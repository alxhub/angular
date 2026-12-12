//! The op declaring a directive's host element (upstream `typecheck/ops/host.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/host.ts

use ng_template_parser::r3_ast::HostElement;

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::scope::Scope;

/// A `TcbOp` which creates an expression for a the host element of a directive (upstream
/// `TcbHostElementOp`).
///
/// Executing this operation returns a reference to the element variable.
pub struct TcbHostElementOp<'a> {
    element: &'a HostElement,
}

impl<'a> TcbHostElementOp<'a> {
    pub fn new(element: &'a HostElement) -> Self {
        Self { element }
    }
}

impl<'a> TcbOp<'a> for TcbHostElementOp<'a> {
    fn optional(&self) -> bool {
        true
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let id = tcb.allocate_id();

        let tag_names = if self.element.tag_names.len() == 1 {
            format!("\"{}\"", self.element.tag_names[0])
        } else {
            format!(
                "null! as {}",
                self.element
                    .tag_names
                    .iter()
                    .map(|t| format!("\"{t}\""))
                    .collect::<Vec<_>>()
                    .join(" | ")
            )
        };

        let initializer = TcbExpr::new(format!("document.createElement({tag_names})"))
            .with_parse_span_info(scope.spans().info(&self.element.source_span));
        scope.add_statement(TcbExpr::new(format!(
            "var {} = {}",
            id,
            initializer.print()
        )));
        Ok(Some(TcbExpr::new(id)))
    }
}
