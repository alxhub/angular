//! Phase: Remove Content Selectors
//!
//! Attributes of `ng-content` named 'select' are specifically removed, because they control which
//! content matches as a property of the `projection`, and are not a plain attribute.
//!
//! Port of upstream `phase_remove_content_selectors.ts`.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/phase_remove_content_selectors.ts

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, UpdateOp};
use crate::util::elements::create_op_xref_map;

pub fn phase_remove_content_selectors(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let elements = create_op_xref_map(unit);
        for id in unit.update.ids() {
            let Some(UpdateOp::Binding(op)) = unit.update.get(id) else {
                continue;
            };
            let Some(&target) = elements.get(&op.target) else {
                panic!("All attributes should have an slottable target.");
            };
            if is_select_attribute(&op.name)
                && matches!(unit.create.get(target), Some(CreateOp::Projection { .. }))
            {
                unit.update.remove(id);
            }
        }
    }
}

fn is_select_attribute(name: &str) -> bool {
    name.to_lowercase() == "select"
}
