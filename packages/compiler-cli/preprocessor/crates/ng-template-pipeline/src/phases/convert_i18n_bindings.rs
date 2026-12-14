//! Phase: Convert i18n bindings (upstream `convert_i18n_bindings.ts`).
//!
//! Some binding instructions in the update block may actually correspond to i18n bindings. In
//! that case, they should be replaced with i18nExp instructions for the dynamic portions.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/convert_i18n_bindings.ts

#![forbid(unsafe_code)]

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, I18nExpressionFor, I18nParamResolutionTime, UpdateOp, XrefId};
use crate::output::OutputExpr;

use super::convert_i18n_text::replace_with_many;

pub fn phase_convert_i18n_bindings(job: &mut ComponentCompilationJob) {
    // Element xref -> (I18nAttributes xref, its target).
    let mut i18n_attributes_by_elem: HashMap<XrefId, (XrefId, XrefId)> = HashMap::new();
    for unit in job.units_mut() {
        for op in unit.create.iter() {
            if let CreateOp::I18nAttributes { xref, target, .. } = op {
                i18n_attributes_by_elem.insert(*target, (*xref, *target));
            }
        }

        for id in unit.update.ids() {
            let Some(
                UpdateOp::Property {
                    target,
                    name,
                    expression,
                    i18n_context,
                    i18n_message,
                    source_span,
                    ..
                }
                | UpdateOp::Attribute {
                    target,
                    name,
                    expression,
                    i18n_context,
                    i18n_message,
                    source_span,
                    ..
                },
            ) = unit.update.get(id)
            else {
                continue;
            };
            let Some(i18n_context) = *i18n_context else {
                continue;
            };

            let OutputExpr::Interpolation { expressions, .. } = expression else {
                continue;
            };

            let Some(&(i18n_attributes_xref, i18n_attributes_target)) =
                i18n_attributes_by_elem.get(target)
            else {
                panic!(
                    "AssertionError: An i18n attribute binding instruction requires the owning element to have an I18nAttributes create instruction"
                );
            };

            if i18n_attributes_target != *target {
                panic!(
                    "AssertionError: Expected i18nAttributes target element to match binding target element"
                );
            }

            // Upstream's `ir.Interpolation` carries the message's placeholder names
            // (`Object.keys(message.placeholders)`, set at ingest); here they are read from the
            // binding's message.
            let i18n_placeholders: Vec<String> = i18n_message
                .as_ref()
                .map(|message| message.placeholders.keys().cloned().collect())
                .unwrap_or_default();
            let mut ops = Vec::new();
            for (i, expr) in expressions.iter().enumerate() {
                if i18n_placeholders.len() != expressions.len() {
                    panic!(
                        "AssertionError: An i18n attribute binding instruction requires the same number of expressions and placeholders, but found {} placeholders and {} expressions",
                        i18n_placeholders.len(),
                        expressions.len()
                    );
                }

                ops.push(UpdateOp::I18nExpression {
                    context: i18n_context,
                    target: i18n_attributes_target,
                    i18n_owner: i18n_attributes_xref,
                    expression: expr.clone(),
                    icu_placeholder: None,
                    i18n_placeholder: Some(i18n_placeholders[i].clone()),
                    resolution_time: I18nParamResolutionTime::Creation,
                    usage: I18nExpressionFor::Attribute,
                    name: name.clone(),
                    source_span: source_span.clone(),
                });
            }
            replace_with_many(&mut unit.update, id, ops);
        }
    }
}
