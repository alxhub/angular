//! Phase: Naming
//!
//! Names template functions and variables across views.
//! Names template functions, listener handlers, and variables across views using
//! Angular's depth-first traversal order.

use std::collections::HashMap;

use crate::compilation::{ComponentCompilationJob, ViewKind};
use crate::ir::{
    AnimationValue, BindingKind, CreateOp, IrOp, SemanticVariable, SemanticVariableId,
    SemanticVariableKind, UpdateOp, VisitorContextFlag, XrefId,
};
use crate::output::OutputExpr;

use super::parse_extracted_styles::hyphenate;
use super::resolve_contexts::CONTEXT_NAME;

pub fn phase_naming(job: &mut ComponentCompilationJob) {
    let job_kind = job.kind;
    let component_name = job.component_name.clone();
    let fn_suffix = job.fn_suffix.clone();

    // 1. Template function names (upstream `addNamesToView` uses `pool.uniqueName(name, false)`
    // so multiple classes with the same name in one file get distinct `Foo_HostBindings` /
    // `Foo_HostBindings1` or `Foo_Template` / `Foo_Template1` names). Track each view's
    // un-suffixed `base_name` (starting from `job.component_name`) so a numeric collision suffix
    // on a parent view's `fn_name` never leaks into its child views' names.
    let root_fn_name = if let Some(existing) = &job.root.fn_name {
        existing.clone()
    } else {
        let name = job.pool.unique_name_with_suffix(
            &sanitize_identifier(&format!("{}_{}", component_name, fn_suffix)),
            false,
        );
        job.root.fn_name = Some(name.clone());
        name
    };

    let mut resolved_base_names: HashMap<XrefId, String> = HashMap::new();
    resolved_base_names.insert(job.root.xref, component_name.clone());

    let mut remaining: Vec<XrefId> = job.views.keys().copied().collect();

    while !remaining.is_empty() {
        let mut progress = false;
        let mut still_remaining = Vec::new();

        for vx in remaining {
            let (parent_xref, view_kind, tag_name, slot) = {
                let view = job.views.get(&vx).unwrap();
                let parent = view.parent.unwrap_or(job.root.xref);
                let slot = view.parent_slot.unwrap_or(vx.0 as usize);
                (parent, view.view_kind, view.tag_name.clone(), slot)
            };

            if let Some(parent_base) = resolved_base_names.get(&parent_xref) {
                let base_name =
                    child_view_base_name(parent_base, view_kind, tag_name.as_deref(), slot);

                let name = if let Some(existing) = &job.views.get(&vx).unwrap().fn_name {
                    existing.clone()
                } else {
                    job.pool.unique_name_with_suffix(
                        &sanitize_identifier(&format!("{}_{}", base_name, fn_suffix)),
                        false,
                    )
                };
                job.views.get_mut(&vx).unwrap().fn_name = Some(name);
                resolved_base_names.insert(vx, base_name);
                progress = true;
            } else {
                still_remaining.push(vx);
            }
        }

        if !progress {
            for vx in still_remaining {
                let (view_kind, tag_name, slot, existing) = {
                    let view = job.views.get(&vx).unwrap();
                    let slot = view.parent_slot.unwrap_or(vx.0 as usize);
                    (
                        view.view_kind,
                        view.tag_name.clone(),
                        slot,
                        view.fn_name.clone(),
                    )
                };
                let base_name =
                    child_view_base_name(&component_name, view_kind, tag_name.as_deref(), slot);
                let name = existing.unwrap_or_else(|| {
                    job.pool.unique_name_with_suffix(
                        &sanitize_identifier(&format!("{}_{}", base_name, fn_suffix)),
                        false,
                    )
                });
                job.views.get_mut(&vx).unwrap().fn_name = Some(name);
                resolved_base_names.insert(vx, base_name);
            }
            break;
        }

        remaining = still_remaining;
    }

    name_update_ops(job);

    // 2. Listener handler names. Host listeners are named after the class:
    // `${baseName}_${animation}${name}_HostBindingHandler` (upstream `addNamesToView`).
    if job.kind == crate::compilation::CompilationJobKind::Host {
        name_host_listeners(job);
    }
    for unit in job.units_mut().filter(|_| job_is_template(job_kind)) {
        let mut tag_names = HashMap::new();
        for op in unit.create.iter() {
            match op {
                CreateOp::ElementStart { xref, tag, .. } => {
                    tag_names.insert(*xref, tag.clone());
                }
                CreateOp::DomTemplate {
                    xref,
                    tag: Some(tag),
                    ..
                } => {
                    tag_names.insert(*xref, tag.clone());
                }
                _ => {}
            }
        }

        unit.create.for_each_mut(|_id, op| match op {
            CreateOp::Listener {
                target,
                name,
                handler_name,
                is_legacy_animation_listener,
                legacy_animation_phase,
                ..
            } => {
                let tag = tag_names
                    .get(target)
                    .map(|s| s.as_str())
                    .unwrap_or("element");
                let tag_sanitized = tag.replace('-', "_");
                let unit_fn = unit.fn_name.as_deref().unwrap_or(&root_fn_name);
                let slot = unit.slots.get(target).copied().unwrap_or(0);
                let mut animation = "";
                if *is_legacy_animation_listener {
                    *name = legacy_animation_listener_name(name, legacy_animation_phase);
                    animation = "animation";
                }
                *handler_name = sanitize_identifier(&format!(
                    "{}_{}_{}{}_{}_listener",
                    unit_fn, tag_sanitized, animation, name, slot
                ));
            }
            CreateOp::TwoWayListener {
                target,
                name,
                handler_name,
                ..
            } => {
                let tag = tag_names
                    .get(target)
                    .map(|s| s.as_str())
                    .unwrap_or("element");
                let tag_sanitized = tag.replace('-', "_");
                let unit_fn = unit.fn_name.as_deref().unwrap_or(&root_fn_name);
                let slot = unit.slots.get(target).copied().unwrap_or(0);
                *handler_name = sanitize_identifier(&format!(
                    "{}_{}_{}_{}_listener",
                    unit_fn, tag_sanitized, name, slot
                ));
            }
            CreateOp::AnimateEnterListener {
                target,
                name,
                handler_name,
                ..
            }
            | CreateOp::AnimateLeaveListener {
                target,
                name,
                handler_name,
                ..
            } => {
                let tag = tag_names
                    .get(target)
                    .map(|s| s.as_str())
                    .unwrap_or("element");
                let tag_sanitized = tag.replace('-', "_");
                let unit_fn = unit.fn_name.as_deref().unwrap_or(&root_fn_name);
                let slot = unit.slots.get(target).copied().unwrap_or(0);
                let animation_kind = name.replacen('.', "", 1);
                *handler_name = sanitize_identifier(&format!(
                    "{}_{}_{}_{}_listener",
                    unit_fn, tag_sanitized, animation_kind, slot
                ));
            }
            CreateOp::AnimateEnter {
                name,
                value: AnimationValue::Handler { fn_name, .. },
                ..
            }
            | CreateOp::AnimateLeave {
                name,
                value: AnimationValue::Handler { fn_name, .. },
                ..
            } => {
                let unit_fn = unit.fn_name.as_deref().unwrap_or(&root_fn_name);
                let animation_kind = name.replacen('.', "", 1);
                *fn_name = Some(sanitize_identifier(&format!(
                    "{}_{}_cb",
                    unit_fn, animation_kind
                )));
            }
            _ => {}
        });
    }

    // 3. Variable naming (upstream `addNamesToView` / `getVariableName`): variables are named in
    // the order upstream's depth-first traversal of views reaches their declarations.
    let mut state = NamingState { index: 0 };
    add_names_to_view(job, job.root.xref, &mut state);
}

/// Builds the un-suffixed base name for a child view from its parent's un-suffixed base name.
fn child_view_base_name(
    parent_base: &str,
    view_kind: ViewKind,
    tag_name: Option<&str>,
    slot: usize,
) -> String {
    if let Some(tag) = tag_name {
        format!("{}_{}_{}", parent_base, tag.replace(['-', ':'], "_"), slot)
    } else if view_kind == ViewKind::Template {
        format!("{}_{}", parent_base, slot)
    } else {
        let kind_str = match view_kind {
            ViewKind::Root => "",
            ViewKind::Conditional => "Conditional",
            ViewKind::Case => "Case",
            ViewKind::For => "For",
            ViewKind::ForEmpty => "ForEmpty",
            ViewKind::Defer => "Defer",
            ViewKind::DeferLoading => "DeferLoading",
            ViewKind::DeferPlaceholder => "DeferPlaceholder",
            ViewKind::DeferError => "DeferError",
            ViewKind::BoundaryPrimary => "Primary",
            ViewKind::BoundaryError => "Error",
            ViewKind::ProjectionFallback => "ProjectionFallback",
            ViewKind::Template => unreachable!(),
        };
        format!("{}_{}_{}", parent_base, kind_str, slot)
    }
}

/// The naming state shared by all views of a job (upstream `{index: number}`).
struct NamingState {
    index: usize,
}

/// What the variable naming traversal does at each step of upstream `unit.ops()`.
enum NamingStep {
    /// Name the variable declared by a variable op.
    Variable(XrefId, SemanticVariableId),
    /// Name the variables of a child view.
    ChildView(XrefId),
}

/// Assigns names to the variables of a view and its descendants (the variable part of upstream
/// `addNamesToView`), then resolves the names of the view's variable reads.
fn add_names_to_view(job: &mut ComponentCompilationJob, view: XrefId, state: &mut NamingState) {
    let steps = naming_steps(job.get_view(view).unwrap());
    let mut var_names: HashMap<XrefId, String> = HashMap::new();
    for step in steps {
        match step {
            NamingStep::Variable(xref, variable) => {
                let name = get_variable_name(job.variables.get_mut(variable), state);
                var_names.insert(xref, name);
            }
            NamingStep::ChildView(child) => add_names_to_view(job, child, state),
        }
    }

    // Having named all variables declared in this view, now we can push those names into the
    // `ir.ReadVariableExpr` expressions which represent reads of those variables.
    let unit = job.get_view_mut(view).unwrap();
    unit.transform_ops(
        &mut |expr, _flags| match expr {
            OutputExpr::ReadVariable { xref, name: None } => match var_names.get(&xref) {
                Some(name) => OutputExpr::ReadVariable {
                    xref,
                    name: Some(name.clone()),
                },
                None => panic!("Variable {} not yet named", xref),
            },
            other => other,
        },
        VisitorContextFlag::NONE,
    );
}

/// The naming steps of a view, in the order of upstream `unit.ops()`: the ops of its functions,
/// then each create op (and its nested ops), then the update ops.
fn naming_steps(unit: &crate::compilation::ViewCompilationUnit) -> Vec<NamingStep> {
    let mut steps = Vec::new();
    for func in unit.functions() {
        for op in func.ops.iter() {
            if let Some(var) = op.as_variable() {
                steps.push(NamingStep::Variable(var.xref, var.variable));
            }
        }
    }
    for op in unit.create.iter() {
        match op {
            CreateOp::Variable(var) => {
                steps.push(NamingStep::Variable(var.xref, var.variable));
            }
            CreateOp::RepeaterCreate {
                item_view_xref,
                empty_view_xref,
                ..
            } => {
                if let Some(empty) = empty_view_xref {
                    steps.push(NamingStep::ChildView(*empty));
                }
                steps.push(NamingStep::ChildView(*item_view_xref));
            }
            CreateOp::Projection {
                fallback_view_xref: Some(fallback),
                ..
            } => steps.push(NamingStep::ChildView(*fallback)),
            CreateOp::ConditionalCreate { view_xref, .. }
            | CreateOp::ConditionalBranchCreate { view_xref, .. } => {
                steps.push(NamingStep::ChildView(*view_xref));
            }
            CreateOp::DomTemplate { xref, .. } => steps.push(NamingStep::ChildView(*xref)),
            _ => {}
        }
        if let Some(nested) = op.nested_ops() {
            for nested_op in nested.iter() {
                if let Some(var) = nested_op.as_variable() {
                    steps.push(NamingStep::Variable(var.xref, var.variable));
                }
            }
        }
    }
    for op in unit.update.iter() {
        if let Some(var) = op.as_variable() {
            steps.push(NamingStep::Variable(var.xref, var.variable));
        }
    }
    steps
}

/// Upstream `getVariableName`: names a semantic variable the first time one of its declarations is
/// reached, and returns its name.
fn get_variable_name(variable: &mut SemanticVariable, state: &mut NamingState) -> String {
    if variable.name.is_none() {
        let name = match &variable.kind {
            SemanticVariableKind::Context { .. } => {
                let name = format!("ctx_r{}", state.index);
                state.index += 1;
                name
            }
            SemanticVariableKind::Identifier { identifier, .. } => {
                // `ctx` is a reserved identifier, so a template variable called `ctx` gets an
                // `i` prefix on its suffix.
                let compat_prefix = if identifier == CONTEXT_NAME { "i" } else { "" };
                state.index += 1;
                format!("{}_{}r{}", identifier, compat_prefix, state.index)
            }
            SemanticVariableKind::BoundaryState { .. } => {
                state.index += 1;
                format!("bnd_r{}", state.index)
            }
            SemanticVariableKind::SavedView { .. } | SemanticVariableKind::Alias { .. } => {
                state.index += 1;
                format!("_r{}", state.index)
            }
        };
        variable.name = Some(name);
    }
    variable.name.clone().unwrap()
}

fn job_is_template(kind: crate::compilation::CompilationJobKind) -> bool {
    kind == crate::compilation::CompilationJobKind::Tmpl
}

/// Names the handlers of a host binding job's listeners (upstream `addNamesToView` with
/// `op.hostListener`): `${baseName}_${animation}${op.name}_HostBindingHandler`, where legacy
/// animation listeners (`@trigger.phase`) get the `animation` infix and `animate.*` listeners
/// drop the `.` of their name.
fn name_host_listeners(job: &mut ComponentCompilationJob) {
    let base_name = job.component_name.clone();
    let unit_fn = job.root.fn_name.clone().unwrap_or_default();
    job.root.create.for_each_mut(|_id, op| match op {
        CreateOp::Listener {
            name,
            handler_name,
            is_legacy_animation_listener,
            legacy_animation_phase,
            ..
        } => {
            let mut animation = "";
            if *is_legacy_animation_listener {
                *name = legacy_animation_listener_name(name, legacy_animation_phase);
                animation = "animation";
            }
            *handler_name = sanitize_identifier(&format!(
                "{}_{}{}_HostBindingHandler",
                base_name, animation, name
            ));
        }
        CreateOp::AnimateEnterListener {
            name, handler_name, ..
        }
        | CreateOp::AnimateLeaveListener {
            name, handler_name, ..
        } => {
            let animation_kind = name.replacen('.', "", 1);
            *handler_name = sanitize_identifier(&format!(
                "{}_{}_HostBindingHandler",
                base_name, animation_kind
            ));
        }
        CreateOp::AnimateEnter {
            name,
            value: AnimationValue::Handler { fn_name, .. },
            ..
        }
        | CreateOp::AnimateLeave {
            name,
            value: AnimationValue::Handler { fn_name, .. },
            ..
        } => {
            let animation_kind = name.replacen('.', "", 1);
            *fn_name = Some(sanitize_identifier(&format!(
                "{}_{}_cb",
                unit_fn, animation_kind
            )));
        }
        _ => {}
    });
}

/// The name of a legacy animation listener, `@<trigger>.<phase>` (upstream
/// `op.name = `@${op.name}.${op.legacyAnimationPhase}``).
fn legacy_animation_listener_name(name: &str, phase: &Option<String>) -> String {
    format!("@{}.{}", name, phase.as_deref().unwrap_or_default())
}

/// The update-op part of upstream `addNamesToView`: legacy animation properties get their `@`
/// prefix, and style and class names are normalized.
fn name_update_ops(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.update.for_each_mut(|_id, op| match op {
            UpdateOp::Property {
                name, binding_kind, ..
            }
            | UpdateOp::DomProperty {
                name, binding_kind, ..
            } => {
                if *binding_kind == BindingKind::LegacyAnimation {
                    *name = format!("@{name}");
                }
            }
            UpdateOp::StyleProp { prop, .. } => {
                *prop = strip_important(&normalize_style_prop_name(prop)).to_string();
            }
            UpdateOp::ClassProp { class_name, .. } => {
                *class_name = strip_important(class_name).to_string();
            }
            _ => {}
        });
    }
}

/// Upstream `normalizeStylePropName`.
fn normalize_style_prop_name(name: &str) -> String {
    if name.starts_with("--") {
        name.to_string()
    } else {
        hyphenate(name)
    }
}

/// Strips `!important` out of the given style or class name (upstream `stripImportant`).
fn strip_important(name: &str) -> &str {
    match name.find("!important") {
        Some(important_index) => &name[..important_index],
        None => name,
    }
}

/// Upstream `sanitizeIdentifier`: replaces every non-word character (`\W`) with `_`.
fn sanitize_identifier(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_non_ascii_component_template_fn_name() {
        assert_eq!(
            sanitize_identifier("ɵEmptyOutletComponent_Template"),
            "_EmptyOutletComponent_Template"
        );
    }
}
