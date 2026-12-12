//! Port of `packages/compiler/test/render3/util/expression.ts`: `humanizeExpressionSource`.

use ng_template_parser::expression_parser::ast::walk_ast;
use ng_template_parser::expression_parser::{
    ASTWithSource, AbsoluteSourceSpan, AstVisitor, TemplateLiteralElement, AST,
};
use ng_template_parser::r3_ast as t;

use crate::expr_utils::unparser::unparse;

/// Upstream `HumanizedExpressionSource`: `[unparsed AST, AST source span]`, with the span as
/// `(start, end)`.
pub type HumanizedExpressionSource = (String, (usize, usize));

/// Upstream `ExpressionSourceHumanizer`.
#[derive(Default)]
struct ExpressionSourceHumanizer {
    result: Vec<HumanizedExpressionSource>,
}

fn span(span: AbsoluteSourceSpan) -> (usize, usize) {
    (span.start, span.end)
}

impl ExpressionSourceHumanizer {
    fn record_ast(&mut self, ast: &AST) {
        self.result.push((unparse(ast), span(ast.source_span())));
    }

    /// Upstream `visitASTWithSource`.
    fn visit_ast_with_source(&mut self, ast: &ASTWithSource) {
        self.result.push((unparse(ast), span(ast.source_span)));
        AstVisitor::visit(self, &ast.ast);
    }
}

impl AstVisitor for ExpressionSourceHumanizer {
    fn visit(&mut self, ast: &AST) {
        // Every overridden `visitXxx` records the node before visiting its children; the ones
        // upstream leaves to `RecursiveAstVisitor` (`visitThisReceiver`, `visitUnary` and
        // `visitEmptyExpr`) do not.
        if !matches!(
            ast,
            AST::ThisReceiver(_) | AST::Unary(_) | AST::EmptyExpr(_)
        ) {
            self.record_ast(ast);
        }
        walk_ast(self, ast);
    }

    fn visit_template_literal_element(&mut self, ast: &TemplateLiteralElement) {
        self.result.push((ast.text.clone(), span(ast.source_span)));
    }
}

impl t::Visitor for ExpressionSourceHumanizer {
    fn visit_template(&mut self, ast: &t::Template) {
        ast.directives.iter().for_each(|d| self.visit_directive(d));
        t::Visitor::visit_all(self, &ast.children);
        for attr in &ast.template_attrs {
            match attr {
                t::TemplateAttr::Bound(a) => self.visit_bound_attribute(a),
                t::TemplateAttr::Text(a) => self.visit_text_attribute(a),
            }
        }
    }
    fn visit_element(&mut self, ast: &t::Element) {
        ast.directives.iter().for_each(|d| self.visit_directive(d));
        t::Visitor::visit_all(self, &ast.children);
        ast.inputs
            .iter()
            .for_each(|i| self.visit_bound_attribute(i));
        ast.outputs.iter().for_each(|o| self.visit_bound_event(o));
    }
    fn visit_reference(&mut self, _ast: &t::Reference) {}
    fn visit_variable(&mut self, _ast: &t::Variable) {}
    fn visit_text_attribute(&mut self, _ast: &t::TextAttribute) {}
    fn visit_bound_attribute(&mut self, ast: &t::BoundAttribute) {
        self.visit_ast_with_source(&ast.value);
    }
    fn visit_bound_event(&mut self, ast: &t::BoundEvent) {
        self.visit_ast_with_source(&ast.handler);
    }
    fn visit_bound_text(&mut self, ast: &t::BoundText) {
        self.visit_ast_with_source(&ast.value);
    }
    fn visit_content(&mut self, ast: &t::Content) {
        t::Visitor::visit_all(self, &ast.children);
    }
    fn visit_text(&mut self, _ast: &t::Text) {}
    fn visit_unknown_block(&mut self, _block: &t::UnknownBlock) {}
    fn visit_icu(&mut self, ast: &t::Icu) {
        for (_, var) in &ast.vars {
            self.visit_bound_text(var);
        }
        for (_, placeholder) in &ast.placeholders {
            match placeholder {
                t::IcuPlaceholder::Text(text) => self.visit_text(text),
                t::IcuPlaceholder::BoundText(text) => self.visit_bound_text(text),
            }
        }
    }
    fn visit_deferred_block(&mut self, deferred: &t::DeferredBlock) {
        // `deferred.visitAll(this)`.
        for (_, trigger) in deferred.hydrate_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in deferred.triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in deferred.prefetch_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        t::Visitor::visit_all(self, &deferred.children);
        if let Some(placeholder) = &deferred.placeholder {
            self.visit_deferred_block_placeholder(placeholder);
        }
        if let Some(loading) = &deferred.loading {
            self.visit_deferred_block_loading(loading);
        }
        if let Some(error) = &deferred.error {
            self.visit_deferred_block_error(error);
        }
    }
    fn visit_deferred_trigger(&mut self, trigger: &t::DeferredTrigger) {
        match trigger {
            t::DeferredTrigger::Bound(bound) => {
                // `recordAst(trigger.value)` of an `ASTWithSource`.
                self.result
                    .push((unparse(&bound.value), span(bound.value.source_span)));
            }
            t::DeferredTrigger::Viewport(viewport) => {
                if let Some(options) = &viewport.options {
                    self.record_ast(&AST::LiteralMap(options.clone()));
                }
            }
            _ => {}
        }
    }
    fn visit_deferred_block_placeholder(&mut self, block: &t::DeferredBlockPlaceholder) {
        t::Visitor::visit_all(self, &block.children);
    }
    fn visit_deferred_block_error(&mut self, block: &t::DeferredBlockError) {
        t::Visitor::visit_all(self, &block.children);
    }
    fn visit_deferred_block_loading(&mut self, block: &t::DeferredBlockLoading) {
        t::Visitor::visit_all(self, &block.children);
    }
    fn visit_switch_block(&mut self, block: &t::SwitchBlock) {
        self.visit_ast_with_source(&block.expression);
        block
            .groups
            .iter()
            .for_each(|g| self.visit_switch_block_case_group(g));
    }
    fn visit_switch_block_case(&mut self, block: &t::SwitchBlockCase) {
        if let Some(expression) = &block.expression {
            self.visit_ast_with_source(expression);
        }
    }
    fn visit_switch_block_case_group(&mut self, block: &t::SwitchBlockCaseGroup) {
        block
            .cases
            .iter()
            .for_each(|c| self.visit_switch_block_case(c));
        t::Visitor::visit_all(self, &block.children);
    }
    fn visit_switch_exhaustive_check(&mut self, _block: &t::SwitchExhaustiveCheck) {}
    fn visit_for_loop_block(&mut self, block: &t::ForLoopBlock) {
        self.visit_variable(&block.item);
        block
            .context_variables
            .iter()
            .for_each(|v| self.visit_variable(v));
        self.visit_ast_with_source(&block.expression);
        t::Visitor::visit_all(self, &block.children);
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }
    fn visit_for_loop_block_empty(&mut self, block: &t::ForLoopBlockEmpty) {
        t::Visitor::visit_all(self, &block.children);
    }
    fn visit_if_block(&mut self, block: &t::IfBlock) {
        block
            .branches
            .iter()
            .for_each(|b| self.visit_if_block_branch(b));
    }
    fn visit_if_block_branch(&mut self, block: &t::IfBlockBranch) {
        if let Some(expression) = &block.expression {
            self.visit_ast_with_source(expression);
        }
        if let Some(alias) = &block.expression_alias {
            self.visit_variable(alias);
        }
        t::Visitor::visit_all(self, &block.children);
    }
    fn visit_boundary_block(&mut self, block: &t::BoundaryBlock) {
        t::Visitor::visit_all(self, &block.children);
        block
            .error_blocks
            .iter()
            .for_each(|b| self.visit_boundary_error_block(b));
    }
    fn visit_boundary_error_block(&mut self, block: &t::BoundaryErrorBlock) {
        if let Some(expression) = &block.expression {
            AstVisitor::visit(self, expression);
        }
        t::Visitor::visit_all(self, &block.children);
    }
    fn visit_let_declaration(&mut self, decl: &t::LetDeclaration) {
        self.visit_ast_with_source(&decl.value);
    }
    fn visit_component(&mut self, ast: &t::Component) {
        t::Visitor::visit_all(self, &ast.children);
        ast.directives.iter().for_each(|d| self.visit_directive(d));
        ast.inputs
            .iter()
            .for_each(|i| self.visit_bound_attribute(i));
        ast.outputs.iter().for_each(|o| self.visit_bound_event(o));
    }
    fn visit_directive(&mut self, ast: &t::Directive) {
        ast.inputs
            .iter()
            .for_each(|i| self.visit_bound_attribute(i));
        ast.outputs.iter().for_each(|o| self.visit_bound_event(o));
    }
    fn visit_content_block(&mut self, block: &t::ContentBlock) {
        t::Visitor::visit_all(self, &block.children);
    }
}

/// Humanizes expression AST source spans in a template by returning an array of tuples
///   `[unparsed AST, AST source span]`
/// for each expression in the template.
pub fn humanize_expression_source(template_asts: &[t::Node]) -> Vec<HumanizedExpressionSource> {
    let mut humanizer = ExpressionSourceHumanizer::default();
    t::Visitor::visit_all(&mut humanizer, template_asts);
    humanizer.result
}

/// `expect(humanized).toContain([source, new AbsoluteSourceSpan(start, end)])`.
#[track_caller]
pub fn assert_contains(
    humanized: &[HumanizedExpressionSource],
    source: &str,
    (start, end): (usize, usize),
) {
    assert!(
        humanized
            .iter()
            .any(|(s, sp)| s == source && *sp == (start, end)),
        "expected {:?} to contain {:?}",
        humanized,
        (source, (start, end))
    );
}
