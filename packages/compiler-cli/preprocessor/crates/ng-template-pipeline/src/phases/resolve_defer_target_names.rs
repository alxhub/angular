//! Phase: Resolve Defer Target Names (port of upstream `phases/defer_resolve_targets.ts`).
//!
//! Some `defer` conditions can reference other elements in the template, using their local
//! reference names. Those references are resolved here, against the local references of the
//! placeholder view (or, for `hydrate` triggers, the main view) and its ancestor views.

use std::collections::HashMap;

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit};
use crate::ir::{CreateOp, XrefId};

/// Whether a trigger is a `hydrate` trigger, which resolves its target in the main view.
fn is_hydrate_trigger(op: &CreateOp) -> bool {
    matches!(
        op,
        CreateOp::DeferHydrateOnViewport { .. }
            | CreateOp::DeferHydrateOnInteraction { .. }
            | CreateOp::DeferHydrateOnHover { .. }
    )
}

/// The target fields of a trigger which targets an element: `(target_name, target_xref,
/// target_slot, walk_step)`.
#[allow(clippy::type_complexity)]
fn trigger_target_mut(
    op: &mut CreateOp,
) -> Option<(
    &mut Option<String>,
    &mut Option<XrefId>,
    &mut Option<usize>,
    &mut Option<i32>,
)> {
    match op {
        CreateOp::DeferOnViewport {
            target_name,
            target_xref,
            target_slot,
            walk_step,
            ..
        }
        | CreateOp::DeferOnInteraction {
            target_name,
            target_xref,
            target_slot,
            walk_step,
        }
        | CreateOp::DeferOnHover {
            target_name,
            target_xref,
            target_slot,
            walk_step,
        }
        | CreateOp::DeferPrefetchOnViewport {
            target_name,
            target_xref,
            target_slot,
            walk_step,
            ..
        }
        | CreateOp::DeferPrefetchOnInteraction {
            target_name,
            target_xref,
            target_slot,
            walk_step,
        }
        | CreateOp::DeferPrefetchOnHover {
            target_name,
            target_xref,
            target_slot,
            walk_step,
        }
        | CreateOp::DeferHydrateOnViewport {
            target_name,
            target_xref,
            target_slot,
            walk_step,
            ..
        }
        | CreateOp::DeferHydrateOnInteraction {
            target_name,
            target_xref,
            target_slot,
            walk_step,
        }
        | CreateOp::DeferHydrateOnHover {
            target_name,
            target_xref,
            target_slot,
            walk_step,
        } => Some((target_name, target_xref, target_slot, walk_step)),
        _ => None,
    }
}

/// The local references of a view that target an element (or template) itself, by name
/// (upstream `getScopeForView`).
fn scope_targets(view: &ViewCompilationUnit) -> HashMap<String, XrefId> {
    let mut targets = HashMap::new();
    for op in view.create.iter() {
        let (CreateOp::ElementStart {
            xref, local_refs, ..
        }
        | CreateOp::Element {
            xref, local_refs, ..
        }
        | CreateOp::ContainerStart {
            xref, local_refs, ..
        }
        | CreateOp::Container {
            xref, local_refs, ..
        }
        | CreateOp::DomTemplate {
            xref, local_refs, ..
        }) = op
        else {
            continue;
        };
        for (name, target) in local_refs {
            if target.is_empty() {
                targets.insert(name.clone(), *xref);
            }
        }
    }
    targets
}

/// The resolved target of a trigger: the target op, and the number of view steps from the defer
/// owner's view to the target's view.
struct ResolvedTarget {
    xref: XrefId,
    steps: i32,
}

/// Upstream `resolveTrigger`.
fn resolve_trigger(
    job: &ComponentCompilationJob,
    defer_owner_view: XrefId,
    target_name: Option<&str>,
    placeholder_view: Option<XrefId>,
) -> Option<ResolvedTarget> {
    let Some(target_name) = target_name else {
        // A trigger with no target name targets the first element of the placeholder view.
        let placeholder = job.get_view(placeholder_view?)?;
        return placeholder
            .create
            .iter()
            .find_map(|op| match op {
                CreateOp::ElementStart { xref, .. }
                | CreateOp::Element { xref, .. }
                | CreateOp::ContainerStart { xref, .. }
                | CreateOp::Container { xref, .. }
                | CreateOp::DomTemplate { xref, .. }
                | CreateOp::RepeaterCreate { xref, .. }
                | CreateOp::ConditionalCreate { xref, .. }
                | CreateOp::ConditionalBranchCreate { xref, .. }
                | CreateOp::BoundaryCreate { xref }
                | CreateOp::Projection { xref, .. } => Some(*xref),
                _ => None,
            })
            .map(|xref| ResolvedTarget { xref, steps: -1 });
    };

    let mut view = Some(placeholder_view.unwrap_or(defer_owner_view));
    let mut step = if placeholder_view.is_some() { -1 } else { 0 };
    while let Some(view_xref) = view {
        let unit = job.get_view(view_xref)?;
        if let Some(&xref) = scope_targets(unit).get(target_name) {
            return Some(ResolvedTarget { xref, steps: step });
        }
        view = unit.parent;
        step += 1;
    }
    None
}

pub fn phase_resolve_defer_target_names(job: &mut ComponentCompilationJob) {
    let view_xrefs: Vec<XrefId> = job.units().map(|unit| unit.xref).collect();
    for unit_xref in view_xrefs {
        let mut resolutions = Vec::new();
        // The views of the defer block whose triggers are being resolved.
        let mut defer_views: Option<(XrefId, Option<XrefId>)> = None;
        for (id, op) in job.get_view(unit_xref).unwrap().create.iter_with_ids() {
            if let CreateOp::Defer {
                main_view_xref,
                placeholder_view_xref,
                ..
            } = op
            {
                defer_views = Some((*main_view_xref, *placeholder_view_xref));
                continue;
            }
            let mut op = op.clone();
            let is_hydrate = is_hydrate_trigger(&op);
            let Some((target_name, ..)) = trigger_target_mut(&mut op) else {
                continue;
            };
            let Some((main_view, placeholder_view)) = defer_views else {
                continue;
            };
            let view = if is_hydrate {
                Some(main_view)
            } else {
                placeholder_view
            };
            if let Some(resolved) = resolve_trigger(job, unit_xref, target_name.as_deref(), view) {
                resolutions.push((id, resolved));
            }
        }
        let unit = job.get_view_mut(unit_xref).unwrap();
        for (id, resolved) in resolutions {
            let op = unit.create.get_mut(id).unwrap();
            let (_, target_xref, target_slot, walk_step) = trigger_target_mut(op).unwrap();
            *target_xref = Some(resolved.xref);
            // The slot is assigned once slots are allocated.
            *target_slot = None;
            *walk_step = Some(resolved.steps);
        }
    }
}
