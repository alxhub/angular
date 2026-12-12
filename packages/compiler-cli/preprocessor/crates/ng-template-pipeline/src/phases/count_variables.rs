//! Phase: Count Variables (port of upstream `phases/var_counting.ts`).
//!
//! Counts the number of variable slots used within each view, and stores that on the view
//! itself, as well as propagates it to the ops that create embedded views. Also assigns the
//! variable offsets of the expressions that consume variable slots.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, IrOp, UpdateOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_count_variables(job: &mut ComponentCompilationJob) {
    // First, count the vars used in each view, and update the view-level counter.
    for unit in job.units_mut() {
        let mut var_count = 0;

        // Count variables on top-level ops first. Don't explore nested expressions just yet.
        for op in unit.create.iter() {
            var_count += vars_used_by_create_op(op);
        }
        for op in unit.update.iter() {
            var_count += vars_used_by_update_op(op);
        }

        // Next, process the expressions which consume vars and assign their offsets. Pure
        // functions are handled in a second pass, since their variable slots must come after the
        // slots of all other expressions, so that the slots of a pure function and of the
        // expressions in its arguments don't overlap.
        let mut first_pass_count_expression_vars = |expr: OutputExpr, _flags| match expr {
            OutputExpr::PipeBind {
                pipe_xref,
                name,
                slot,
                exp,
                args,
                ..
            } => {
                let var_offset = var_count;
                // The piped value counts as an argument of the pipe.
                var_count += 1 + (1 + args.len());
                OutputExpr::PipeBind {
                    pipe_xref,
                    name,
                    slot,
                    var_offset,
                    exp,
                    args,
                }
            }
            OutputExpr::PipeBindVariadic {
                pipe_xref,
                name,
                slot,
                num_args,
                args_expr,
                ..
            } => {
                let var_offset = var_count;
                var_count += 1 + num_args;
                OutputExpr::PipeBindVariadic {
                    pipe_xref,
                    name,
                    slot,
                    var_offset,
                    num_args,
                    args_expr,
                }
            }
            OutputExpr::IrArrowFunction(mut func) => {
                func.var_offset = Some(var_count);
                var_count += 1;
                OutputExpr::IrArrowFunction(func)
            }
            OutputExpr::StoreLet { target, value } => {
                var_count += 1;
                OutputExpr::StoreLet { target, value }
            }
            other => other,
        };
        unit.create.for_each_mut(|_, op| {
            op.transform_expressions(
                &mut first_pass_count_expression_vars,
                VisitorContextFlag::NONE,
            )
        });
        unit.update.for_each_mut(|_, op| {
            op.transform_expressions(
                &mut first_pass_count_expression_vars,
                VisitorContextFlag::NONE,
            )
        });

        let mut second_pass_count_expression_vars = |expr: OutputExpr, _flags| match expr {
            OutputExpr::PureFunctionExpr {
                fn_expr,
                fn_name,
                args,
                ..
            } => {
                let var_offset = var_count;
                var_count += 1 + args.len();
                OutputExpr::PureFunctionExpr {
                    var_offset,
                    fn_expr,
                    fn_name,
                    args,
                }
            }
            other => other,
        };
        unit.create.for_each_mut(|_, op| {
            op.transform_expressions(
                &mut second_pass_count_expression_vars,
                VisitorContextFlag::NONE,
            )
        });
        unit.update.for_each_mut(|_, op| {
            op.transform_expressions(
                &mut second_pass_count_expression_vars,
                VisitorContextFlag::NONE,
            )
        });

        unit.vars = var_count;
    }
}

/// The number of variable slots used by a create op (upstream `varsUsedByOp`).
fn vars_used_by_create_op(op: &CreateOp) -> usize {
    match op {
        // A repeater with an `@empty` block uses a slot to track whether it is empty.
        CreateOp::RepeaterCreate {
            empty_view_xref, ..
        } => usize::from(empty_view_xref.is_some()),
        _ => 0,
    }
}

/// The number of variable slots used by an update op (upstream `varsUsedByOp`).
fn vars_used_by_update_op(op: &UpdateOp) -> usize {
    match op {
        UpdateOp::Attribute { expression, .. } => {
            let mut slots = 1;
            if let OutputExpr::Interpolation { expressions, .. } = expression {
                if !is_singleton_interpolation(expression) {
                    slots += expressions.len();
                }
            }
            slots
        }
        UpdateOp::Property { expression, .. } | UpdateOp::DomProperty { expression, .. } => {
            let mut slots = 1;
            if let OutputExpr::Interpolation { expressions, .. } = expression {
                slots += expressions.len();
            }
            slots
        }
        UpdateOp::TwoWayProperty { .. } => 1,
        UpdateOp::StyleProp { expression, .. }
        | UpdateOp::ClassProp { expression, .. }
        | UpdateOp::StyleMap { expression, .. }
        | UpdateOp::ClassMap { expression, .. } => {
            let mut slots = 2;
            if let OutputExpr::Interpolation { expressions, .. } = expression {
                slots += expressions.len();
            }
            slots
        }
        UpdateOp::InterpolateText { expressions, .. } => expressions.len(),
        UpdateOp::I18nExpression { .. }
        | UpdateOp::Conditional { .. }
        | UpdateOp::Boundary { .. }
        | UpdateOp::DeferWhen { .. }
        | UpdateOp::DeferPrefetchWhen { .. }
        | UpdateOp::DeferHydrateWhen { .. }
        | UpdateOp::StoreLet { .. } => 1,
        // Upstream `varsUsedByOp` has a `Control` case returning 2, but `createControlOp` does not
        // give the op `TRAIT_CONSUMES_VARS`, so `countVariables` never asks it: it uses no slots.
        UpdateOp::Control { .. }
        | UpdateOp::Binding(_)
        | UpdateOp::AnimationBinding { .. }
        | UpdateOp::Repeater { .. }
        | UpdateOp::Advance { .. }
        | UpdateOp::I18nApply { .. }
        | UpdateOp::Statement(_)
        | UpdateOp::Variable(_) => 0,
    }
}

/// Upstream `isSingletonInterpolation`.
fn is_singleton_interpolation(expr: &OutputExpr) -> bool {
    let OutputExpr::Interpolation {
        strings,
        expressions,
        ..
    } = expr
    else {
        return false;
    };
    expressions.len() == 1 && strings.len() == 2 && strings[0].is_empty() && strings[1].is_empty()
}
