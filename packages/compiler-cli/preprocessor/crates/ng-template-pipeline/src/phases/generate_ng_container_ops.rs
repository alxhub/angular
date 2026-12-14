//! Phase: Generate Ng-Container Ops
//!
//! Replaces `ElementStart`, `Element`, and `ElementEnd` operations on `<ng-container>` tags
//! with dedicated `ContainerStart`, `Container`, and `ContainerEnd` operations.

use std::collections::HashSet;

use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

pub fn phase_generate_ng_container_ops(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let mut container_xrefs = HashSet::new();

        for op in unit.create.iter() {
            match op {
                CreateOp::ElementStart { xref, tag, .. } if tag == "ng-container" => {
                    container_xrefs.insert(*xref);
                }
                CreateOp::Element { xref, tag, .. } if tag == "ng-container" => {
                    container_xrefs.insert(*xref);
                }
                _ => {}
            }
        }

        if container_xrefs.is_empty() {
            continue;
        }

        let ids = unit.create.ids();
        for id in ids {
            let Some(op) = unit.create.get(id).cloned() else {
                continue;
            };

            match op {
                CreateOp::ElementStart {
                    xref,
                    tag,
                    const_index,
                    local_refs,
                    local_ref_index,
                    non_bindable,
                    start_source_span,
                    whole_source_span,
                    ..
                } if tag == "ng-container" => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    unit.create.replace(
                        id,
                        CreateOp::ContainerStart {
                            xref,
                            slot,
                            const_index,
                            local_ref_index,
                            local_refs,
                            non_bindable,
                            start_source_span,
                            whole_source_span,
                        },
                    );
                }
                CreateOp::Element {
                    xref,
                    tag,
                    const_index,
                    local_refs,
                    local_ref_index,
                    non_bindable,
                    whole_source_span,
                    ..
                } if tag == "ng-container" => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    unit.create.replace(
                        id,
                        CreateOp::Container {
                            xref,
                            slot,
                            const_index,
                            local_ref_index,
                            local_refs,
                            non_bindable,
                            whole_source_span,
                        },
                    );
                }
                CreateOp::ElementEnd {
                    xref, source_span, ..
                } if container_xrefs.contains(&xref) => {
                    unit.create
                        .replace(id, CreateOp::ContainerEnd { xref, source_span });
                }
                _ => {}
            }
        }
    }
}
