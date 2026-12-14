//! Phase: Resolve i18n element placeholders.
//!
//! Records the slot values of elements, templates and projections that are placeholders in i18n
//! messages into the params map of the corresponding i18n context. Mirrors Angular's
//! `resolve_i18n_element_placeholders.ts`.

#![forbid(unsafe_code)]

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{
    CreateOp, I18nParamValue, I18nParamValueFlags, I18nParamValueKind, I18nPlaceholderRef,
    TemplateKind, XrefId,
};

/// The current i18n block while stepping through a view's creation ops.
#[derive(Clone, Copy)]
struct CurrentBlock {
    sub_template_index: Option<usize>,
    context: XrefId,
}

/// Collected param values: (context xref, placeholder name, value), in insertion order.
type ParamAdditions = Vec<(XrefId, String, I18nParamValue)>;

pub fn phase_resolve_i18n_element_placeholders(job: &mut ComponentCompilationJob) {
    let mut additions = ParamAdditions::new();
    let root = job.root.xref;
    resolve_placeholders_for_view(job, root, &mut additions, None);

    let mut by_context: HashMap<XrefId, Vec<(String, I18nParamValue)>> = HashMap::new();
    for (ctx, name, value) in additions {
        by_context.entry(ctx).or_default().push((name, value));
    }
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| {
            let CreateOp::I18nContext { xref, params, .. } = op else {
                return;
            };
            let Some(values) = by_context.remove(xref) else {
                return;
            };
            for (name, value) in values {
                params.entry_or_insert_with(&name, Vec::new).push(value);
            }
        });
    }
}

/// Recursively resolves element and template tag placeholders in the given view.
/// `pending_structural_directive` is the slot of a structural directive template whose element
/// has not been recorded yet.
fn resolve_placeholders_for_view(
    job: &ComponentCompilationJob,
    view_xref: XrefId,
    additions: &mut ParamAdditions,
    mut pending_structural_directive: Option<usize>,
) {
    let Some(unit) = job.get_view(view_xref) else {
        return;
    };
    let slot_of = |xref: XrefId| unit.slots.get(&xref).copied().unwrap_or(0);

    let mut current: Option<CurrentBlock> = None;
    let mut pending_structural_directive_closes: HashMap<XrefId, usize> = HashMap::new();

    for op in unit.create.iter() {
        match op {
            CreateOp::I18nStart {
                context,
                sub_template_index,
                ..
            } => {
                current = context.map(|context| CurrentBlock {
                    sub_template_index: *sub_template_index,
                    context,
                });
            }
            CreateOp::I18nEnd { .. } => current = None,
            CreateOp::ElementStart { xref, .. } | CreateOp::Element { xref, .. } => {
                let Some(placeholder) = job.i18n_placeholders.get(xref) else {
                    continue;
                };
                let Some(block) = current else {
                    continue;
                };
                record_element_start(
                    additions,
                    slot_of(*xref),
                    placeholder,
                    block,
                    pending_structural_directive,
                );
                // If there is a separate close tag placeholder for this element, save the pending
                // structural directive so it can be passed to the closing tag as well.
                if let Some(sd) = pending_structural_directive {
                    if !placeholder.close_name.is_empty() {
                        pending_structural_directive_closes.insert(*xref, sd);
                    }
                }
                pending_structural_directive = None;
                if matches!(op, CreateOp::Element { .. }) {
                    // A collapsed element: record its close tag immediately.
                    let sd = pending_structural_directive_closes.remove(xref);
                    record_element_close(additions, slot_of(*xref), placeholder, block, sd);
                }
            }
            CreateOp::ElementEnd { xref, .. } => {
                let Some(placeholder) = job.i18n_placeholders.get(xref) else {
                    continue;
                };
                let Some(block) = current else {
                    continue;
                };
                let sd = pending_structural_directive_closes.remove(xref);
                record_element_close(additions, slot_of(*xref), placeholder, block, sd);
            }
            CreateOp::Projection {
                xref,
                fallback_view_xref,
                ..
            } => {
                if let (Some(placeholder), Some(block)) = (job.i18n_placeholders.get(xref), current)
                {
                    record_element_start(
                        additions,
                        slot_of(*xref),
                        placeholder,
                        block,
                        pending_structural_directive,
                    );
                    record_element_close(
                        additions,
                        slot_of(*xref),
                        placeholder,
                        block,
                        pending_structural_directive,
                    );
                    pending_structural_directive = None;
                }
                if let Some(fallback) = fallback_view_xref {
                    resolve_placeholders_for_view(job, *fallback, additions, None);
                }
            }
            CreateOp::ConditionalCreate {
                view_xref: child, ..
            }
            | CreateOp::ConditionalBranchCreate {
                view_xref: child, ..
            }
            | CreateOp::DomTemplate { xref: child, .. } => {
                let slot = slot_of(op.xref().unwrap_or(*child));
                let placeholder = job.i18n_placeholders.get(child);
                let (Some(placeholder), Some(block)) = (placeholder, current) else {
                    // No i18n placeholder: just recurse into the view in case it contains i18n
                    // blocks.
                    resolve_placeholders_for_view(job, *child, additions, None);
                    continue;
                };
                if matches!(
                    op,
                    CreateOp::DomTemplate {
                        template_kind: TemplateKind::Structural,
                        ..
                    }
                ) {
                    // A structural directive template: record nothing yet. Pass the template as a
                    // pending structural directive, recorded together with the element, content
                    // or template it belongs to.
                    resolve_placeholders_for_view(job, *child, additions, Some(slot));
                } else {
                    record_template_start(
                        job,
                        *child,
                        additions,
                        slot,
                        placeholder,
                        block,
                        pending_structural_directive,
                    );
                    resolve_placeholders_for_view(job, *child, additions, None);
                    record_template_close(
                        job,
                        *child,
                        additions,
                        slot,
                        placeholder,
                        block,
                        pending_structural_directive,
                    );
                    pending_structural_directive = None;
                }
            }
            CreateOp::RepeaterCreate {
                xref,
                item_view_xref,
                empty_view_xref,
                ..
            } => {
                // RepeaterCreate has 3 slots: the op itself, the @for template and the
                // (optional) @empty template.
                let base = slot_of(*xref);
                resolve_repeater_view(
                    job,
                    *item_view_xref,
                    base + 1,
                    current,
                    additions,
                    &mut pending_structural_directive,
                );
                if let Some(empty) = empty_view_xref {
                    resolve_repeater_view(
                        job,
                        *empty,
                        base + 2,
                        current,
                        additions,
                        &mut pending_structural_directive,
                    );
                }
            }
            _ => {}
        }
    }
}

fn resolve_repeater_view(
    job: &ComponentCompilationJob,
    view: XrefId,
    slot: usize,
    current: Option<CurrentBlock>,
    additions: &mut ParamAdditions,
    pending_structural_directive: &mut Option<usize>,
) {
    let (Some(placeholder), Some(block)) = (job.i18n_placeholders.get(&view), current) else {
        resolve_placeholders_for_view(job, view, additions, None);
        return;
    };
    record_template_start(
        job,
        view,
        additions,
        slot,
        placeholder,
        block,
        *pending_structural_directive,
    );
    resolve_placeholders_for_view(job, view, additions, None);
    record_template_close(
        job,
        view,
        additions,
        slot,
        placeholder,
        block,
        *pending_structural_directive,
    );
    *pending_structural_directive = None;
}

fn add_param(
    additions: &mut ParamAdditions,
    block: CurrentBlock,
    placeholder: &str,
    value: I18nParamValueKind,
    sub_template_index: Option<usize>,
    flags: I18nParamValueFlags,
) {
    additions.push((
        block.context,
        placeholder.to_string(),
        I18nParamValue {
            value,
            sub_template_index,
            flags,
        },
    ));
}

/// Records an i18n param value for the start of an element.
fn record_element_start(
    additions: &mut ParamAdditions,
    slot: usize,
    placeholder: &I18nPlaceholderRef,
    block: CurrentBlock,
    structural_directive: Option<usize>,
) {
    let mut flags = I18nParamValueFlags::ELEMENT_TAG | I18nParamValueFlags::OPEN_TAG;
    let mut value = I18nParamValueKind::Index(slot);
    // If the element is associated with a structural directive, start it as well.
    if let Some(template) = structural_directive {
        flags |= I18nParamValueFlags::TEMPLATE_TAG;
        value = I18nParamValueKind::ElementAndTemplate {
            element: slot,
            template,
        };
    }
    // For self-closing tags, there is no close tag placeholder. Instead, the start tag
    // placeholder accounts for the start and close of the element.
    if placeholder.close_name.is_empty() {
        flags |= I18nParamValueFlags::CLOSE_TAG;
    }
    add_param(
        additions,
        block,
        &placeholder.start_name,
        value,
        block.sub_template_index,
        flags,
    );
}

/// Records an i18n param value for the closing of an element.
fn record_element_close(
    additions: &mut ParamAdditions,
    slot: usize,
    placeholder: &I18nPlaceholderRef,
    block: CurrentBlock,
    structural_directive: Option<usize>,
) {
    // Self-closing tags don't have a closing tag placeholder; the element closing is recorded via
    // an additional flag on the element start value.
    if placeholder.close_name.is_empty() {
        return;
    }
    let mut flags = I18nParamValueFlags::ELEMENT_TAG | I18nParamValueFlags::CLOSE_TAG;
    let mut value = I18nParamValueKind::Index(slot);
    if let Some(template) = structural_directive {
        flags |= I18nParamValueFlags::TEMPLATE_TAG;
        value = I18nParamValueKind::ElementAndTemplate {
            element: slot,
            template,
        };
    }
    add_param(
        additions,
        block,
        &placeholder.close_name,
        value,
        block.sub_template_index,
        flags,
    );
}

/// Records an i18n param value for the start of a template.
fn record_template_start(
    job: &ComponentCompilationJob,
    view: XrefId,
    additions: &mut ParamAdditions,
    slot: usize,
    placeholder: &I18nPlaceholderRef,
    block: CurrentBlock,
    structural_directive: Option<usize>,
) {
    let mut flags = I18nParamValueFlags::TEMPLATE_TAG | I18nParamValueFlags::OPEN_TAG;
    if placeholder.close_name.is_empty() {
        flags |= I18nParamValueFlags::CLOSE_TAG;
    }
    // If the template is associated with a structural directive, record the structural
    // directive's start first, using the current i18n block's sub-template index.
    if let Some(sd_slot) = structural_directive {
        add_param(
            additions,
            block,
            &placeholder.start_name,
            I18nParamValueKind::Index(sd_slot),
            block.sub_template_index,
            flags,
        );
    }
    add_param(
        additions,
        block,
        &placeholder.start_name,
        I18nParamValueKind::Index(slot),
        sub_template_index_for_template_tag(job, block, view),
        flags,
    );
}

/// Records an i18n param value for the closing of a template.
fn record_template_close(
    job: &ComponentCompilationJob,
    view: XrefId,
    additions: &mut ParamAdditions,
    slot: usize,
    placeholder: &I18nPlaceholderRef,
    block: CurrentBlock,
    structural_directive: Option<usize>,
) {
    if placeholder.close_name.is_empty() {
        return;
    }
    let flags = I18nParamValueFlags::TEMPLATE_TAG | I18nParamValueFlags::CLOSE_TAG;
    add_param(
        additions,
        block,
        &placeholder.close_name,
        I18nParamValueKind::Index(slot),
        sub_template_index_for_template_tag(job, block, view),
        flags,
    );
    if let Some(sd_slot) = structural_directive {
        add_param(
            additions,
            block,
            &placeholder.close_name,
            I18nParamValueKind::Index(sd_slot),
            block.sub_template_index,
            flags,
        );
    }
}

/// The sub-template index for a template tag: the index of the child i18n block inside the
/// template's view, falling back to the current block's index.
fn sub_template_index_for_template_tag(
    job: &ComponentCompilationJob,
    block: CurrentBlock,
    view: XrefId,
) -> Option<usize> {
    let Some(unit) = job.get_view(view) else {
        return block.sub_template_index;
    };
    for op in unit.create.iter() {
        if let CreateOp::I18nStart {
            sub_template_index, ..
        } = op
        {
            return *sub_template_index;
        }
    }
    block.sub_template_index
}
