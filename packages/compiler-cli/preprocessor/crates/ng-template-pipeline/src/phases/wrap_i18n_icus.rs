//! Phase: Wrap ICUs that are not already inside an i18n block in i18n start/end ops.
//!
//! Mirrors Angular's `wrap_icus.ts`.

#![forbid(unsafe_code)]

use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

pub fn phase_wrap_i18n_icus(job: &mut ComponentCompilationJob) {
    let unit_xrefs: Vec<_> = job.units().map(|u| u.xref).collect();
    for unit_xref in unit_xrefs {
        let Some(unit) = job.get_view(unit_xref) else {
            continue;
        };
        let ids = unit.create.ids();
        let mut in_i18n = false;
        let mut added_i18n_id = None;
        for id in ids {
            let Some(op) = job
                .get_view(unit_xref)
                .and_then(|u| u.create.get(id))
                .cloned()
            else {
                continue;
            };
            match op {
                CreateOp::I18nStart { .. } => in_i18n = true,
                CreateOp::I18nEnd { .. } => in_i18n = false,
                CreateOp::IcuStart { message, .. } if !in_i18n => {
                    let xref = job.allocate_xref_id();
                    added_i18n_id = Some(xref);
                    let unit = job.get_view_mut(unit_xref).unwrap();
                    unit.create
                        .insert_before(id, CreateOp::i18n_start(xref, message, None));
                }
                CreateOp::IcuEnd { .. } => {
                    if let Some(xref) = added_i18n_id.take() {
                        let unit = job.get_view_mut(unit_xref).unwrap();
                        unit.create.insert_after(
                            id,
                            CreateOp::I18nEnd {
                                xref,
                                source_span: crate::output::ast::SourceSpan::default(),
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }
}
