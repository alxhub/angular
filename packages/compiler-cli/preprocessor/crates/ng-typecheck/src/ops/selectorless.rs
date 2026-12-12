//! Ops for selectorless component nodes (upstream `typecheck/ops/selectorless.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/selectorless.ts

use ng_template_parser::r3_ast::Component;

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::scope::Scope;

// TODO(crisbeto): the logic for determining the fallback tag name of a Component node is
// still being designed. For now fall back to `ng-component`, but this will have to be
// revisited once the design is finalized.
pub fn get_component_tag_name(node: &Component) -> &str {
    node.tag_name
        .as_deref()
        .filter(|tag| !tag.is_empty())
        .unwrap_or("ng-component")
}

/// A `TcbOp` which creates an expression for a native DOM element from a `Component` (upstream
/// `TcbComponentNodeOp`).
///
/// Executing this operation returns a reference to the element variable.
pub struct TcbComponentNodeOp<'a> {
    component: &'a Component,
}

impl<'a> TcbComponentNodeOp<'a> {
    pub fn new(component: &'a Component) -> Self {
        Self { component }
    }
}

impl<'a> TcbOp<'a> for TcbComponentNodeOp<'a> {
    fn optional(&self) -> bool {
        true
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let id = tcb.allocate_id();
        let initializer = TcbExpr::new(format!(
            "document.createElement(\"{}\")",
            get_component_tag_name(self.component)
        ))
        .with_parse_span_info(scope.spans().info(&self.component.start_source_span));
        scope.add_statement(TcbExpr::new(format!(
            "var {} = {}",
            id,
            initializer.print()
        )));
        Ok(Some(TcbExpr::new(id)))
    }
}
