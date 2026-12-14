//! Phase: Collapse Empty Instructions
//!
//! Collapses `ElementStart` and `ElementEnd` instructions with no children or listeners into `Element`.

use std::collections::HashSet;

use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

pub fn phase_collapse_empty_instructions(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let mut listener_targets = HashSet::new();
        for op in unit.create.iter() {
            match op {
                CreateOp::Listener { target, .. }
                | CreateOp::TwoWayListener { target, .. }
                | CreateOp::AnimateEnter { target, .. }
                | CreateOp::AnimateLeave { target, .. }
                | CreateOp::AnimateEnterListener { target, .. }
                | CreateOp::AnimateLeaveListener { target, .. } => {
                    listener_targets.insert(*target);
                }
                _ => {}
            }
        }

        let ids = unit.create.ids();
        let mut i = 0;
        while i < ids.len() {
            let start_id = ids[i];

            if let Some(CreateOp::ElementStart {
                xref,
                tag,
                const_index,
                local_refs,
                local_ref_index,
                non_bindable,
                namespace,
                whole_source_span,
                ..
            }) = unit.create.get(start_id).cloned()
            {
                if !listener_targets.contains(&xref) {
                    let mut j = i + 1;
                    let mut only_pipes = true;
                    while j < ids.len() {
                        match unit.create.get(ids[j]) {
                            Some(CreateOp::Pipe { .. }) => {
                                j += 1;
                            }
                            Some(CreateOp::ElementEnd { xref: end_xref, .. })
                                if *end_xref == xref =>
                            {
                                break;
                            }
                            _ => {
                                only_pipes = false;
                                break;
                            }
                        }
                    }

                    if only_pipes && j < ids.len() {
                        let end_id = ids[j];
                        unit.create.replace(
                            start_id,
                            CreateOp::Element {
                                xref,
                                tag,
                                const_index,
                                local_refs,
                                local_ref_index,
                                non_bindable,
                                namespace,
                                whole_source_span,
                            },
                        );
                        unit.create.remove(end_id);
                        i += 1;
                        continue;
                    }
                }
            }

            if let Some(CreateOp::ContainerStart {
                xref,
                slot,
                const_index,
                local_ref_index,
                local_refs,
                non_bindable,
                whole_source_span,
                ..
            }) = unit.create.get(start_id).cloned()
            {
                if !listener_targets.contains(&xref) {
                    let mut j = i + 1;
                    let mut only_pipes = true;
                    while j < ids.len() {
                        match unit.create.get(ids[j]) {
                            Some(CreateOp::Pipe { .. }) => {
                                j += 1;
                            }
                            Some(CreateOp::ContainerEnd { xref: end_xref, .. })
                                if *end_xref == xref =>
                            {
                                break;
                            }
                            _ => {
                                only_pipes = false;
                                break;
                            }
                        }
                    }

                    if only_pipes && j < ids.len() {
                        let end_id = ids[j];
                        unit.create.replace(
                            start_id,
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
                        unit.create.remove(end_id);
                        i += 1;
                        continue;
                    }
                }
            }

            if let Some(CreateOp::I18nStart {
                xref,
                root,
                message,
                slot,
                const_index,
                sub_template_index,
                source_span,
                ..
            }) = unit.create.get(start_id).cloned()
            {
                let mut j = i + 1;
                let mut only_pipes = true;
                while j < ids.len() {
                    match unit.create.get(ids[j]) {
                        Some(CreateOp::Pipe { .. }) => {
                            j += 1;
                        }
                        Some(CreateOp::I18nEnd { xref: end_xref, .. }) if *end_xref == xref => {
                            break;
                        }
                        _ => {
                            only_pipes = false;
                            break;
                        }
                    }
                }

                if only_pipes && j < ids.len() {
                    let end_id = ids[j];
                    unit.create.replace(
                        start_id,
                        CreateOp::I18n {
                            xref,
                            root,
                            message,
                            slot,
                            const_index,
                            sub_template_index,
                            source_span,
                        },
                    );
                    unit.create.remove(end_id);
                    i += 1;
                    continue;
                }
            }
            i += 1;
        }
    }
}
