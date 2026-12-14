//! OXC-based Type Check Block (`.ngtypecheck.ts`) AST index and `SymbolBuilder` port.
//!
//! Replaces TS6 `ts.createSourceFile` and `@angular/compiler-cli/private/hybrid_analysis`
//! (`findTypeCheckBlock`, `findFirstMatchingNode`, `findSourceLocation`,
//! `hasIgnoreForDiagnosticsMarker`, `hasExpressionIdentifier`, `isInHostBindingTcb`,
//! `SymbolBuilder`) with zero Node.js and zero TS6 dependency.

use std::collections::HashMap;

use ng_template_parser::expression_parser::ast::AST;
use ng_template_parser::r3_ast::Node;
use ng_template_parser::render3::view::t2_api::{
    AstKey, BindingConsumer, BindingNode, BoundTarget, DirectiveOwner, ReferenceTarget,
    TemplateEntity,
};
use ng_typecheck::api::TcbDirectiveMetadata;
use ng_typecheck::comments::ExpressionIdentifier;
use ng_typecheck::host_bindings::HOST_BINDING_GUARD_COMMENT_TEXT;
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::{walk, Visit};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use crate::template_target::{expr_source_span, PathItem, TargetContext, TemplateTarget};
use crate::text::{is_within, utf8_to_utf16_offset};

/// A location inside a `.ngtypecheck.ts` file (UTF-8 byte offset in `tcb_code`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcbLocation {
    pub tcb_path: String,
    pub position_in_file: usize,
}

/// Kind of node indexed in [`ParsedTcb`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcbNodeKind {
    Function,
    VariableDeclarator,
    Identifier,
    PropertyAccess,
    ComputedMember,
    CallExpression,
    AssignmentExpression,
    StringLiteral,
    BlockStatement,
    ExpressionStatement,
    Other,
}

/// Indexed AST node in a `.ngtypecheck.ts` file.
#[derive(Debug, Clone)]
pub struct TcbAstNode {
    pub idx: usize,
    pub parent: Option<usize>,
    pub kind: TcbNodeKind,
    /// UTF-8 byte span `(start, end)` in `tcb_code`.
    pub start: usize,
    pub end: usize,
    /// Identifier / variable / property name when applicable.
    pub name: Option<String>,
    /// For `PropertyAccess` (`obj.prop`), the byte span of `prop`.
    pub property_name_span: Option<(usize, usize)>,
    /// For `CallExpression`, the byte offset just after `(` where arguments begin.
    pub call_args_start: Option<usize>,
    /// For `AssignmentExpression` (`a = b`), the left-hand expression's root identifier name.
    pub lhs_root_ident: Option<String>,
    /// For `PropertyAccess` / `ComputedMember`, the receiver's root identifier name.
    pub receiver_root_ident: Option<String>,
    /// Trailing `/*start,end*/` UTF-16 template span comment attached to this node, if any.
    pub span_comment: Option<(usize, usize)>,
    /// Trailing `/*T:...*/` expression identifiers attached to this node.
    pub expr_ids: Vec<ExpressionIdentifier>,
    /// Trailing `/*D:ignore*/` marker attached to this node.
    pub has_ignore_for_diagnostics: bool,
    /// Whether this node lies inside an `if (true /*hostBindingsBlockGuard*/)` block.
    pub in_host_binding_block: bool,
    /// Index of the owning TCB function in [`ParsedTcb::functions`], if any.
    pub tcb_fn_idx: Option<usize>,
}

/// Indexed TCB function (`/*tcb1*/\nfunction _tcb1(...) { ... }`).
#[derive(Debug, Clone)]
pub struct TcbFunctionInfo {
    pub type_check_id: String,
    pub fn_name: String,
    pub start: usize,
    pub end: usize,
    pub node_idx: usize,
}

/// Parsed comment metadata extracted from OXC's comment stream.
#[derive(Debug, Clone)]
struct ParsedComment {
    start: usize,
    end: usize,
    text: String,
}

/// OXC-parsed and indexed Type Check Block file.
#[derive(Debug, Clone)]
pub struct ParsedTcb {
    pub tcb_path: String,
    pub code: String,
    pub functions: Vec<TcbFunctionInfo>,
    pub nodes: Vec<TcbAstNode>,
    /// Map from variable name (`_t1`, `_t2`, ...) to whether its declaration carries
    /// `/*T:DIR*/` or `/*T:HOSTDIR*/`.
    pub directive_vars: HashMap<String, bool>,
}

/// Filter predicate for [`ParsedTcb::find_first_matching_node`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeFilter {
    Any,
    Identifier,
    IdentifierOrStringLiteral,
    PropertyAccess,
    VariableDeclarator,
    CallExpression,
}

impl ParsedTcb {
    /// Parses `code` using `oxc_parser` and builds the full node/comment/TCB-function index.
    pub fn parse(tcb_path: impl Into<String>, code: impl Into<String>) -> Self {
        let tcb_path = tcb_path.into();
        let code = code.into();
        let (functions, nodes, directive_vars) = {
            // `ng-typecheck` intentionally emits `this. /*T:COMPCOMP*/ /*D:ignore*/;` (an
            // incomplete member access) so TS7 can serve top-level component completions.
            // OXC's parser aborts the enclosing function on a bare `this.;`, so we synthesize a
            // same-byte-length valid buffer (`this._/*T:COMPCOMP*/`) strictly for OXC parsing
            // while preserving the exact byte offsets and unmodified `code` for TS7.
            let parse_buf = sanitize_tcb_for_oxc(&code);
            let allocator = Allocator::default();
            let source_type = SourceType::ts();
            let parsed = Parser::new(&allocator, &parse_buf, source_type).parse();

            let comments: Vec<ParsedComment> = parsed
                .program
                .comments
                .iter()
                .map(|c| {
                    let start = c.span.start as usize;
                    let end = c.span.end as usize;
                    let raw = parse_buf.get(start..end).unwrap_or("");
                    let inner = raw
                        .strip_prefix("/*")
                        .and_then(|s| s.strip_suffix("*/"))
                        .unwrap_or(raw)
                        .trim()
                        .to_string();
                    ParsedComment {
                        start,
                        end,
                        text: inner,
                    }
                })
                .collect();

            let mut collector = TcbCollector {
                code: &parse_buf,
                comments: &comments,
                nodes: Vec::new(),
                functions: Vec::new(),
                directive_vars: HashMap::new(),
                parent_stack: Vec::new(),
                current_tcb_fn: None,
                host_binding_depth: 0,
            };
            collector.visit_program(&parsed.program);

            // Attach trailing comments to nodes cleanly.
            attach_trailing_comments(&parse_buf, &comments, &mut collector.nodes);

            // Identify directive variables (`var _t1 = ... /*T:DIR*/` or `var _t1: ... /*T:DIR*/`).
            for node in &collector.nodes {
                if node.kind == TcbNodeKind::VariableDeclarator {
                    if let Some(var_name) = &node.name {
                        let has_dir = node.expr_ids.iter().any(|id| {
                            matches!(
                                id,
                                ExpressionIdentifier::Directive
                                    | ExpressionIdentifier::HostDirective
                            )
                        }) || has_descendant_expr_id(
                            &collector.nodes,
                            node.idx,
                            &[
                                ExpressionIdentifier::Directive,
                                ExpressionIdentifier::HostDirective,
                            ],
                        );
                        if has_dir {
                            collector.directive_vars.insert(var_name.clone(), true);
                        }
                    }
                }
            }

            (collector.functions, collector.nodes, collector.directive_vars)
        };

        Self {
            tcb_path,
            code,
            functions,
            nodes,
            directive_vars,
        }
    }

    /// Returns the `TcbFunctionInfo` for a given `type_check_id`, or the first TCB function if
    /// there is only one and no exact match.
    pub fn find_tcb_function(&self, type_check_id: &str) -> Option<&TcbFunctionInfo> {
        self.functions
            .iter()
            .find(|f| f.type_check_id == type_check_id)
    }

    /// Finds the first AST node inside `tcb_fn_idx` (or across the whole file if `None`) whose
    /// trailing `/*start,end*/` comment matches `utf16_span` and satisfies `filter` and optional
    /// `required_expr_id`.
    pub fn find_first_matching_node(
        &self,
        tcb_fn_idx: Option<usize>,
        utf16_span: Option<(usize, usize)>,
        filter: NodeFilter,
        required_expr_id: Option<ExpressionIdentifier>,
    ) -> Option<&TcbAstNode> {
        let mut best: Option<&TcbAstNode> = None;
        for node in &self.nodes {
            if let Some(fn_idx) = tcb_fn_idx {
                if node.tcb_fn_idx != Some(fn_idx) {
                    continue;
                }
            }
            if let Some(target_span) = utf16_span {
                if node.span_comment != Some(target_span) {
                    continue;
                }
            }
            if let Some(req_id) = required_expr_id {
                if !node.expr_ids.contains(&req_id) {
                    continue;
                }
            }
            if !matches_filter(node.kind, filter) {
                continue;
            }
            // Prefer the tightest (or first) matching node at that span, matching TS `forEachChild`.
            best = Some(node);
            break;
        }
        best
    }

    /// Finds the tightest AST node containing `byte_offset`.
    pub fn find_node_at(&self, byte_offset: usize) -> Option<&TcbAstNode> {
        let mut best: Option<&TcbAstNode> = None;
        for node in &self.nodes {
            if byte_offset >= node.start && byte_offset <= node.end {
                let len = node.end.saturating_sub(node.start);
                let replace = match best {
                    None => true,
                    Some(prev) => len <= prev.end.saturating_sub(prev.start),
                };
                if replace {
                    best = Some(node);
                }
            }
        }
        best
    }

    /// Walks up from `node_idx` to find the nearest trailing `/*start,end*/` span comment and
    /// owning TCB function ID, porting `findSourceLocation` in `diagnostic_mapping.ts`.
    pub fn find_source_location(
        &self,
        byte_offset: usize,
        is_diagnostics_request: bool,
    ) -> Option<TcbSourceLocation> {
        let start_node = self.find_node_at(byte_offset)?;

        // Fallback for broken syntax (e.g. `this.;`): check closest preceding node for `/*D:ignore*/`.
        if is_diagnostics_request {
            if let Some(preceding) = self.find_closest_preceding_node(byte_offset) {
                if preceding.has_ignore_for_diagnostics {
                    return None;
                }
            }
        }

        let mut cursor = Some(start_node.idx);
        let mut found_span: Option<(usize, usize)> = None;
        let mut tcb_fn_idx = start_node.tcb_fn_idx;
        let mut in_host_binding = start_node.in_host_binding_block;

        while let Some(idx) = cursor {
            let n = &self.nodes[idx];
            if is_diagnostics_request && n.has_ignore_for_diagnostics {
                return None;
            }
            if found_span.is_none() {
                if let Some(span) = n.span_comment {
                    found_span = Some(span);
                }
            }
            if tcb_fn_idx.is_none() {
                tcb_fn_idx = n.tcb_fn_idx;
            }
            if n.in_host_binding_block {
                in_host_binding = true;
            }
            cursor = n.parent;
        }

        let (start, end) = found_span?;
        let type_check_id = tcb_fn_idx
            .and_then(|i| self.functions.get(i))
            .map(|f| f.type_check_id.clone())
            .unwrap_or_default();

        Some(TcbSourceLocation {
            type_check_id,
            utf16_start: start,
            utf16_end: end,
            in_host_binding,
        })
    }

    fn find_closest_preceding_node(&self, byte_offset: usize) -> Option<&TcbAstNode> {
        let mut best: Option<&TcbAstNode> = None;
        for node in &self.nodes {
            if node.end <= byte_offset {
                let replace = match best {
                    None => true,
                    Some(prev) => node.end > prev.end,
                };
                if replace {
                    best = Some(node);
                }
            }
        }
        best
    }

    /// Checks whether `node` refers to a TCB directive variable (`var _t1 = ... /*T:DIR*/`).
    pub fn is_directive_target(&self, node: &TcbAstNode) -> bool {
        let var_name = node
            .lhs_root_ident
            .as_deref()
            .or(node.receiver_root_ident.as_deref())
            .or_else(|| {
                (node.kind == TcbNodeKind::Identifier)
                    .then(|| node.name.as_deref())
                    .flatten()
            });
        var_name.is_some_and(|v| self.directive_vars.get(v).copied().unwrap_or(false))
    }

    /// Finds the argument list start offset of the enclosing `CallExpression` for
    /// `CallExpressionInArgContext` in signature help.
    pub fn find_enclosing_call_args_start(&self, byte_offset: usize) -> Option<usize> {
        let mut cursor = self.find_node_at(byte_offset).map(|n| n.idx);
        while let Some(idx) = cursor {
            let n = &self.nodes[idx];
            if n.kind == TcbNodeKind::CallExpression {
                return n.call_args_start;
            }
            cursor = n.parent;
        }
        None
    }

    /// Finds the `/*T:COMPCOMP*/` component completion marker inside `tcb_fn_idx`, returning the
    /// byte offset immediately after `this.` for top-level component completion queries.
    pub fn find_component_completion_offset(&self, tcb_fn_idx: Option<usize>) -> Option<usize> {
        self.find_first_matching_node(
            tcb_fn_idx,
            None,
            NodeFilter::Any,
            Some(ExpressionIdentifier::ComponentCompletion),
        )
        .map(|n| n.property_name_span.map_or(n.start, |(s, _)| s))
    }
}

/// Replaces `this. /*T:COMPCOMP*/` with same-byte-length `this._/*T:COMPCOMP*/` so `oxc_parser`
/// parses the entire TCB function cleanly without shifting any byte offset.
fn sanitize_tcb_for_oxc(code: &str) -> String {
    let mut out = code.to_string();
    let needle = "this. /*T:COMPCOMP*/";
    let replacement = "this._/*T:COMPCOMP*/";
    debug_assert_eq!(needle.len(), replacement.len());
    if out.contains(needle) {
        out = out.replace(needle, replacement);
    }
    out
}

/// Source span mapped back from a TCB diagnostic or reference location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcbSourceLocation {
    pub type_check_id: String,
    pub utf16_start: usize,
    pub utf16_end: usize,
    pub in_host_binding: bool,
}

fn matches_filter(kind: TcbNodeKind, filter: NodeFilter) -> bool {
    match filter {
        NodeFilter::Any => true,
        NodeFilter::Identifier => kind == TcbNodeKind::Identifier,
        NodeFilter::IdentifierOrStringLiteral => {
            matches!(kind, TcbNodeKind::Identifier | TcbNodeKind::StringLiteral)
        }
        NodeFilter::PropertyAccess => kind == TcbNodeKind::PropertyAccess,
        NodeFilter::VariableDeclarator => kind == TcbNodeKind::VariableDeclarator,
        NodeFilter::CallExpression => kind == TcbNodeKind::CallExpression,
    }
}

fn has_descendant_expr_id(
    nodes: &[TcbAstNode],
    root_idx: usize,
    targets: &[ExpressionIdentifier],
) -> bool {
    let root = &nodes[root_idx];
    for n in nodes.iter().skip(root_idx + 1) {
        if n.start >= root.end {
            break;
        }
        if n.expr_ids.iter().any(|id| targets.contains(id)) {
            return true;
        }
    }
    false
}

/// Parses `/*start,end*/` comment text into `(start, end)`.
fn parse_span_comment(text: &str) -> Option<(usize, usize)> {
    let (a, b) = text.split_once(',')?;
    let start = a.trim().parse::<usize>().ok()?;
    let end = b.trim().parse::<usize>().ok()?;
    Some((start, end))
}

/// Parses `/*T:...*/` comment text into an [`ExpressionIdentifier`] (handling optional `:id` suffix).
fn parse_expr_identifier_comment(text: &str) -> Option<ExpressionIdentifier> {
    let rest = text.strip_prefix("T:")?;
    let tag = rest.split(':').next()?;
    match tag {
        "DIR" => Some(ExpressionIdentifier::Directive),
        "HOSTDIR" => Some(ExpressionIdentifier::HostDirective),
        "COMPCOMP" => Some(ExpressionIdentifier::ComponentCompletion),
        "EP" => Some(ExpressionIdentifier::EventParameter),
        "VAE" => Some(ExpressionIdentifier::VariableAsExpression),
        _ => None,
    }
}

/// Attaches trailing trivia comments (`/*start,end*/`, `/*T:...*/`, `/*D:ignore*/`) to the AST
/// nodes whose `end` immediately precedes the comment (separated only by whitespace/other comments).
fn attach_trailing_comments(code: &str, comments: &[ParsedComment], nodes: &mut [TcbAstNode]) {
    if comments.is_empty() || nodes.is_empty() {
        return;
    }

    // Group consecutive comments separated only by whitespace into comment runs.
    let mut runs: Vec<(usize, usize, Vec<&ParsedComment>)> = Vec::new();
    for c in comments {
        let join = runs.last().is_some_and(|(_, prev_end, _)| {
            code.get(*prev_end..c.start)
                .is_some_and(|gap| gap.chars().all(char::is_whitespace))
        });
        if join {
            let last = runs.last_mut().unwrap();
            last.1 = c.end;
            last.2.push(c);
        } else {
            runs.push((c.start, c.end, vec![c]));
        }
    }

    // For each comment run, attach its parsed annotations to every node whose `end` lands right
    // before the run (only whitespace between `node.end` and `run_start`), excluding container
    // statements when a tighter expression node shares the same `end`? Actually in TS,
    // `getTrailingCommentRanges(code, node.end)` returns the SAME trailing comments for every
    // AST node ending at that offset — matching TS's exact semantics!
    for (run_start, _run_end, run_comments) in &runs {
        let mut span_comment: Option<(usize, usize)> = None;
        let mut expr_ids: Vec<ExpressionIdentifier> = Vec::new();
        let mut has_ignore = false;

        for c in run_comments {
            if c.text == "D:ignore" {
                has_ignore = true;
            } else if let Some(id) = parse_expr_identifier_comment(&c.text) {
                expr_ids.push(id);
            } else if let Some(sp) = parse_span_comment(&c.text) {
                span_comment = Some(sp);
            }
        }

        if span_comment.is_none() && expr_ids.is_empty() && !has_ignore {
            continue;
        }

        for node in nodes.iter_mut() {
            if node.end <= *run_start {
                let gap = code.get(node.end..*run_start).unwrap_or("");
                if !gap.is_empty() && gap.chars().all(char::is_whitespace) || gap.is_empty() {
                    // Don't cross newlines into unrelated statements.
                    if gap.contains('\n') {
                        continue;
                    }
                    if let Some(sp) = span_comment {
                        if node.span_comment.is_none() {
                            node.span_comment = Some(sp);
                        }
                    }
                    for id in &expr_ids {
                        if !node.expr_ids.contains(id) {
                            node.expr_ids.push(*id);
                        }
                    }
                    if has_ignore {
                        node.has_ignore_for_diagnostics = true;
                    }
                }
            }
        }
    }
}

struct TcbCollector<'a> {
    code: &'a str,
    comments: &'a [ParsedComment],
    nodes: Vec<TcbAstNode>,
    functions: Vec<TcbFunctionInfo>,
    directive_vars: HashMap<String, bool>,
    parent_stack: Vec<usize>,
    current_tcb_fn: Option<usize>,
    host_binding_depth: usize,
}

impl<'a> TcbCollector<'a> {
    fn push_node(
        &mut self,
        kind: TcbNodeKind,
        start: usize,
        end: usize,
        name: Option<String>,
    ) -> usize {
        let idx = self.nodes.len();
        let parent = self.parent_stack.last().copied();
        self.nodes.push(TcbAstNode {
            idx,
            parent,
            kind,
            start,
            end,
            name,
            property_name_span: None,
            call_args_start: None,
            lhs_root_ident: None,
            receiver_root_ident: None,
            span_comment: None,
            expr_ids: Vec::new(),
            has_ignore_for_diagnostics: false,
            in_host_binding_block: self.host_binding_depth > 0,
            tcb_fn_idx: self.current_tcb_fn,
        });
        idx
    }

    fn leading_tcb_id(&self, fn_start: usize) -> Option<String> {
        let mut best: Option<&ParsedComment> = None;
        for c in self.comments {
            if c.end <= fn_start {
                let gap = self.code.get(c.end..fn_start).unwrap_or("");
                if gap.chars().all(char::is_whitespace) {
                    best = Some(c);
                }
            }
        }
        best.map(|c| c.text.clone())
    }

    fn expr_contains_host_guard(&self, start: usize, end: usize) -> bool {
        self.comments
            .iter()
            .any(|c| c.start >= start && c.end <= end && c.text == HOST_BINDING_GUARD_COMMENT_TEXT)
    }
}

fn root_ident_of_expr(expr: &Expression<'_>) -> Option<String> {
    match expr {
        Expression::Identifier(id) => Some(id.name.as_str().to_string()),
        Expression::ParenthesizedExpression(p) => root_ident_of_expr(&p.expression),
        Expression::TSAsExpression(a) => root_ident_of_expr(&a.expression),
        Expression::TSNonNullExpression(n) => root_ident_of_expr(&n.expression),
        Expression::StaticMemberExpression(m) => root_ident_of_expr(&m.object),
        Expression::ComputedMemberExpression(m) => root_ident_of_expr(&m.object),
        _ => None,
    }
}

fn root_ident_of_assign_target(target: &AssignmentTarget<'_>) -> Option<String> {
    match target {
        AssignmentTarget::AssignmentTargetIdentifier(id) => Some(id.name.as_str().to_string()),
        AssignmentTarget::StaticMemberExpression(m) => root_ident_of_expr(&m.object),
        AssignmentTarget::ComputedMemberExpression(m) => root_ident_of_expr(&m.object),
        AssignmentTarget::TSAsExpression(a) => root_ident_of_expr(&a.expression),
        AssignmentTarget::TSNonNullExpression(n) => root_ident_of_expr(&n.expression),
        _ => None,
    }
}

impl<'a> Visit<'a> for TcbCollector<'a> {
    fn visit_function(&mut self, it: &Function<'a>, flags: oxc_syntax::scope::ScopeFlags) {
        let span = it.span;
        let fn_name = it
            .id
            .as_ref()
            .map(|id| id.name.as_str().to_string())
            .unwrap_or_default();
        let is_tcb_fn = self.current_tcb_fn.is_none() && fn_name.starts_with("_tcb");
        let prev_fn = self.current_tcb_fn;
        let idx = self.push_node(
            TcbNodeKind::Function,
            span.start as usize,
            span.end as usize,
            Some(fn_name.clone()),
        );
        if is_tcb_fn {
            let type_check_id = self
                .leading_tcb_id(span.start as usize)
                .unwrap_or_else(|| fn_name.trim_start_matches('_').to_string());
            let fn_idx = self.functions.len();
            self.functions.push(TcbFunctionInfo {
                type_check_id,
                fn_name,
                start: span.start as usize,
                end: span.end as usize,
                node_idx: idx,
            });
            self.nodes[idx].tcb_fn_idx = Some(fn_idx);
            self.current_tcb_fn = Some(fn_idx);
        }
        self.parent_stack.push(idx);
        walk::walk_function(self, it, flags);
        self.parent_stack.pop();
        self.current_tcb_fn = prev_fn;
    }

    fn visit_if_statement(&mut self, it: &IfStatement<'a>) {
        let is_host_guard = self.expr_contains_host_guard(
            it.span.start as usize,
            it.consequent.span().start as usize,
        );
        if is_host_guard {
            self.host_binding_depth += 1;
        }
        walk::walk_if_statement(self, it);
        if is_host_guard {
            self.host_binding_depth -= 1;
        }
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        let span = it.span;
        let name = match &it.id {
            BindingPattern::BindingIdentifier(id) => Some(id.name.as_str().to_string()),
            _ => None,
        };
        let idx = self.push_node(
            TcbNodeKind::VariableDeclarator,
            span.start as usize,
            span.end as usize,
            name,
        );
        self.parent_stack.push(idx);
        walk::walk_variable_declarator(self, it);
        self.parent_stack.pop();
    }

    fn visit_binding_identifier(&mut self, it: &BindingIdentifier<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::Identifier,
            span.start as usize,
            span.end as usize,
            Some(it.name.as_str().to_string()),
        );
        self.parent_stack.push(idx);
        walk::walk_binding_identifier(self, it);
        self.parent_stack.pop();
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::Identifier,
            span.start as usize,
            span.end as usize,
            Some(it.name.as_str().to_string()),
        );
        self.parent_stack.push(idx);
        walk::walk_identifier_reference(self, it);
        self.parent_stack.pop();
    }

    fn visit_identifier_name(&mut self, it: &IdentifierName<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::Identifier,
            span.start as usize,
            span.end as usize,
            Some(it.name.as_str().to_string()),
        );
        self.parent_stack.push(idx);
        walk::walk_identifier_name(self, it);
        self.parent_stack.pop();
    }

    fn visit_string_literal(&mut self, it: &StringLiteral<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::StringLiteral,
            span.start as usize,
            span.end as usize,
            Some(it.value.as_str().to_string()),
        );
        self.parent_stack.push(idx);
        walk::walk_string_literal(self, it);
        self.parent_stack.pop();
    }

    fn visit_static_member_expression(&mut self, it: &StaticMemberExpression<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::PropertyAccess,
            span.start as usize,
            span.end as usize,
            Some(it.property.name.as_str().to_string()),
        );
        self.nodes[idx].property_name_span =
            Some((it.property.span.start as usize, it.property.span.end as usize));
        self.nodes[idx].receiver_root_ident = root_ident_of_expr(&it.object);
        self.parent_stack.push(idx);
        walk::walk_static_member_expression(self, it);
        self.parent_stack.pop();
    }

    fn visit_computed_member_expression(&mut self, it: &ComputedMemberExpression<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::ComputedMember,
            span.start as usize,
            span.end as usize,
            None,
        );
        self.nodes[idx].receiver_root_ident = root_ident_of_expr(&it.object);
        self.parent_stack.push(idx);
        walk::walk_computed_member_expression(self, it);
        self.parent_stack.pop();
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::CallExpression,
            span.start as usize,
            span.end as usize,
            None,
        );
        let callee_end = it.callee.span().end as usize;
        let open_paren = self
            .code
            .get(callee_end..span.end as usize)
            .and_then(|s| s.find('('))
            .map(|rel| callee_end + rel + 1);
        self.nodes[idx].call_args_start = open_paren;
        self.parent_stack.push(idx);
        walk::walk_call_expression(self, it);
        self.parent_stack.pop();
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::AssignmentExpression,
            span.start as usize,
            span.end as usize,
            None,
        );
        self.nodes[idx].lhs_root_ident = root_ident_of_assign_target(&it.left);
        self.parent_stack.push(idx);
        walk::walk_assignment_expression(self, it);
        self.parent_stack.pop();
    }

    fn visit_expression_statement(&mut self, it: &ExpressionStatement<'a>) {
        let span = it.span;
        let idx = self.push_node(
            TcbNodeKind::ExpressionStatement,
            span.start as usize,
            span.end as usize,
            None,
        );
        self.parent_stack.push(idx);
        walk::walk_expression_statement(self, it);
        self.parent_stack.pop();
    }
}

/// Resolved Angular template symbol (port of `SymbolBuilder` / `SymbolKind`).
#[derive(Debug, Clone)]
pub enum NgSymbol {
    Directive {
        tcb_location: TcbLocation,
        is_component: bool,
        selector: Option<String>,
        class_name: String,
        file_path: Option<String>,
    },
    Element {
        tcb_location: Option<TcbLocation>,
        directives: Vec<DirectiveSymbolInfo>,
    },
    Template {
        directives: Vec<DirectiveSymbolInfo>,
    },
    Pipe {
        tcb_location: Option<TcbLocation>,
        class_tcb_location: Option<TcbLocation>,
        name: String,
    },
    Input {
        bindings: Vec<BindingSymbolInfo>,
    },
    Output {
        bindings: Vec<BindingSymbolInfo>,
    },
    DomBinding {
        host_directives: Vec<DirectiveSymbolInfo>,
    },
    Expression {
        tcb_location: TcbLocation,
    },
    LetDeclaration {
        local_var_location: Option<TcbLocation>,
        initializer_location: Option<TcbLocation>,
    },
    Reference {
        reference_var_location: Option<TcbLocation>,
        target_location: Option<TcbLocation>,
    },
    Variable {
        local_var_location: Option<TcbLocation>,
        initializer_location: Option<TcbLocation>,
    },
}

#[derive(Debug, Clone)]
pub struct DirectiveSymbolInfo {
    pub tcb_location: TcbLocation,
    pub is_component: bool,
    pub selector: Option<String>,
    pub class_name: String,
    pub file_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct BindingSymbolInfo {
    pub tcb_location: TcbLocation,
    pub target_directive: Option<DirectiveSymbolInfo>,
}

/// Computes TCB selection byte spans for `angular/getTcb` at `target`.
pub fn get_tcb_nodes_for_target(
    parsed_tcb: &ParsedTcb,
    tcb_fn_idx: Option<usize>,
    target: &TemplateTarget<'_>,
    template_source: &str,
) -> Vec<(usize, usize, bool)> {
    let mut results = Vec::new();
    let to_utf16 = |s: usize, e: usize| {
        (
            utf8_to_utf16_offset(template_source, s),
            utf8_to_utf16_offset(template_source, e),
        )
    };

    match &target.context {
        TargetContext::RawExpression { node, .. }
        | TargetContext::CallExpressionInArgContext { node } => {
            if let AST::PropertyRead(p) = node {
                let sp = to_utf16(p.name_span.start, p.name_span.end);
                if let Some(n) = parsed_tcb.find_first_matching_node(
                    tcb_fn_idx,
                    Some(sp),
                    NodeFilter::IdentifierOrStringLiteral,
                    None,
                ) {
                    results.push((n.start, n.end, parsed_tcb.is_directive_target(n)));
                    return results;
                }
                if let Some(n) = parsed_tcb.find_first_matching_node(
                    tcb_fn_idx,
                    Some(sp),
                    NodeFilter::PropertyAccess,
                    None,
                ) {
                    let (s, e) = n.property_name_span.unwrap_or((n.start, n.end));
                    results.push((s, e, parsed_tcb.is_directive_target(n)));
                    return results;
                }
            } else if let AST::SafePropertyRead(p) = node {
                let sp = to_utf16(p.name_span.start, p.name_span.end);
                if let Some(n) = parsed_tcb.find_first_matching_node(
                    tcb_fn_idx,
                    Some(sp),
                    NodeFilter::IdentifierOrStringLiteral,
                    None,
                ) {
                    results.push((n.start, n.end, parsed_tcb.is_directive_target(n)));
                    return results;
                }
            }
            let sp = expr_source_span(node);
            let utf16 = to_utf16(sp.start, sp.end);
            if let Some(n) =
                parsed_tcb.find_first_matching_node(tcb_fn_idx, Some(utf16), NodeFilter::Any, None)
            {
                results.push((n.start, n.end, parsed_tcb.is_directive_target(n)));
            }
        }
        TargetContext::TwoWayBindingContext { input, output } => {
            for sp in [&input.source_span, &output.source_span] {
                let utf16 = to_utf16(sp.start.offset, sp.end.offset);
                if let Some(n) = parsed_tcb.find_first_matching_node(
                    tcb_fn_idx,
                    Some(utf16),
                    NodeFilter::Any,
                    None,
                ) {
                    results.push((n.start, n.end, parsed_tcb.is_directive_target(n)));
                }
            }
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Variable(v),
        } => {
            let sp = to_utf16(v.key_span.start.offset, v.key_span.end.offset);
            if let Some(n) = parsed_tcb.find_first_matching_node(
                tcb_fn_idx,
                Some(sp),
                NodeFilter::Identifier,
                None,
            ) {
                results.push((n.start, n.end, parsed_tcb.is_directive_target(n)));
                return results;
            }
            let sp = to_utf16(v.source_span.start.offset, v.source_span.end.offset);
            if let Some(n) =
                parsed_tcb.find_first_matching_node(tcb_fn_idx, Some(sp), NodeFilter::Any, None)
            {
                results.push((n.start, n.end, parsed_tcb.is_directive_target(n)));
            }
        }
        _ => {
            let span = target.context.primary_item().source_span_bytes().or_else(|| {
                match &target.context {
                    TargetContext::ElementInTagContext { element }
                    | TargetContext::ElementInBodyContext { element } => Some((
                        element.source_span.start.offset,
                        element.source_span.end.offset,
                    )),
                    _ => None,
                }
            });
            if let Some((s, e)) = span {
                let utf16 = to_utf16(s, e);
                if let Some(n) = parsed_tcb.find_first_matching_node(
                    tcb_fn_idx,
                    Some(utf16),
                    NodeFilter::Any,
                    None,
                ) {
                    results.push((n.start, n.end, parsed_tcb.is_directive_target(n)));
                }
            }
        }
    }

    results
}

/// Resolves the [`NgSymbol`] for a [`TemplateTarget`] against [`ParsedTcb`] and [`BoundTarget`].
pub fn build_symbol_for_target<'a, B>(
    parsed_tcb: &ParsedTcb,
    tcb_fn_idx: Option<usize>,
    target: &TemplateTarget<'a>,
    bound_target: &B,
    template_source: &str,
) -> Option<NgSymbol>
where
    B: BoundTarget<'a, TcbDirectiveMetadata>,
{
    let to_utf16 = |s: usize, e: usize| {
        (
            utf8_to_utf16_offset(template_source, s),
            utf8_to_utf16_offset(template_source, e),
        )
    };
    let make_loc = |pos: usize| TcbLocation {
        tcb_path: parsed_tcb.tcb_path.clone(),
        position_in_file: pos,
    };

    let collect_directives = |owner: DirectiveOwner<'a>, host_span: (usize, usize)| {
        let utf16_host = to_utf16(host_span.0, host_span.1);
        let dirs = bound_target.get_directives_of_node(owner).unwrap_or_default();
        let mut out = Vec::new();
        for dir in dirs {
            // Find TCB variable declarator or expression with /*T:DIR*/ matching this element span.
            let tcb_pos = parsed_tcb
                .nodes
                .iter()
                .find(|n| {
                    (tcb_fn_idx.is_none() || n.tcb_fn_idx == tcb_fn_idx)
                        && n.span_comment == Some(utf16_host)
                        && (n.expr_ids.contains(&ExpressionIdentifier::Directive)
                            || n.expr_ids.contains(&ExpressionIdentifier::HostDirective))
                })
                .map(|n| n.start)
                .or_else(|| {
                    parsed_tcb
                        .find_first_matching_node(
                            tcb_fn_idx,
                            Some(utf16_host),
                            NodeFilter::VariableDeclarator,
                            None,
                        )
                        .map(|n| n.start)
                })
                .or_else(|| {
                    parsed_tcb
                        .find_first_matching_node(
                            tcb_fn_idx,
                            Some(utf16_host),
                            NodeFilter::Any,
                            None,
                        )
                        .map(|n| n.start)
                });
            if let Some(pos) = tcb_pos {
                out.push(DirectiveSymbolInfo {
                    tcb_location: make_loc(pos),
                    is_component: dir.is_component,
                    selector: dir.selector.clone(),
                    class_name: dir.name.clone(),
                    file_path: dir.r#ref.node_file_path.clone(),
                });
            }
        }
        out
    };

    match &target.context {
        TargetContext::ElementInTagContext { element }
        | TargetContext::ElementInBodyContext { element } => {
            let host_span = (
                element.start_source_span.start.offset,
                element.start_source_span.end.offset,
            );
            let directives = collect_directives(DirectiveOwner::Element(element), host_span);
            let utf16 = to_utf16(host_span.0, host_span.1);
            let tcb_loc = parsed_tcb
                .find_first_matching_node(tcb_fn_idx, Some(utf16), NodeFilter::Any, None)
                .map(|n| make_loc(n.start));
            Some(NgSymbol::Element {
                tcb_location: tcb_loc,
                directives,
            })
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Node(Node::Template(tpl)),
        } => {
            let host_span = (tpl.source_span.start.offset, tpl.source_span.end.offset);
            let directives = collect_directives(DirectiveOwner::Template(tpl), host_span);
            Some(NgSymbol::Template { directives })
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Variable(var),
        } => {
            let key_utf16 = to_utf16(var.key_span.start.offset, var.key_span.end.offset);
            let full_utf16 = to_utf16(var.source_span.start.offset, var.source_span.end.offset);
            let local_var = parsed_tcb
                .find_first_matching_node(
                    tcb_fn_idx,
                    Some(key_utf16),
                    NodeFilter::Identifier,
                    None,
                )
                .or_else(|| {
                    parsed_tcb.find_first_matching_node(
                        tcb_fn_idx,
                        Some(full_utf16),
                        NodeFilter::Identifier,
                        None,
                    )
                })
                .map(|n| make_loc(n.start));
            let init = parsed_tcb
                .find_first_matching_node(tcb_fn_idx, Some(full_utf16), NodeFilter::Any, None)
                .map(|n| make_loc(n.start));
            Some(NgSymbol::Variable {
                local_var_location: local_var,
                initializer_location: init,
            })
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Node(Node::LetDeclaration(decl)),
        } => {
            let name_utf16 = to_utf16(decl.name_span.start.offset, decl.name_span.end.offset);
            let full_utf16 = to_utf16(decl.source_span.start.offset, decl.source_span.end.offset);
            let local_var = parsed_tcb
                .find_first_matching_node(
                    tcb_fn_idx,
                    Some(name_utf16),
                    NodeFilter::Identifier,
                    None,
                )
                .or_else(|| {
                    parsed_tcb.find_first_matching_node(
                        tcb_fn_idx,
                        Some(full_utf16),
                        NodeFilter::Identifier,
                        None,
                    )
                })
                .map(|n| make_loc(n.start));
            let init = parsed_tcb
                .find_first_matching_node(tcb_fn_idx, Some(full_utf16), NodeFilter::Any, None)
                .map(|n| make_loc(n.start));
            Some(NgSymbol::LetDeclaration {
                local_var_location: local_var,
                initializer_location: init,
            })
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Reference(r),
        } => {
            let key_utf16 = to_utf16(r.key_span.start.offset, r.key_span.end.offset);
            let full_utf16 = to_utf16(r.source_span.start.offset, r.source_span.end.offset);
            let ref_var = parsed_tcb
                .find_first_matching_node(
                    tcb_fn_idx,
                    Some(key_utf16),
                    NodeFilter::Identifier,
                    None,
                )
                .or_else(|| {
                    parsed_tcb.find_first_matching_node(
                        tcb_fn_idx,
                        Some(full_utf16),
                        NodeFilter::Identifier,
                        None,
                    )
                })
                .map(|n| make_loc(n.start));
            let target_loc = bound_target.get_reference_target(r).and_then(|rt| match rt {
                ReferenceTarget::Directive { node, .. } => {
                    let s = match node {
                        DirectiveOwner::Element(el) => {
                            (el.source_span.start.offset, el.source_span.end.offset)
                        }
                        DirectiveOwner::Template(tpl) => {
                            (tpl.source_span.start.offset, tpl.source_span.end.offset)
                        }
                        DirectiveOwner::Component(c) => {
                            (c.source_span.start.offset, c.source_span.end.offset)
                        }
                        DirectiveOwner::Directive(d) => {
                            (d.source_span.start.offset, d.source_span.end.offset)
                        }
                        DirectiveOwner::HostElement(h) => {
                            (h.source_span.start.offset, h.source_span.end.offset)
                        }
                    };
                    let utf16 = to_utf16(s.0, s.1);
                    parsed_tcb
                        .find_first_matching_node(tcb_fn_idx, Some(utf16), NodeFilter::Any, None)
                        .map(|n| make_loc(n.start))
                }
                ReferenceTarget::Element(el) => {
                    let utf16 = to_utf16(el.source_span.start.offset, el.source_span.end.offset);
                    parsed_tcb
                        .find_first_matching_node(tcb_fn_idx, Some(utf16), NodeFilter::Any, None)
                        .map(|n| make_loc(n.start))
                }
                ReferenceTarget::Template(tpl) => {
                    let utf16 = to_utf16(tpl.source_span.start.offset, tpl.source_span.end.offset);
                    parsed_tcb
                        .find_first_matching_node(tcb_fn_idx, Some(utf16), NodeFilter::Any, None)
                        .map(|n| make_loc(n.start))
                }
            });
            Some(NgSymbol::Reference {
                reference_var_location: ref_var,
                target_location: target_loc,
            })
        }
        TargetContext::TwoWayBindingContext { input, .. } => build_binding_symbol(
            parsed_tcb,
            tcb_fn_idx,
            BindingNode::BoundAttribute(input),
            (input.key_span.start.offset, input.key_span.end.offset),
            (input.source_span.start.offset, input.source_span.end.offset),
            false,
            target.parent.as_ref(),
            bound_target,
            &to_utf16,
            &make_loc,
            &collect_directives,
        ),
        TargetContext::AttributeInKeyContext { node }
        | TargetContext::AttributeInValueContext { node } => match node {
            PathItem::BoundAttribute(attr) => build_binding_symbol(
                parsed_tcb,
                tcb_fn_idx,
                BindingNode::BoundAttribute(attr),
                (attr.key_span.start.offset, attr.key_span.end.offset),
                (attr.source_span.start.offset, attr.source_span.end.offset),
                false,
                target.parent.as_ref(),
                bound_target,
                &to_utf16,
                &make_loc,
                &collect_directives,
            ),
            PathItem::BoundEvent(ev) => build_binding_symbol(
                parsed_tcb,
                tcb_fn_idx,
                BindingNode::BoundEvent(ev),
                (ev.key_span.start.offset, ev.key_span.end.offset),
                (ev.source_span.start.offset, ev.source_span.end.offset),
                true,
                target.parent.as_ref(),
                bound_target,
                &to_utf16,
                &make_loc,
                &collect_directives,
            ),
            PathItem::TextAttribute(attr) => {
                let ks = attr.key_span.as_ref().unwrap_or(&attr.source_span);
                build_binding_symbol(
                    parsed_tcb,
                    tcb_fn_idx,
                    BindingNode::TextAttribute(attr),
                    (ks.start.offset, ks.end.offset),
                    (attr.source_span.start.offset, attr.source_span.end.offset),
                    false,
                    target.parent.as_ref(),
                    bound_target,
                    &to_utf16,
                    &make_loc,
                    &collect_directives,
                )
            }
            _ => None,
        },
        TargetContext::RawExpression { node, .. }
        | TargetContext::CallExpressionInArgContext { node } => {
            if let AST::BindingPipe(pipe) = node {
                let name_utf16 = to_utf16(pipe.name_span.start, pipe.name_span.end);
                let full_utf16 = to_utf16(pipe.source_span.start, pipe.source_span.end);
                let loc = parsed_tcb
                    .find_first_matching_node(
                        tcb_fn_idx,
                        Some(name_utf16),
                        NodeFilter::Identifier,
                        None,
                    )
                    .or_else(|| {
                        parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(name_utf16),
                            NodeFilter::Any,
                            None,
                        )
                    })
                    .or_else(|| {
                        parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(full_utf16),
                            NodeFilter::Any,
                            None,
                        )
                    })
                    .map(|n| make_loc(n.start));
                return Some(NgSymbol::Pipe {
                    tcb_location: loc.clone(),
                    class_tcb_location: loc,
                    name: pipe.name.clone(),
                });
            }

            // Check if expression targets a local template entity (#ref, let-var, @let).
            if let Some(entity) = bound_target.get_expression_target(AstKey::of(node)) {
                match entity {
                    TemplateEntity::Variable(v) => {
                        let sp = expr_source_span(node);
                        let utf16 = to_utf16(sp.start, sp.end);
                        if let Some(n) = parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(utf16),
                            NodeFilter::Any,
                            None,
                        ) {
                            return Some(NgSymbol::Expression {
                                tcb_location: make_loc(n.start),
                            });
                        }
                        let key_utf16 = to_utf16(v.key_span.start.offset, v.key_span.end.offset);
                        if let Some(n) = parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(key_utf16),
                            NodeFilter::Identifier,
                            None,
                        ) {
                            return Some(NgSymbol::Variable {
                                local_var_location: Some(make_loc(n.start)),
                                initializer_location: None,
                            });
                        }
                    }
                    TemplateEntity::Reference(r) => {
                        let sp = expr_source_span(node);
                        let utf16 = to_utf16(sp.start, sp.end);
                        if let Some(n) = parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(utf16),
                            NodeFilter::Any,
                            None,
                        ) {
                            return Some(NgSymbol::Expression {
                                tcb_location: make_loc(n.start),
                            });
                        }
                        let key_utf16 = to_utf16(r.key_span.start.offset, r.key_span.end.offset);
                        if let Some(n) = parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(key_utf16),
                            NodeFilter::Identifier,
                            None,
                        ) {
                            return Some(NgSymbol::Reference {
                                reference_var_location: Some(make_loc(n.start)),
                                target_location: None,
                            });
                        }
                    }
                    TemplateEntity::LetDeclaration(decl) => {
                        let sp = expr_source_span(node);
                        let utf16 = to_utf16(sp.start, sp.end);
                        if let Some(n) = parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(utf16),
                            NodeFilter::Any,
                            None,
                        ) {
                            return Some(NgSymbol::Expression {
                                tcb_location: make_loc(n.start),
                            });
                        }
                        let name_utf16 =
                            to_utf16(decl.name_span.start.offset, decl.name_span.end.offset);
                        if let Some(n) = parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(name_utf16),
                            NodeFilter::Identifier,
                            None,
                        ) {
                            return Some(NgSymbol::LetDeclaration {
                                local_var_location: Some(make_loc(n.start)),
                                initializer_location: None,
                            });
                        }
                    }
                    TemplateEntity::ArrowFunctionIdentifierParameter(param) => {
                        let sp = param.source_span;
                        let utf16 = to_utf16(sp.start, sp.end);
                        if let Some(n) = parsed_tcb.find_first_matching_node(
                            tcb_fn_idx,
                            Some(utf16),
                            NodeFilter::Any,
                            None,
                        ) {
                            return Some(NgSymbol::Expression {
                                tcb_location: make_loc(n.start),
                            });
                        }
                    }
                }
            }

            // General expression lookup: for PropertyRead / SafePropertyRead, prefer `name_span`.
            let tcb_pos = match node {
                AST::PropertyRead(p) => {
                    let name_utf16 = to_utf16(p.name_span.start, p.name_span.end);
                    parsed_tcb
                        .find_first_matching_node(
                            tcb_fn_idx,
                            Some(name_utf16),
                            NodeFilter::IdentifierOrStringLiteral,
                            None,
                        )
                        .map(|n| n.start)
                        .or_else(|| {
                            parsed_tcb
                                .find_first_matching_node(
                                    tcb_fn_idx,
                                    Some(name_utf16),
                                    NodeFilter::PropertyAccess,
                                    None,
                                )
                                .map(|n| n.property_name_span.map_or(n.start, |(s, _)| s))
                        })
                }
                AST::SafePropertyRead(p) => {
                    let name_utf16 = to_utf16(p.name_span.start, p.name_span.end);
                    parsed_tcb
                        .find_first_matching_node(
                            tcb_fn_idx,
                            Some(name_utf16),
                            NodeFilter::IdentifierOrStringLiteral,
                            None,
                        )
                        .map(|n| n.start)
                }
                _ => None,
            }
            .or_else(|| {
                let sp = expr_source_span(node);
                let utf16 = to_utf16(sp.start, sp.end);
                parsed_tcb
                    .find_first_matching_node(tcb_fn_idx, Some(utf16), NodeFilter::Any, None)
                    .map(|n| n.start)
            })?;

            Some(NgSymbol::Expression {
                tcb_location: make_loc(tcb_pos),
            })
        }
        TargetContext::RawTemplateNode { .. } => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_binding_symbol<'a, B, F1, F2, F3>(
    parsed_tcb: &ParsedTcb,
    tcb_fn_idx: Option<usize>,
    binding: BindingNode<'a>,
    key_span: (usize, usize),
    full_span: (usize, usize),
    is_output: bool,
    parent: Option<&PathItem<'a>>,
    bound_target: &B,
    to_utf16: &F1,
    make_loc: &F2,
    collect_directives: &F3,
) -> Option<NgSymbol>
where
    B: BoundTarget<'a, TcbDirectiveMetadata>,
    F1: Fn(usize, usize) -> (usize, usize),
    F2: Fn(usize) -> TcbLocation,
    F3: Fn(DirectiveOwner<'a>, (usize, usize)) -> Vec<DirectiveSymbolInfo>,
{
    let key_utf16 = to_utf16(key_span.0, key_span.1);
    let full_utf16 = to_utf16(full_span.0, full_span.1);

    let find_binding_loc = || {
        parsed_tcb
            .find_first_matching_node(
                tcb_fn_idx,
                Some(key_utf16),
                NodeFilter::IdentifierOrStringLiteral,
                None,
            )
            .or_else(|| {
                parsed_tcb.find_first_matching_node(
                    tcb_fn_idx,
                    Some(key_utf16),
                    NodeFilter::Any,
                    None,
                )
            })
            .or_else(|| {
                parsed_tcb.find_first_matching_node(
                    tcb_fn_idx,
                    Some(full_utf16),
                    NodeFilter::Any,
                    None,
                )
            })
            .map(|n| make_loc(n.start))
    };

    match bound_target.get_consumer_of_binding(binding) {
        Some(BindingConsumer::Directive(dir)) => {
            let host_directives = match parent {
                Some(PathItem::Node(Node::Element(el))) => collect_directives(
                    DirectiveOwner::Element(el),
                    (el.start_source_span.start.offset, el.start_source_span.end.offset),
                ),
                Some(PathItem::Node(Node::Template(tpl))) => collect_directives(
                    DirectiveOwner::Template(tpl),
                    (tpl.source_span.start.offset, tpl.source_span.end.offset),
                ),
                _ => Vec::new(),
            };
            let target_dir = host_directives
                .into_iter()
                .find(|d| d.class_name == dir.name);
            let loc = find_binding_loc()
                .or_else(|| target_dir.as_ref().map(|d| d.tcb_location.clone()))?;
            let info = BindingSymbolInfo {
                tcb_location: loc,
                target_directive: target_dir,
            };
            if is_output {
                Some(NgSymbol::Output {
                    bindings: vec![info],
                })
            } else {
                Some(NgSymbol::Input {
                    bindings: vec![info],
                })
            }
        }
        Some(BindingConsumer::Element(el)) => {
            let host_directives = collect_directives(
                DirectiveOwner::Element(el),
                (el.start_source_span.start.offset, el.start_source_span.end.offset),
            );
            if let Some(loc) = find_binding_loc() {
                let info = BindingSymbolInfo {
                    tcb_location: loc,
                    target_directive: None,
                };
                if is_output {
                    return Some(NgSymbol::Output {
                        bindings: vec![info],
                    });
                } else if !matches!(binding, BindingNode::TextAttribute(_)) {
                    return Some(NgSymbol::Input {
                        bindings: vec![info],
                    });
                }
            }
            Some(NgSymbol::DomBinding { host_directives })
        }
        Some(BindingConsumer::Template(tpl)) => {
            let host_directives = collect_directives(
                DirectiveOwner::Template(tpl),
                (tpl.source_span.start.offset, tpl.source_span.end.offset),
            );
            Some(NgSymbol::DomBinding { host_directives })
        }
        None => find_binding_loc().map(|loc| {
            let info = BindingSymbolInfo {
                tcb_location: loc,
                target_directive: None,
            };
            if is_output {
                NgSymbol::Output {
                    bindings: vec![info],
                }
            } else {
                NgSymbol::Input {
                    bindings: vec![info],
                }
            }
        }),
    }
}

/// Checks whether a UTF-8 byte `offset` in a TypeScript file is inside any host binding/listener
/// span of `class_meta`.
pub fn is_position_in_host_binding(class_meta: &ng_analyze::ClassMetadata, offset: usize) -> bool {
    for hb in &class_meta.host_bindings {
        let sp = &hb.decorator_span;
        if is_within(offset, sp.start as usize, sp.end as usize) {
            return true;
        }
    }
    for hl in &class_meta.host_listeners {
        let sp = &hl.decorator_span;
        if is_within(offset, sp.start as usize, sp.end as usize) {
            return true;
        }
    }
    let host_props = class_meta
        .component
        .as_ref()
        .map(|c| c.host_properties.as_slice())
        .or_else(|| {
            class_meta
                .directive
                .as_ref()
                .map(|d| d.host_properties.as_slice())
        });
    if let Some(props) = host_props {
        for hp in props {
            let ksp = &hp.key.source_span;
            if is_within(offset, ksp.start as usize, ksp.end as usize) {
                return true;
            }
            let vsp = &hp.value.source_span;
            if is_within(offset, vsp.start as usize, vsp.end as usize) {
                return true;
            }
        }
    }
    false
}

/// Convenience helper: finds the tightest identifier/string literal at `byte_offset` in a raw
/// `.ts` file using `oxc_parser` (replaces TS6 `ts.createSourceFile` in `references_and_rename.ts`).
pub struct TsFileCursorInfo {
    pub string_literal_value: Option<String>,
    pub string_literal_span: Option<(usize, usize)>,
    pub is_pipe_name_property: bool,
    pub enclosing_class_name: Option<String>,
    pub enclosing_class_span: Option<(usize, usize)>,
    pub enclosing_class_member_spans: Vec<(String, usize, usize)>,
}

/// Inspects a TypeScript source file at `byte_offset` using OXC (zero TS6 dependency).
pub fn inspect_ts_file_at_offset(source: &str, byte_offset: usize) -> TsFileCursorInfo {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    let mut visitor = TsCursorVisitor {
        byte_offset,
        info: TsFileCursorInfo {
            string_literal_value: None,
            string_literal_span: None,
            is_pipe_name_property: false,
            enclosing_class_name: None,
            enclosing_class_span: None,
            enclosing_class_member_spans: Vec::new(),
        },
        in_pipe_decorator: false,
        in_name_property: false,
    };
    visitor.visit_program(&parsed.program);
    visitor.info
}

struct TsCursorVisitor {
    byte_offset: usize,
    info: TsFileCursorInfo,
    in_pipe_decorator: bool,
    in_name_property: bool,
}

impl<'a> Visit<'a> for TsCursorVisitor {
    fn visit_class(&mut self, it: &Class<'a>) {
        if is_within(self.byte_offset, it.span.start as usize, it.span.end as usize) {
            self.info.enclosing_class_name = it.id.as_ref().map(|id| id.name.as_str().to_string());
            self.info.enclosing_class_span = Some((it.span.start as usize, it.span.end as usize));
            self.info.enclosing_class_member_spans.clear();
            for elem in &it.body.body {
                match elem {
                    ClassElement::MethodDefinition(m) => {
                        if let Some(name) = m.key.static_name() {
                            let sp = m.key.span();
                            self.info.enclosing_class_member_spans.push((
                                name.into_owned(),
                                sp.start as usize,
                                sp.end as usize,
                            ));
                        }
                    }
                    ClassElement::PropertyDefinition(p) => {
                        if let Some(name) = p.key.static_name() {
                            let sp = p.key.span();
                            self.info.enclosing_class_member_spans.push((
                                name.into_owned(),
                                sp.start as usize,
                                sp.end as usize,
                            ));
                        }
                    }
                    _ => {}
                }
            }
        }
        walk::walk_class(self, it);
    }

    fn visit_decorator(&mut self, it: &Decorator<'a>) {
        let prev = self.in_pipe_decorator;
        if let Expression::CallExpression(call) = &it.expression {
            if let Expression::Identifier(id) = &call.callee {
                if id.name.as_str() == "Pipe" {
                    self.in_pipe_decorator = true;
                }
            }
        }
        walk::walk_decorator(self, it);
        self.in_pipe_decorator = prev;
    }

    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        let prev = self.in_name_property;
        if self.in_pipe_decorator
            && it
                .key
                .static_name()
                .is_some_and(|n| n.as_ref() == "name")
        {
            self.in_name_property = true;
        }
        walk::walk_object_property(self, it);
        self.in_name_property = prev;
    }

    fn visit_string_literal(&mut self, it: &StringLiteral<'a>) {
        if is_within(self.byte_offset, it.span.start as usize, it.span.end as usize) {
            self.info.string_literal_value = Some(it.value.as_str().to_string());
            self.info.string_literal_span = Some((it.span.start as usize, it.span.end as usize));
            if self.in_pipe_decorator && self.in_name_property {
                self.info.is_pipe_name_property = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tcb_comments_and_maps_diagnostics() {
        let tcb = r#"
/*tcb1*/
function _tcb1(ctx: AppComponent) {
  var _t1: MyDir /*T:DIR*/ = null! /*10,20*/;
  ctx.title /*25,30*/;
  ctx.broken /*D:ignore*/ /*35,41*/;
  if (true /*hostBindingsBlockGuard*/) {
    ctx.hostProp /*50,58*/;
  }
}
"#;
        let parsed = ParsedTcb::parse("/app.ngtypecheck.ts", tcb);
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].type_check_id, "tcb1");
        assert!(parsed.directive_vars.get("_t1").copied().unwrap_or(false));

        let title_pos = tcb.find("title").unwrap() + 1;
        let loc = parsed.find_source_location(title_pos, true).unwrap();
        assert_eq!(loc.type_check_id, "tcb1");
        assert_eq!((loc.utf16_start, loc.utf16_end), (25, 30));
        assert!(!loc.in_host_binding);

        let broken_pos = tcb.find("broken").unwrap() + 1;
        assert!(parsed.find_source_location(broken_pos, true).is_none());

        let host_pos = tcb.find("hostProp").unwrap() + 1;
        let hloc = parsed.find_source_location(host_pos, true).unwrap();
        assert!(hloc.in_host_binding);
        assert_eq!((hloc.utf16_start, hloc.utf16_end), (50, 58));
    }

    #[test]
    fn parses_real_ng_typecheck_tcb_with_compcomp_syntax_recovery() {
        let tcb = r#"/*tcb1*/
function _tcb1(this: i0.AppComponent) {
if (true) {
this. /*T:COMPCOMP*/ /*D:ignore*/;
var _t7 /*T:DIR:0*/ /*98,172*/ = null! as i3.ChildComponent /*T:VAE*/;
"" + (_pipe1.transform /*52,57*/(((this).title /*44,49*/) /*44,49*/) /*44,57*/);
}
}"#;
        let parsed = ParsedTcb::parse("/app.ngtypecheck.ts", tcb);
        assert_eq!(parsed.functions.len(), 1, "funcs: {:?}", parsed.functions);
        let n = parsed.find_first_matching_node(
            Some(0),
            Some((44, 49)),
            NodeFilter::IdentifierOrStringLiteral,
            None,
        );
        assert!(
            n.is_some(),
            "expected match for (44,49), nodes with spans: {:?}",
            parsed
                .nodes
                .iter()
                .filter(|n| n.span_comment.is_some())
                .map(|n| (n.kind, n.name.as_deref(), n.span_comment, n.tcb_fn_idx))
                .collect::<Vec<_>>()
        );
    }
}
