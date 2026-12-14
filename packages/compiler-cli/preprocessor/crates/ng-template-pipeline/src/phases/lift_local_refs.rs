//! Phase: Lift Local Refs
//!
//! Extracts local references (#name) declared on elements, registers their
//! constant arrays in the constant pool, and assigns local_ref_index.

use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;
use crate::output::OutputExpr;

pub fn phase_lift_local_refs(job: &mut ComponentCompilationJob) {
    let mut ref_consts: Vec<(usize, OutputExpr)> = Vec::new();

    for unit in job.units() {
        for op in unit.create.iter() {
            let local_refs = match op {
                CreateOp::ElementStart { local_refs, .. }
                | CreateOp::Element { local_refs, .. }
                | CreateOp::DomTemplate { local_refs, .. } => local_refs,
                _ => continue,
            };

            if local_refs.is_empty() {
                continue;
            }

            let const_items: Vec<OutputExpr> = local_refs
                .iter()
                .flat_map(|(name, target)| {
                    vec![
                        OutputExpr::single_quote_string(name),
                        OutputExpr::single_quote_string(target),
                    ]
                })
                .collect();

            ref_consts.push((ref_consts.len(), OutputExpr::LiteralArray(const_items)));
        }
    }

    let mut const_indices = Vec::new();
    for (_idx, const_expr) in ref_consts {
        let const_idx = job.add_const(const_expr.clone());
        job.pool.add_const(const_expr);
        const_indices.push(const_idx);
    }

    let mut assign_idx = 0;
    for unit in job.units_mut() {
        let create_ids = unit.create.ids();
        for id in create_ids {
            let Some(op) = unit.create.get_mut(id) else {
                continue;
            };

            let local_refs_len = match op {
                CreateOp::ElementStart { local_refs, .. }
                | CreateOp::Element { local_refs, .. }
                | CreateOp::DomTemplate { local_refs, .. } => local_refs.len(),
                _ => continue,
            };

            if local_refs_len == 0 {
                continue;
            }

            let const_idx = const_indices[assign_idx];
            assign_idx += 1;

            match unit.create.get_mut(id) {
                Some(CreateOp::ElementStart {
                    local_ref_index, ..
                })
                | Some(CreateOp::Element {
                    local_ref_index, ..
                })
                | Some(CreateOp::DomTemplate {
                    local_ref_index, ..
                }) => {
                    *local_ref_index = Some(const_idx);
                }
                _ => {}
            }
        }
    }
}
