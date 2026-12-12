//! Phase: Apply i18n expressions.
//!
//! Adds `I18nApply` ops after i18n expressions that are not followed by more expressions for the
//! same i18n block (or the same element, for i18n attributes). Mirrors Angular's
//! `apply_i18n_expressions.ts`.

#![forbid(unsafe_code)]

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, UpdateOp, XrefId};

pub fn phase_apply_i18n_expressions(job: &mut ComponentCompilationJob) {
    // Context xref -> the i18n block of the context (`None` for attribute contexts).
    let mut context_blocks: HashMap<XrefId, Option<XrefId>> = HashMap::new();
    for unit in job.units() {
        for op in unit.create.iter() {
            if let CreateOp::I18nContext {
                xref, i18n_block, ..
            } = op
            {
                context_blocks.insert(*xref, *i18n_block);
            }
        }
    }

    for unit in job.units_mut() {
        let mut inserts = Vec::new();
        for (id, op) in unit.update.iter_with_ids() {
            let UpdateOp::I18nExpression {
                context,
                i18n_owner,
                ..
            } = op
            else {
                continue;
            };
            let next = unit.update.next_id(id).and_then(|n| unit.update.get(n));
            let needs_apply = match next {
                Some(UpdateOp::I18nExpression {
                    context: next_context,
                    i18n_owner: next_owner,
                    ..
                }) => {
                    let block = context_blocks.get(context).copied().flatten();
                    let next_block = context_blocks.get(next_context).copied().flatten();
                    match block {
                        // A block context: apply if the next expression targets another block.
                        Some(b) => Some(b) != next_block,
                        // An attribute context: apply if the next expression is for another
                        // element.
                        None => i18n_owner != next_owner,
                    }
                }
                _ => true,
            };
            if needs_apply {
                inserts.push((id, *i18n_owner));
            }
        }
        for (id, owner) in inserts {
            unit.update.insert_after(
                id,
                UpdateOp::I18nApply {
                    target: owner,
                    source_span: crate::output::SourceSpan::NONE,
                },
            );
        }
    }
}
