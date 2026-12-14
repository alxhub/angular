//! Phase: Extract Pure Functions (port of upstream `phases/pure_function_extraction.ts`).
//!
//! Extracts the bodies of pure functions (`PureFunctionExpr`) into shared constants of the
//! constant pool (e.g. `_c0`), deduplicating equivalent bodies.

use crate::compilation::ComponentCompilationJob;
use crate::ir::VisitorContextFlag;
use crate::output::OutputExpr;

pub fn phase_extract_pure_functions(job: &mut ComponentCompilationJob) {
    let pool = &mut job.pool;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        unit.transform_ops(
            &mut |expr, _flags| match expr {
                OutputExpr::PureFunctionExpr {
                    var_offset,
                    fn_expr: Some(body),
                    args,
                    ..
                } => OutputExpr::PureFunctionExpr {
                    var_offset,
                    fn_name: pool.get_or_insert_pure_fn(*body),
                    fn_expr: None,
                    args,
                },
                other => other,
            },
            VisitorContextFlag::NONE,
        );
    }
}
