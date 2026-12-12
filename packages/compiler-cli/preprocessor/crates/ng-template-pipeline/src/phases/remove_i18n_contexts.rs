//! Phase: Remove i18n contexts.
//!
//! Removes all `I18nContext` operations from the create op lists across all units.

#![forbid(unsafe_code)]

use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

pub fn phase_remove_i18n_contexts(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let to_remove: Vec<_> = unit
            .create
            .iter_with_ids()
            .filter_map(|(id, op)| {
                if matches!(op, CreateOp::I18nContext { .. }) {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();

        for id in to_remove {
            unit.create.remove(id);
        }
    }
}
