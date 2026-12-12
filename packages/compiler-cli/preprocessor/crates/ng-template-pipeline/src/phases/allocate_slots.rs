//! Phase: Slot Allocation
//!
//! Assigns declaration slot indices (0, 1, 2, ...) to elements, text nodes, and control flow in each view.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_allocate_slots(job: &mut ComponentCompilationJob) {
    let mut child_view_slots = Vec::new();

    for unit in job.units_mut() {
        let mut slot_count = 0;
        for op in unit.create.iter() {
            let Some(xref) = op.xref() else {
                continue;
            };
            match op {
                CreateOp::ElementStart { local_refs, .. }
                | CreateOp::Element { local_refs, .. }
                | CreateOp::ContainerStart { local_refs, .. }
                | CreateOp::Container { local_refs, .. } => {
                    unit.slots.insert(xref, slot_count);
                    slot_count += 1;
                    // Each local reference uses a slot after its element.
                    slot_count += local_refs.len();
                }
                CreateOp::DeclareLet { .. }
                | CreateOp::BoundaryCreate { .. }
                | CreateOp::Text { .. }
                | CreateOp::Pipe { .. }
                | CreateOp::I18nStart { .. }
                | CreateOp::I18n { .. }
                | CreateOp::I18nAttributes { .. } => {
                    unit.slots.insert(xref, slot_count);
                    slot_count += 1;
                }
                CreateOp::Projection {
                    fallback_view_xref, ..
                } => {
                    let proj_slot = slot_count;
                    unit.slots.insert(xref, proj_slot);
                    slot_count += 1;
                    if let Some(fallback_xref) = fallback_view_xref {
                        child_view_slots.push((*fallback_xref, proj_slot));
                        slot_count += 1;
                    }
                }
                CreateOp::ConditionalCreate { view_xref, .. }
                | CreateOp::ConditionalBranchCreate { view_xref, .. } => {
                    unit.slots.insert(xref, slot_count);
                    child_view_slots.push((*view_xref, slot_count));
                    slot_count += 1;
                }
                CreateOp::RepeaterCreate {
                    item_view_xref,
                    empty_view_xref,
                    ..
                } => {
                    let repeater_slot = slot_count;
                    unit.slots.insert(xref, repeater_slot);
                    slot_count += 1;
                    let item_slot = slot_count;
                    child_view_slots.push((*item_view_xref, item_slot));
                    slot_count += 1;
                    if let Some(empty_xref) = empty_view_xref {
                        let empty_slot = slot_count;
                        child_view_slots.push((*empty_xref, empty_slot));
                        slot_count += 1;
                    }
                }
                CreateOp::DomTemplate { local_refs, .. } => {
                    unit.slots.insert(xref, slot_count);
                    child_view_slots.push((xref, slot_count));
                    slot_count += 1;
                    // Each local reference uses a slot after its element.
                    slot_count += local_refs.len();
                }
                CreateOp::Defer { .. } => {
                    unit.slots.insert(xref, slot_count);
                    // The defer operation consumes 2 slots (one for ɵɵdefer and one reserved for defer state index).
                    slot_count += 2;
                }
                CreateOp::ForeignComponent { .. } => {
                    unit.slots.insert(xref, slot_count);
                    slot_count += 1;
                }
                _ => {}
            }
        }
        unit.decls = slot_count;

        let create_ids = unit.create.ids();
        for id in create_ids {
            if let Some(CreateOp::Pipe { xref, slot, .. }) = unit.create.get_mut(id) {
                if let Some(s) = unit.slots.get(xref) {
                    *slot = *s;
                }
            }
            if let Some(CreateOp::Projection { xref, slot, .. }) = unit.create.get_mut(id) {
                if let Some(s) = unit.slots.get(xref) {
                    *slot = *s;
                }
            }
            if let Some(CreateOp::DomTemplate { xref, slot, .. }) = unit.create.get_mut(id) {
                if let Some(s) = unit.slots.get(xref) {
                    *slot = *s;
                }
            }
            if let Some(CreateOp::ContainerStart { xref, slot, .. }) = unit.create.get_mut(id) {
                if let Some(s) = unit.slots.get(xref) {
                    *slot = *s;
                }
            }
            if let Some(CreateOp::Container { xref, slot, .. }) = unit.create.get_mut(id) {
                if let Some(s) = unit.slots.get(xref) {
                    *slot = *s;
                }
            }
            if let Some(CreateOp::Defer {
                xref,
                main_view_xref,
                loading_view_xref,
                placeholder_view_xref,
                error_view_xref,
                slot,
                main_slot,
                loading_slot,
                placeholder_slot,
                error_slot,
                ..
            }) = unit.create.get_mut(id)
            {
                if let Some(s) = unit.slots.get(xref) {
                    *slot = *s;
                }
                if let Some(s) = unit.slots.get(main_view_xref) {
                    *main_slot = *s;
                }
                if let Some(loading_xref) = loading_view_xref {
                    *loading_slot = unit.slots.get(loading_xref).copied();
                }
                if let Some(ph_xref) = placeholder_view_xref {
                    *placeholder_slot = unit.slots.get(ph_xref).copied();
                }
                if let Some(err_xref) = error_view_xref {
                    *error_slot = unit.slots.get(err_xref).copied();
                }
            }
            if let Some(CreateOp::ForeignComponent { xref, slot, .. }) = unit.create.get_mut(id) {
                if let Some(s) = unit.slots.get(xref) {
                    *slot = *s;
                }
            }
        }
    }

    let mut all_slots = std::collections::HashMap::new();
    for unit in job.units() {
        for (xref, slot) in &unit.slots {
            all_slots.insert(*xref, *slot);
        }
    }

    for unit in job.units_mut() {
        let create_ids = unit.create.ids();
        for id in create_ids {
            if let Some(
                CreateOp::DeferOnViewport {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferOnInteraction {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferOnHover {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferPrefetchOnViewport {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferPrefetchOnInteraction {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferPrefetchOnHover {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferHydrateOnViewport {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferHydrateOnInteraction {
                    target_xref,
                    target_slot,
                    ..
                }
                | CreateOp::DeferHydrateOnHover {
                    target_xref,
                    target_slot,
                    ..
                },
            ) = unit.create.get_mut(id)
            {
                if let (None, Some(tx)) = (&*target_slot, target_xref) {
                    *target_slot = all_slots.get(tx).copied();
                }
            }
        }

        // The slot of each pipe binding is the slot of its pipe (upstream shares the pipe op's
        // `SlotHandle` with the binding expression).
        unit.transform_ops(
            &mut |expr, _flags| match expr {
                OutputExpr::PipeBind {
                    pipe_xref: Some(pipe_xref),
                    name,
                    slot,
                    var_offset,
                    exp,
                    args,
                } => OutputExpr::PipeBind {
                    pipe_xref: Some(pipe_xref),
                    name,
                    slot: all_slots.get(&pipe_xref).copied().unwrap_or(slot),
                    var_offset,
                    exp,
                    args,
                },
                OutputExpr::PipeBindVariadic {
                    pipe_xref: Some(pipe_xref),
                    name,
                    slot,
                    var_offset,
                    num_args,
                    args_expr,
                } => OutputExpr::PipeBindVariadic {
                    pipe_xref: Some(pipe_xref),
                    name,
                    slot: all_slots.get(&pipe_xref).copied().unwrap_or(slot),
                    var_offset,
                    num_args,
                    args_expr,
                },
                other => other,
            },
            VisitorContextFlag::NONE,
        );
    }

    for (view_xref, slot) in child_view_slots {
        if let Some(view) = job.views.get_mut(&view_xref) {
            view.parent_slot = Some(slot);
        }
    }
}
