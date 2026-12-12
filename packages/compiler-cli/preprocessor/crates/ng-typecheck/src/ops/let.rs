//! The op declaring a `@let` declaration (upstream `typecheck/ops/let.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/let.ts

use ng_template_parser::r3_ast::LetDeclaration;

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::expression::tcb_expression;
use crate::ops::scope::Scope;

/// A `TcbOp` which generates a constant for a `LetDeclaration` (upstream
/// `TcbLetDeclarationOp`).
pub struct TcbLetDeclarationOp<'a> {
    node: &'a LetDeclaration,
}

impl<'a> TcbLetDeclarationOp<'a> {
    pub fn new(node: &'a LetDeclaration) -> Self {
        Self { node }
    }
}

impl<'a> TcbOp<'a> for TcbLetDeclarationOp<'a> {
    /// `@let` declarations are mandatory, because their expressions
    /// should be checked even if they aren't referenced anywhere.
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let id = TcbExpr::new(tcb.allocate_id())
            .with_parse_span_info(scope.spans().info(&self.node.name_span));
        let value = tcb_expression(&self.node.value.ast, tcb, scope)?.wrapped_for_type_checker();
        // Value needs to be wrapped, because spans for the expressions inside of it can
        // be picked up incorrectly as belonging to the full variable declaration.
        let var_statement = TcbExpr::new(format!("const {} = {}", id.print(), value.print()))
            .with_parse_span_info(scope.spans().info(&self.node.source_span));
        scope.add_statement(var_statement);
        Ok(Some(id))
    }
}
