//! Phase: Generate Projection Defs (upstream `generate_projection_def.ts`).
//!
//! Locate projection slots, populate the each component's `ngContentSelectors` literal field,
//! populate `project` arguments, and generate the required `projectionDef` instruction for the
//! job's root view.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/generate_projection_def.ts

use ng_template_parser::core::parse_selector_to_r3_selector;

use crate::compilation::ComponentCompilationJob;
use crate::conversion::{literal_or_array_literal, LiteralType};
use crate::ir::CreateOp;
use crate::phases::collect_element_consts::r3_selector_literal;

pub fn phase_generate_projection_defs(job: &mut ComponentCompilationJob) {
    // TODO: Why does TemplateDefinitionBuilder force a shared constant?
    let share = true;

    // Collect all selectors from this component, and its nested views. Also, assign each
    // projection a unique ascending projection slot index.
    let mut selectors: Vec<String> = Vec::new();
    let mut projection_slot_index = 0;
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| {
            if let CreateOp::Projection {
                selector,
                selector_index,
                ..
            } = op
            {
                selectors.push(selector.clone());
                *selector_index = projection_slot_index;
                projection_slot_index += 1;
            }
        });
    }

    if !selectors.is_empty() {
        // Create the projectionDef array. If we only found a single wildcard selector, then we
        // use the default behavior with no arguments instead.
        let mut def_expr = None;
        if selectors.len() > 1 || selectors[0] != "*" {
            let def = LiteralType::Array(
                selectors
                    .iter()
                    .map(|s| {
                        if s == "*" {
                            LiteralType::String(s.clone())
                        } else {
                            LiteralType::Array(
                                parse_selector_to_r3_selector(Some(s))
                                    .unwrap_or_else(|error| panic!("{error}"))
                                    .iter()
                                    .map(|selector| r3_selector_literal(selector))
                                    .collect(),
                            )
                        }
                    })
                    .collect(),
            );
            let literal = job
                .pool
                .get_const_literal(literal_or_array_literal(&def), share);
            def_expr = Some(job.pool.resolve_const_literal(&literal));
        }

        // Create the ngContentSelectors constant.
        let selectors_literal = LiteralType::Array(
            selectors
                .iter()
                .map(|s| LiteralType::String(s.clone()))
                .collect(),
        );
        let literal = job
            .pool
            .get_const_literal(literal_or_array_literal(&selectors_literal), share);
        job.ng_content_selectors = Some(job.pool.resolve_const_literal(&literal));

        // The projection def instruction goes at the beginning of the root view, before any
        // `projection` instructions.
        job.root
            .create
            .push_front(CreateOp::ProjectionDef { def: def_expr });

        // The raw selectors, for the component's type declaration (`ɵɵComponentDeclaration`).
        job.ng_content_selectors_raw = Some(if job.content_selectors.is_empty() {
            selectors
        } else {
            job.content_selectors.clone()
        });
    }
}
