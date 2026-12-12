//! Phase: Specialize Control Properties
//!
//! Port of upstream `specializeControlProperties` (template/pipeline/src/phases/
//! control_directives.ts). Every binding of an eligible control property on an element or
//! `ng-container` gets a `ControlCreate` op right after the element's create op and a `Control`
//! op right after the binding.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/control_directives.ts

use crate::compilation::ComponentCompilationJob;
use crate::compilation::ViewCompilationUnit;
use crate::ir::{CreateOp, OpId, OpKind, UpdateOp, XrefId};

/// Upstream `ELIGIBLE_CONTROL_PROPERTIES`: the control properties and the binding kinds that make
/// them control bindings.
fn is_eligible_control_property(name: &str, kind: OpKind) -> bool {
    match name {
        "formField" | "formControl" => kind == OpKind::Property,
        "formControlName" => matches!(kind, OpKind::Property | OpKind::Attribute),
        "ngModel" => matches!(
            kind,
            OpKind::Attribute | OpKind::Property | OpKind::TwoWayProperty
        ),
        _ => false,
    }
}

pub fn phase_specialize_control_properties(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        process_view(unit);
    }
}

fn process_view(view: &mut ViewCompilationUnit) {
    for id in view.update.ids() {
        let Some(op) = view.update.get(id) else {
            continue;
        };
        // Handle Property ops, TwoWayProperty ops (for [(ngModel)]), and Attribute ops (for
        // static formControlName="name")
        let (target, name, source_span) = match op {
            UpdateOp::Property {
                target,
                name,
                source_span,
                ..
            }
            | UpdateOp::TwoWayProperty {
                target,
                name,
                source_span,
                ..
            }
            | UpdateOp::Attribute {
                target,
                name,
                source_span,
                ..
            } => (*target, name.as_str(), source_span.clone()),
            _ => continue,
        };
        if is_eligible_control_property(name, op.kind()) {
            add_control_instruction(view, target, id, source_span);
        }
    }
}

/// Upstream `CONTROL_OP_CREATE_KINDS` / `isRelevantCreateOp`: the create ops a control
/// instruction can apply to.
fn control_target(op: &CreateOp) -> Option<XrefId> {
    match op {
        CreateOp::Element { xref, .. }
        | CreateOp::ElementStart { xref, .. }
        | CreateOp::Container { xref, .. }
        | CreateOp::ContainerStart { xref, .. } => Some(*xref),
        _ => None,
    }
}

/// Upstream `findCreateInstruction`.
fn find_create_instruction(view: &ViewCompilationUnit, target: XrefId) -> Option<OpId> {
    view.create
        .iter_with_ids()
        .find(|(_, op)| control_target(op) == Some(target))
        .map(|(id, _)| id)
}

/// Upstream `addControlInstruction`.
fn add_control_instruction(
    view: &mut ViewCompilationUnit,
    target: XrefId,
    property_op: OpId,
    source_span: crate::output::SourceSpan,
) {
    let Some(target_create_op) = find_create_instruction(view, target) else {
        // If we didn't find a relevant create instruction, it's possible this property
        // was applied to an element that doesn't support control instructions (like a
        // structural directive or block). We can safely ignore it.
        return;
    };

    view.create.insert_after(
        target_create_op,
        CreateOp::ControlCreate {
            target,
            source_span: source_span.clone(),
        },
    );
    view.update.insert_after(
        property_op,
        UpdateOp::Control {
            target,
            source_span,
        },
    );
}
