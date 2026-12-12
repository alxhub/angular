//! Phase: Deduplicate Text Bindings (upstream `deduplicate_text_bindings.ts`).
//!
//! Deduplicate text bindings, e.g. `<div class="cls1" class="cls2">`.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/deduplicate_text_bindings.ts

use std::collections::{HashMap, HashSet};

use crate::compilation::ComponentCompilationJob;
use crate::ir::{UpdateOp, XrefId};

pub fn phase_deduplicate_text_bindings(job: &mut ComponentCompilationJob) {
    let mut seen: HashMap<XrefId, HashSet<String>> = HashMap::new();
    for unit in job.units_mut() {
        for id in unit.update.ids_reversed() {
            let Some(UpdateOp::Binding(op)) = unit.update.get(id) else {
                continue;
            };
            if !op.is_text_attribute {
                continue;
            }
            let seen_for_element = seen.entry(op.target).or_default();
            // For most duplicated attributes, TemplateDefinitionBuilder lists all of the values in
            // the consts array. However, for style and class attributes it only keeps the last
            // one. We replicate that behavior here since it has actual consequences for apps with
            // duplicate class or style attrs.
            let name = op.name.clone();
            if seen_for_element.contains(&name) && (name == "style" || name == "class") {
                unit.update.remove(id);
            }
            seen_for_element.insert(name);
        }
    }
}
