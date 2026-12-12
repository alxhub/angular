//! Phase: Disable Bindings (upstream `nonbindable.ts`).
//!
//! When a container is marked with `ngNonBindable`, the non-bindable characteristic also applies
//! to all descendants of that container. Therefore, we must emit `disableBindings` and
//! `enableBindings` instructions for every such container.

use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

pub fn phase_disable_bindings(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let ids = unit.create.ids();
        let mut non_bindable_starts = Vec::new();

        for id in &ids {
            if let Some(
                CreateOp::ElementStart {
                    xref,
                    non_bindable: true,
                    ..
                }
                | CreateOp::ContainerStart {
                    xref,
                    non_bindable: true,
                    ..
                },
            ) = unit.create.get(*id)
            {
                non_bindable_starts.push((*id, *xref));
            }
        }

        for (start_id, xref) in non_bindable_starts {
            unit.create
                .insert_after(start_id, CreateOp::DisableBindings);

            let current_ids = unit.create.ids();
            for end_id in &current_ids {
                if let Some(
                    CreateOp::ElementEnd { xref: end_xref, .. }
                    | CreateOp::ContainerEnd { xref: end_xref, .. },
                ) = unit.create.get(*end_id)
                {
                    if *end_xref == xref {
                        unit.create.insert_before(*end_id, CreateOp::EnableBindings);
                        break;
                    }
                }
            }
        }
    }
}
