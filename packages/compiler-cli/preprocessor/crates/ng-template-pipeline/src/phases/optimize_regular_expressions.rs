//! Phase: Optimize Regular Expressions (port of upstream
//! `phases/regular_expression_optimization.ts`).
//!
//! Optimizes regular expressions used in expressions: those without stateful flags (`g` and `y`)
//! are extracted into shared constants, so that they aren't re-created on every evaluation.

use crate::compilation::ComponentCompilationJob;
use crate::ir::VisitorContextFlag;
use crate::output::OutputExpr;

pub fn phase_optimize_regular_expressions(job: &mut ComponentCompilationJob) {
    let pool = &mut job.pool;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        unit.transform_ops(
            &mut |expr, _flags| match expr {
                OutputExpr::RegularExpression { pattern, flags } if can_optimize_regex(&flags) => {
                    let key = format!("/{}/{}", pattern, flags);
                    pool.get_shared_final_const(
                        &key,
                        OutputExpr::RegularExpression { pattern, flags },
                    )
                }
                other => other,
            },
            VisitorContextFlag::NONE,
        );
    }
}

/// Whether a regular expression is safe to share: it has no flags that make it stateful.
fn can_optimize_regex(flags: &str) -> bool {
    flags
        .chars()
        .all(|flag| matches!(flag, 'd' | 'i' | 'm' | 's' | 'u' | 'v'))
}
