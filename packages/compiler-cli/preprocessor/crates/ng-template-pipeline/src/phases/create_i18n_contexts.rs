//! Phase: Create i18n contexts.
//!
//! Creates an `I18nContext` op for each root i18n block, each ICU referenced as a sub-message,
//! and each translated attribute. Child i18n blocks (from templates nested inside an i18n block)
//! share the context of their root block. Mirrors Angular's `create_i18n_contexts.ts`.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::Arc;

use crate::compilation::ComponentCompilationJob;
use ng_template_parser::i18n::Message;

use crate::ir::{CreateOp, I18nContextKind, OrderedMap, UpdateOp, XrefId};

pub fn phase_create_i18n_contexts(job: &mut ComponentCompilationJob) {
    create_attribute_contexts(job);

    let unit_xrefs: Vec<XrefId> = job.units().map(|u| u.xref).collect();

    // Create i18n context ops for root i18n blocks.
    // Root block xref -> (unit xref, context xref)
    let mut block_contexts: HashMap<XrefId, (XrefId, XrefId)> = HashMap::new();
    for &unit_xref in &unit_xrefs {
        let unit = job.get_view(unit_xref).unwrap();
        let roots: Vec<_> = unit
            .create
            .iter_with_ids()
            .filter_map(|(id, op)| match op {
                CreateOp::I18nStart {
                    xref,
                    root,
                    message,
                    ..
                } if xref == root => Some((id, *xref, message.clone())),
                _ => None,
            })
            .collect();
        for (id, block_xref, message) in roots {
            let ctx_xref = job.allocate_xref_id();
            let unit = job.get_view_mut(unit_xref).unwrap();
            unit.create.push_back(CreateOp::I18nContext {
                xref: ctx_xref,
                context_kind: I18nContextKind::RootI18n,
                i18n_block: Some(block_xref),
                message,
                params: OrderedMap::new(),
                postprocessing_params: OrderedMap::new(),
            });
            if let Some(CreateOp::I18nStart { context, .. }) = unit.create.get_mut(id) {
                *context = Some(ctx_xref);
            }
            block_contexts.insert(block_xref, (unit_xref, ctx_xref));
        }
    }

    // Assign i18n contexts for child i18n blocks; they inherit the context of their root block.
    for &unit_xref in &unit_xrefs {
        let unit = job.get_view_mut(unit_xref).unwrap();
        unit.create.for_each_mut(|_id, op| {
            if let CreateOp::I18nStart {
                xref,
                root,
                context,
                ..
            } = op
            {
                if xref != root {
                    *context = block_contexts.get(root).map(|(_, ctx)| *ctx);
                }
            }
        });
    }

    // Create or assign i18n contexts for ICUs.
    for &unit_xref in &unit_xrefs {
        let unit = job.get_view(unit_xref).unwrap();
        let ids = unit.create.ids();
        // (block xref, root xref, message id, context)
        let mut current_i18n: Option<(XrefId, XrefId, String, Option<XrefId>)> = None;
        for id in ids {
            let Some(op) = job
                .get_view(unit_xref)
                .and_then(|u| u.create.get(id))
                .cloned()
            else {
                continue;
            };
            match op {
                CreateOp::I18nStart {
                    xref,
                    root,
                    message,
                    context,
                    ..
                } => current_i18n = Some((xref, root, message.id.clone(), context)),
                CreateOp::I18nEnd { .. } => current_i18n = None,
                CreateOp::IcuStart { message, .. } => {
                    let Some((block_xref, root, block_message_id, block_context)) =
                        current_i18n.clone()
                    else {
                        continue;
                    };
                    if message.id != block_message_id {
                        // This ICU is a sub-message inside its parent i18n block message; give it
                        // its own context.
                        let ctx_xref = job.allocate_xref_id();
                        let unit = job.get_view_mut(unit_xref).unwrap();
                        unit.create.push_back(CreateOp::I18nContext {
                            xref: ctx_xref,
                            context_kind: I18nContextKind::Icu,
                            i18n_block: Some(root),
                            message,
                            params: OrderedMap::new(),
                            postprocessing_params: OrderedMap::new(),
                        });
                        if let Some(CreateOp::IcuStart { context, .. }) = unit.create.get_mut(id) {
                            *context = Some(ctx_xref);
                        }
                    } else {
                        // This ICU is the only translatable content in its parent i18n block;
                        // convert the parent's context into an ICU context.
                        let unit = job.get_view_mut(unit_xref).unwrap();
                        if let Some(CreateOp::IcuStart { context, .. }) = unit.create.get_mut(id) {
                            *context = block_context;
                        }
                        let block_root = block_contexts
                            .get(&block_xref)
                            .or_else(|| block_contexts.get(&root))
                            .copied();
                        if let Some((ctx_unit, ctx_xref)) = block_root {
                            set_context_kind(job, ctx_unit, ctx_xref, I18nContextKind::Icu);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn set_context_kind(
    job: &mut ComponentCompilationJob,
    unit_xref: XrefId,
    ctx_xref: XrefId,
    kind: I18nContextKind,
) {
    let Some(unit) = job.get_view_mut(unit_xref) else {
        return;
    };
    unit.create.for_each_mut(|_id, op| {
        if let CreateOp::I18nContext {
            xref, context_kind, ..
        } = op
        {
            if *xref == ctx_xref {
                *context_kind = kind;
            }
        }
    });
}

/// Creates i18n context ops for translated attributes: each binding, property, attribute or
/// extracted attribute with an i18n message gets the context of its message, which is created the
/// first time the message is seen (upstream's first loop over `unit.ops()`).
fn create_attribute_contexts(job: &mut ComponentCompilationJob) {
    let unit_xrefs: Vec<XrefId> = job.units().map(|u| u.xref).collect();
    let mut attr_context_by_message: Vec<(Arc<Message>, XrefId)> = Vec::new();
    let mut context_for =
        |job: &mut ComponentCompilationJob, unit_xref: XrefId, message: &Arc<Message>| {
            if let Some((_, context)) = attr_context_by_message
                .iter()
                .find(|(m, _)| Arc::ptr_eq(m, message))
            {
                return *context;
            }
            let context = job.allocate_xref_id();
            job.get_view_mut(unit_xref)
                .unwrap()
                .create
                .push_back(CreateOp::I18nContext {
                    xref: context,
                    context_kind: I18nContextKind::Attr,
                    i18n_block: None,
                    message: message.clone(),
                    params: OrderedMap::new(),
                    postprocessing_params: OrderedMap::new(),
                });
            attr_context_by_message.push((message.clone(), context));
            context
        };
    for unit_xref in unit_xrefs {
        // `unit.ops()`: the create ops, then the update ops.
        let create_ids = job.get_view(unit_xref).unwrap().create.ids();
        for id in create_ids {
            let Some(CreateOp::ExtractedAttribute(op)) =
                job.get_view(unit_xref).unwrap().create.get(id)
            else {
                continue;
            };
            let Some(message) = op.i18n_message.clone() else {
                continue;
            };
            let context = context_for(job, unit_xref, &message);
            if let Some(CreateOp::ExtractedAttribute(op)) =
                job.get_view_mut(unit_xref).unwrap().create.get_mut(id)
            {
                op.i18n_context = Some(context);
            }
        }
        let update_ids = job.get_view(unit_xref).unwrap().update.ids();
        for id in update_ids {
            let message = match job.get_view(unit_xref).unwrap().update.get(id) {
                Some(UpdateOp::Binding(op)) => op.i18n_message.clone(),
                Some(
                    UpdateOp::Property { i18n_message, .. }
                    | UpdateOp::Attribute { i18n_message, .. },
                ) => i18n_message.clone(),
                _ => None,
            };
            let Some(message) = message else {
                continue;
            };
            let context = context_for(job, unit_xref, &message);
            match job.get_view_mut(unit_xref).unwrap().update.get_mut(id) {
                Some(UpdateOp::Binding(op)) => op.i18n_context = Some(context),
                Some(
                    UpdateOp::Property { i18n_context, .. }
                    | UpdateOp::Attribute { i18n_context, .. },
                ) => *i18n_context = Some(context),
                _ => {}
            }
        }
    }
}
