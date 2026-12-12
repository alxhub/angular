//! Phase: Generate Boundary Conditions (port of upstream `phases/boundary_conditions.ts`).
//!
//! Builds the expression an `@boundary` passes to `ɵɵboundaryUpdate` to select the view to
//! render:
//!
//! ```text
//! bnd.error === null ? primarySlot : (when1 ? errorSlot1 : ... : fallbackSlot | -1)
//! ```
//!
//! where `bnd` is the boundary state ([`OutputExpr::BoundaryState`], resolved by
//! `resolve_boundaries`). Reads of an `@error` block's `$error` variables inside its `when`
//! condition are replaced with `bnd.error`.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{
    transform_expressions_in_expression, CreateOp, UpdateOp, VisitorContextFlag, XrefId,
};
use crate::output::{BinaryOperator, OutputExpr};

pub fn phase_generate_boundary_conditions(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        // The `$error` variable names of each `@error` view (upstream looks up the
        // `BoundaryErrorCreate` op of each branch).
        let error_var_names: Vec<(XrefId, Vec<String>)> = unit
            .create
            .iter()
            .filter_map(|op| match op {
                CreateOp::ConditionalBranchCreate {
                    xref,
                    boundary_error: Some(info),
                    ..
                } => Some((
                    *xref,
                    info.context_variables
                        .iter()
                        .filter(|(_, value)| value == "$error")
                        .map(|(name, _)| name.clone())
                        .collect(),
                )),
                _ => None,
            })
            .collect();

        unit.update.for_each_mut(|_, op| {
            let UpdateOp::Boundary {
                target,
                primary,
                conditions,
                processed_expr,
            } = op
            else {
                return;
            };
            let boundary_state_expr = OutputExpr::boundary_state(*target);
            let error_prop = boundary_state_expr.prop("error");
            let condition = OutputExpr::binary(
                BinaryOperator::Identical,
                error_prop.clone(),
                OutputExpr::null(),
            );

            let mut error_result_expr = match conditions.iter().find(|c| c.expr.is_none()) {
                Some(fallback) => OutputExpr::SlotLiteral(fallback.target),
                None => OutputExpr::number(-1.0),
            };

            for branch in conditions.iter().rev() {
                let Some(mut condition_expr) = branch.expr.clone() else {
                    continue;
                };
                let names = error_var_names
                    .iter()
                    .find(|(xref, _)| *xref == branch.target)
                    .map(|(_, names)| names.as_slice())
                    .unwrap_or_default();
                if !names.is_empty() {
                    transform_expressions_in_expression(
                        &mut condition_expr,
                        &mut |expr, _flags| match expr {
                            OutputExpr::LexicalRead(name) if names.contains(&name) => {
                                error_prop.clone()
                            }
                            other => other,
                        },
                        VisitorContextFlag::NONE,
                    );
                }
                error_result_expr = OutputExpr::conditional(
                    condition_expr,
                    OutputExpr::SlotLiteral(branch.target),
                    error_result_expr,
                );
            }

            *processed_expr = Some(OutputExpr::conditional(
                condition,
                OutputExpr::SlotLiteral(*primary),
                error_result_expr,
            ));
        });
    }
}
