//! Port of ngp's `src/extended_diagnostics/checks/missing_ngforof_let.ts`.

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::r3_ast::{Node, TemplateAttr};

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::extended_diagnostics::checks::missing_control_flow_directive::template_attr_name;
use crate::typecheck::tcb::TcbTargetInput;

/// Ensures a user doesn't forget to omit `let` when using ngfor.
/// Will return diagnostic information when `let` is missing.
///
/// Mirrors `MissingNgForOfLetCheck` in
/// `ngtsc/typecheck/extended/checks/missing_ngforof_let/index.ts`.
struct MissingNgForOfLetCheck;

impl<'a> TemplateCheck<'a> for MissingNgForOfLetCheck {
    fn code(&self) -> ErrorCode {
        ErrorCode::MissingNgforofLet
    }

    fn run(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        template: &'a [Node],
    ) -> Vec<Diagnostic> {
        template_check_with_visitor_run(self, ctx, component, template)
    }
}

impl<'a> TemplateCheckWithVisitor<'a> for MissingNgForOfLetCheck {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::Template(node) = node else {
            return Vec::new();
        };

        if node.template_attrs.is_empty() {
            return Vec::new();
        }
        let Some(attr) = node
            .template_attrs
            .iter()
            .find(|x| template_attr_name(x) == "ngFor")
        else {
            return Vec::new();
        };

        if !node.variables.is_empty() {
            return Vec::new();
        }

        let error_string = format_extended_error(
            ErrorCode::MissingNgforofLet,
            Some("Your ngFor is missing a value. Did you forget to add the `let` keyword?"),
        );

        let source_span = match attr {
            TemplateAttr::Bound(attr) => &attr.source_span,
            TemplateAttr::Text(attr) => &attr.source_span,
        };
        vec![ctx.make_template_diagnostic(source_span, error_string, None)]
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::MissingNgforofLet,
    name: extended_template_diagnostic_name::MISSING_NGFOROF_LET,
    create: |_| Some(Box::new(MissingNgForOfLetCheck)),
};
