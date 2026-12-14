//! The op checking `IntersectionObserver` options (upstream
//! `typecheck/ops/intersection_observer.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/intersection_observer.ts

use ng_template_parser::expression_parser::ast::LiteralMap;

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::expression::{BaseTcbExpressionTranslator, TcbExpressionTranslator};
use crate::ops::scope::Scope;

/// A `TcbOp` which can be used to type check the options of an `IntersectionObserver` (upstream
/// `TcbIntersectionObserverOp`).
pub struct TcbIntersectionObserverOp<'a> {
    options: &'a LiteralMap,
}

impl<'a> TcbIntersectionObserverOp<'a> {
    pub fn new(options: &'a LiteralMap) -> Self {
        Self { options }
    }
}

impl<'a> TcbOp<'a> for TcbIntersectionObserverOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let options =
            BaseTcbExpressionTranslator { tcb, scope }.translate_literal_map(self.options)?;
        scope.add_statement(TcbExpr::new(format!(
            "new IntersectionObserver(null!, {})",
            options.print()
        )));
        Ok(None)
    }
}
