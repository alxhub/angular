//! Phase: Optimize Store Let (port of upstream `phases/store_let_optimization.ts`).
//!
//! Removes any `storeLet` calls that aren't referenced outside of the current view: such a
//! declaration is only read through its local variable within the view. The `declareLet` op of
//! such a declaration is removed too, unless its value contains a pipe (pipes need the
//! declaration's slot to be allocated, since they inject the view).

use std::collections::HashSet;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{
    transform_expressions_in_expression, CreateOp, IrOp, OpId, VisitorContextFlag, XrefId,
};
use crate::output::OutputExpr;

pub fn phase_optimize_store_let(job: &mut ComponentCompilationJob) {
    let mut let_used_externally: HashSet<XrefId> = HashSet::new();
    let mut declare_let_ops: Vec<(XrefId, XrefId, OpId)> = Vec::new();

    // Since `@let` declarations can be referenced in child views, both in the creation block
    // (via listeners) and in the update block, we have to look through all the ops to find the
    // references.
    for unit in job.units() {
        for (id, op) in unit.create.iter_with_ids() {
            if let CreateOp::DeclareLet { xref, .. } = op {
                declare_let_ops.push((*xref, unit.xref, id));
            }
        }
        unit.visit_ops(
            &mut |expr, _flags| {
                if let OutputExpr::ContextLetReference { target, .. } = expr {
                    let_used_externally.insert(*target);
                }
            },
            VisitorContextFlag::NONE,
        );
    }

    let mut declare_lets_to_remove: Vec<XrefId> = Vec::new();
    for unit in job.units_mut() {
        unit.update.for_each_mut(|_, op| {
            op.transform_expressions(
                &mut |expr, _flags| match expr {
                    OutputExpr::StoreLet { target, value }
                        if !let_used_externally.contains(&target) =>
                    {
                        // If a @let isn't used in other views, we don't have to store its value.
                        if !has_pipe(&value) {
                            // Furthermore, if it doesn't have a pipe, we can also drop the
                            // `declareLet` instruction, because its slot won't be accessed.
                            declare_lets_to_remove.push(target);
                        }
                        *value
                    }
                    other => other,
                },
                VisitorContextFlag::NONE,
            );
        });
    }

    for target in declare_lets_to_remove {
        let Some(&(_, unit_xref, id)) = declare_let_ops.iter().find(|(xref, ..)| *xref == target)
        else {
            continue;
        };
        job.get_view_mut(unit_xref).unwrap().create.remove(id);
    }
}

/// Determines if a `@let` value contains a pipe.
fn has_pipe(value: &OutputExpr) -> bool {
    let mut result = false;
    let mut value = value.clone();
    transform_expressions_in_expression(
        &mut value,
        &mut |expr, _flags| {
            if matches!(
                expr,
                OutputExpr::PipeBind { .. } | OutputExpr::PipeBindVariadic { .. }
            ) {
                result = true;
            }
            expr
        },
        VisitorContextFlag::NONE,
    );
    result
}
