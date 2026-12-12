//! Port of ngp's `src/extended_diagnostics/checks/suffix_not_supported.ts`.

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::expression_parser::ast::BindingType;
use ng_template_parser::r3_ast::Node;

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

const STYLE_SUFFIXES: [&str; 3] = ["px", "%", "em"];

/// `SUFFIX_ERROR_MSG`.
fn suffix_error_msg() -> String {
    format_extended_error(
        ErrorCode::SuffixNotSupported,
        Some(&format!(
            "The {} suffixes are only supported on style bindings",
            STYLE_SUFFIXES
                .iter()
                .map(|suffix| format!("'.{suffix}'"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    )
}

/// A check which detects when the `.px`, `.%`, and `.em` suffixes are used with an attribute
/// binding. These suffixes are only available for style bindings.
///
/// Mirrors `SuffixNotSupportedCheck` in
/// `ngtsc/typecheck/extended/checks/suffix_not_supported/index.ts`.
struct SuffixNotSupportedCheck;

impl<'a> TemplateCheck<'a> for SuffixNotSupportedCheck {
    fn code(&self) -> ErrorCode {
        ErrorCode::SuffixNotSupported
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

impl<'a> TemplateCheckWithVisitor<'a> for SuffixNotSupportedCheck {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::BoundAttribute(node) = node else {
            return Vec::new();
        };

        if node.type_ != BindingType::Attribute
            || !STYLE_SUFFIXES
                .iter()
                .any(|suffix| node.name.ends_with(&format!(".{suffix}")))
        {
            return Vec::new();
        }

        vec![ctx.make_template_diagnostic(&node.key_span, suffix_error_msg(), None)]
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::SuffixNotSupported,
    name: extended_template_diagnostic_name::SUFFIX_NOT_SUPPORTED,
    create: |_| Some(Box::new(SuffixNotSupportedCheck)),
};
