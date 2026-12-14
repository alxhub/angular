//! Port of ngp's `src/extended_diagnostics/checks/skip_hydration_not_static.ts`.

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::r3_ast::Node;

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

const NG_SKIP_HYDRATION_ATTR_NAME: &str = "ngSkipHydration";

/// Ensures that the special attribute `ngSkipHydration` is not a binding and has no other value
/// than `"true"` or an empty value.
///
/// Mirrors `NgSkipHydrationSpec` in
/// `ngtsc/typecheck/extended/checks/skip_hydration_not_static/index.ts`.
struct NgSkipHydrationSpec;

impl<'a> TemplateCheck<'a> for NgSkipHydrationSpec {
    fn code(&self) -> ErrorCode {
        ErrorCode::SkipHydrationNotStatic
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

impl<'a> TemplateCheckWithVisitor<'a> for NgSkipHydrationSpec {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        if let CombinedNode::BoundAttribute(node) = node {
            if node.name == NG_SKIP_HYDRATION_ATTR_NAME {
                let error_string = format_extended_error(
                    ErrorCode::SkipHydrationNotStatic,
                    Some("ngSkipHydration should not be used as a binding"),
                );
                return vec![ctx.make_template_diagnostic(&node.source_span, error_string, None)];
            }
        }

        let accepted_values = ["true", ""];
        if let CombinedNode::TextAttribute(node) = node {
            if node.name == NG_SKIP_HYDRATION_ATTR_NAME
                && !accepted_values.contains(&node.value.as_str())
            {
                let error_string = format_extended_error(
                    ErrorCode::SkipHydrationNotStatic,
                    Some("ngSkipHydration only accepts \"true\" or \"\" as value or no value at all. For example 'ngSkipHydration=\"true\"' or 'ngSkipHydration'"),
                );
                return vec![ctx.make_template_diagnostic(&node.source_span, error_string, None)];
            }
        }

        Vec::new()
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::SkipHydrationNotStatic,
    name: extended_template_diagnostic_name::SKIP_HYDRATION_NOT_STATIC,
    create: |_| Some(Box::new(NgSkipHydrationSpec)),
};
