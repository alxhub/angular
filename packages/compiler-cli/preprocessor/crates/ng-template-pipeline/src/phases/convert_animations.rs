//! Phase: Convert Animations (upstream `convert_animations.ts`).
//!
//! Turns each `animate.enter` / `animate.leave` binding into the animation op that is created
//! right after its element (or, in a host binding job, at the end of the create list).
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/convert_animations.ts

use std::collections::HashSet;

use crate::compilation::{CompilationJobKind, ComponentCompilationJob};
use crate::ir::{AnimationBindingKind, AnimationValue, CreateOp, OpArena, UpdateOp, XrefId};
use crate::output::OutputStmt;

pub fn phase_convert_animations(job: &mut ComponentCompilationJob) {
    let mut elements: HashSet<XrefId> = HashSet::new();
    for unit in job.units() {
        for op in unit.create.iter() {
            if !op.is_element_or_container_op() {
                continue;
            }
            if let Some(xref) = op.xref() {
                elements.insert(xref);
            }
        }
    }

    let is_host = job.kind == CompilationJobKind::Host;
    for unit in job.units_mut() {
        for id in unit.update.ids() {
            let Some(UpdateOp::AnimationBinding {
                target,
                name,
                expression,
                animation_binding_kind,
                source_span,
            }) = unit.update.get(id).cloned()
            else {
                continue;
            };
            let create_animation_op = get_animation_op(
                target,
                name,
                expression,
                animation_binding_kind,
                source_span,
            );
            if is_host {
                unit.create.push_back(create_animation_op);
            } else {
                if !elements.contains(&target) {
                    panic!("All attributes should have an element-like target.");
                }
                let element = unit
                    .create
                    .iter_with_ids()
                    .find(|(_, op)| op.is_element_or_container_op() && op.xref() == Some(target))
                    .map(|(element, _)| element)
                    .expect("All attributes should have an element-like target.");
                unit.create.insert_after(element, create_animation_op);
            }
            unit.update.remove(id);
        }
    }
}

/// Upstream `getAnimationOp`.
fn get_animation_op(
    target: XrefId,
    name: String,
    expression: crate::output::OutputExpr,
    animation_binding_kind: AnimationBindingKind,
    source_span: crate::output::SourceSpan,
) -> CreateOp {
    let value = match animation_binding_kind {
        // This is a simple string case.
        AnimationBindingKind::String => AnimationValue::String(expression),
        AnimationBindingKind::Value => {
            let mut handler_ops = OpArena::new();
            handler_ops.push_back(UpdateOp::Statement(OutputStmt::return_expr(expression)));
            AnimationValue::Handler {
                fn_name: None,
                handler_ops,
            }
        }
    };
    if name == "animate.enter" {
        CreateOp::AnimateEnter {
            target,
            name,
            value,
            source_span,
        }
    } else {
        CreateOp::AnimateLeave {
            target,
            name,
            value,
            source_span,
        }
    }
}
