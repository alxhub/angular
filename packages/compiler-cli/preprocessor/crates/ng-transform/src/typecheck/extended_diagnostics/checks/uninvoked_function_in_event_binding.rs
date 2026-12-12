//! Port of ngp's `src/extended_diagnostics/checks/uninvoked_function_in_event_binding.ts`.

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::expression_parser::ast::{ParsedEventType, AST};
use ng_template_parser::r3_ast::{BoundEvent, Node};

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory, TemplateCheckWithVisitor,
    TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

/// Ensures that functions in event bindings are called.
///
/// Mirrors `UninvokedFunctionInEventBindingSpec` in
/// `ngtsc/typecheck/extended/checks/uninvoked_function_in_event_binding/index.ts`.
///
/// TODO: Implement the `PropertyRead` / `SafePropertyRead` call-signature check in NG8111, which
/// requires `ts.TypeChecker` (`type.getCallSignatures()`).
struct UninvokedFunctionInEventBindingSpec;

impl<'a> TemplateCheck<'a> for UninvokedFunctionInEventBindingSpec {
    fn code(&self) -> ErrorCode {
        ErrorCode::UninvokedFunctionInEventBinding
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

impl<'a> TemplateCheckWithVisitor<'a> for UninvokedFunctionInEventBindingSpec {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::BoundEvent(node) = node else {
            return Vec::new();
        };

        if node.type_ != ParsedEventType::Regular && node.type_ != ParsedEventType::LegacyAnimation
        {
            return Vec::new();
        }

        match &node.handler.ast {
            AST::Chain(chain) => chain
                .expressions
                .iter()
                .flat_map(|expression| assert_expression_invoked(expression, component, node, ctx))
                .collect(),
            AST::Conditional(conditional) => [&*conditional.true_exp, &*conditional.false_exp]
                .into_iter()
                .flat_map(|expression| assert_expression_invoked(expression, component, node, ctx))
                .collect(),
            ast => assert_expression_invoked(ast, component, node, ctx),
        }
    }
}

fn assert_expression_invoked(
    expression: &AST,
    _component: &TcbTargetInput<'_>,
    node: &BoundEvent,
    ctx: &TemplateContext<'_, '_>,
) -> Vec<Diagnostic> {
    match expression {
        AST::Call(_) | AST::SafeCall(_) => Vec::new(),
        AST::ArrowFunction(_) => {
            let error_string = "Arrow function will not be invoked in this event listener. Did you intend to call a method?";
            vec![ctx.make_template_diagnostic(&node.source_span, error_string.to_string(), None)]
        }
        _ => Vec::new(),
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::UninvokedFunctionInEventBinding,
    name: extended_template_diagnostic_name::UNINVOKED_FUNCTION_IN_EVENT_BINDING,
    create: |_| Some(Box::new(UninvokedFunctionInEventBindingSpec)),
};
