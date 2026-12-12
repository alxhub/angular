//! Port of upstream `template/pipeline/src/util/elements.ts`.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/util/elements.ts

use std::collections::HashMap;

use crate::compilation::ViewCompilationUnit;
use crate::ir::{CreateOp, OpId, XrefId};
use crate::phases::assign_i18n_slot_dependencies::consumes_slot;

/// Gets a map of all elements in the given view by their xref id (upstream `createOpXrefMap`).
pub fn create_op_xref_map(unit: &ViewCompilationUnit) -> HashMap<XrefId, OpId> {
    let mut map = HashMap::new();
    for (id, op) in unit.create.iter_with_ids() {
        if !consumes_slot(op) {
            continue;
        }
        if let Some(xref) = op.xref() {
            map.insert(xref, id);
        }

        // TODO(dylhunn): `@for` loops with `@empty` blocks need to be special-cased here,
        // because the slot consumer trait currently only supports one slot per consumer and we
        // need two. This should be revisited when making the refactors mentioned in:
        // https://github.com/angular/angular/pull/53620#discussion_r1430918822
        if let CreateOp::RepeaterCreate {
            empty_view_xref: Some(empty_view),
            ..
        } = op
        {
            map.insert(*empty_view, id);
        }
    }
    map
}
