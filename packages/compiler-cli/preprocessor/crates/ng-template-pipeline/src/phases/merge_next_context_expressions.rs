//! Phase: Merge Next Context Expressions (port of upstream `phases/next_context_merging.ts`).
//!
//! Merges logically sequential `NextContext` expressions.
//!
//! `NextContext` expressions are generated with a step count of 1. A statement consisting of a
//! single `NextContext` whose result is unused can be merged into the next `NextContext` of the
//! same op list, as long as nothing in between depends on the current view.

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit};
use crate::ir::{IrOp, OpArena, VisitorContextFlag};
use crate::output::{OutputExpr, OutputStmt};

pub fn phase_merge_next_context_expressions(job: &mut ComponentCompilationJob) {
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        merge_in_unit(unit);
    }
}

fn merge_in_unit(unit: &mut ViewCompilationUnit) {
    unit.for_each_function_mut(|func| merge_next_contexts_in_ops(&mut func.ops));
    unit.create.for_each_mut(|_, op| {
        if op.is_listener_like() {
            merge_next_contexts_in_ops(op.nested_ops_mut().unwrap());
        }
    });
    merge_next_contexts_in_ops(&mut unit.create);
    merge_next_contexts_in_ops(&mut unit.update);
}

fn merge_next_contexts_in_ops<T: IrOp>(ops: &mut OpArena<T>) {
    for id in ops.ids() {
        let Some(op) = ops.get(id) else {
            // Removed by an earlier merge.
            continue;
        };
        let Some(OutputStmt::ExpressionStmt(OutputExpr::NextContext { steps })) = op.as_statement()
        else {
            continue;
        };
        let merge_steps = *steps;

        // Try to merge this `NextContext` into a following one.
        let mut try_to_merge = true;
        let mut candidate = ops.next_id(id);
        while let Some(candidate_id) = candidate {
            if !try_to_merge {
                break;
            }
            let candidate_op = ops.get_mut(candidate_id).unwrap();
            let mut merged = false;
            candidate_op.transform_expressions(
                &mut |expr, flags| {
                    if !try_to_merge || flags.contains(VisitorContextFlag::IN_CHILD_OPERATION) {
                        return expr;
                    }
                    match expr {
                        OutputExpr::NextContext { steps } => {
                            // Merge the previous `NextContext` into this one.
                            try_to_merge = false;
                            merged = true;
                            OutputExpr::NextContext {
                                steps: steps + merge_steps,
                            }
                        }
                        OutputExpr::GetCurrentView
                        | OutputExpr::Reference { .. }
                        | OutputExpr::ContextLetReference { .. } => {
                            // Can't merge past a dependency on the context.
                            try_to_merge = false;
                            expr
                        }
                        other => other,
                    }
                },
                VisitorContextFlag::NONE,
            );
            if merged {
                ops.remove(id);
            }
            candidate = ops.next_id(candidate_id);
        }
    }
}
