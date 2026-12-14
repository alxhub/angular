//! Phase: Attach Source Locations
//!
//! Attaches source span locations and template coordinate metadata to template operations.

use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

/// Locates all of the elements defined in a creation block and outputs an op that will expose
/// their definition location in the DOM.
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/attach_source_locations.ts
pub fn phase_attach_source_locations(job: &mut ComponentCompilationJob) {
    let Some(source) = job.debug_locations.clone() else {
        return;
    };
    let source_locations = job.source_locations.clone();

    for unit in job.units_mut() {
        let mut locations = Vec::new();
        for op in unit.create.iter() {
            let (CreateOp::ElementStart { xref, .. } | CreateOp::Element { xref, .. }) = op else {
                continue;
            };
            let Some(slot) = unit.slot(*xref) else {
                continue;
            };
            let Some((offset, line, column)) = source_locations
                .get(xref)
                .and_then(|&start| source.location(start))
            else {
                continue;
            };
            locations.push((slot, offset, line, column));
        }

        if !locations.is_empty() {
            unit.create.push_back(CreateOp::SourceLocation {
                template_path: source.relative_template_path.clone(),
                locations,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::XrefId;
    use crate::output::ConstantPool;

    #[test]
    fn test_attach_source_locations_emits_source_location_op() {
        let pool = ConstantPool::new();
        let mut job = ComponentCompilationJob::new("TestCmp", pool);
        job.debug_locations = Some(crate::compilation::DebugLocationSource {
            relative_template_path: "app.component.html".to_string(),
            file_text: "<p></p>\n  <div></div>".to_string(),
        });

        let el_xref = XrefId(1);
        job.root
            .create
            .push_back(CreateOp::element_start(el_xref, "div", None));
        job.root.slots.insert(el_xref, 0);
        job.source_locations.insert(el_xref, 10);

        phase_attach_source_locations(&mut job);

        let emitted = job.root.create.iter().any(|op| match op {
            CreateOp::SourceLocation {
                template_path,
                locations,
            } => template_path == "app.component.html" && locations == &vec![(0, 10, 1, 2)],
            _ => false,
        });

        assert!(
            emitted,
            "Expected CreateOp::SourceLocation to be emitted when debug locations are enabled"
        );
    }

    #[test]
    fn test_attach_source_locations_disabled_by_default() {
        let pool = ConstantPool::new();
        let mut job = ComponentCompilationJob::new("TestCmp", pool);
        assert!(job.debug_locations.is_none());

        let el_xref = XrefId(1);
        job.root
            .create
            .push_back(CreateOp::element_start(el_xref, "div", None));
        job.root.slots.insert(el_xref, 0);
        job.source_locations.insert(el_xref, 0);

        phase_attach_source_locations(&mut job);

        let has_source_location = job
            .root
            .create
            .iter()
            .any(|op| matches!(op, CreateOp::SourceLocation { .. }));
        assert!(!has_source_location);
    }

    #[test]
    fn test_location_counts_utf16_units() {
        let source = crate::compilation::DebugLocationSource {
            relative_template_path: "cmp.ts".to_string(),
            // `é` is 2 bytes but 1 UTF-16 unit.
            file_text: "const t = `é\n  <b></b>`;".to_string(),
        };
        // `<b>` is at file byte offset 16 (the template starts at 11; `é` = 2 bytes, `\n`,
        // 2 spaces).
        assert_eq!(source.location(16), Some((15, 1, 2)));
    }
}
