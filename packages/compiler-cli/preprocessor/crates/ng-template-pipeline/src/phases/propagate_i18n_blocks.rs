//! Phase: Propagate i18n blocks to embedded views.
//!
//! Propagates i18n blocks down through child templates that act as placeholders in the root i18n
//! message. Performs an in-order traversal of all the views, adds `I18nStart`/`I18nEnd` op pairs
//! into descending views, and assigns an increasing sub-template index to each descending view.
//! Mirrors Angular's `propagate_i18n_blocks.ts`.

#![forbid(unsafe_code)]

use std::sync::Arc;

use ng_template_parser::i18n::Message;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, XrefId};

/// The i18n block currently being traversed: its xref, root xref and message.
#[derive(Clone)]
struct CurrentBlock {
    root: XrefId,
    message: Arc<Message>,
    sub_template_index: Option<usize>,
}

pub fn phase_propagate_i18n_blocks(job: &mut ComponentCompilationJob) {
    let root_xref = job.root.xref;
    propagate_to_templates(job, root_xref, 0);
}

/// Propagates i18n ops in the given view through to any child views recursively.
fn propagate_to_templates(
    job: &mut ComponentCompilationJob,
    view_xref: XrefId,
    mut sub_template_index: usize,
) -> usize {
    let Some(unit) = job.get_view(view_xref) else {
        return sub_template_index;
    };
    let ids = unit.create.ids();
    let mut i18n_block: Option<CurrentBlock> = None;
    for id in ids {
        let Some(op) = job
            .get_view(view_xref)
            .and_then(|u| u.create.get(id))
            .cloned()
        else {
            continue;
        };
        match op {
            CreateOp::I18nStart { root, message, .. } => {
                let index = if sub_template_index == 0 {
                    None
                } else {
                    Some(sub_template_index)
                };
                if let Some(CreateOp::I18nStart {
                    sub_template_index: s,
                    ..
                }) = job
                    .get_view_mut(view_xref)
                    .and_then(|u| u.create.get_mut(id))
                {
                    *s = index;
                }
                i18n_block = Some(CurrentBlock {
                    root,
                    message,
                    sub_template_index: index,
                });
            }
            CreateOp::I18nEnd { .. } => {
                // When exiting a root-level i18n block, reset the sub-template index counter.
                if i18n_block
                    .as_ref()
                    .is_some_and(|b| b.sub_template_index.is_none())
                {
                    sub_template_index = 0;
                }
                i18n_block = None;
            }
            CreateOp::ConditionalCreate {
                view_xref: child, ..
            }
            | CreateOp::ConditionalBranchCreate {
                view_xref: child, ..
            }
            | CreateOp::DomTemplate { xref: child, .. } => {
                sub_template_index =
                    propagate_for_view(job, child, i18n_block.as_ref(), sub_template_index);
            }
            CreateOp::RepeaterCreate {
                item_view_xref,
                empty_view_xref,
                ..
            } => {
                sub_template_index = propagate_for_view(
                    job,
                    item_view_xref,
                    i18n_block.as_ref(),
                    sub_template_index,
                );
                if let Some(empty) = empty_view_xref {
                    sub_template_index =
                        propagate_for_view(job, empty, i18n_block.as_ref(), sub_template_index);
                }
            }
            CreateOp::Projection {
                fallback_view_xref: Some(fallback),
                ..
            } => {
                sub_template_index =
                    propagate_for_view(job, fallback, i18n_block.as_ref(), sub_template_index);
            }
            _ => {}
        }
    }
    sub_template_index
}

/// Propagates i18n blocks for a view: if the view has an i18n placeholder (i.e. it is a template
/// inside an i18n block), increments the sub-template counter and wraps the view in a child i18n
/// block.
fn propagate_for_view(
    job: &mut ComponentCompilationJob,
    view_xref: XrefId,
    i18n_block: Option<&CurrentBlock>,
    mut sub_template_index: usize,
) -> usize {
    if job.i18n_placeholders.contains_key(&view_xref) {
        if let Some(block) = i18n_block {
            sub_template_index += 1;
            wrap_template_with_i18n(job, view_xref, block);
        }
    }
    propagate_to_templates(job, view_xref, sub_template_index)
}

/// Wraps a template view with i18n start and end ops, unless already propagated.
fn wrap_template_with_i18n(
    job: &mut ComponentCompilationJob,
    view_xref: XrefId,
    parent: &CurrentBlock,
) {
    let already_wrapped = job
        .get_view(view_xref)
        .and_then(|u| u.create.head().and_then(|h| u.create.get(h)))
        .is_some_and(|op| matches!(op, CreateOp::I18nStart { .. }));
    if already_wrapped {
        return;
    }
    let xref = job.allocate_xref_id();
    let Some(unit) = job.get_view_mut(view_xref) else {
        return;
    };
    unit.create.push_front(CreateOp::i18n_start(
        xref,
        parent.message.clone(),
        Some(parent.root),
    ));
    unit.create.push_back(CreateOp::I18nEnd {
        xref,
        source_span: crate::output::ast::SourceSpan::default(),
    });
}
