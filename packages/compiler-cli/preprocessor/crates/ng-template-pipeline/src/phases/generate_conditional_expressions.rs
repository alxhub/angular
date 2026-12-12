//! Phase: Generate Conditional Expressions (port of upstream `phases/conditionals.ts`).
//!
//! Collapse the various conditions of conditional ops (if, switch) into a single test
//! expression, which selects the slot of the branch to render.

use crate::compilation::ComponentCompilationJob;
use crate::ir::UpdateOp;
use crate::output::{BinaryOperator, OutputExpr};

pub fn phase_generate_conditional_expressions(job: &mut ComponentCompilationJob) {
    let xref_ids = &mut job.xref_ids;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        unit.update.for_each_mut(|_, op| {
            let UpdateOp::Conditional {
                test,
                conditions,
                processed,
                context_value,
                ..
            } = op
            else {
                return;
            };

            // Any case with a `null` condition is `default`. If one exists, default to it
            // instead.
            let mut test_expr = match conditions.iter().position(|cond| cond.expr.is_none()) {
                Some(default_case) => {
                    OutputExpr::SlotLiteral(conditions.remove(default_case).target)
                }
                None => {
                    // By default, a switch evaluates to `-1`, causing no template to be displayed.
                    OutputExpr::number(-1.0)
                }
            };

            // Switch expressions assign their main test to a temporary, to avoid re-executing it.
            let mut tmp = test
                .clone()
                .map(|test| OutputExpr::assign_temporary(test, xref_ids.allocate()));

            let mut case_expression_temporary_xref = None;

            // For each remaining condition, test whether the temporary satisfies the check. (If
            // no temp is present, just check each expression directly.)
            for i in (0..conditions.len()).rev() {
                let conditional_case = &mut conditions[i];
                let Some(case_expr) = conditional_case.expr.take() else {
                    continue;
                };
                let case_expr = if let Some(tmp_expr) = &mut tmp {
                    let use_tmp = if i == 0 {
                        std::mem::take(tmp_expr)
                    } else {
                        let OutputExpr::AssignTemporary { xref, .. } = tmp_expr else {
                            unreachable!()
                        };
                        OutputExpr::read_temporary(*xref)
                    };
                    OutputExpr::binary(BinaryOperator::Identical, use_tmp, case_expr)
                } else if conditional_case.alias.is_some() {
                    // Since we can only pass one variable into the conditional instruction,
                    // reuse the same variable to store the result of the expression.
                    let xref =
                        *case_expression_temporary_xref.get_or_insert_with(|| xref_ids.allocate());
                    *context_value = Some(OutputExpr::read_temporary(xref));
                    OutputExpr::assign_temporary(case_expr, xref)
                } else {
                    case_expr
                };
                test_expr = OutputExpr::conditional(
                    case_expr,
                    OutputExpr::SlotLiteral(conditional_case.target),
                    test_expr,
                );
            }

            // Save the resulting aggregate expression.
            *processed = Some(test_expr);

            // Clear out the conditions, now that they're no longer needed.
            conditions.clear();
        });
    }
}
