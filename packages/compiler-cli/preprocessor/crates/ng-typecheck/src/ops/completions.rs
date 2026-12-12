//! The completion point op (upstream `typecheck/ops/completions.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/completions.ts

use crate::comments::ExpressionIdentifier;
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::scope::Scope;

/// A `TcbOp` which generates a completion point for the component context (upstream
/// `TcbComponentContextCompletionOp`).
///
/// This completion point looks like `this. ;` in the TCB output, and does not produce
/// diagnostics. TypeScript autocompletion APIs can be used at this completion point (after the
/// '.') to produce autocompletion results of properties and methods from the template's component
/// context.
pub struct TcbComponentContextCompletionOp;

impl<'a> TcbOp<'a> for TcbComponentContextCompletionOp {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, _tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let ctx = TcbExpr::new("this.")
            .with_ignore_diagnostics()
            .with_expression_identifier(ExpressionIdentifier::ComponentCompletion, None);
        scope.add_statement(ctx);
        Ok(None)
    }
}
