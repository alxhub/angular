//! JavaScript code printer / serializer for Output AST.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ng_template_parser::parse_util::{ParseLocation, ParseSourceSpan};

use super::ast::{
    BinaryOperator, FnParam, LeadingComment, LiteralValue, LocalizedStringExpr, OutputExpr,
    OutputLiteralMapEntry, OutputStmt, UnaryOperator, VarModifier,
};

/// A source-map point recorded while printing Output AST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintedMapping {
    /// UTF-8 byte offset within the printed `text`.
    pub offset: usize,
    /// URL of the source file, as recorded on the Output AST's `ParseSourceSpan`.
    pub source: String,
    /// Content of the source file, when the span carries it.
    pub source_content: Option<Arc<str>>,
    /// UTF-8 byte offset into the source file.
    pub source_offset: usize,
    /// Zero-based line in the source file.
    pub line: u32,
    /// Zero-based UTF-16 column in the source file.
    pub column: u32,
}

/// Text produced by [`OutputAstPrinter`], along with the source-map points it maps back to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrintedCode {
    pub text: String,
    pub mappings: Vec<PrintedMapping>,
}

/// The module key the template pipeline gives `@angular/core` references
/// (`OutputExpr::external(CORE_MODULE, ...)`), where upstream's `Identifiers` carry the
/// `@angular/core` module name. A printer resolves it to the file's namespace alias for
/// `@angular/core` (`with_core_namespace`), as upstream's `ExpressionPrinter` resolves module names
/// when it prints an `ExternalExpr`. Without one it prints as `i0`, the alias of a file that binds
/// no conflicting name.
pub const CORE_MODULE: &str = "i0";

/// Serializes Output AST expressions and statements into JavaScript source code.
#[derive(Debug, Clone)]
pub struct OutputAstPrinter {
    indent_level: usize,
    indent_str: &'static str,
    buffer: String,
    single_quotes: bool,
    print_types: bool,
    /// The namespace alias `CORE_MODULE` references print through.
    core_namespace: String,
    /// Variable names declared with `const`, matching upstream `EmitterVisitor.constVariableNames`.
    const_variable_names: HashSet<String>,
    /// The span text is currently attributed to, or `None` before the first ranged node.
    current_span: Option<ParseSourceSpan>,
    /// Whether a ranged node just started or ended, so the next printed text records a point.
    needs_point: bool,
    /// Set by a ranged node whose immediate child must not record its own range (literal array
    /// entries, `$localize` placeholders).
    suppress_next_span: bool,
    /// Leading comments are emitted before a node's start mapping, so they don't record points.
    in_comment: bool,
    /// Recorded `(utf8_byte_offset_in_buffer, span)` points.
    points: Vec<(usize, ParseSourceSpan)>,
}

/// Whether `expr` is an unparenthesized ECMAScript `OptionalExpression` chain
/// (e.g. `a?.b`, `a?.b.c(1)`, `a?.[k]`), which cannot appear directly as the tag of a
/// tagged template literal without surrounding parentheses.
fn contains_optional_chain(expr: &OutputExpr) -> bool {
    match expr.unwrap_span() {
        OutputExpr::ReadProp(rp) => rp.optional || contains_optional_chain(&rp.receiver),
        OutputExpr::ReadKey(rk) => rk.optional || contains_optional_chain(&rk.receiver),
        OutputExpr::InvokeFunctionExpr {
            fn_expr, optional, ..
        } => *optional || contains_optional_chain(fn_expr),
        _ => false,
    }
}

impl Default for OutputAstPrinter {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputAstPrinter {
    pub fn new() -> Self {
        Self {
            indent_level: 0,
            indent_str: "  ",
            buffer: String::new(),
            single_quotes: false,
            print_types: true,
            core_namespace: CORE_MODULE.to_string(),
            const_variable_names: HashSet::new(),
            current_span: None,
            needs_point: false,
            suppress_next_span: false,
            in_comment: false,
            points: Vec::new(),
        }
    }

    fn before_write(&mut self) {
        if self.in_comment {
            return;
        }
        // Once a child prints something, it is no longer the "immediate child" to suppress.
        self.suppress_next_span = false;
        if self.needs_point {
            if let Some(span) = self.current_span.clone() {
                self.record_point(self.buffer.len(), span);
            }
        }
    }

    fn record_point(&mut self, offset: usize, span: ParseSourceSpan) {
        if let Some(last) = self.points.last_mut() {
            if last.0 == offset {
                // Several nodes starting at the same position: the innermost one wins, as in TypeScript.
                last.1 = span;
                self.needs_point = false;
                return;
            }
        }
        self.points.push((offset, span));
        self.needs_point = false;
    }

    fn write_str(&mut self, s: &str) {
        if !s.is_empty() {
            self.before_write();
            self.buffer.push_str(s);
        }
    }

    fn write_char(&mut self, c: char) {
        self.before_write();
        self.buffer.push(c);
    }

    fn with_span(
        &mut self,
        span: Option<&ParseSourceSpan>,
        suppress_child: bool,
        f: impl FnOnce(&mut Self),
    ) {
        let effective_span = if self.suppress_next_span {
            self.suppress_next_span = false;
            None
        } else {
            span
        };
        let Some(span) = effective_span.filter(|s| !s.start.file.url.is_empty()) else {
            f(self);
            return;
        };
        let end_span = ParseSourceSpan::new(span.end.clone(), span.end.clone());
        self.current_span = Some(span.clone());
        self.needs_point = true;
        self.suppress_next_span = suppress_child;
        f(self);
        self.suppress_next_span = false;
        // Anything printed after the node maps to its end, until the next ranged node starts.
        self.current_span = Some(end_span);
        self.needs_point = true;
    }

    fn with_comments(&mut self, f: impl FnOnce(&mut Self)) {
        let prev = self.in_comment;
        self.in_comment = true;
        f(self);
        self.in_comment = prev;
    }

    /// Pre-populates the set of `const` variable names already in scope.
    pub fn with_const_variables<'a>(mut self, names: impl IntoIterator<Item = &'a str>) -> Self {
        self.const_variable_names
            .extend(names.into_iter().map(str::to_string));
        self
    }

    /// Prints `CORE_MODULE` references through `core_namespace`, the file's alias for
    /// `@angular/core` (`ImportManager::get_or_create_namespace("@angular/core")`).
    pub fn with_core_namespace(mut self, core_namespace: impl Into<String>) -> Self {
        self.core_namespace = core_namespace.into();
        self
    }

    pub fn with_single_quotes(mut self, single_quotes: bool) -> Self {
        self.single_quotes = single_quotes;
        self
    }

    pub fn with_types(mut self, print_types: bool) -> Self {
        self.print_types = print_types;
        self
    }

    pub fn with_indent_level(mut self, indent_level: usize) -> Self {
        self.indent_level = indent_level;
        self
    }

    /// Serializes a single statement.
    pub fn print_stmt(&mut self, stmt: &OutputStmt) {
        match stmt {
            OutputStmt::IfStmt {
                condition,
                true_case,
                false_case,
            } => {
                self.write_indent();
                self.write_str("if (");
                self.print_expr_with_precedence(condition, 0);
                self.write_str(") {");

                if true_case.is_empty() && false_case.is_empty() {
                    self.write_str("}\n");
                    return;
                }

                self.write_char('\n');
                self.indent_level += 1;
                for s in true_case {
                    self.print_stmt(s);
                }
                self.indent_level -= 1;

                if !false_case.is_empty() {
                    self.write_indent();
                    self.write_str("} else {\n");
                    self.indent_level += 1;
                    for s in false_case {
                        self.print_stmt(s);
                    }
                    self.indent_level -= 1;
                }

                self.write_indent();
                self.write_str("}\n");
            }
            OutputStmt::ExpressionStmt(expr) => {
                self.write_indent();
                let needs_parens = matches!(
                    expr.unwrap_span(),
                    OutputExpr::Literal(
                        LiteralValue::String(_) | LiteralValue::SingleQuoteString(_)
                    )
                );
                if needs_parens {
                    self.write_char('(');
                }
                self.print_expr_with_precedence(expr, 0);
                if needs_parens {
                    self.write_char(')');
                }
                self.write_str(";\n");
            }
            OutputStmt::ReturnStmt {
                value: opt_expr,
                leading_comments,
            } => {
                self.print_leading_comments(leading_comments);
                self.write_indent();
                if let Some(expr) = opt_expr {
                    self.write_str("return ");
                    let unwrapped = expr.unwrap_span();
                    let is_assign = matches!(
                        unwrapped,
                        OutputExpr::BinaryOperatorExpr {
                            op,
                            ..
                        } if op.is_assignment()
                    );
                    let is_binary_with_cond =
                        matches!(unwrapped, OutputExpr::BinaryOperatorExpr { .. })
                            && expr_contains_conditional(unwrapped);
                    let needs_parens = is_assign || is_binary_with_cond;
                    if needs_parens {
                        self.write_char('(');
                        self.print_expr_with_precedence(expr, 0);
                        self.write_char(')');
                    } else {
                        self.print_expr_with_precedence(expr, 0);
                    }
                    self.write_str(";\n");
                } else {
                    self.write_str("return;\n");
                }
            }
            OutputStmt::DeclareVarStmt {
                name,
                value,
                modifier,
                type_name,
            } => {
                self.write_indent();
                match modifier {
                    super::ast::VarModifier::Var => self.write_str("var "),
                    super::ast::VarModifier::Let => self.write_str("let "),
                    super::ast::VarModifier::Const => self.write_str("const "),
                }
                self.write_str(name);
                if self.print_types {
                    if let Some(t) = type_name {
                        self.write_str(": ");
                        self.write_str(t);
                    }
                }
                if let Some(val) = value {
                    self.write_str(" = ");
                    self.print_expr_with_precedence(val, 0);
                }
                self.write_str(";\n");
                if matches!(modifier, VarModifier::Const) {
                    self.const_variable_names.insert(name.clone());
                }
            }
            OutputStmt::DeclareFnStmt {
                name,
                params,
                body,
                return_type,
            } => {
                self.write_indent();
                self.write_str("function ");
                self.write_str(name);
                self.write_char('(');
                self.print_params(params);
                self.write_char(')');
                if self.print_types {
                    if let Some(ret) = return_type {
                        self.write_str(": ");
                        self.write_str(ret);
                    }
                }
                self.write_str(" {\n");
                self.indent_level += 1;
                for s in body {
                    self.print_stmt(s);
                }
                self.indent_level -= 1;
                self.write_indent();
                self.write_str("}\n");
            }
            OutputStmt::Comment(text) => {
                self.with_comments(|p| {
                    p.write_indent();
                    p.write_str(text);
                    p.write_char('\n');
                });
            }
        }
    }

    /// Upstream `AbstractEmitterVisitor.printLeadingComments`.
    fn print_leading_comments(&mut self, comments: &[LeadingComment]) {
        self.with_comments(|p| {
            for comment in comments {
                if comment.multiline {
                    p.write_indent();
                    p.write_str("/* ");
                    p.write_str(&comment.text);
                    p.write_str(" */");
                    p.write_char(if comment.trailing_newline { '\n' } else { ' ' });
                } else {
                    for line in comment.text.split('\n') {
                        p.write_indent();
                        p.write_str("// ");
                        p.write_str(line);
                        p.write_char('\n');
                    }
                }
            }
        });
    }

    /// Upstream `printLeadingComments` for an expression-level node (a literal map entry): the
    /// comments precede it on the same line, or end it with a line break.
    fn print_inline_leading_comments(&mut self, comments: &[LeadingComment]) {
        self.with_comments(|p| {
            for comment in comments {
                if comment.multiline {
                    p.write_str("/* ");
                    p.write_str(&comment.text);
                    p.write_str(" */");
                    p.write_char(if comment.trailing_newline { '\n' } else { ' ' });
                } else {
                    for line in comment.text.split('\n') {
                        p.write_str("// ");
                        p.write_str(line);
                        p.write_char('\n');
                    }
                }
            }
        });
    }

    /// Serializes multiple statements.
    pub fn print_stmts(&mut self, stmts: &[OutputStmt]) {
        for stmt in stmts {
            self.print_stmt(stmt);
        }
    }

    /// Serializes an expression at top-level precedence.
    pub fn print_expr(&mut self, expr: &OutputExpr) {
        self.print_expr_with_precedence(expr, 0);
    }

    fn print_call_chain(&mut self, expr: &OutputExpr) {
        enum Frame<'a> {
            Span(Option<ParseSourceSpan>),
            Call {
                args: &'a [OutputExpr],
                optional: bool,
                wrap_fn_parens: bool,
            },
        }
        // Unroll left-nested `WithSourceSpan` / `InvokeFunctionExpr` chains iteratively so
        // 256-link instruction chains use O(1) stack space (critical for WASM's 1MB stack).
        let mut frames: Vec<Frame<'_>> = Vec::new();
        let mut cur = expr;
        loop {
            match cur {
                OutputExpr::WithSourceSpan { expr: inner, span }
                    if matches!(inner.unwrap_span(), OutputExpr::InvokeFunctionExpr { .. }) =>
                {
                    let effective = if self.suppress_next_span {
                        self.suppress_next_span = false;
                        None
                    } else {
                        span.0.as_deref().filter(|s| !s.start.file.url.is_empty())
                    };
                    let end_span = effective.map(|s| {
                        let end = ParseSourceSpan::new(s.end.clone(), s.end.clone());
                        self.current_span = Some(s.clone());
                        self.needs_point = true;
                        self.suppress_next_span = false;
                        end
                    });
                    frames.push(Frame::Span(end_span));
                    cur = inner;
                }
                OutputExpr::InvokeFunctionExpr {
                    fn_expr,
                    args,
                    optional,
                } => {
                    let wrap_fn_parens = matches!(
                        fn_expr.unwrap_span(),
                        OutputExpr::FunctionExpr { .. } | OutputExpr::ArrowFunctionExpr { .. }
                    );
                    frames.push(Frame::Call {
                        args,
                        optional: *optional,
                        wrap_fn_parens,
                    });
                    cur = fn_expr;
                }
                _ => break,
            }
        }

        let wrap_base = matches!(
            frames.last(),
            Some(Frame::Call {
                wrap_fn_parens: true,
                ..
            })
        );
        if wrap_base {
            self.write_char('(');
        }
        self.print_expr_with_precedence(cur, 17);
        if wrap_base {
            self.write_char(')');
        }

        for frame in frames.into_iter().rev() {
            match frame {
                Frame::Span(Some(end_span)) => {
                    self.suppress_next_span = false;
                    self.current_span = Some(end_span);
                    self.needs_point = true;
                }
                Frame::Span(None) => {}
                Frame::Call { args, optional, .. } => {
                    if optional {
                        self.write_str("?.(");
                    } else {
                        self.write_char('(');
                    }
                    for (i, arg) in args.iter().enumerate() {
                        if i > 0 {
                            self.write_str(", ");
                        }
                        let is_assignment = matches!(
                            arg.unwrap_span(),
                            OutputExpr::BinaryOperatorExpr { op, .. } if op.is_assignment()
                        );
                        if is_assignment {
                            self.write_char('(');
                        }
                        self.print_expr_with_precedence(arg, 0);
                        if is_assignment {
                            self.write_char(')');
                        }
                    }
                    self.write_char(')');
                }
            }
        }
    }

    fn print_expr_with_precedence(&mut self, expr: &OutputExpr, min_precedence: u8) {
        if matches!(expr.unwrap_span(), OutputExpr::InvokeFunctionExpr { .. }) {
            self.print_call_chain(expr);
            return;
        }
        match expr {
            OutputExpr::WithSourceSpan { expr, span } => {
                // Mirror TS `EmitterVisitor.visitLiteralArrayExpr`: for array literals with a
                // source span, map each entry to the array's span with `suppress_child = true`
                // rather than wrapping `[` and `]`.
                if let OutputExpr::LiteralArray(items) = expr.as_ref() {
                    self.write_char('[');
                    for (i, item) in items.iter().enumerate() {
                        if i > 0 {
                            self.write_str(", ");
                        }
                        self.with_span(span.0.as_deref(), true, |p| {
                            p.print_expr_with_precedence(item, 0);
                        });
                    }
                    self.write_char(']');
                    return;
                }
                self.with_span(span.0.as_deref(), false, |p| {
                    p.print_expr_with_precedence(expr, min_precedence);
                });
            }
            OutputExpr::LocalizedString(loc) => {
                let LocalizedStringExpr {
                    head,
                    parts,
                    expressions,
                    placeholder_spans,
                    source_span,
                } = loc.as_ref();
                self.with_span(source_span.0.as_deref(), false, |p| {
                    p.write_str("$localize");
                    let count = expressions.len();
                    p.with_span(head.source_span.0.as_deref(), false, |p| {
                        p.write_char('`');
                        p.write_str(&head.raw_text);
                        if count > 0 {
                            p.write_str("${");
                        } else {
                            p.write_char('`');
                        }
                        for (i, expr) in expressions.iter().enumerate() {
                            let ph_span = placeholder_spans.get(i).and_then(|s| s.0.as_deref());
                            p.with_span(ph_span, true, |p| {
                                p.print_expr_with_precedence(expr, 0);
                            });
                            if let Some(part) = parts.get(i) {
                                p.with_span(part.source_span.0.as_deref(), false, |p| {
                                    p.write_char('}');
                                    p.write_str(&part.raw_text);
                                    if i + 1 < count {
                                        p.write_str("${");
                                    } else {
                                        p.write_char('`');
                                    }
                                });
                            }
                        }
                    });
                });
            }
            OutputExpr::ReadVar(name) => {
                self.write_str(name);
            }
            OutputExpr::ReadProp(prop) => {
                let is_fn_expr =
                    matches!(prop.receiver.unwrap_span(), OutputExpr::FunctionExpr { .. });
                if is_fn_expr {
                    self.write_char('(');
                }
                self.print_expr_with_precedence(&prop.receiver, 17);
                if is_fn_expr {
                    self.write_char(')');
                }
                if prop.optional {
                    self.write_str("?.");
                } else {
                    self.write_char('.');
                }
                self.write_str(&prop.name);
            }
            OutputExpr::ReadKey(key) => {
                let is_fn_expr =
                    matches!(key.receiver.unwrap_span(), OutputExpr::FunctionExpr { .. });
                if is_fn_expr {
                    self.write_char('(');
                }
                self.print_expr_with_precedence(&key.receiver, 17);
                if is_fn_expr {
                    self.write_char(')');
                }
                if key.optional {
                    self.write_str("?.[");
                } else {
                    self.write_char('[');
                }
                self.print_expr_with_precedence(&key.index, 0);
                self.write_char(']');
            }
            OutputExpr::Parenthesized(expr) => {
                if matches!(
                    expr.unwrap_span(),
                    OutputExpr::PipeBind { .. }
                        | OutputExpr::PipeBindVariadic { .. }
                        | OutputExpr::IrArrowFunction(_)
                ) {
                    self.print_expr_with_precedence(expr, min_precedence);
                } else {
                    self.write_char('(');
                    self.print_expr_with_precedence(expr, 0);
                    self.write_char(')');
                }
            }
            OutputExpr::UnaryOperator(unary) => {
                let is_update = matches!(
                    unary.op,
                    UnaryOperator::Increment | UnaryOperator::Decrement
                );
                if self.print_types && is_update && self.references_const_variable(&unary.expr) {
                    self.add_unique_single_line_comment(" @ts-ignore");
                }
                let need_parens = min_precedence > 15;
                if need_parens {
                    self.write_char('(');
                }
                if unary.is_prefix {
                    let op = unary.op.as_str();
                    self.write_str(op);
                    let operand_start = self.buffer.len();
                    self.print_expr_with_precedence(&unary.expr, 16);
                    // Keep `-(-x)` and `+(++x)` from fusing into `--x`/`+++x`.
                    let fuses = matches!(op, "+" | "-" | "++" | "--")
                        && self.buffer[operand_start..].starts_with(&op[..1]);
                    if fuses {
                        self.buffer.insert(operand_start, ' ');
                        for (offset, _) in &mut self.points {
                            if *offset >= operand_start {
                                *offset += 1;
                            }
                        }
                    }
                } else {
                    self.print_expr_with_precedence(&unary.expr, 16);
                    self.write_str(unary.op.as_str());
                }
                if need_parens {
                    self.write_char(')');
                }
            }
            OutputExpr::Literal(val) => match val {
                LiteralValue::Null => self.write_str("null"),
                LiteralValue::Undefined => self.write_str("undefined"),
                LiteralValue::Bool(b) => {
                    self.write_str(if *b { "true" } else { "false" });
                }
                LiteralValue::Number(n) => {
                    self.write_str(&number_to_js_string(*n));
                }
                LiteralValue::String(s) => {
                    self.print_escaped_string(s);
                }
                LiteralValue::SingleQuoteString(s) => {
                    self.print_escaped_single_quote_string(s);
                }
            },
            OutputExpr::LiteralArray(items) => {
                self.write_char('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        self.write_str(", ");
                    }
                    self.print_expr_with_precedence(item, 0);
                }
                self.write_char(']');
            }
            OutputExpr::LiteralMap(entries) => {
                self.write_char('{');
                for (i, entry) in entries.iter().enumerate() {
                    match entry {
                        OutputLiteralMapEntry::Property {
                            key,
                            quoted,
                            value,
                            leading_comments,
                        } => {
                            let has_leading_comments = !leading_comments.is_empty();
                            if i > 0 {
                                self.write_str(if has_leading_comments { ",\n" } else { ", " });
                            } else if has_leading_comments {
                                self.write_char('\n');
                            }
                            self.print_inline_leading_comments(leading_comments);
                            if *quoted {
                                self.print_escaped_single_quote_string(key);
                            } else if is_valid_js_identifier(key) {
                                self.write_str(key);
                            } else {
                                self.print_escaped_string(key);
                            }
                            self.write_str(": ");
                            self.print_expr_with_precedence(value, 0);
                        }
                        OutputLiteralMapEntry::Spread(expr) => {
                            if i > 0 {
                                self.write_str(", ");
                            }
                            self.write_str("...");
                            self.print_expr_with_precedence(expr, 0);
                        }
                    }
                }
                self.write_char('}');
            }
            OutputExpr::Spread(expr) => {
                self.write_str("...");
                self.print_expr_with_precedence(expr, 0);
            }
            OutputExpr::RegularExpression { pattern, flags } => {
                self.write_char('/');
                self.write_str(pattern);
                self.write_char('/');
                self.write_str(flags);
            }
            OutputExpr::TemplateLiteral {
                elements,
                expressions,
            } => {
                let first_span = elements.first().and_then(|e| e.source_span.0.as_deref());
                self.with_span(first_span, false, |p| {
                    p.write_char('`');
                    for (i, part) in elements.iter().enumerate() {
                        p.with_span(part.source_span.0.as_deref(), false, |p| {
                            p.write_str(&part.raw_text);
                        });
                        if i < expressions.len() {
                            p.write_str("${");
                            p.print_expr_with_precedence(&expressions[i], 0);
                            p.write_char('}');
                        }
                    }
                    p.write_char('`');
                });
            }
            OutputExpr::TaggedTemplateLiteral { tag, template } => {
                if self.print_types && matches!(tag.unwrap_span(), OutputExpr::Literal(_)) {
                    self.add_unique_single_line_comment(" @ts-ignore");
                }
                // ECMAScript forbids an unparenthesized OptionalExpression as the tag of a
                // TaggedTemplate (SyntaxError: Invalid tagged template on optional chain).
                if contains_optional_chain(tag) {
                    self.write_char('(');
                    self.print_expr_with_precedence(tag, 0);
                    self.write_char(')');
                } else {
                    self.print_expr_with_precedence(tag, 17);
                }
                self.print_expr_with_precedence(template, 0);
            }
            OutputExpr::Block(stmts) => {
                self.write_str("{\n");
                self.indent_level += 1;
                for stmt in stmts {
                    self.write_indent();
                    self.print_stmt(stmt);
                    self.write_char('\n');
                }
                self.indent_level -= 1;
                self.write_indent();
                self.write_char('}');
            }
            OutputExpr::FunctionExpr {
                name,
                params,
                body,
                return_type,
            } => {
                self.write_str("function");
                if let Some(n) = name {
                    self.write_char(' ');
                    self.write_str(n);
                }
                self.write_char('(');
                self.print_params(params);
                self.write_char(')');
                if self.print_types {
                    if let Some(ret) = return_type {
                        self.write_str(": ");
                        self.write_str(ret);
                    }
                }

                if body.is_empty() {
                    self.write_str(" {}");
                    return;
                }

                self.write_str(" {\n");
                self.indent_level += 1;
                for s in body {
                    self.print_stmt(s);
                }
                self.indent_level -= 1;
                self.write_indent();
                self.write_char('}');
            }
            OutputExpr::BinaryOperatorExpr { op, lhs, rhs } => {
                // Mirror TS `ExpressionPrinter.visitBinaryOperatorExpr`: emit a `// @ts-ignore`
                // guard when TypeScript would reject an expression in the generated runtime
                // template code that Angular's TCB/OOB diagnostics already cover (or allow via
                // extra parenthesization).
                if self.print_types
                    && (binary_needs_ts_ignore(*op, lhs, rhs)
                        || (op.is_assignment() && self.references_const_variable(lhs)))
                {
                    self.add_unique_single_line_comment(" @ts-ignore");
                }
                let op_prec = op.precedence();
                let need_parens = op_prec < min_precedence;

                if need_parens {
                    self.write_char('(');
                }

                if op.is_assignment() {
                    self.print_expr_with_precedence(lhs, op_prec + 1);
                    self.write_char(' ');
                    self.write_str(op.as_str());
                    self.write_char(' ');
                    self.print_expr_with_precedence(rhs, op_prec);
                } else {
                    self.print_binary_operand(*op, lhs, false);
                    self.write_char(' ');
                    self.write_str(op.as_str());
                    self.write_char(' ');
                    self.print_binary_operand(*op, rhs, true);
                }

                if need_parens {
                    self.write_char(')');
                }
            }
            OutputExpr::InvokeFunctionExpr {
                fn_expr,
                args,
                optional,
            } => {
                let is_fn_expr = matches!(
                    fn_expr.unwrap_span(),
                    OutputExpr::FunctionExpr { .. } | OutputExpr::ArrowFunctionExpr { .. }
                );
                if is_fn_expr {
                    self.write_char('(');
                }
                self.print_expr_with_precedence(fn_expr, 17);
                if is_fn_expr {
                    self.write_char(')');
                }

                if *optional {
                    self.write_str("?.(");
                } else {
                    self.write_char('(');
                }
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        self.write_str(", ");
                    }
                    // An assignment passed as an argument is parenthesized, as Prettier (which
                    // formats the output of the TypeScript pipeline) prints it.
                    let is_assignment = matches!(
                        arg.unwrap_span(),
                        OutputExpr::BinaryOperatorExpr { op, .. } if op.is_assignment()
                    );
                    if is_assignment {
                        self.write_char('(');
                    }
                    self.print_expr_with_precedence(arg, 0);
                    if is_assignment {
                        self.write_char(')');
                    }
                }
                self.write_char(')');
            }
            // Upstream `AbstractEmitterVisitor.visitInstantiateExpr`.
            OutputExpr::InstantiateExpr { class_expr, args } => {
                self.write_str("new ");
                self.print_expr_with_precedence(class_expr, 17);
                self.write_char('(');
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        self.write_str(", ");
                    }
                    self.print_expr_with_precedence(arg, 0);
                }
                self.write_char(')');
            }
            OutputExpr::ExternalExpr { module, name } => {
                if let Some(m) = module {
                    let namespace = if m == CORE_MODULE {
                        self.core_namespace.clone()
                    } else {
                        m.clone()
                    };
                    self.write_str(&namespace);
                    self.write_char('.');
                }
                self.write_str(name);
            }
            OutputExpr::WrappedNodeExpr(code) => {
                self.write_str(code);
            }
            // Upstream `AbstractEmitterVisitor.visitDynamicImportExpr`.
            OutputExpr::DynamicImport(url) => {
                self.write_str("import(");
                self.print_escaped_string(url);
                self.write_char(')');
            }
            OutputExpr::WithLeadingComments { expr, comments } => {
                self.print_inline_leading_comments(comments);
                self.print_expr_with_precedence(expr, min_precedence);
            }
            OutputExpr::ConditionalExpr {
                condition,
                true_expr,
                false_expr,
            } => {
                let needs_parens = min_precedence > 3;
                if needs_parens {
                    self.write_char('(');
                }
                self.print_conditional_operand(condition, 4);
                self.write_str(" ? ");
                self.print_conditional_operand(true_expr, 0);
                self.write_str(" : ");
                self.print_conditional_operand(false_expr, 3);
                if needs_parens {
                    self.write_char(')');
                }
            }
            OutputExpr::PipeBind {
                slot,
                var_offset,
                exp,
                args,
                ..
            } => {
                let fn_name = match args.len() {
                    0 => "ɵɵpipeBind1",
                    1 => "ɵɵpipeBind2",
                    2 => "ɵɵpipeBind3",
                    3 => "ɵɵpipeBind4",
                    _ => "ɵɵpipeBindV",
                };
                self.print_core_symbol(fn_name);
                self.write_char('(');
                self.write_str(&slot.to_string());
                self.write_str(", ");
                self.write_str(&var_offset.to_string());
                self.write_str(", ");
                self.print_expr_with_precedence(exp, 0);
                for arg in args {
                    self.write_str(", ");
                    self.print_expr_with_precedence(arg, 0);
                }
                self.write_char(')');
            }
            OutputExpr::PipeBindVariadic {
                slot,
                var_offset,
                args_expr,
                ..
            } => {
                self.print_core_symbol("ɵɵpipeBindV");
                self.write_char('(');
                self.write_str(&slot.to_string());
                self.write_str(", ");
                self.write_str(&var_offset.to_string());
                self.write_str(", ");
                self.print_expr_with_precedence(args_expr, 0);
                self.write_char(')');
            }
            OutputExpr::PureFunctionExpr {
                var_offset,
                fn_name,
                args,
                ..
            } => {
                let num_args = args.len();
                if num_args <= 8 {
                    self.print_core_symbol(&format!("ɵɵpureFunction{}", num_args));
                    self.write_char('(');
                    self.write_str(&var_offset.to_string());
                    self.write_str(", ");
                    self.write_str(fn_name);
                    for arg in args {
                        self.write_str(", ");
                        self.print_expr_with_precedence(arg, 0);
                    }
                    self.write_char(')');
                } else {
                    self.print_core_symbol("ɵɵpureFunctionV");
                    self.write_char('(');
                    self.write_str(&var_offset.to_string());
                    self.write_str(", ");
                    self.write_str(fn_name);
                    self.write_str(", [");
                    for (i, arg) in args.iter().enumerate() {
                        if i > 0 {
                            self.write_str(", ");
                        }
                        self.print_expr_with_precedence(arg, 0);
                    }
                    self.write_str("])");
                }
            }
            OutputExpr::ArrowFunctionExpr {
                params,
                body,
                return_type,
            } => {
                self.write_char('(');
                self.print_params(params);
                self.write_char(')');
                if self.print_types {
                    if let Some(ret) = return_type {
                        self.write_str(": ");
                        self.write_str(ret);
                    }
                }
                self.write_str(" => ");
                let is_obj = matches!(body.unwrap_span(), OutputExpr::LiteralMap(_));
                if is_obj {
                    self.write_char('(');
                }
                self.print_expr_with_precedence(body, 0);
                if is_obj {
                    self.write_char(')');
                }
            }
            OutputExpr::ContextLetReference { slot, .. } => {
                self.print_core_symbol("ɵɵreadContextLet");
                self.write_str(&format!("({})", slot));
            }
            OutputExpr::Reference { slot, .. } => {
                self.print_core_symbol("ɵɵreference");
                self.write_str(&format!("({})", slot));
            }
            OutputExpr::Empty => {}
            OutputExpr::Interpolation {
                strings,
                expressions,
                ..
            } => {
                let n = expressions.len();
                if n <= 8 {
                    let fn_name = if n == 0 {
                        "ɵɵinterpolate".to_string()
                    } else {
                        format!("ɵɵinterpolate{}", n)
                    };
                    self.print_core_symbol(&fn_name);
                    self.write_char('(');
                    for (i, expr) in expressions.iter().enumerate() {
                        self.print_escaped_single_quote_string(
                            strings.get(i).unwrap_or(&String::new()),
                        );
                        self.write_str(", ");
                        self.print_expr_with_precedence(expr, 0);
                        if i + 1 < n || !strings.get(n).map(|s| s.is_empty()).unwrap_or(true) {
                            self.write_str(", ");
                        }
                    }
                    if let Some(last) = strings.get(n) {
                        if !last.is_empty() {
                            self.print_escaped_single_quote_string(last);
                        }
                    }
                    self.write_char(')');
                } else {
                    self.print_core_symbol("ɵɵinterpolateV");
                    self.write_str("([");
                    for (i, expr) in expressions.iter().enumerate() {
                        if i > 0 {
                            self.write_str(", ");
                        }
                        self.print_escaped_single_quote_string(
                            strings.get(i).unwrap_or(&String::new()),
                        );
                        self.write_str(", ");
                        self.print_expr_with_precedence(expr, 0);
                    }
                    if let Some(last) = strings.get(n) {
                        if !last.is_empty() {
                            self.write_str(", ");
                            self.print_escaped_single_quote_string(last);
                        }
                    }
                    self.write_str("])");
                }
            }
            OutputExpr::AssignTemporary { expr, name, .. } => {
                if let Some(n) = name {
                    self.write_char('(');
                    self.write_str(n);
                    self.write_str(" = ");
                    self.print_expr_with_precedence(expr, 1);
                    self.write_char(')');
                } else {
                    self.print_expr_with_precedence(expr, min_precedence);
                }
            }
            OutputExpr::ReadTemporary { name, .. } => {
                if let Some(n) = name {
                    self.write_str(n);
                }
            }
            OutputExpr::SafeTernary { guard, expr } => {
                let needs_parens = min_precedence > 3;
                if needs_parens {
                    self.write_char('(');
                }
                self.print_expr_with_precedence(guard, 10);
                self.write_str(" == null ? null : ");
                self.print_conditional_operand(expr, 3);
                if needs_parens {
                    self.write_char(')');
                }
            }
            OutputExpr::SafeNavigationMigration(inner) | OutputExpr::ConstCollected(inner) => {
                self.print_expr_with_precedence(inner, min_precedence);
            }
            OutputExpr::LexicalRead(name) => {
                self.write_str(name);
            }
            OutputExpr::Context(xref) => {
                self.write_str(&format!("ctx_xref_{}", xref.0));
            }
            OutputExpr::BoundaryState(xref) => {
                self.write_str(&format!("bnd_xref_{}", xref.0));
            }
            OutputExpr::Invalid => {
                self.print_core_symbol("ɵɵinvalid");
                self.write_str("()");
            }
            // IR expressions which `reify` lowers to output expressions; they are only printed
            // when debugging the IR.
            OutputExpr::ReadVariable { xref, name } => match name {
                Some(name) => self.write_str(name),
                None => self.write_str(&format!("var_xref_{}", xref.0)),
            },
            OutputExpr::NextContext { steps } => {
                self.write_str(&format!("ɵnextContext({})", steps));
            }
            OutputExpr::GetCurrentView => self.write_str("ɵgetCurrentView()"),
            OutputExpr::RestoreView(_) => self.write_str("ɵrestoreView()"),
            OutputExpr::ResetView(inner) => {
                self.write_str("ɵresetView(");
                self.print_expr_with_precedence(inner, 0);
                self.write_char(')');
            }
            OutputExpr::StoreLet { value, .. } => {
                self.write_str("ɵstoreLet(");
                self.print_expr_with_precedence(value, 0);
                self.write_char(')');
            }
            OutputExpr::TrackContext(_) => self.write_str("this"),
            OutputExpr::SlotLiteral(xref) => {
                self.write_str(&format!("slot_xref_{}", xref.0));
            }
            OutputExpr::TwoWayBindingSet { .. } => self.write_str("ɵtwoWayBindingSet()"),
            OutputExpr::IrArrowFunction(func) => {
                self.write_str(&format!("ɵarrowFunction({})", func.index));
            }
            OutputExpr::ForeignContent { view, .. } => {
                self.write_str(&format!("ɵforeignContent({})", view.0));
            }
        }
    }

    /// Prints an operand of the (non-assignment) binary operator `parent`.
    ///
    /// A binary operand is parenthesized when `binary_operand_needs_parens`
    /// says so; any other operand is parenthesized by precedence alone (the
    /// left operand binds at the operator's level, the right one tighter, as
    /// every non-assignment binary operator is left-associative or, for `**`,
    /// parenthesized explicitly).
    fn print_binary_operand(&mut self, parent: BinaryOperator, operand: &OutputExpr, is_rhs: bool) {
        let OutputExpr::BinaryOperatorExpr { op, .. } = operand.unwrap_span() else {
            let parent_prec = parent.precedence();
            let min = if is_rhs || parent == BinaryOperator::Exponentiation {
                parent_prec + 1
            } else {
                parent_prec
            };
            self.print_expr_with_precedence(operand, min);
            return;
        };
        if binary_operand_needs_parens(parent, *op, is_rhs) {
            self.write_char('(');
            self.print_expr_with_precedence(operand, 0);
            self.write_char(')');
        } else {
            self.print_expr_with_precedence(operand, 0);
        }
    }

    /// Prints the test or a branch of a conditional. A `??` operand is
    /// parenthesized: the goldens hold Prettier's normal form, which wraps
    /// nullish coalescing inside a conditional for readability.
    fn print_conditional_operand(&mut self, operand: &OutputExpr, min_precedence: u8) {
        if matches!(
            operand.unwrap_span(),
            OutputExpr::BinaryOperatorExpr {
                op: BinaryOperator::NullishCoalesce,
                ..
            }
        ) {
            self.write_char('(');
            self.print_expr_with_precedence(operand, 0);
            self.write_char(')');
        } else {
            self.print_expr_with_precedence(operand, min_precedence);
        }
    }

    fn print_params(&mut self, params: &[FnParam]) {
        for (i, param) in params.iter().enumerate() {
            if i > 0 {
                self.write_str(", ");
            }
            self.write_str(&param.name);
            if self.print_types {
                if let Some(type_name) = &param.type_name {
                    self.write_str(": ");
                    self.write_str(type_name);
                }
            }
        }
    }

    fn print_escaped_string(&mut self, s: &str) {
        if self.single_quotes {
            self.print_escaped_single_quote_string(s);
        } else {
            self.print_escaped_double_quote_string(s);
        }
    }

    fn print_escaped_double_quote_string(&mut self, s: &str) {
        self.write_char('"');
        self.push_escaped_string_body(s, '"');
        self.write_char('"');
    }

    fn print_escaped_single_quote_string(&mut self, s: &str) {
        if s.contains('\'') && !s.contains('"') {
            self.print_escaped_double_quote_string(s);
            return;
        }
        self.write_char('\'');
        self.push_escaped_string_body(s, '\'');
        self.write_char('\'');
    }

    /// Escapes a string literal body to match upstream `AbstractEmitterVisitor` /
    /// `ExpressionPrinter` (`escapeIdentifier(..., /* escapeNonAscii */ true)`):
    /// escapes the delimiting quote, `\`, `\n`, `\r`, C0 control characters
    /// (`\0`/`\x00`, `\b`, `\t`, `\v`, `\f`, `\u00XX`), and all non-ASCII UTF-16
    /// code units (`\uXXXX`, including `\uFFFD` i18n markers and surrogate pairs).
    fn push_escaped_string_body(&mut self, s: &str, quote: char) {
        use std::fmt::Write as _;

        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                c if c == quote => {
                    self.buffer.push('\\');
                    self.buffer.push(quote);
                }
                '\\' => self.buffer.push_str("\\\\"),
                '\n' => self.buffer.push_str("\\n"),
                '\r' => self.buffer.push_str("\\r"),
                '\t' => self.buffer.push_str("\\t"),
                '\u{0008}' => self.buffer.push_str("\\b"),
                '\u{000B}' => self.buffer.push_str("\\v"),
                '\u{000C}' => self.buffer.push_str("\\f"),
                '\0' => {
                    let next_is_digit = chars.peek().is_some_and(char::is_ascii_digit);
                    self.buffer
                        .push_str(if next_is_digit { "\\x00" } else { "\\0" });
                }
                c if c <= '\u{001F}' || c >= '\u{0080}' => {
                    let mut buf = [0u16; 2];
                    for unit in c.encode_utf16(&mut buf) {
                        let _ = write!(self.buffer, "\\u{:04X}", *unit);
                    }
                }
                _ => self.buffer.push(c),
            }
        }
    }

    fn write_indent(&mut self) {
        for _ in 0..self.indent_level {
            self.buffer.push_str(self.indent_str);
        }
    }

    /// Prints `<core namespace>.<name>`: an `@angular/core` symbol an IR expression lowers to.
    fn print_core_symbol(&mut self, name: &str) {
        let ns = self.core_namespace.clone();
        self.write_str(&ns);
        self.write_char('.');
        self.write_str(name);
    }

    /// Inserts `//<comment_text>` on its own line immediately before the current line unless the
    /// preceding line already matches it, mirroring `EmitterVisitorContext.addUniqueSingleLineComment`.
    fn add_unique_single_line_comment(&mut self, comment_text: &str) {
        let comment = format!("//{comment_text}");
        let current_line_start = self.buffer.rfind('\n').map_or(0, |idx| idx + 1);
        if current_line_start > 0 {
            let prev_line_end = current_line_start - 1;
            let prev_line_start = self.buffer[..prev_line_end]
                .rfind('\n')
                .map_or(0, |idx| idx + 1);
            let prev_line = &self.buffer[prev_line_start..prev_line_end];
            if prev_line.trim_start() == comment {
                return;
            }
        }
        let indent = if current_line_start < self.buffer.len() {
            let indent_len = self.buffer[current_line_start..]
                .bytes()
                .take_while(|&b| b == b' ')
                .count();
            self.buffer[current_line_start..current_line_start + indent_len].to_string()
        } else {
            self.indent_str.repeat(self.indent_level)
        };
        let insertion = format!("{indent}{comment}\n");
        let delta = insertion.len();
        self.buffer.insert_str(current_line_start, &insertion);
        for (offset, _) in &mut self.points {
            if *offset >= current_line_start {
                *offset += delta;
            }
        }
    }

    /// Whether `target` (ignoring wrapping parentheses) reads a `const`-declared variable.
    fn references_const_variable(&self, mut target: &OutputExpr) -> bool {
        loop {
            target = target.unwrap_span();
            if let OutputExpr::Parenthesized(inner) = target {
                target = inner;
            } else {
                break;
            }
        }
        matches!(target, OutputExpr::ReadVar(name) if self.const_variable_names.contains(name))
    }

    /// Consumes the printer and returns the accumulated source code.
    pub fn finish(self) -> String {
        self.buffer
    }

    /// Consumes the printer and returns both the accumulated source code and recorded source
    /// mappings.
    pub fn finish_with_mappings(mut self) -> PrintedCode {
        if self.needs_point {
            if let Some(span) = self.current_span.take() {
                self.record_point(self.buffer.len(), span);
            }
        }
        let mut line_starts_cache: HashMap<usize, (Arc<str>, Vec<usize>)> = HashMap::new();
        let mappings = self
            .points
            .into_iter()
            .map(|(offset, span)| {
                let file = &span.start.file;
                let file_key = Arc::as_ptr(file) as usize;
                let (content_arc, line_starts) =
                    line_starts_cache.entry(file_key).or_insert_with(|| {
                        let content: Arc<str> = Arc::from(file.content.as_str());
                        let mut starts = vec![0usize];
                        for (idx, b) in content.bytes().enumerate() {
                            if b == b'\n' {
                                starts.push(idx + 1);
                            }
                        }
                        (content, starts)
                    });
                let source_offset = span.start.offset;
                let (line, column) = if source_offset <= content_arc.len()
                    && content_arc.is_char_boundary(source_offset)
                {
                    let line_idx = line_starts
                        .partition_point(|&start| start <= source_offset)
                        .saturating_sub(1);
                    let col = content_arc[line_starts[line_idx]..source_offset]
                        .encode_utf16()
                        .count() as u32;
                    (line_idx as u32, col)
                } else {
                    (span.start.line as u32, span.start.col as u32)
                };
                PrintedMapping {
                    offset,
                    source: file.url.clone(),
                    source_content: Some(Arc::clone(content_arc)),
                    source_offset,
                    line,
                    column,
                }
            })
            .collect();
        PrintedCode {
            text: self.buffer,
            mappings,
        }
    }
}

/// Converts a single [`ParseLocation`] into a [`PrintedMapping`] at byte `offset` in the printed
/// output, computing `(line, utf16_column)` from the location's source file content when possible.
pub fn location_to_printed_mapping(offset: usize, loc: &ParseLocation) -> PrintedMapping {
    let content = loc.file.content.as_str();
    let source_offset = loc.offset;
    let (line, column) =
        if source_offset <= content.len() && content.is_char_boundary(source_offset) {
            let prefix = &content[..source_offset];
            let line_start = prefix.rfind('\n').map_or(0, |i| i + 1);
            let line = prefix.bytes().filter(|&b| b == b'\n').count() as u32;
            let col = prefix[line_start..].encode_utf16().count() as u32;
            (line, col)
        } else {
            (loc.line as u32, loc.col as u32)
        };
    PrintedMapping {
        offset,
        source: loc.file.url.clone(),
        source_content: Some(Arc::from(content)),
        source_offset,
        line,
        column,
    }
}

fn is_numeric_operator(op: BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::Bigger
            | BinaryOperator::BiggerEquals
            | BinaryOperator::Lower
            | BinaryOperator::LowerEquals
            | BinaryOperator::Minus
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
            | BinaryOperator::Modulo
            | BinaryOperator::Exponentiation
    )
}

fn is_equality_operator(op: BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::Equals
            | BinaryOperator::NotEquals
            | BinaryOperator::Identical
            | BinaryOperator::NotIdentical
    )
}

fn is_valid_typeof_value(value: &str) -> bool {
    matches!(
        value,
        "string" | "number" | "bigint" | "boolean" | "symbol" | "undefined" | "object" | "function"
    )
}

fn is_not_expr(expr: &OutputExpr) -> bool {
    matches!(
        expr.unwrap_span(),
        OutputExpr::UnaryOperator(u) if u.op == UnaryOperator::Not
    )
}

fn is_typeof_expr(expr: &OutputExpr) -> bool {
    matches!(
        expr.unwrap_span(),
        OutputExpr::UnaryOperator(u) if u.op == UnaryOperator::Typeof
    )
}

fn is_never_nullish(expr: &OutputExpr) -> bool {
    match expr.unwrap_span() {
        OutputExpr::Parenthesized(inner) => is_never_nullish(inner),
        OutputExpr::BinaryOperatorExpr { op, .. } => !matches!(
            op,
            BinaryOperator::And | BinaryOperator::Or | BinaryOperator::NullishCoalesce
        ),
        OutputExpr::UnaryOperator(u) => matches!(
            u.op,
            UnaryOperator::Not
                | UnaryOperator::Minus
                | UnaryOperator::Plus
                | UnaryOperator::Increment
                | UnaryOperator::Decrement
        ),
        OutputExpr::Literal(_) => true,
        _ => false,
    }
}

fn is_non_boolean_literal(expr: &OutputExpr) -> bool {
    matches!(
        expr.unwrap_span(),
        OutputExpr::Literal(val) if !matches!(val, LiteralValue::Bool(_))
    )
}

fn is_invalid_typeof_literal(expr: &OutputExpr) -> bool {
    match expr.unwrap_span() {
        OutputExpr::Literal(LiteralValue::String(s) | LiteralValue::SingleQuoteString(s)) => {
            !is_valid_typeof_value(s)
        }
        OutputExpr::Literal(_) => true,
        _ => false,
    }
}

fn binary_needs_ts_ignore(op: BinaryOperator, lhs: &OutputExpr, rhs: &OutputExpr) -> bool {
    if op == BinaryOperator::NullishCoalesce {
        return is_never_nullish(lhs);
    }
    if op == BinaryOperator::In {
        return matches!(rhs.unwrap_span(), OutputExpr::Literal(_));
    }
    if op == BinaryOperator::InstanceOf {
        return matches!(lhs.unwrap_span(), OutputExpr::Literal(_));
    }
    if is_numeric_operator(op) {
        return is_not_expr(lhs) || is_not_expr(rhs);
    }
    if is_equality_operator(op) {
        return (is_not_expr(lhs) && is_non_boolean_literal(rhs))
            || (is_not_expr(rhs) && is_non_boolean_literal(lhs))
            || (is_typeof_expr(lhs) && is_invalid_typeof_literal(rhs))
            || (is_typeof_expr(rhs) && is_invalid_typeof_literal(lhs));
    }
    false
}

fn is_valid_js_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// Helper function to convert an `OutputStmt` into a formatted JavaScript string.
pub fn stmt_to_js(stmt: &OutputStmt) -> String {
    let mut printer = OutputAstPrinter::new();
    printer.print_stmt(stmt);
    printer.finish()
}

pub fn stmt_to_js_single_quotes(stmt: &OutputStmt) -> String {
    let mut printer = OutputAstPrinter::new().with_single_quotes(true);
    printer.print_stmt(stmt);
    printer.finish()
}

/// Helper function to convert an `OutputExpr` into a JavaScript expression string.
pub fn expr_to_js(expr: &OutputExpr) -> String {
    let mut printer = OutputAstPrinter::new();
    printer.print_expr(expr);
    printer.finish()
}

pub fn expr_to_js_single_quotes(expr: &OutputExpr) -> String {
    let mut printer = OutputAstPrinter::new().with_single_quotes(true);
    printer.print_expr(expr);
    printer.finish()
}

/// Helper function to convert a slice of `OutputStmt` into a JavaScript string.
pub fn stmts_to_js(stmts: &[OutputStmt]) -> String {
    let mut printer = OutputAstPrinter::new();
    printer.print_stmts(stmts);
    printer.finish()
}

pub fn stmts_to_js_single_quotes(stmts: &[OutputStmt]) -> String {
    let mut printer = OutputAstPrinter::new().with_single_quotes(true);
    printer.print_stmts(stmts);
    printer.finish()
}

/// `stmts_to_js_single_quotes`, printing `CORE_MODULE` references through `core_namespace`.
pub fn stmts_to_js_single_quotes_with_core(stmts: &[OutputStmt], core_namespace: &str) -> String {
    let mut printer = OutputAstPrinter::new()
        .with_single_quotes(true)
        .with_core_namespace(core_namespace);
    printer.print_stmts(stmts);
    printer.finish()
}

impl OutputStmt {
    pub fn to_js(&self) -> String {
        stmt_to_js(self)
    }

    pub fn to_js_single_quotes(&self) -> String {
        stmt_to_js_single_quotes(self)
    }

    /// `to_js`, printing `CORE_MODULE` references through `core_namespace`.
    pub fn to_js_with_core(&self, core_namespace: &str) -> String {
        let mut printer = OutputAstPrinter::new().with_core_namespace(core_namespace);
        printer.print_stmt(self);
        printer.finish()
    }

    /// `to_js_single_quotes`, printing `CORE_MODULE` references through `core_namespace`.
    pub fn to_js_single_quotes_with_core(&self, core_namespace: &str) -> String {
        stmts_to_js_single_quotes_with_core(std::slice::from_ref(self), core_namespace)
    }
}

impl OutputExpr {
    pub fn to_js(&self) -> String {
        expr_to_js(self)
    }

    pub fn to_js_single_quotes(&self) -> String {
        expr_to_js_single_quotes(self)
    }

    /// `to_js`, printing `CORE_MODULE` references through `core_namespace`.
    pub fn to_js_with_core(&self, core_namespace: &str) -> String {
        let mut printer = OutputAstPrinter::new().with_core_namespace(core_namespace);
        printer.print_expr(self);
        printer.finish()
    }

    /// `to_js_single_quotes`, printing `CORE_MODULE` references through `core_namespace`.
    pub fn to_js_single_quotes_with_core(&self, core_namespace: &str) -> String {
        let mut printer = OutputAstPrinter::new()
            .with_single_quotes(true)
            .with_core_namespace(core_namespace);
        printer.print_expr(self);
        printer.finish()
    }
}

/// Whether the binary operand `child` of the binary `parent` is printed in
/// parentheses.
///
/// Parentheses the grammar requires come first: a looser-binding operand, a
/// right operand of equal precedence (every binary operator here is
/// left-associative, and `**` operands are grouped explicitly), and `??` mixed
/// with `&&`/`||`, which JavaScript rejects without them. This is the grouping
/// upstream gets from TypeScript's parenthesizer when ngtsc's translator builds
/// `ts.BinaryExpression` nodes.
///
/// The remaining cases add parentheses that are redundant but clarify mixed
/// operators (`(a && b) || c`, `(a * b) % c`, `(a == b) == c`). They mirror
/// Prettier's `needsParens`/`shouldFlatten`, since emitted output is compared
/// against goldens stored in Prettier's normal form.
fn binary_operand_needs_parens(
    parent: BinaryOperator,
    child: BinaryOperator,
    is_rhs: bool,
) -> bool {
    use BinaryOperator as Op;
    let is_logical = |op: Op| matches!(op, Op::And | Op::Or | Op::NullishCoalesce);
    if is_logical(parent)
        && is_logical(child)
        && ((parent == Op::NullishCoalesce) != (child == Op::NullishCoalesce))
    {
        return true;
    }
    let (parent_prec, child_prec) = (parent.precedence(), child.precedence());
    if parent_prec > child_prec {
        return true;
    }
    if parent_prec == child_prec {
        return is_rhs || !should_flatten(parent, child);
    }
    if child == Op::Modulo {
        return matches!(parent, Op::Plus | Op::Minus);
    }
    (parent == Op::Or && child == Op::And) || matches!(parent, Op::BitwiseOr | Op::BitwiseAnd)
}

/// Whether a chain of `parent` and `child` operators of equal precedence
/// prints without grouping (Prettier's `shouldFlatten`).
fn should_flatten(parent: BinaryOperator, child: BinaryOperator) -> bool {
    use BinaryOperator as Op;
    let is_equality = |op: Op| {
        matches!(
            op,
            Op::Equals | Op::NotEquals | Op::Identical | Op::NotIdentical
        )
    };
    let is_multiplicative = |op: Op| matches!(op, Op::Multiply | Op::Divide | Op::Modulo);
    if parent == Op::Exponentiation || (is_equality(parent) && is_equality(child)) {
        return false;
    }
    if (child == Op::Modulo && is_multiplicative(parent))
        || (parent == Op::Modulo && is_multiplicative(child))
    {
        return false;
    }
    !(is_multiplicative(parent) && is_multiplicative(child) && parent != child)
}

/// Formats a number the way upstream's emitter does (`${value}`, i.e.
/// JavaScript's `Number.prototype.toString`), so `Infinity`, `-Infinity` and
/// `NaN` print as such and large or small magnitudes use exponent notation.
/// The exponent is written without `+` (`1e21`), the normal form of the
/// goldens (Prettier normalizes numeric literals that way).
fn number_to_js_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value == 0.0 {
        return "0".to_string();
    }
    if value.is_sign_negative() {
        return format!("-{}", number_to_js_string(-value));
    }
    if value.is_infinite() {
        return "Infinity".to_string();
    }
    // Rust's `{:e}` gives the shortest digits that round-trip, as JavaScript
    // does: `d[.ddd]e<exp>`.
    let formatted = format!("{value:e}");
    let (mantissa, exponent) = formatted.split_once('e').unwrap_or((&formatted, "0"));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let k = digits.len() as i32;
    // ECMAScript Number::toString: `n` is the position of the decimal point.
    let n = exponent + 1;
    if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else if k == 1 {
        format!("{digits}e{}", n - 1)
    } else {
        format!("{}.{}e{}", &digits[..1], &digits[1..], n - 1)
    }
}

fn expr_contains_conditional(expr: &OutputExpr) -> bool {
    match expr.unwrap_span() {
        OutputExpr::ConditionalExpr { .. } => true,
        OutputExpr::Parenthesized(inner) => expr_contains_conditional(inner),
        OutputExpr::BinaryOperatorExpr { lhs, rhs, .. } => {
            expr_contains_conditional(lhs) || expr_contains_conditional(rhs)
        }
        OutputExpr::UnaryOperator(u) => expr_contains_conditional(&u.expr),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_instantiate_expr_with_parenthesized_binary_class() {
        let expr = OutputExpr::instantiate(
            OutputExpr::binary(
                BinaryOperator::Or,
                OutputExpr::variable("t"),
                OutputExpr::variable("Cls"),
            ),
            vec![OutputExpr::variable("a"), OutputExpr::number(1.0)],
        );
        assert_eq!(expr_to_js_single_quotes(&expr), "new (t || Cls)(a, 1)");
    }

    #[test]
    fn prints_leading_comments_of_literal_map_entries() {
        let expr = OutputExpr::LiteralMap(vec![OutputLiteralMapEntry::Property {
            key: "type".to_string(),
            quoted: false,
            value: OutputExpr::variable("Dep"),
            leading_comments: vec![LeadingComment::ts_ignore()],
        }]);
        assert_eq!(
            expr_to_js_single_quotes(&expr),
            "{\n/* @ts-ignore */\ntype: Dep}"
        );
    }

    #[test]
    fn escapes_i18n_fffd_and_non_ascii_and_control_chars_in_strings() {
        assert_eq!(
            expr_to_js(&OutputExpr::string("\u{FFFD}/*4:3\u{FFFD}")),
            r#""\uFFFD/*4:3\uFFFD""#
        );
        assert_eq!(
            expr_to_js_single_quotes(&OutputExpr::single_quote_string("\u{FFFD}*2:1\u{FFFD}")),
            r"'\uFFFD*2:1\uFFFD'"
        );
        assert_eq!(
            expr_to_js_single_quotes(&OutputExpr::string("Jos\u{00E9} & \u{1F60A}")),
            r"'Jos\u00E9 & \uD83D\uDE0A'"
        );
        assert_eq!(expr_to_js(&OutputExpr::string("🚀")), r#""\uD83D\uDE80""#);
        assert_eq!(
            expr_to_js_single_quotes(&OutputExpr::string(
                "a\tb\u{0008}c\u{000B}d\u{000C}e\0f\09\u{0001}\u{001F}"
            )),
            r"'a\tb\bc\vd\fe\0f\x009\u0001\u001F'"
        );
        // Single-quote strings containing `'` without `"` switch to double quotes and still escape.
        assert_eq!(
            expr_to_js_single_quotes(&OutputExpr::single_quote_string("it's \u{FFFD}0\u{FFFD}")),
            r#""it's \uFFFD0\uFFFD""#
        );
    }

    #[test]
    fn escapes_non_ascii_in_localize_placeholder_expressions_but_not_template_raw_text() {
        use super::super::ast::TemplateLiteralElement;

        let expr = OutputExpr::TaggedTemplateLiteral {
            tag: Box::new(OutputExpr::variable("$localize")),
            template: Box::new(OutputExpr::TemplateLiteral {
                elements: vec![
                    TemplateLiteralElement::with_raw_text(
                        ":\u{241F}123:Hello \u{00A0}".to_string(),
                        ":\u{241F}123:Hello \u{00A0}".to_string(),
                    ),
                    TemplateLiteralElement::with_raw_text(
                        ":INTERPOLATION:!".to_string(),
                        ":INTERPOLATION:!".to_string(),
                    ),
                ],
                expressions: vec![OutputExpr::single_quote_string("\u{FFFD}0\u{FFFD}")],
            }),
        };
        assert_eq!(
            expr_to_js_single_quotes(&expr),
            "$localize`:\u{241F}123:Hello \u{00A0}${'\\uFFFD0\\uFFFD'}:INTERPOLATION:!`"
        );
    }

    #[test]
    fn quotes_and_escapes_non_ascii_literal_map_keys() {
        let expr = OutputExpr::LiteralMap(vec![
            OutputLiteralMapEntry::property("fooBar", OutputExpr::number(1.0)),
            OutputLiteralMapEntry::property("foo\u{00E9}", OutputExpr::number(2.0)),
            OutputLiteralMapEntry::quoted_property(
                "closeBlockElse",
                OutputExpr::string("\u{FFFD}/*4:3\u{FFFD}"),
            ),
        ]);
        assert_eq!(
            expr_to_js_single_quotes(&expr),
            r"{fooBar: 1, 'foo\u00E9': 2, 'closeBlockElse': '\uFFFD/*4:3\uFFFD'}"
        );
    }

    #[test]
    fn emits_ts_ignore_for_const_assignments_and_updates() {
        use super::super::ast::UnaryOperatorExpr;

        let unary = |op: UnaryOperator, expr: OutputExpr, is_prefix: bool| {
            OutputExpr::UnaryOperator(UnaryOperatorExpr {
                op,
                expr: Box::new(expr),
                is_prefix,
            })
        };

        let stmts = vec![
            OutputStmt::declare_const("y_r2", OutputExpr::variable("val"), None),
            OutputStmt::DeclareVarStmt {
                name: "mut_r3".to_string(),
                value: Some(OutputExpr::number(0.0)),
                modifier: VarModifier::Let,
                type_name: None,
            },
            OutputStmt::ReturnStmt {
                value: Some(OutputExpr::binary(
                    BinaryOperator::Assign,
                    OutputExpr::variable("y_r2"),
                    unary(UnaryOperator::Not, OutputExpr::variable("y_r2"), true),
                )),
                leading_comments: Vec::new(),
            },
            OutputStmt::ExpressionStmt(unary(
                UnaryOperator::Increment,
                OutputExpr::variable("y_r2"),
                false,
            )),
            OutputStmt::ExpressionStmt(unary(
                UnaryOperator::Decrement,
                OutputExpr::variable("y_r2"),
                true,
            )),
            OutputStmt::ExpressionStmt(OutputExpr::binary(
                BinaryOperator::Assign,
                OutputExpr::variable("prop"),
                unary(
                    UnaryOperator::Increment,
                    OutputExpr::variable("y_r2"),
                    false,
                ),
            )),
            OutputStmt::ExpressionStmt(OutputExpr::binary(
                BinaryOperator::PlusAssign,
                OutputExpr::Parenthesized(Box::new(OutputExpr::variable("y_r2"))),
                OutputExpr::number(1.0),
            )),
            // Writes to `let` variables must not get `// @ts-ignore`.
            OutputStmt::ExpressionStmt(OutputExpr::binary(
                BinaryOperator::Assign,
                OutputExpr::variable("mut_r3"),
                OutputExpr::number(2.0),
            )),
            OutputStmt::ExpressionStmt(unary(
                UnaryOperator::Increment,
                OutputExpr::variable("mut_r3"),
                false,
            )),
        ];
        let printed = stmts_to_js_single_quotes(&stmts);
        assert_eq!(
            printed,
            concat!(
                "const y_r2 = val;\n",
                "let mut_r3 = 0;\n",
                "// @ts-ignore\n",
                "return (y_r2 = !y_r2);\n",
                "// @ts-ignore\n",
                "y_r2++;\n",
                "// @ts-ignore\n",
                "--y_r2;\n",
                "// @ts-ignore\n",
                "prop = y_r2++;\n",
                "// @ts-ignore\n",
                "(y_r2) += 1;\n",
                "mut_r3 = 2;\n",
                "mut_r3++;\n",
            )
        );

        // `with_types(false)` suppresses every `// @ts-ignore`.
        let mut js_printer = OutputAstPrinter::new()
            .with_single_quotes(true)
            .with_types(false);
        js_printer.print_stmts(&stmts);
        assert!(!js_printer.finish().contains("@ts-ignore"));
    }

    #[test]
    fn emits_ts_ignore_for_binary_and_tagged_template_guards() {
        use super::super::ast::UnaryOperatorExpr;

        let not = |expr: OutputExpr| {
            OutputExpr::UnaryOperator(UnaryOperatorExpr {
                op: UnaryOperator::Not,
                expr: Box::new(expr),
                is_prefix: true,
            })
        };
        let typeof_expr = |expr: OutputExpr| {
            OutputExpr::UnaryOperator(UnaryOperatorExpr {
                op: UnaryOperator::Typeof,
                expr: Box::new(expr),
                is_prefix: true,
            })
        };

        let cases: Vec<(&str, OutputExpr, bool)> = vec![
            (
                "invalid in literal rhs",
                OutputExpr::binary(
                    BinaryOperator::In,
                    OutputExpr::single_quote_string("foo"),
                    OutputExpr::single_quote_string("foobar"),
                ),
                true,
            ),
            (
                "valid in variable rhs",
                OutputExpr::binary(
                    BinaryOperator::In,
                    OutputExpr::single_quote_string("foo"),
                    OutputExpr::variable("obj"),
                ),
                false,
            ),
            (
                "invalid instanceof literal lhs",
                OutputExpr::binary(
                    BinaryOperator::InstanceOf,
                    OutputExpr::single_quote_string("foo"),
                    OutputExpr::variable("String"),
                ),
                true,
            ),
            (
                "valid instanceof variable lhs",
                OutputExpr::binary(
                    BinaryOperator::InstanceOf,
                    OutputExpr::variable("x"),
                    OutputExpr::variable("String"),
                ),
                false,
            ),
            (
                "misused not in equality with string",
                OutputExpr::binary(
                    BinaryOperator::Identical,
                    not(typeof_expr(OutputExpr::variable("x"))),
                    OutputExpr::single_quote_string("object"),
                ),
                true,
            ),
            (
                "not in equality with boolean literal",
                OutputExpr::binary(
                    BinaryOperator::Identical,
                    not(OutputExpr::variable("x")),
                    OutputExpr::bool(true),
                ),
                false,
            ),
            (
                "invalid typeof comparison",
                OutputExpr::binary(
                    BinaryOperator::Identical,
                    typeof_expr(OutputExpr::variable("x")),
                    OutputExpr::single_quote_string("foobar"),
                ),
                true,
            ),
            (
                "valid typeof comparison",
                OutputExpr::binary(
                    BinaryOperator::Identical,
                    typeof_expr(OutputExpr::variable("x")),
                    OutputExpr::single_quote_string("string"),
                ),
                false,
            ),
            (
                "numeric op with not",
                OutputExpr::binary(
                    BinaryOperator::Bigger,
                    not(OutputExpr::variable("a")),
                    OutputExpr::number(1.0),
                ),
                true,
            ),
            (
                "nullish coalesce with never-nullish lhs",
                OutputExpr::binary(
                    BinaryOperator::NullishCoalesce,
                    OutputExpr::binary(
                        BinaryOperator::Identical,
                        OutputExpr::variable("a"),
                        OutputExpr::variable("b"),
                    ),
                    OutputExpr::variable("c"),
                ),
                true,
            ),
            (
                "nullish coalesce with nullable lhs",
                OutputExpr::binary(
                    BinaryOperator::NullishCoalesce,
                    OutputExpr::variable("a"),
                    OutputExpr::variable("b"),
                ),
                false,
            ),
            (
                "tagged template with literal tag",
                OutputExpr::tagged_template_literal(
                    OutputExpr::null(),
                    OutputExpr::template_literal(vec!["foo".to_string()], vec![]),
                ),
                true,
            ),
            (
                "tagged template with identifier tag",
                OutputExpr::tagged_template_literal(
                    OutputExpr::variable("tag"),
                    OutputExpr::template_literal(vec!["foo".to_string()], vec![]),
                ),
                false,
            ),
        ];

        for (label, expr, expect_ignore) in cases {
            let printed = stmt_to_js_single_quotes(&OutputStmt::ExpressionStmt(expr.clone()));
            assert_eq!(
                printed.starts_with("// @ts-ignore\n"),
                expect_ignore,
                "case '{label}' produced:\n{printed}"
            );

            // Never emit `@ts-ignore` when `print_types` is false.
            let mut js_printer = OutputAstPrinter::new()
                .with_single_quotes(true)
                .with_types(false);
            js_printer.print_stmt(&OutputStmt::ExpressionStmt(expr));
            assert!(
                !js_printer.finish().contains("@ts-ignore"),
                "case '{label}' emitted @ts-ignore in JS mode"
            );
        }
    }

    #[test]
    fn deduplicates_ts_ignore_on_same_line() {
        let expr = OutputExpr::binary(
            BinaryOperator::And,
            OutputExpr::binary(
                BinaryOperator::In,
                OutputExpr::single_quote_string("a"),
                OutputExpr::single_quote_string("b"),
            ),
            OutputExpr::binary(
                BinaryOperator::InstanceOf,
                OutputExpr::single_quote_string("c"),
                OutputExpr::variable("String"),
            ),
        );
        let printed = stmt_to_js_single_quotes(&OutputStmt::ExpressionStmt(expr));
        assert_eq!(
            printed.matches("// @ts-ignore").count(),
            1,
            "expected single @ts-ignore, got:\n{printed}"
        );
    }

    #[test]
    fn records_source_mappings_across_spans_and_shifts_on_ts_ignore() {
        use crate::output::ast::{SourceSpan, TemplateLiteralElement};
        use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile, ParseSourceSpan};

        let file = ParseSourceFile::new("<div>🚀</div>", "/test.html");
        let span = |start: usize, end: usize| {
            SourceSpan::new(ParseSourceSpan::new(
                ParseLocation::new(file.clone(), start, 0, start),
                ParseLocation::new(file.clone(), end, 0, end),
            ))
        };

        // `add_unique_single_line_comment` inserts `// @ts-ignore\n` before the current line and
        // must shift previously recorded points on that line forward.
        let expr = OutputExpr::binary(
            BinaryOperator::In,
            OutputExpr::variable("a").with_span(span(0, 5)),
            OutputExpr::single_quote_string("b"),
        );
        let mut printer = OutputAstPrinter::new().with_single_quotes(true);
        printer.print_stmt(&OutputStmt::ExpressionStmt(expr));
        let printed = printer.finish_with_mappings();
        assert_eq!(printed.text, "// @ts-ignore\na in 'b';\n");
        let a_offset = printed.text.find("a in 'b'").unwrap();
        assert_eq!(printed.mappings[0].offset, a_offset);
        assert_eq!(printed.mappings[0].source, "/test.html");
        assert_eq!(
            (printed.mappings[0].line, printed.mappings[0].column),
            (0, 0)
        );

        // UTF-16 column after multi-byte emoji `🚀` (4 UTF-8 bytes = 2 UTF-16 code units).
        let after_emoji_byte = "<div>🚀".len();
        let end_span = span(after_emoji_byte, file.content.len());
        let mut emoji_printer = OutputAstPrinter::new().with_single_quotes(true);
        emoji_printer.print_expr(&OutputExpr::variable("x").with_span(end_span));
        let emoji_printed = emoji_printer.finish_with_mappings();
        assert_eq!(emoji_printed.mappings[0].column, 7); // "<div>" (5) + "🚀" (2 UTF-16 units)

        // `$localize` maps head, placeholder (suppressing inner literal), and tail parts.
        let loc_expr = OutputExpr::LocalizedString(Box::new(LocalizedStringExpr {
            head: TemplateLiteralElement::new("Hi ").with_source_span(span(0, 5)),
            parts: vec![TemplateLiteralElement::new(":PH:!").with_source_span(span(9, 15))],
            expressions: vec![OutputExpr::single_quote_string("p").with_span(span(0, 1))],
            placeholder_spans: vec![span(5, 9)],
            source_span: span(0, 15),
        }));
        let mut loc_printer = OutputAstPrinter::new().with_single_quotes(true);
        loc_printer.print_expr(&loc_expr);
        let loc_printed = loc_printer.finish_with_mappings();
        assert_eq!(loc_printed.text, "$localize`Hi ${'p'}:PH:!`");
        let ph_offset = loc_printed.text.find("'p'").unwrap();
        let ph_mapping = loc_printed
            .mappings
            .iter()
            .find(|m| m.offset == ph_offset)
            .expect("placeholder mapping");
        assert_eq!(ph_mapping.source_offset, 5);
    }
}
