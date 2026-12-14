//! Port of ngp's `src/extended_diagnostics/checks/unparenthesized_nullish_coalescing.ts`.

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::expression_parser::ast::AST;
use ng_template_parser::r3_ast::Node;

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

/// Ensures that parentheses are used to disambiguate precedence when nullish coalescing is mixed
/// with logical and/or. Returns diagnostics for the cases where parentheses are needed.
///
/// Mirrors `UnparenthesizedNullishCoalescing` in
/// `ngtsc/typecheck/extended/checks/unparenthesized_nullish_coalescing/index.ts`.
struct UnparenthesizedNullishCoalescing;

impl<'a> TemplateCheck<'a> for UnparenthesizedNullishCoalescing {
    fn code(&self) -> ErrorCode {
        ErrorCode::UnparenthesizedNullishCoalescing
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

fn is_nullish_coalescing(ast: &AST) -> bool {
    matches!(ast, AST::Binary(binary) if binary.operation == "??")
}

impl<'a> TemplateCheckWithVisitor<'a> for UnparenthesizedNullishCoalescing {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::Ast(AST::Binary(node)) = node else {
            return Vec::new();
        };
        if (node.operation == "&&" || node.operation == "||")
            && (is_nullish_coalescing(&node.left) || is_nullish_coalescing(&node.right))
        {
            let diagnostic = ctx.make_template_diagnostic(
                node.source_span,
                format_extended_error(
                    ErrorCode::UnparenthesizedNullishCoalescing,
                    Some("Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'"),
                ),
                None,
            );
            return vec![diagnostic];
        }
        Vec::new()
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::UnparenthesizedNullishCoalescing,
    name: extended_template_diagnostic_name::UNPARENTHESIZED_NULLISH_COALESCING,
    create: |_| Some(Box::new(UnparenthesizedNullishCoalescing)),
};
