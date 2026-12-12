//! Phase: Collect Const Expressions (port of upstream `phases/has_const_expression_collection.ts`).
//!
//! `ConstCollected` expressions may be present in any IR expression. Such an expression needs to
//! be collected into the component's consts array, and replaced with its index there.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{transform_expressions_in_op_list, CreateOp, IrOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_collect_const_expressions(job: &mut ComponentCompilationJob) {
    let mut consts = std::mem::take(&mut job.consts);
    for unit in job.units_mut() {
        unit.for_each_function_mut(|func| {
            transform_expressions_in_op_list(
                &mut func.ops,
                &mut |expr, _flags| collect_const_expr(&mut consts, expr),
                VisitorContextFlag::NONE,
            );
        });
        unit.create.for_each_mut(|_, op| {
            // Upstream `configureDeferInstructions` attaches `ConstCollectedExpr` to
            // `op.loadingConfig` and `op.placeholderConfig`, which `transformExpressionsInOp`
            // visits in order `loadingConfig`, then `placeholderConfig`, then `resolverFn`.
            if let CreateOp::Defer {
                loading_timing,
                placeholder_minimum,
                loading_config_index,
                placeholder_config_index,
                ..
            } = op
            {
                if let Some((after, minimum)) = *loading_timing {
                    let timing_arr = match (minimum, after) {
                        (Some(min), Some(aft)) => vec![
                            OutputExpr::number(min as f64),
                            OutputExpr::number(aft as f64),
                        ],
                        (Some(min), None) => {
                            vec![OutputExpr::number(min as f64), OutputExpr::null()]
                        }
                        (None, Some(aft)) => {
                            vec![OutputExpr::null(), OutputExpr::number(aft as f64)]
                        }
                        (None, None) => vec![],
                    };
                    if !timing_arr.is_empty() {
                        *loading_config_index = Some(add_const(
                            &mut consts,
                            OutputExpr::LiteralArray(timing_arr),
                        ));
                    }
                }
                if let Some(min) = *placeholder_minimum {
                    *placeholder_config_index = Some(add_const(
                        &mut consts,
                        OutputExpr::LiteralArray(vec![OutputExpr::number(min as f64)]),
                    ));
                }
            }
            op.transform_expressions(
                &mut |expr, _flags| collect_const_expr(&mut consts, expr),
                VisitorContextFlag::NONE,
            );
            if let Some(nested) = op.nested_ops_mut() {
                transform_expressions_in_op_list(
                    nested,
                    &mut |expr, _flags| collect_const_expr(&mut consts, expr),
                    VisitorContextFlag::NONE,
                );
            }
        });
        transform_expressions_in_op_list(
            &mut unit.update,
            &mut |expr, _flags| collect_const_expr(&mut consts, expr),
            VisitorContextFlag::NONE,
        );
    }
    job.consts = consts;
}

fn collect_const_expr(consts: &mut Vec<OutputExpr>, expr: OutputExpr) -> OutputExpr {
    match expr {
        OutputExpr::ConstCollected(inner) => {
            OutputExpr::number(add_const(consts, *inner) as f64)
        }
        other => other,
    }
}

/// Upstream `ComponentCompilationJob.addConst`.
fn add_const(consts: &mut Vec<OutputExpr>, expr: OutputExpr) -> usize {
    if let Some(index) = consts.iter().position(|existing| *existing == expr) {
        return index;
    }
    consts.push(expr);
    consts.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::UpdateOp;
    use crate::ir::XrefId;
    use crate::output::{ConstantPool, LiteralValue};

    #[test]
    fn test_collect_const_expressions_hoists_const_collected() {
        let pool = ConstantPool::new();
        let mut job = ComponentCompilationJob::new("TestCmp", pool);
        let target = XrefId(0);

        job.root.update.push_back(UpdateOp::property(
            target,
            "config",
            OutputExpr::const_collected(OutputExpr::LiteralArray(vec![
                OutputExpr::number(1.0),
                OutputExpr::number(2.0),
            ])),
        ));

        phase_collect_const_expressions(&mut job);

        assert_eq!(job.consts.len(), 1);
        assert_eq!(
            job.consts[0],
            OutputExpr::LiteralArray(vec![OutputExpr::number(1.0), OutputExpr::number(2.0)])
        );

        let op = job.root.update.iter().next().unwrap();
        let UpdateOp::Property { expression, .. } = op else {
            panic!("Expected Property op");
        };
        assert_eq!(expression, &OutputExpr::Literal(LiteralValue::Number(0.0)));
    }
}
