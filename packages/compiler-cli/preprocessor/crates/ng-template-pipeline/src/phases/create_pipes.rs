//! Phase: Create Pipes (port of upstream `phases/pipe_creation.ts`).
//!
//! This phase generates pipe creation instructions. We do this based on the pipe bindings found in
//! the update block, in the order we see them. Each pipe is created right after the op its
//! binding's update op targets (after any pipes already created for that op).

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit};
use crate::ir::{CreateOp, IrOp, VisitorContextFlag, XrefId};
use crate::output::OutputExpr;

pub fn phase_create_pipes(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        process_pipe_bindings_in_view(unit);
    }
}

fn process_pipe_bindings_in_view(unit: &mut ViewCompilationUnit) {
    let mut pipes: Vec<(XrefId, XrefId, String)> = Vec::new();
    for update_op in unit.update.iter() {
        let target = update_op.target();
        update_op.visit_expressions(
            &mut |expr, flags| {
                let OutputExpr::PipeBind {
                    pipe_xref: Some(pipe_xref),
                    name,
                    ..
                } = expr
                else {
                    return;
                };
                if flags.contains(VisitorContextFlag::IN_CHILD_OPERATION) {
                    panic!("AssertionError: pipe bindings should not appear in child expressions");
                }
                let Some(target) = target else {
                    panic!("AssertionError: expected slot handle to be assigned for pipe creation");
                };
                pipes.push((target, *pipe_xref, name.clone()));
            },
            VisitorContextFlag::NONE,
        );
    }
    for (target, pipe_xref, name) in pipes {
        add_pipe_to_creation_block(unit, target, pipe_xref, name);
    }
}

/// Whether a create op consumes a slot (upstream `hasConsumesSlotTrait`).
fn consumes_slot(op: &CreateOp) -> bool {
    matches!(
        op,
        CreateOp::ElementStart { .. }
            | CreateOp::Element { .. }
            | CreateOp::ContainerStart { .. }
            | CreateOp::Container { .. }
            | CreateOp::Text { .. }
            | CreateOp::Projection { .. }
            | CreateOp::ConditionalCreate { .. }
            | CreateOp::ConditionalBranchCreate { .. }
            | CreateOp::BoundaryCreate { .. }
            | CreateOp::RepeaterCreate { .. }
            | CreateOp::Pipe { .. }
            | CreateOp::DomTemplate { .. }
            | CreateOp::Defer { .. }
            | CreateOp::DeclareLet { .. }
            | CreateOp::I18nStart { .. }
            | CreateOp::I18n { .. }
            | CreateOp::I18nAttributes { .. }
            | CreateOp::ForeignComponent { .. }
    )
}

/// Upstream `addPipeToCreationBlock`.
fn add_pipe_to_creation_block(
    unit: &mut ViewCompilationUnit,
    after_target_xref: XrefId,
    pipe_xref: XrefId,
    name: String,
) {
    let target = unit
        .create
        .iter_with_ids()
        .find(|(_, op)| consumes_slot(op) && op.xref() == Some(after_target_xref))
        .map(|(id, _)| id);
    let Some(mut insert_after) = target else {
        panic!(
            "AssertionError: unable to find insertion point for pipe {}",
            name
        );
    };
    // If we have found the right op, we need to skip over any pipe ops which are already
    // present (so pipes are created in the order their bindings appear).
    while let Some(next) = unit.create.next_id(insert_after) {
        if !matches!(unit.create.get(next), Some(CreateOp::Pipe { .. })) {
            break;
        }
        insert_after = next;
    }
    unit.create.insert_after(
        insert_after,
        CreateOp::Pipe {
            xref: pipe_xref,
            slot: 0,
            name,
        },
    );
}
