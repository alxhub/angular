//! The op rendering `@switch` blocks (upstream `typecheck/ops/switch_block.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/switch_block.ts

use ng_template_parser::r3_ast::{SwitchBlock, SwitchBlockCaseGroup};

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::{get_statements_block, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::tcb_expression;
use crate::ops::scope::Scope;

/// A `TcbOp` which renders a `switch` block as a TypeScript `switch` statement (upstream
/// `TcbSwitchOp`).
///
/// Executing this operation returns nothing.
pub struct TcbSwitchOp<'a> {
    block: &'a SwitchBlock,
}

impl<'a> TcbSwitchOp<'a> {
    pub fn new(block: &'a SwitchBlock) -> Self {
        Self { block }
    }

    fn generate_guard(
        &self,
        tcb: &Context<'a>,
        scope: &Scope<'_, 'a>,
        group: &'a SwitchBlockCaseGroup,
        switch_value: &TcbExpr,
    ) -> TcbResult<Option<TcbExpr>> {
        // For non-default cases, the guard needs to compare against the case value, e.g.
        // `switchExpression === caseExpression`.
        let has_default = group.cases.iter().any(|c| c.expression.is_none());

        if !has_default {
            let mut guard: Option<TcbExpr> = None;

            for switch_case in &group.cases {
                if let Some(case_expression) = &switch_case.expression {
                    // The expression needs to be ignored for diagnostics since it has been
                    // checked already.
                    let expression =
                        tcb_expression(&case_expression.ast, tcb, scope)?.with_ignore_diagnostics();
                    let comparison = TcbExpr::new(format!(
                        "{} === {}",
                        switch_value.print(),
                        expression.print()
                    ));

                    guard = Some(match guard {
                        None => comparison,
                        Some(guard) => {
                            TcbExpr::new(format!("({}) || ({})", guard.print(), comparison.print()))
                        }
                    });
                }
            }

            return Ok(guard);
        }

        // To fully narrow the type in the default case, we need to generate an expression that
        // negates the values of all of the other expressions. For example:
        // @switch (expr) {
        //   @case (1) {}
        //   @case (2) {}
        //   @default {}
        // }
        // Will produce the guard `expr !== 1 && expr !== 2`.
        let mut guard: Option<TcbExpr> = None;

        for current_group in &self.block.groups {
            if std::ptr::eq(current_group, group) {
                continue;
            }

            for switch_case in &current_group.cases {
                // Skip the default case.
                let Some(case_expression) = &switch_case.expression else {
                    continue;
                };

                // The expression needs to be ignored for diagnostics since it has been checked
                // already.
                let expression =
                    tcb_expression(&case_expression.ast, tcb, scope)?.with_ignore_diagnostics();
                let comparison = TcbExpr::new(format!(
                    "{} !== {}",
                    switch_value.print(),
                    expression.print()
                ));

                guard = Some(match guard {
                    None => comparison,
                    Some(guard) => {
                        TcbExpr::new(format!("({}) && ({})", guard.print(), comparison.print()))
                    }
                });
            }
        }

        Ok(guard)
    }
}

impl<'a> TcbOp<'a> for TcbSwitchOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let switch_expression = tcb_expression(&self.block.expression.ast, tcb, scope)?;
        let mut clauses: Vec<TcbExpr> = Vec::new();
        for current in &self.block.groups {
            let check_body = tcb.env.config().check_control_flow_bodies;
            let guard = if check_body {
                self.generate_guard(tcb, scope, current, &switch_expression)?
            } else {
                None
            };
            let clause_scope = scope.create_child_scope(
                scope,
                None,
                Some(if check_body { &current.children } else { &[] }),
                guard,
            )?;

            let mut statements = clause_scope.render()?;
            statements.push(TcbExpr::new("break"));

            for (index, switch_case) in current.cases.iter().enumerate() {
                let statements_str = get_statements_block(
                    if index == current.cases.len() - 1 {
                        &statements
                    } else {
                        &[]
                    },
                    true, /* single_line */
                );

                let source = match &switch_case.expression {
                    None => format!("default: {statements_str}"),
                    Some(case_expression) => format!(
                        "case {}: {}",
                        tcb_expression(&case_expression.ast, tcb, scope)?.print(),
                        statements_str
                    ),
                };

                clauses.push(TcbExpr::new(source));
            }
        }

        if let Some(exhaustive_check) = &self.block.exhaustive_check {
            let translate_expression = match &exhaustive_check.expression {
                Some(expression) => &expression.ast,
                None => &self.block.expression.ast,
            };

            let switch_value = tcb_expression(translate_expression, tcb, scope)?;
            let exhaustive_id = tcb.allocate_id();

            clauses.push(TcbExpr::new(format!(
                "default: const tcbExhaustive{}: never = {};",
                exhaustive_id,
                switch_value.print()
            )));
        }

        scope.add_statement(TcbExpr::new(format!(
            "switch ({}) {{ {} }}",
            switch_expression.print(),
            clauses
                .iter()
                .map(TcbExpr::print)
                .collect::<Vec<_>>()
                .join("\n")
        )));

        Ok(None)
    }
}
