//! Phase: Remove unused i18n attributes ops.
//!
//! If an element's i18n attributes are all static (no runtime i18n expressions),
//! removes the `CreateOp::I18nAttributes` op because the values are baked directly
//! into the element's consts.

#![forbid(unsafe_code)]

use std::collections::HashSet;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, UpdateOp};

pub fn phase_remove_unused_i18n_attributes_ops(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let mut active_owners = HashSet::new();
        for op in unit.update.iter() {
            if let UpdateOp::I18nExpression { i18n_owner, .. } = op {
                active_owners.insert(*i18n_owner);
            }
        }

        let mut to_remove = Vec::new();
        for (id, op) in unit.create.iter_with_ids() {
            if let CreateOp::I18nAttributes { xref, .. } = op {
                if !active_owners.contains(xref) {
                    to_remove.push(id);
                }
            }
        }

        for id in to_remove {
            unit.create.remove(id);
        }
    }
}
