//! The op rendering `@boundary` blocks (upstream `typecheck/ops/boundary.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/boundary.ts

use ng_template_parser::r3_ast::BoundaryBlock;

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::{get_statements_block, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::tcb_expression;
use crate::ops::scope::{Scope, ScopedNodeArg};

/// A `TcbOp` which renders a `boundary` template block (upstream `TcbBoundaryOp`).
pub struct TcbBoundaryOp<'a> {
    block: &'a BoundaryBlock,
}

impl<'a> TcbBoundaryOp<'a> {
    pub fn new(block: &'a BoundaryBlock) -> Self {
        Self { block }
    }

    fn generate_catch_branch(
        &self,
        tcb: &Context<'a>,
        scope: &Scope<'_, 'a>,
        index: usize,
    ) -> TcbResult<Vec<TcbExpr>> {
        let Some(error_block) = self.block.error_blocks.get(index) else {
            return Ok(Vec::new());
        };

        let check_body = tcb.env.config().check_control_flow_bodies;

        // Create a outerScope for the condition evaluation that declares the alias
        let outer_scope = scope.create_child_scope(
            scope,
            Some(ScopedNodeArg::BoundaryErrorBlock(error_block)),
            Some(&[]),
            None,
        )?;

        // Render alias declarations for the condition context
        let mut result_statements: Vec<TcbExpr> = outer_scope.render()?;

        // Evaluate the condition
        let expression = match &error_block.expression {
            Some(expression) => Some(tcb_expression(expression, tcb, &outer_scope)?),
            None => None,
        };

        // Body block scope inherits from outerScope (so it has the alias) but passes null as node
        // context to prevent re-declaring the alias inside the block body.
        let body_scope = outer_scope.create_child_scope(
            &outer_scope,
            None,
            Some(if check_body {
                &error_block.children
            } else {
                &[]
            }),
            None,
        )?;
        let body_block_str = format!(
            "{{\n{}}}",
            get_statements_block(&body_scope.render()?, false)
        );

        let next_branch_statements = self.generate_catch_branch(tcb, scope, index + 1)?;

        match expression {
            Some(expression) => {
                let else_str = if next_branch_statements.is_empty() {
                    String::new()
                } else {
                    format!(
                        " else {{\n{}}}",
                        get_statements_block(&next_branch_statements, false)
                    )
                };
                result_statements.push(TcbExpr::new(format!(
                    "if ({}) {}{}",
                    expression.print(),
                    body_block_str,
                    else_str
                )));
            }
            None => {
                // If no expression, it's a general fallback block.
                result_statements.push(TcbExpr::new(body_block_str));
            }
        }
        Ok(result_statements)
    }
}

impl<'a> TcbOp<'a> for TcbBoundaryOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let check_body = tcb.env.config().check_control_flow_bodies;

        // 1. Render try body
        let try_body_scope = scope.create_child_scope(
            scope,
            None,
            Some(if check_body {
                &self.block.children
            } else {
                &[]
            }),
            None,
        )?;
        let try_block_str = format!(
            "{{\n{}}}",
            get_statements_block(&try_body_scope.render()?, false)
        );

        // 2. Render catch clause if there are error blocks
        if !self.block.error_blocks.is_empty() {
            // Create an inner block where we execute the chain of error branches
            let inner_catch_statements = self.generate_catch_branch(tcb, scope, 0)?;
            let catch_block_str = format!(
                "{{\n{}}}",
                get_statements_block(&inner_catch_statements, false)
            );

            scope.add_statement(TcbExpr::new(format!(
                "try {try_block_str} catch (err) {catch_block_str}"
            )));
        } else {
            scope.add_statement(TcbExpr::new(try_block_str));
        }
        Ok(None)
    }
}
