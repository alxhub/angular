//! Phase: Generate Advance (port of upstream `phases/generate_advance.ts`).
//!
//! Generate `ir.AdvanceOp`s in between `ir.UpdateOp`s that ensure the runtime's implicit slot
//! context will be advanced correctly.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{IrOp, UpdateOp, VisitorContextFlag, XrefId};
use crate::output::OutputExpr;

pub fn phase_generate_advance(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        // Note that slots are allocated for every op which consumes one, so `unit.slots` is the
        // map of upstream `slotMap`.
        let mut slot_context = 0;
        for id in unit.update.ids() {
            let op = unit.update.get(id).unwrap();
            let consumer = match slot_context_consumer(op) {
                Some(target) => Some(target),
                None => {
                    let mut consumer = None;
                    op.visit_expressions(
                        &mut |expr, _flags| {
                            if let (None, OutputExpr::StoreLet { target, .. }) = (consumer, expr) {
                                consumer = Some(*target);
                            }
                        },
                        VisitorContextFlag::NONE,
                    );
                    consumer
                }
            };
            let Some(consumer) = consumer else {
                continue;
            };
            let Some(&slot) = unit.slots.get(&consumer) else {
                panic!(
                    "AssertionError: reference to unknown slot for target {}",
                    consumer
                );
            };
            if slot_context != slot {
                // We need to advance to the consumer's slot.
                let Some(delta) = slot.checked_sub(slot_context) else {
                    panic!("AssertionError: slot counter should never need to move backwards");
                };
                let source_span = op.source_span();
                unit.update
                    .insert_before(id, UpdateOp::Advance { delta, source_span });
                slot_context = slot;
            }
        }
    }
}

/// The target of an update op which depends on the slot context (upstream
/// `hasDependsOnSlotContextTrait`).
fn slot_context_consumer(op: &UpdateOp) -> Option<XrefId> {
    match op {
        UpdateOp::Property { target, .. }
        | UpdateOp::DomProperty { target, .. }
        | UpdateOp::Attribute { target, .. }
        | UpdateOp::TwoWayProperty { target, .. }
        | UpdateOp::Control { target, .. }
        | UpdateOp::InterpolateText { target, .. }
        | UpdateOp::Conditional { target, .. }
        | UpdateOp::Boundary { target, .. }
        | UpdateOp::Repeater { target, .. }
        | UpdateOp::StyleMap { target, .. }
        | UpdateOp::ClassMap { target, .. }
        | UpdateOp::StyleProp { target, .. }
        | UpdateOp::ClassProp { target, .. }
        | UpdateOp::DeferWhen { target, .. }
        | UpdateOp::DeferPrefetchWhen { target, .. }
        | UpdateOp::DeferHydrateWhen { target, .. }
        | UpdateOp::I18nExpression { target, .. }
        | UpdateOp::StoreLet { target, .. } => Some(*target),
        UpdateOp::I18nApply { .. }
        | UpdateOp::Binding(_)
        | UpdateOp::AnimationBinding { .. }
        | UpdateOp::Advance { .. }
        | UpdateOp::Statement(_)
        | UpdateOp::Variable(_) => None,
    }
}
