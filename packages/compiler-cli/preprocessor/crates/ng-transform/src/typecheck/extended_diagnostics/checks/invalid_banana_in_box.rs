//! Port of ngp's `src/extended_diagnostics/checks/invalid_banana_in_box.ts`.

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

/// Ensures the two-way binding syntax is correct.
/// Parentheses should be inside the brackets "[()]".
/// Will return diagnostic information when "([])" is found.
///
/// Mirrors `InvalidBananaInBoxCheck` in
/// `ngtsc/typecheck/extended/checks/invalid_banana_in_box/index.ts`.
struct InvalidBananaInBoxCheck;

impl<'a> TemplateCheck<'a> for InvalidBananaInBoxCheck {
    fn code(&self) -> ErrorCode {
        ErrorCode::InvalidBananaInBox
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

impl<'a> TemplateCheckWithVisitor<'a> for InvalidBananaInBoxCheck {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::BoundEvent(node) = node else {
            return Vec::new();
        };

        let name = &node.name;
        if !name.starts_with('[') || !name.ends_with(']') {
            return Vec::new();
        }

        let bound_syntax = node.source_span.to_string();
        // `name.slice(1, -1)`: `name` is at least `[` and `]`, both one byte.
        let inner = name.get(1..name.len().saturating_sub(1)).unwrap_or("");
        let expected_bound_syntax =
            bound_syntax.replacen(&format!("({name})"), &format!("[({inner})]"), 1);
        let diagnostic = ctx.make_template_diagnostic(
            &node.source_span,
            format_extended_error(
                ErrorCode::InvalidBananaInBox,
                Some(&format!(
                    "In the two-way binding syntax the parentheses should be inside the brackets, ex. '{expected_bound_syntax}'"
                )),
            ),
            None,
        );
        vec![diagnostic]
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::InvalidBananaInBox,
    name: extended_template_diagnostic_name::INVALID_BANANA_IN_BOX,
    create: |_| Some(Box::new(InvalidBananaInBoxCheck)),
};
