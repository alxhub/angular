//! Phase: Transform Two-Way Binding Set (port of upstream
//! `phases/transform_two_way_binding_set.ts`).
//!
//! Transforms a `TwoWayBindingSet` expression into an expression that either sets a value
//! through the `twoWayBindingSet` instruction or falls back to setting the value directly. E.g.
//! the expression `TwoWayBindingSet(target, value)` becomes:
//! `ng.twoWayBindingSet(target, value) || (target = value)`.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, IrOp, VisitorContextFlag};
use crate::output::{BinaryOperator, OutputExpr};

pub fn phase_transform_two_way_binding_set(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_, op| {
            if !matches!(op, CreateOp::TwoWayListener { .. }) {
                return;
            }
            op.transform_expressions(
                &mut |expr, _flags| {
                    let OutputExpr::TwoWayBindingSet { target, value } = expr else {
                        return expr;
                    };
                    let binding_set = || {
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵtwoWayBindingSet"),
                            vec![(*target).clone(), (*value).clone()],
                        )
                    };
                    match target.unwrap_span() {
                        OutputExpr::ReadProp(_) | OutputExpr::ReadKey(_) => OutputExpr::binary(
                            BinaryOperator::Or,
                            binding_set(),
                            OutputExpr::binary(BinaryOperator::Assign, *target, *value),
                        ),
                        OutputExpr::ReadVariable { .. } => binding_set(),
                        _ => panic!("Unsupported expression in two-way action binding."),
                    }
                },
                VisitorContextFlag::IN_CHILD_OPERATION,
            );
        });
    }
}
