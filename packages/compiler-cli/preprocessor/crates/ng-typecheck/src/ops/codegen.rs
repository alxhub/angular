//! Text-based code generation for type check blocks (upstream `typecheck/ops/codegen.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/codegen.ts

use std::cell::RefCell;
use std::fmt::Write as _;
use std::rc::Rc;

use ng_template_parser::expression_parser::ast::AbsoluteSourceSpan;
use ng_template_parser::parse_util::ParseSourceSpan;

use crate::api::{TcbSpanFile, TcbSpanOffsets};
use crate::comments::{CommentTriviaType, ExpressionIdentifier};

/// A span a [`TcbExpr`] can record: either an expression span or a template node span
/// (`AbsoluteSourceSpan | ParseSourceSpan`).
#[derive(Debug, Clone, Copy)]
pub enum TcbSpan<'s> {
    Absolute(AbsoluteSourceSpan),
    Parse(&'s ParseSourceSpan),
}

impl From<AbsoluteSourceSpan> for TcbSpan<'_> {
    fn from(span: AbsoluteSourceSpan) -> Self {
        TcbSpan::Absolute(span)
    }
}

impl<'s> From<&'s ParseSourceSpan> for TcbSpan<'s> {
    fn from(span: &'s ParseSourceSpan) -> Self {
        TcbSpan::Parse(span)
    }
}

/// The offsets a span comment records for a [`TcbSpan`], made by a [`TcbSpans`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseSpanInfo {
    start: usize,
    end: usize,
}

/// Turns the spans of one text (the template's, or the class file's for host bindings) into the
/// offsets the type check block's span comments record (see [`TcbSpanOffsets`]).
///
/// Upstream's `addParseSpanInfo` writes a span's offsets as they are. Here every span goes
/// through the converter of the file it points into, which a [`Scope`](crate::ops::scope::Scope)
/// knows for the nodes it holds.
#[derive(Clone, Copy)]
pub struct TcbSpans<'s> {
    offsets: &'s dyn TcbSpanOffsets,
    file: TcbSpanFile,
}

impl<'s> TcbSpans<'s> {
    pub fn new(offsets: &'s dyn TcbSpanOffsets, file: TcbSpanFile) -> Self {
        Self { offsets, file }
    }

    /// The text the spans point into.
    pub fn file(&self) -> TcbSpanFile {
        self.file
    }

    /// The offsets the span comment of `span` records.
    pub fn info<'x>(&self, span: impl Into<TcbSpan<'x>>) -> ParseSpanInfo {
        let (start, end) = match span.into() {
            TcbSpan::Absolute(span) => (span.start, span.end),
            TcbSpan::Parse(span) => (span.start.offset, span.end.offset),
        };
        ParseSpanInfo {
            start: self.offsets.tcb_offset(self.file, start),
            end: self.offsets.tcb_offset(self.file, end),
        }
    }
}

/// The state of a [`TcbExpr`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct TcbExprState {
    source: String,
    /// Text for the content containing the expression's location information.
    span_comment: Option<String>,
    /// Text for the content containing the expression's identifier.
    identifier_comment: Option<String>,
    /// Text of the comment instructing the type checker to ignore diagnostics coming from this
    /// expression.
    ignore_comment: Option<String>,
}

/// Represents an expression generated within a type check block (upstream `TcbExpr`).
///
/// Upstream's `TcbExpr` is an object that is passed around and mutated in place, and the
/// generated code depends on that sharing: `Scope.executeOp` returns the very expression it
/// caches for an op, so a caller that wraps it (`wrapForTypeChecker`) changes what later
/// resolutions of the op read. `TcbExpr` is therefore a shared handle: `clone` aliases the same
/// expression, as copying an object reference does in TypeScript, and `TcbExpr::new` creates a
/// new one.
#[derive(Debug, Clone)]
pub struct TcbExpr(Rc<RefCell<TcbExprState>>);

impl PartialEq for TcbExpr {
    fn eq(&self, other: &Self) -> bool {
        *self.0.borrow() == *other.0.borrow()
    }
}

impl Eq for TcbExpr {}

impl TcbExpr {
    pub fn new(source: impl Into<String>) -> Self {
        Self(Rc::new(RefCell::new(TcbExprState {
            source: source.into(),
            span_comment: None,
            identifier_comment: None,
            ignore_comment: None,
        })))
    }

    /// Wraps a string value in quotes and escapes relevant characters (upstream
    /// `quoteAndEscape`, which passes the value through `JSON.stringify`).
    pub fn quote_and_escape(value: &str) -> String {
        json_stringify(value)
    }

    /// Converts the node's current state to a string, with its comments (upstream `print()`).
    pub fn print(&self) -> String {
        let state = self.0.borrow();
        let mut out = state.source.clone();
        format_comment(&mut out, state.identifier_comment.as_deref());
        format_comment(&mut out, state.ignore_comment.as_deref());
        format_comment(&mut out, state.span_comment.as_deref());
        out
    }

    /// Converts the node's current state to a string, skipping the comments associated with the
    /// expression (upstream `print(true)`).
    pub fn print_ignoring_comments(&self) -> String {
        self.0.borrow().source.clone()
    }

    /// Adds a synthetic comment to the expression that represents the parse span of the provided
    /// node. This comment can later be retrieved as trivia of a node to recover original source
    /// locations.
    ///
    /// The span's offsets come from [`TcbSpans::info`], which converts them to the unit upstream
    /// records.
    pub fn add_parse_span_info(&mut self, span: ParseSpanInfo) -> &mut Self {
        let ParseSpanInfo { start, end } = span;
        self.0.borrow_mut().span_comment = Some(format!("{start},{end}"));
        self
    }

    /// Marks the expression to be ignored for diagnostics.
    pub fn mark_ignore_diagnostics(&mut self) -> &mut Self {
        self.0.borrow_mut().ignore_comment =
            Some(format!("{}:ignore", CommentTriviaType::Diagnostic.as_str()));
        self
    }

    /// Wraps the expression in parenthesis such that inserted span comments become attached to
    /// the proper node.
    pub fn wrap_for_type_checker(&mut self) -> &mut Self {
        let source = format!("({})", self.print());
        let mut state = self.0.borrow_mut();
        state.source = source;
        state.span_comment = None;
        state.identifier_comment = None;
        state.ignore_comment = None;
        drop(state);
        self
    }

    /// Tags the expression with an identifier.
    pub fn add_expression_identifier(
        &mut self,
        identifier: ExpressionIdentifier,
        id: Option<usize>,
    ) -> &mut Self {
        let mut comment = format!(
            "{}:{}",
            CommentTriviaType::ExpressionTypeIdentifier.as_str(),
            identifier.as_str()
        );
        if let Some(id) = id {
            let _ = write!(comment, ":{id}");
        }
        self.0.borrow_mut().identifier_comment = Some(comment);
        self
    }

    /// Builder-style [`TcbExpr::add_parse_span_info`].
    pub fn with_parse_span_info(mut self, span: ParseSpanInfo) -> Self {
        self.add_parse_span_info(span);
        self
    }

    /// Builder-style [`TcbExpr::mark_ignore_diagnostics`].
    pub fn with_ignore_diagnostics(mut self) -> Self {
        self.mark_ignore_diagnostics();
        self
    }

    /// Builder-style [`TcbExpr::wrap_for_type_checker`].
    pub fn wrapped_for_type_checker(mut self) -> Self {
        self.wrap_for_type_checker();
        self
    }

    /// Builder-style [`TcbExpr::add_expression_identifier`].
    pub fn with_expression_identifier(
        mut self,
        identifier: ExpressionIdentifier,
        id: Option<usize>,
    ) -> Self {
        self.add_expression_identifier(identifier, id);
        self
    }
}

/// Format a comment string as a TypeScript comment.
fn format_comment(out: &mut String, content: Option<&str>) {
    let Some(content) = content.filter(|c| !c.is_empty()) else {
        return;
    };
    let _ = write!(out, " /*{content}*/");
}

/// `JSON.stringify` of a string: quotes it, escaping `"`, `\` and control characters as the
/// ECMAScript `QuoteJSONString` operation does.
pub fn json_stringify(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Declares a variable with a specific type.
///
/// * `identifier` - Identifier used to refer to the variable.
/// * `type` - Type that the variable should be initialized to.
pub fn declare_variable(identifier: &TcbExpr, mut r#type: TcbExpr) -> TcbExpr {
    r#type.add_expression_identifier(ExpressionIdentifier::VariableAsExpression, None);
    TcbExpr::new(format!(
        "var {} = null! as {}",
        identifier.print(),
        r#type.print()
    ))
}

/// Formats an array of `TcbExpr` as a block of single statements.
///
/// * `single_line` - Whether to print them on a single line or across multiple (upstream's
///   default is multiple).
pub fn get_statements_block(expressions: &[TcbExpr], single_line: bool) -> String {
    let mut result = String::new();
    for expr in expressions {
        result.push_str(&expr.print());
        result.push(';');
        result.push(if single_line { ' ' } else { '\n' });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_comments_in_upstream_order() {
        let mut expr = TcbExpr::new("a");
        let spans = TcbSpans::new(&crate::api::Utf8SpanOffsets, TcbSpanFile::Template);
        expr.add_parse_span_info(spans.info(AbsoluteSourceSpan::new(1, 2)))
            .mark_ignore_diagnostics()
            .add_expression_identifier(ExpressionIdentifier::Directive, None);
        assert_eq!(expr.print(), "a /*T:DIR*/ /*D:ignore*/ /*1,2*/");
        assert_eq!(expr.print_ignoring_comments(), "a");
        expr.wrap_for_type_checker();
        assert_eq!(expr.print(), "(a /*T:DIR*/ /*D:ignore*/ /*1,2*/)");
    }

    #[test]
    fn quote_and_escape_matches_json_stringify() {
        assert_eq!(
            TcbExpr::quote_and_escape("a\"b\\c\nd\u{1}é"),
            "\"a\\\"b\\\\c\\nd\\u0001é\""
        );
    }

    #[test]
    fn declare_variable_tags_type() {
        let expr = declare_variable(&TcbExpr::new("_t1"), TcbExpr::new("i0.Foo"));
        assert_eq!(expr.print(), "var _t1 = null! as i0.Foo /*T:VAE*/");
    }
}
