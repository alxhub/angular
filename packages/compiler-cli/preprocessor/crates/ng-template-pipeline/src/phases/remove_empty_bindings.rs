//! Phase: Remove Empty Bindings (upstream `remove_empty_bindings.ts`).
//!
//! Binding with no content can be safely deleted.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/remove_empty_bindings.ts

use crate::compilation::ComponentCompilationJob;
use crate::ir::UpdateOp;
use crate::output::OutputExpr;

pub fn phase_remove_empty_bindings(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        for id in unit.update.ids() {
            let expression = match unit.update.get(id) {
                Some(
                    UpdateOp::Attribute { expression, .. }
                    | UpdateOp::ClassProp { expression, .. }
                    | UpdateOp::ClassMap { expression, .. }
                    | UpdateOp::Property { expression, .. }
                    | UpdateOp::StyleProp { expression, .. }
                    | UpdateOp::StyleMap { expression, .. },
                ) => expression,
                Some(UpdateOp::Binding(op)) => &op.expression,
                _ => continue,
            };
            if matches!(expression, OutputExpr::Empty) {
                unit.update.remove(id);
            }
        }
    }
}
