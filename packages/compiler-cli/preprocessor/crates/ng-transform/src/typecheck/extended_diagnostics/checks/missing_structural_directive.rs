//! Port of ngp's `src/extended_diagnostics/checks/missing_structural_directive.ts`.

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::r3_ast::{Node, TemplateAttr};
use ng_template_parser::render3::view::t2_api::DirectiveOwner;

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::extended_diagnostics::checks::missing_control_flow_directive::template_attr_name;
use crate::typecheck::tcb::TcbTargetInput;

/// The list of known control flow directives present in the `CommonModule`.
///
/// If these control flow directives are missing they will be reported by a separate diagnostic.
pub const KNOWN_CONTROL_FLOW_DIRECTIVES: [&str; 8] = [
    "ngIf",
    "ngFor",
    "ngForOf",
    "ngForTrackBy",
    "ngSwitchCase",
    "ngSwitchDefault",
    "ngIfThen",
    "ngIfElse",
];

/// Ensures that there are no structural directives (something like *select or *featureFlag)
/// used in a template of a *standalone* component without importing the directive.
///
/// Mirrors `MissingStructuralDirectiveCheck` in
/// `ngtsc/typecheck/extended/checks/missing_structural_directive/index.ts`.
struct MissingStructuralDirectiveCheck;

impl<'a> TemplateCheck<'a> for MissingStructuralDirectiveCheck {
    fn code(&self) -> ErrorCode {
        ErrorCode::MissingStructuralDirective
    }

    fn run(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        template: &'a [Node],
    ) -> Vec<Diagnostic> {
        if !component.is_standalone {
            return Vec::new();
        }
        template_check_with_visitor_run(self, ctx, component, template)
    }
}

impl<'a> TemplateCheckWithVisitor<'a> for MissingStructuralDirectiveCheck {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::Template(node) = node else {
            return Vec::new();
        };

        // Return nothing if all nested control flow directives are imported, as any missing values
        // in the KNOWN_CONTROL_FLOW_DIRECTIVES set will be caught by the
        // missing_control_flow_directive check.
        let Some(custom_structural_directive) = node
            .template_attrs
            .iter()
            .find(|attr| !KNOWN_CONTROL_FLOW_DIRECTIVES.contains(&template_attr_name(attr)))
        else {
            return Vec::new();
        };
        let name = template_attr_name(custom_structural_directive);

        // Filter out the directives that aren't structural ones. For example if someone writes
        // `<div *customDir class="foo">` and defines a directive with selector `.foo`, the
        // directive will still be added to the node's directives list.
        let matching_dirs = ctx
            .bound_target
            .get_directives_of_node(DirectiveOwner::Template(node));
        let attribute_selector = format!("[{name}]");
        let has_structural_directive = matching_dirs.is_some_and(|dirs| {
            dirs.iter().any(|dir| {
                dir.selector
                    .as_deref()
                    .is_some_and(|selector| selector.contains(&attribute_selector))
            })
        });
        if has_structural_directive {
            return Vec::new();
        }

        let source_span = match custom_structural_directive {
            TemplateAttr::Bound(attr) => &attr.key_span,
            TemplateAttr::Text(attr) => attr.key_span.as_ref().unwrap_or(&attr.source_span),
        };
        let error_message = format_extended_error(
            ErrorCode::MissingStructuralDirective,
            Some(&format!(
                "A structural directive `{name}` was used in the template \
                 without a corresponding import in the component. \
                 Make sure that the directive is included in the `@Component.imports` array of this component."
            )),
        );

        vec![ctx.make_template_diagnostic(source_span, error_message, None)]
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::MissingStructuralDirective,
    name: extended_template_diagnostic_name::MISSING_STRUCTURAL_DIRECTIVE,
    create: |_| Some(Box::new(MissingStructuralDirectiveCheck)),
};
