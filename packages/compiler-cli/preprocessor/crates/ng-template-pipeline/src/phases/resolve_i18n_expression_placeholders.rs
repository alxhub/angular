//! Phase: Resolve i18n expression placeholders.
//!
//! Records the expression index of each i18n expression into the params map of its i18n context
//! (or the postprocessing params, for expressions resolved during post-processing), and into the
//! ICU placeholder it contributes to. Mirrors Angular's
//! `resolve_i18n_expression_placeholders.ts`.

#![forbid(unsafe_code)]

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{
    CreateOp, I18nExpressionFor, I18nParamResolutionTime, I18nParamValue, I18nParamValueFlags,
    I18nParamValueKind, UpdateOp, XrefId,
};

pub fn phase_resolve_i18n_expression_placeholders(job: &mut ComponentCompilationJob) {
    // The sub-template index of each i18n block.
    let mut sub_template_indices: HashMap<XrefId, Option<usize>> = HashMap::new();
    for unit in job.units() {
        for op in unit.create.iter() {
            if let CreateOp::I18nStart {
                xref,
                sub_template_index,
                ..
            } = op
            {
                sub_template_indices.insert(*xref, *sub_template_index);
            }
        }
    }

    // The next available expression index for each reference. Normal i18n expressions and
    // attribute expressions use different references, since child i18n blocks in templates don't
    // get their own context but may target a different slot.
    let mut expression_indices: HashMap<XrefId, usize> = HashMap::new();

    // (context, placeholder, resolution time, value)
    let mut param_updates: Vec<(XrefId, String, I18nParamResolutionTime, I18nParamValue)> =
        Vec::new();
    // (icu placeholder op xref, value)
    let mut icu_updates: Vec<(XrefId, I18nParamValue)> = Vec::new();

    for unit in job.units() {
        for op in unit.update.iter() {
            let UpdateOp::I18nExpression {
                context,
                i18n_owner,
                usage,
                icu_placeholder,
                i18n_placeholder,
                resolution_time,
                ..
            } = op
            else {
                continue;
            };
            let reference = if *usage == I18nExpressionFor::Text {
                *i18n_owner
            } else {
                *context
            };
            let index = expression_indices.get(&reference).copied().unwrap_or(0);
            let sub_template_index = sub_template_indices.get(i18n_owner).copied().flatten();
            let value = I18nParamValue {
                value: I18nParamValueKind::Index(index),
                sub_template_index,
                flags: I18nParamValueFlags::EXPRESSION_INDEX,
            };
            if let Some(name) = i18n_placeholder {
                param_updates.push((*context, name.clone(), *resolution_time, value.clone()));
            }
            if let Some(icu) = icu_placeholder {
                icu_updates.push((*icu, value));
            }
            expression_indices.insert(reference, index + 1);
        }
    }

    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| match op {
            CreateOp::I18nContext {
                xref,
                params,
                postprocessing_params,
                ..
            } => {
                for (ctx, name, time, value) in &param_updates {
                    if ctx != xref {
                        continue;
                    }
                    let map = match time {
                        I18nParamResolutionTime::Creation => &mut *params,
                        I18nParamResolutionTime::Postprocessing => &mut *postprocessing_params,
                    };
                    map.entry_or_insert_with(name, Vec::new).push(value.clone());
                }
            }
            CreateOp::IcuPlaceholder {
                xref,
                expression_placeholders,
                ..
            } => {
                for (icu, value) in &icu_updates {
                    if icu == xref {
                        expression_placeholders.push(value.clone());
                    }
                }
            }
            _ => {}
        });
    }
}
