//! Template semantics checks (port of ngp's `src/template_semantics.ts`).

use ng_template_parser::expression_parser::ast::{
    is_assignment_operation, is_update_operation, unwrap_write_target, AstVisitor, Binary,
    PropertyRead, Unary, AST,
};
use ng_template_parser::r3_ast::{BoundEvent, Node, Variable, Visitor};
use ng_template_parser::render3::view::t2_api::{AstKey, BoundTarget, TemplateEntity};
use ng_typecheck::api::{TcbDirectiveMetadata, TcbSpanFile};
use ng_typecheck::oob::OutOfBandDiagnosticCategory;

use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::{Diagnostic, DiagnosticRelatedInformation};

/// Verifies the semantics of a component's template, reporting the diagnostics of ngtsc's
/// `TemplateSemanticsCheckerImpl`:
/// https://github.com/angular/angular/blob/main/packages/compiler-cli/src/ngtsc/typecheck/template_semantics/src/template_semantics_checker.ts
pub fn get_template_semantics_diagnostics<'a>(
    type_check_id: &str,
    nodes: &[Node],
    bound_target: &dyn BoundTarget<'a, TcbDirectiveMetadata>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut template_visitor = TemplateSemanticsVisitor {
        type_check_id,
        bound_target,
        diagnostics: &mut diagnostics,
    };
    for node in nodes {
        template_visitor.visit_node(node);
    }
    diagnostics
}

/// Visitor that verifies the semantics of a template.
struct TemplateSemanticsVisitor<'v, 'a> {
    type_check_id: &'v str,
    bound_target: &'v dyn BoundTarget<'a, TcbDirectiveMetadata>,
    diagnostics: &'v mut Vec<Diagnostic>,
}

impl Visitor for TemplateSemanticsVisitor<'_, '_> {
    fn visit_bound_event(&mut self, event: &BoundEvent) {
        // `super.visitBoundEvent(event)` visits nothing; then
        // `event.handler.visit(this.expressionVisitor, event)`, the event as the visit's context.
        let mut expression_visitor = ExpressionsSemanticsVisitor {
            type_check_id: self.type_check_id,
            bound_target: self.bound_target,
            diagnostics: self.diagnostics,
            context: event,
        };
        expression_visitor.visit(&event.handler.ast);
    }
}

/// Visitor that verifies the semantics of the expressions within a template. `context` is the
/// node whose expression it visits (upstream passes it to each visit method as `context`).
struct ExpressionsSemanticsVisitor<'v, 'a> {
    type_check_id: &'v str,
    bound_target: &'v dyn BoundTarget<'a, TcbDirectiveMetadata>,
    diagnostics: &'v mut Vec<Diagnostic>,
    context: &'v BoundEvent,
}

impl AstVisitor for ExpressionsSemanticsVisitor<'_, '_> {
    fn visit_binary(&mut self, ast: &Binary) {
        if is_assignment_operation(&ast.operation) {
            if let AST::PropertyRead(left) = &*ast.left {
                self.check_for_illegal_write_in_event_binding(left);
            }
        }

        // Always recurse since the right-hand side may contain other writes (e.g. `prop = y++`).
        self.visit(&ast.left);
        self.visit(&ast.right);
    }

    fn visit_unary(&mut self, ast: &Unary) {
        if is_update_operation(&ast.operator) {
            // The target of an update operator can be wrapped in parentheses or a non-null
            // assertion (e.g. `(value)++` or `value!++`), neither of which affect what is being
            // written to.
            let target = unwrap_write_target(&ast.expr);

            if let AST::PropertyRead(target) = target {
                self.check_for_illegal_write_in_event_binding(target);
            }
        }

        self.visit(&ast.expr);
    }

    // TODO(parity): ngtsc also visits property reads (`visitPropertyRead`) to report two-way
    // bindings to template variables and `@let` declarations that don't hold signals ("Cannot use a
    // non-signal variable '…' in a two-way binding expression. Template variables are read-only."
    // and "Cannot use non-signal @let declaration '…' in a two-way binding expression. @let
    // declarations are read-only."). It tells signals apart with the type checker
    // (`isSignalReference(templateTypeChecker.getSymbolOfNode(target, component))`), which the
    // preprocessor doesn't have, so that check isn't ported rather than flag valid signal writes.
}

impl<'v> ExpressionsSemanticsVisitor<'v, '_> {
    fn check_for_illegal_write_in_event_binding(&mut self, ast: &PropertyRead) {
        let Some(event) = self.should_check_for_illegal_writes(ast) else {
            return;
        };

        let target = self
            .bound_target
            .get_expression_target(AstKey::of_node(ast));
        if let Some(TemplateEntity::Variable(target)) = target {
            let message = format!(
                "Cannot use variable '{}' as the left-hand side of an assignment expression. Template variables are read-only.",
                target.name
            );
            self.report_illegal_write(event, target, message);
        }
    }

    fn report_illegal_write(&mut self, event: &BoundEvent, target: &Variable, message: String) {
        let span = target.value_span.as_ref().unwrap_or(&target.source_span);
        self.diagnostics.push(Diagnostic {
            type_check_id: self.type_check_id.to_string(),
            category: OutOfBandDiagnosticCategory::Error,
            code: Some(ErrorCode::WriteToReadOnlyVariable as u32),
            message,
            start: event.handler_span.start.offset,
            end: event.handler_span.end.offset,
            file: TcbSpanFile::Template,
            source_file_path: None,
            related_information: vec![DiagnosticRelatedInformation {
                message: format!("'{}' is declared here.", target.name),
                start: span.start.offset,
                end: span.end.offset,
                source_file_path: None,
                file: TcbSpanFile::Template,
            }],
        });
    }

    /// The event the expression is in, if the write `ast` should be checked: one to a property of
    /// the implicit receiver (or `this`) in an event handler.
    fn should_check_for_illegal_writes(&self, ast: &PropertyRead) -> Option<&'v BoundEvent> {
        // The context is always a `BoundEvent`: only event handlers are visited.
        matches!(
            *ast.receiver,
            AST::ImplicitReceiver(_) | AST::ThisReceiver(_)
        )
        .then_some(self.context)
    }
}
