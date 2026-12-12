//! Phase: Collapse Singleton Interpolations
//!
//! Collapses singleton interpolations like `{{foo}}` with empty prefixes and suffixes into direct expressions.

use crate::compilation::ComponentCompilationJob;
use crate::ir::UpdateOp;
use crate::output::OutputExpr;

pub fn phase_collapse_singleton_interpolations(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let ids = unit.update.ids();
        for id in ids {
            let Some(op) = unit.update.get_mut(id) else {
                continue;
            };

            let expr = match op {
                UpdateOp::Attribute { expression, .. }
                | UpdateOp::StyleProp { expression, .. }
                | UpdateOp::ClassProp { expression, .. }
                | UpdateOp::StyleMap { expression, .. }
                | UpdateOp::ClassMap { expression, .. } => expression,
                _ => continue,
            };

            let OutputExpr::Interpolation {
                strings,
                expressions,
                ..
            } = expr
            else {
                continue;
            };

            if strings.len() == 2
                && strings[0].is_empty()
                && strings[1].is_empty()
                && expressions.len() == 1
            {
                *expr = expressions.remove(0);
            }
        }
    }
}
