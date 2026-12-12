//! The op rendering `@if` blocks (upstream `typecheck/ops/if_block.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/if_block.ts

use ng_template_parser::r3_ast::{IfBlock, IfBlockBranch};

use crate::ops::base::{TcbError, TcbOp, TcbResult};
use crate::ops::codegen::{get_statements_block, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::tcb_expression;
use crate::ops::references::LocalSymbol;
use crate::ops::scope::{Scope, ScopedNodeArg};

/// The expression scopes of the branches generated so far (upstream's `expressionScopes` map),
/// as a list linking each branch's scope to the previous branches': each scope lives in the frame
/// of the recursive `generate_branch` call that created it.
struct ExpressionScopes<'c, 'a> {
    index: usize,
    scope: &'c Scope<'c, 'a>,
    previous: Option<&'c ExpressionScopes<'c, 'a>>,
}

impl<'c, 'a> ExpressionScopes<'c, 'a> {
    fn get(&self, index: usize) -> Option<&'c Scope<'c, 'a>> {
        let mut current = Some(self);
        while let Some(link) = current {
            if link.index == index {
                return Some(link.scope);
            }
            current = link.previous;
        }
        None
    }
}

/// A `TcbOp` which renders an `if` template block as a TypeScript `if` statement (upstream
/// `TcbIfBlockOp`).
///
/// Executing this operation returns nothing.
pub struct TcbIfBlockOp<'a> {
    block: &'a IfBlock,
}

impl<'a> TcbIfBlockOp<'a> {
    pub fn new(block: &'a IfBlock) -> Self {
        Self { block }
    }

    fn generate_branch<'c>(
        &self,
        tcb: &Context<'a>,
        scope: &'c Scope<'c, 'a>,
        index: usize,
        expression_scopes: Option<&ExpressionScopes<'c, 'a>>,
    ) -> TcbResult<Option<TcbExpr>> {
        let Some(branch) = self.block.branches.get(index) else {
            return Ok(None);
        };

        // If the expression is null, it means that it's an `else` statement.
        let Some(branch_expression) = &branch.expression else {
            let branch_scope =
                self.get_branch_scope(tcb, scope, branch, index, expression_scopes)?;
            return Ok(Some(TcbExpr::new(format!(
                "{{\n{}}}",
                get_statements_block(&branch_scope.render()?, false)
            ))));
        };

        // We process the expression first in the parent scope, but create a scope around the
        // block that the body will inherit from. We do this, because we need to declare a
        // separate variable for the case where the expression has an alias _and_ because we need
        // the processed expression when generating the guard for the body.
        let outer_scope = scope.create_child_scope(
            scope,
            Some(ScopedNodeArg::IfBlockBranch(branch)),
            Some(&[]),
            None,
        )?;
        for stmt in outer_scope.render()? {
            scope.add_statement(stmt);
        }
        let expression_scopes = ExpressionScopes {
            index,
            scope: &outer_scope,
            previous: expression_scopes,
        };

        let mut expression = tcb_expression(&branch_expression.ast, tcb, scope)?;
        if let Some(expression_alias) = &branch.expression_alias {
            expression = TcbExpr::new(format!(
                "({}) && {}",
                expression.print(),
                outer_scope
                    .resolve(LocalSymbol::Variable(expression_alias), None)?
                    .print()
            ));
        }
        let body_scope =
            self.get_branch_scope(tcb, &outer_scope, branch, index, Some(&expression_scopes))?;
        let if_statement = format!(
            "if ({}) {{\n{}}}",
            expression.print(),
            get_statements_block(&body_scope.render()?, false)
        );
        let else_branch = self.generate_branch(tcb, scope, index + 1, Some(&expression_scopes))?;

        Ok(Some(TcbExpr::new(match else_branch {
            Some(else_branch) => format!("{} else {}", if_statement, else_branch.print()),
            None => if_statement,
        })))
    }

    fn get_branch_scope<'p>(
        &self,
        tcb: &Context<'a>,
        parent_scope: &'p Scope<'p, 'a>,
        branch: &'a IfBlockBranch,
        index: usize,
        expression_scopes: Option<&ExpressionScopes<'_, 'a>>,
    ) -> TcbResult<Scope<'p, 'a>> {
        let check_body = tcb.env.config().check_control_flow_bodies;
        let guard = if check_body {
            self.generate_branch_guard(tcb, index, expression_scopes)?
        } else {
            None
        };
        parent_scope.create_child_scope(
            parent_scope,
            None,
            Some(if check_body { &branch.children } else { &[] }),
            guard,
        )
    }

    fn generate_branch_guard(
        &self,
        tcb: &Context<'a>,
        index: usize,
        expression_scopes: Option<&ExpressionScopes<'_, 'a>>,
    ) -> TcbResult<Option<TcbExpr>> {
        let mut guard: Option<TcbExpr> = None;

        // Since event listeners are inside callbacks, type narrowing doesn't apply to them
        // anymore. To recreate the behavior, we generate an expression that negates all the
        // values of the branches _before_ the current one, and then we add the current branch's
        // expression on top. For example
        // `@if (expr === 1) {} @else if (expr === 2) {} @else if (expr === 3)`, the guard for the
        // last expression will be `!(expr === 1) && !(expr === 2) && expr === 3`.
        for i in 0..=index {
            let branch = &self.block.branches[i];

            // Skip over branches without an expression.
            let Some(branch_expression) = &branch.expression else {
                continue;
            };

            // This shouldn't happen since all the state is handled
            // internally, but we have the check just in case.
            let Some(expression_scope) = expression_scopes.and_then(|scopes| scopes.get(i)) else {
                return Err(TcbError(format!(
                    "Could not determine expression scope of branch at index {i}"
                )));
            };

            // We need to recreate the expression and mark it to be ignored for diagnostics,
            // because it was already checked as a part of the block's condition and we don't
            // want it to produce a duplicate diagnostic.
            let mut expression = tcb_expression(&branch_expression.ast, tcb, expression_scope)?;
            if let Some(expression_alias) = &branch.expression_alias {
                expression = TcbExpr::new(format!(
                    "({}) && {}",
                    expression.print(),
                    expression_scope
                        .resolve(LocalSymbol::Variable(expression_alias), None)?
                        .print()
                ));
            }
            expression.mark_ignore_diagnostics();

            // The expressions of the preceding branches have to be negated
            // (e.g. `expr` becomes `!(expr)`) when comparing in the guard, except
            // for the branch's own expression which is preserved as is.
            let comparison_expression = if i == index {
                expression
            } else {
                TcbExpr::new(format!("!({})", expression.print()))
            };

            // Finally add the expression to the guard with an && operator.
            guard = Some(match guard {
                None => comparison_expression,
                Some(guard) => TcbExpr::new(format!(
                    "({}) && ({})",
                    guard.print(),
                    comparison_expression.print()
                )),
            });
        }

        Ok(guard)
    }
}

impl<'a> TcbOp<'a> for TcbIfBlockOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        if let Some(root) = self.generate_branch(tcb, scope, 0, None)? {
            scope.add_statement(root);
        }
        Ok(None)
    }
}
