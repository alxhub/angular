//! Port of ngp's `src/extended_diagnostics/checks/missing_control_flow_directive.ts`.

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
use crate::typecheck::tcb::TcbTargetInput;

/// The directive and built-in control flow block of a known control flow attribute.
pub struct KnownControlFlowDirective {
    pub directive: &'static str,
    pub built_in: &'static str,
}

/// The list of known control flow directives present in the `CommonModule`, and their
/// corresponding imports (`KNOWN_CONTROL_FLOW_DIRECTIVES`).
pub const KNOWN_CONTROL_FLOW_DIRECTIVES: [(&str, KnownControlFlowDirective); 4] = [
    (
        "ngIf",
        KnownControlFlowDirective {
            directive: "NgIf",
            built_in: "@if",
        },
    ),
    (
        "ngFor",
        KnownControlFlowDirective {
            directive: "NgFor",
            built_in: "@for",
        },
    ),
    (
        "ngSwitchCase",
        KnownControlFlowDirective {
            directive: "NgSwitchCase",
            built_in: "@switch with @case",
        },
    ),
    (
        "ngSwitchDefault",
        KnownControlFlowDirective {
            directive: "NgSwitchDefault",
            built_in: "@switch with @default",
        },
    ),
];

fn known_control_flow_directive(name: &str) -> Option<&'static KnownControlFlowDirective> {
    KNOWN_CONTROL_FLOW_DIRECTIVES
        .iter()
        .find(|(attr, _)| *attr == name)
        .map(|(_, directive)| directive)
}

/// Ensures that there are no known control flow directives (such as *ngIf and *ngFor) used in a
/// template of a *standalone* component without importing a `CommonModule`. Returns diagnostics
/// in case such a directive is detected.
///
/// Mirrors `MissingControlFlowDirectiveCheck` in
/// `ngtsc/typecheck/extended/checks/missing_control_flow_directive/index.ts`.
struct MissingControlFlowDirectiveCheck;

impl<'a> TemplateCheck<'a> for MissingControlFlowDirectiveCheck {
    fn code(&self) -> ErrorCode {
        ErrorCode::MissingControlFlowDirective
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

impl<'a> TemplateCheckWithVisitor<'a> for MissingControlFlowDirectiveCheck {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::Template(node) = node else {
            return Vec::new();
        };

        let Some(control_flow_attr) = node
            .template_attrs
            .iter()
            .find(|attr| known_control_flow_directive(template_attr_name(attr)).is_some())
        else {
            return Vec::new();
        };

        let matching_dirs = ctx
            .bound_target
            .get_directives_of_node(DirectiveOwner::Template(node));
        if matching_dirs.is_some_and(|dirs| !dirs.is_empty()) {
            return Vec::new();
        }

        let source_span = match control_flow_attr {
            TemplateAttr::Bound(attr) => &attr.key_span,
            TemplateAttr::Text(attr) => attr.key_span.as_ref().unwrap_or(&attr.source_span),
        };
        let name = template_attr_name(control_flow_attr);
        let directive_and_built_in =
            known_control_flow_directive(name).expect("found by its name above");
        let error_message = format_extended_error(
            ErrorCode::MissingControlFlowDirective,
            Some(&format!(
                "The `*{name}` directive was used in the template, \
                 but neither the `{directive}` directive nor the `CommonModule` was imported. \
                 Use Angular's built-in control flow {built_in} or \
                 make sure that either the `{directive}` directive or the `CommonModule` \
                 is included in the `@Component.imports` array of this component.",
                directive = directive_and_built_in.directive,
                built_in = directive_and_built_in.built_in,
            )),
        );

        vec![ctx.make_template_diagnostic(source_span, error_message, None)]
    }
}

/// The `name` of a template attribute.
pub(crate) fn template_attr_name(attr: &TemplateAttr) -> &str {
    match attr {
        TemplateAttr::Bound(attr) => &attr.name,
        TemplateAttr::Text(attr) => &attr.name,
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::MissingControlFlowDirective,
    name: extended_template_diagnostic_name::MISSING_CONTROL_FLOW_DIRECTIVE,
    create: |_| Some(Box::new(MissingControlFlowDirectiveCheck)),
};
