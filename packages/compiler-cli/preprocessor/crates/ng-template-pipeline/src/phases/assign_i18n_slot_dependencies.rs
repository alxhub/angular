//! Phase: Assign i18n slot dependencies.
//!
//! Updates i18n expression ops to target the last slot in their owning i18n block, and moves them
//! after the last update instruction that depends on that slot. Mirrors Angular's
//! `assign_i18n_slot_dependencies.ts`.

#![forbid(unsafe_code)]

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, I18nExpressionFor, IrOp, UpdateOp, VisitorContextFlag, XrefId};
use crate::output::OutputExpr;

struct BlockState {
    block_xref: XrefId,
    last_slot_consumer: XrefId,
}

/// Whether the create op consumes a slot (`hasConsumesSlotTrait`).
pub(crate) fn consumes_slot(op: &CreateOp) -> bool {
    matches!(
        op,
        CreateOp::ElementStart { .. }
            | CreateOp::Element { .. }
            | CreateOp::ContainerStart { .. }
            | CreateOp::Container { .. }
            | CreateOp::DeclareLet { .. }
            | CreateOp::Text { .. }
            | CreateOp::Pipe { .. }
            | CreateOp::I18nStart { .. }
            | CreateOp::I18n { .. }
            | CreateOp::I18nAttributes { .. }
            | CreateOp::Projection { .. }
            | CreateOp::ConditionalCreate { .. }
            | CreateOp::ConditionalBranchCreate { .. }
            | CreateOp::RepeaterCreate { .. }
            | CreateOp::DomTemplate { .. }
            | CreateOp::Defer { .. }
            | CreateOp::ForeignComponent { .. }
    )
}

pub fn phase_assign_i18n_slot_dependencies(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        // The current update op; `None` represents the end of the update list.
        let mut cursor = unit.update.head();
        // I18n expressions currently being moved.
        let mut in_progress: Vec<UpdateOp> = Vec::new();
        // Non-null while iterating through an i18nStart/i18nEnd pair.
        let mut state: Option<BlockState> = None;

        let create_ops: Vec<CreateOp> = unit.create.iter().cloned().collect();
        for create_op in &create_ops {
            match create_op {
                CreateOp::I18nStart { xref, .. } => {
                    state = Some(BlockState {
                        block_xref: *xref,
                        last_slot_consumer: *xref,
                    });
                }
                CreateOp::I18nEnd { .. } => {
                    let last = state.as_ref().map(|s| s.last_slot_consumer);
                    for mut op in in_progress.drain(..) {
                        if let (UpdateOp::I18nExpression { target, .. }, Some(last)) =
                            (&mut op, last)
                        {
                            *target = last;
                        }
                        match cursor {
                            Some(id) => {
                                unit.update.insert_before(id, op);
                            }
                            None => {
                                unit.update.push_back(op);
                            }
                        }
                    }
                    state = None;
                }
                _ => {}
            }

            if !consumes_slot(create_op) {
                continue;
            }
            let Some(create_xref) = create_op.xref() else {
                continue;
            };
            if let Some(s) = state.as_mut() {
                s.last_slot_consumer = create_xref;
            }

            while let Some(id) = cursor {
                let Some(update_op) = unit.update.get(id) else {
                    break;
                };
                let next = unit.update.next_id(id);
                if let (
                    Some(s),
                    UpdateOp::I18nExpression {
                        usage: I18nExpressionFor::Text,
                        i18n_owner,
                        ..
                    },
                ) = (&state, update_op)
                {
                    if *i18n_owner == s.block_xref {
                        if let Some(op) = unit.update.remove(id) {
                            in_progress.push(op);
                        }
                        cursor = next;
                        continue;
                    }
                }
                if update_op.target().is_some_and(|t| t != create_xref) {
                    break;
                }
                // A statement or variable whose expressions depend on another slot (a
                // `StoreLet`) also ends the run of ops targeting this slot.
                if matches!(update_op, UpdateOp::Statement(_) | UpdateOp::Variable(_)) {
                    let mut has_different_target = false;
                    update_op.visit_expressions(
                        &mut |expr, _flags| {
                            if let OutputExpr::StoreLet { target, .. } = expr {
                                has_different_target |= *target != create_xref;
                            }
                        },
                        VisitorContextFlag::NONE,
                    );
                    if has_different_target {
                        break;
                    }
                }
                cursor = next;
            }
        }
    }
}
