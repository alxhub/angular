//! Ops declaring template and block variables (upstream `typecheck/ops/variables.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/variables.ts

use ng_template_parser::r3_ast::{Template, Variable};

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::{declare_variable, TcbExpr};
use crate::ops::context::Context;
use crate::ops::references::LocalSymbol;
use crate::ops::scope::Scope;

/// A `TcbOp` which renders a variable that is implicitly available within a block (e.g. `$count`
/// in a `@for` block) (upstream `TcbBlockImplicitVariableOp`).
///
/// Executing this operation returns the identifier which can be used to refer to the variable.
pub struct TcbBlockImplicitVariableOp<'a> {
    r#type: TcbExpr,
    variable: &'a Variable,
}

impl<'a> TcbBlockImplicitVariableOp<'a> {
    pub fn new(r#type: TcbExpr, variable: &'a Variable) -> Self {
        Self { r#type, variable }
    }
}

impl<'a> TcbOp<'a> for TcbBlockImplicitVariableOp<'a> {
    fn optional(&self) -> bool {
        true
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let id = TcbExpr::new(tcb.allocate_id())
            .with_parse_span_info(scope.spans().info(&self.variable.key_span));
        let variable = declare_variable(&id, self.r#type.clone())
            .with_parse_span_info(scope.spans().info(&self.variable.source_span));
        scope.add_statement(variable);
        Ok(Some(id))
    }
}

/// A `TcbOp` which creates an expression for particular let- `Variable` on a `Template`'s context
/// (upstream `TcbTemplateVariableOp`).
///
/// Executing this operation returns a reference to the variable variable (lol).
pub struct TcbTemplateVariableOp<'a> {
    template: &'a Template,
    variable: &'a Variable,
}

impl<'a> TcbTemplateVariableOp<'a> {
    pub fn new(template: &'a Template, variable: &'a Variable) -> Self {
        Self { template, variable }
    }
}

impl<'a> TcbOp<'a> for TcbTemplateVariableOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        // Look for a context variable for the template.
        let ctx = scope.resolve(LocalSymbol::Template(self.template), None)?;

        // Allocate an identifier for the Variable, and initialize it to a read of the variable
        // on the template context.
        let id = TcbExpr::new(tcb.allocate_id())
            .with_parse_span_info(scope.spans().info(&self.variable.key_span));
        let value = if self.variable.value.is_empty() {
            "$implicit"
        } else {
            &self.variable.value
        };
        let mut initializer = TcbExpr::new(format!("{}.{}", ctx.print(), value));

        // Declare the variable, and return its identifier.
        if let Some(value_span) = &self.variable.value_span {
            initializer
                .add_parse_span_info(scope.spans().info(value_span))
                .wrap_for_type_checker();
        }
        let variable = TcbExpr::new(format!("var {} = {}", id.print(), initializer.print()))
            .with_parse_span_info(scope.spans().info(&self.variable.source_span));
        scope.add_statement(variable);
        Ok(Some(id))
    }
}

/// A `TcbOp` which renders a variable defined inside of block syntax (e.g.
/// `@if (expr; as var) {}`) (upstream `TcbBlockVariableOp`).
///
/// Executing this operation returns the identifier which can be used to refer to the variable.
pub struct TcbBlockVariableOp<'a> {
    initializer: TcbExpr,
    variable: &'a Variable,
}

impl<'a> TcbBlockVariableOp<'a> {
    pub fn new(initializer: TcbExpr, variable: &'a Variable) -> Self {
        Self {
            initializer,
            variable,
        }
    }
}

impl<'a> TcbOp<'a> for TcbBlockVariableOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let id = TcbExpr::new(tcb.allocate_id())
            .with_parse_span_info(scope.spans().info(&self.variable.key_span));
        let initializer = self.initializer.clone().wrapped_for_type_checker();
        let variable = TcbExpr::new(format!("var {} = {}", id.print(), initializer.print()))
            .with_parse_span_info(scope.spans().info(&self.variable.source_span));
        scope.add_statement(variable);
        Ok(Some(id))
    }
}
