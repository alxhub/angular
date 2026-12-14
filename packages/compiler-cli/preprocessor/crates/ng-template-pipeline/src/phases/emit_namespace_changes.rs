//! Phase: Emit Namespace Changes (upstream `namespace.ts`).
//!
//! Change namespaces between HTML, SVG and MathML, depending on the next element.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/namespace.ts

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, Namespace};

pub fn phase_emit_namespace_changes(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let mut active_namespace = Namespace::Html;

        for id in unit.create.ids() {
            let Some(CreateOp::ElementStart { namespace, .. }) = unit.create.get(id) else {
                continue;
            };
            let namespace = *namespace;
            if namespace != active_namespace {
                unit.create
                    .insert_before(id, CreateOp::Namespace(namespace));
                active_namespace = namespace;
            }
        }
    }
}
