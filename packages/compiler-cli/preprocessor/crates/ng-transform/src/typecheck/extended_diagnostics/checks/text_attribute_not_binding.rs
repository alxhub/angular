//! Port of ngp's `src/extended_diagnostics/checks/text_attribute_not_binding.ts`.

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

/// Ensures that attributes that have the "special" angular binding prefix (attr., style., and
/// class.) are interpreted as bindings.
///
/// Mirrors `TextAttributeNotBindingSpec` in
/// `ngtsc/typecheck/extended/checks/text_attribute_not_binding/index.ts`.
struct TextAttributeNotBindingSpec;

impl<'a> TemplateCheck<'a> for TextAttributeNotBindingSpec {
    fn code(&self) -> ErrorCode {
        ErrorCode::TextAttributeNotBinding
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

impl<'a> TemplateCheckWithVisitor<'a> for TextAttributeNotBindingSpec {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::TextAttribute(node) = node else {
            return Vec::new();
        };

        let name = &node.name;
        if !name.starts_with("attr.") && !name.starts_with("style.") && !name.starts_with("class.")
        {
            return Vec::new();
        }

        let mut error_string;
        if name.starts_with("attr.") {
            let static_attr = name.replacen("attr.", "", 1);
            error_string =
                "Static attributes should be written without the 'attr.' prefix.".to_string();
            if !node.value.is_empty() {
                error_string.push_str(&format!(" For example, {static_attr}=\"{}\".", node.value));
            }
        } else {
            let expected_key = format!("[{name}]");
            let expected_value = if node.value == "true" || node.value == "false" {
                node.value.clone()
            } else {
                format!("'{}'", node.value)
            };
            error_string =
                "Attribute, style, and class bindings should be enclosed with square braces."
                    .to_string();
            if !node.value.is_empty() {
                error_string.push_str(&format!(
                    " For example, '{expected_key}=\"{expected_value}\"'."
                ));
            }
            error_string =
                format_extended_error(ErrorCode::TextAttributeNotBinding, Some(&error_string));
        }

        vec![ctx.make_template_diagnostic(&node.source_span, error_string, None)]
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::TextAttributeNotBinding,
    name: extended_template_diagnostic_name::TEXT_ATTRIBUTE_NOT_BINDING,
    create: |_| Some(Box::new(TextAttributeNotBindingSpec)),
};
