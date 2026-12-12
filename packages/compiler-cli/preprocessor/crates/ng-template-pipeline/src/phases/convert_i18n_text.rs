//! Phase: Convert i18n text.
//!
//! Removes text nodes within i18n blocks (their content is already captured in the i18n message),
//! converts text nodes that are ICU placeholders into `IcuPlaceholder` ops, and converts text
//! interpolations into `I18nExpression` ops. Mirrors Angular's `i18n_text_extraction.ts`.

#![forbid(unsafe_code)]

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, I18nExpressionFor, I18nParamResolutionTime, UpdateOp, XrefId};

/// The i18n block and ICU (if any) a removed text node belonged to.
#[derive(Clone, Copy)]
struct TextOwner {
    i18n_block: XrefId,
    i18n_context: Option<XrefId>,
    icu_context: Option<Option<XrefId>>,
}

pub fn phase_convert_i18n_text(job: &mut ComponentCompilationJob) {
    let unit_xrefs: Vec<XrefId> = job.units().map(|u| u.xref).collect();
    for unit_xref in unit_xrefs {
        convert_unit(job, unit_xref);
    }
}

fn convert_unit(job: &mut ComponentCompilationJob, unit_xref: XrefId) {
    let Some(unit) = job.get_view(unit_xref) else {
        return;
    };
    let ids = unit.create.ids();

    let mut current_i18n: Option<(XrefId, Option<XrefId>)> = None;
    let mut current_icu: Option<Option<XrefId>> = None;
    let mut text_owners: HashMap<XrefId, TextOwner> = HashMap::new();
    let mut icu_placeholder_by_text: HashMap<XrefId, XrefId> = HashMap::new();

    for id in ids {
        let Some(op) = job
            .get_view(unit_xref)
            .and_then(|u| u.create.get(id))
            .cloned()
        else {
            continue;
        };
        match op {
            CreateOp::I18nStart { xref, context, .. } => current_i18n = Some((xref, context)),
            CreateOp::I18nEnd { .. } => current_i18n = None,
            CreateOp::IcuStart { context, .. } => current_icu = Some(context),
            CreateOp::IcuEnd { .. } => current_icu = None,
            CreateOp::Text {
                xref,
                initial_value,
                icu_placeholder,
                ..
            } => {
                let Some((i18n_block, i18n_context)) = current_i18n else {
                    continue;
                };
                text_owners.insert(
                    xref,
                    TextOwner {
                        i18n_block,
                        i18n_context,
                        icu_context: current_icu,
                    },
                );
                match icu_placeholder {
                    Some(name) => {
                        // Represent the ICU placeholder with its own op. Its static text is
                        // initially the text value; it is overwritten below if the text is an
                        // interpolation.
                        let placeholder_xref = job.allocate_xref_id();
                        let unit = job.get_view_mut(unit_xref).unwrap();
                        unit.create.replace(
                            id,
                            CreateOp::IcuPlaceholder {
                                xref: placeholder_xref,
                                name,
                                strings: vec![initial_value],
                                expression_placeholders: Vec::new(),
                            },
                        );
                        icu_placeholder_by_text.insert(xref, placeholder_xref);
                    }
                    None => {
                        // The text value is already accounted for in the translated message.
                        let unit = job.get_view_mut(unit_xref).unwrap();
                        unit.create.remove(id);
                    }
                }
            }
            _ => {}
        }
    }

    // Represent interpolations of removed text nodes as a series of i18n expressions.
    let unit = job.get_view(unit_xref).unwrap();
    let update_ids = unit.update.ids();
    for id in update_ids {
        let Some(UpdateOp::InterpolateText {
            target,
            strings,
            expressions,
            i18n_placeholders,
            source_span,
        }) = job
            .get_view(unit_xref)
            .and_then(|u| u.update.get(id))
            .cloned()
        else {
            continue;
        };
        let Some(owner) = text_owners.get(&target).copied() else {
            continue;
        };
        let icu_placeholder = icu_placeholder_by_text.get(&target).copied();
        let (context, resolution_time) = match owner.icu_context {
            Some(icu_ctx) => (icu_ctx, I18nParamResolutionTime::Postprocessing),
            None => (owner.i18n_context, I18nParamResolutionTime::Creation),
        };
        let context = context.unwrap_or(owner.i18n_block);
        let new_ops: Vec<UpdateOp> = expressions
            .into_iter()
            .enumerate()
            .map(|(i, expression)| {
                let expr_span = expression
                    .source_span()
                    .map(|s| crate::output::SourceSpan::new(s.clone()))
                    .unwrap_or_else(|| source_span.clone());
                UpdateOp::I18nExpression {
                    context,
                    target: owner.i18n_block,
                    i18n_owner: owner.i18n_block,
                    expression,
                    icu_placeholder,
                    i18n_placeholder: i18n_placeholders.get(i).cloned(),
                    resolution_time,
                    usage: I18nExpressionFor::Text,
                    name: String::new(),
                    source_span: expr_span,
                }
            })
            .collect();

        let unit = job.get_view_mut(unit_xref).unwrap();
        replace_with_many(&mut unit.update, id, new_ops);

        // If this interpolation is part of an ICU placeholder, record its strings.
        if let Some(placeholder_xref) = icu_placeholder {
            unit.create.for_each_mut(|_id, op| {
                if let CreateOp::IcuPlaceholder {
                    xref,
                    strings: ph_strings,
                    ..
                } = op
                {
                    if *xref == placeholder_xref {
                        *ph_strings = strings.clone();
                    }
                }
            });
        }
    }
}

/// Replaces the op `id` with `ops` (`OpList.replaceWithMany`); removes it if `ops` is empty.
pub(crate) fn replace_with_many(
    list: &mut crate::ir::OpArena<UpdateOp>,
    id: crate::ir::OpId,
    ops: Vec<UpdateOp>,
) {
    let mut iter = ops.into_iter();
    let Some(first) = iter.next() else {
        list.remove(id);
        return;
    };
    list.replace(id, first);
    let mut prev = id;
    for op in iter {
        prev = list.insert_after(prev, op);
    }
}
