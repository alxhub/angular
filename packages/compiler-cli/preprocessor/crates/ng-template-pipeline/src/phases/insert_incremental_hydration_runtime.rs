use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

/// Phase: insert_incremental_hydration_runtime
/// - Emits ɵɵenableIncrementalHydrationRuntime() once per view immediately before
///   the first @defer block in that view that has hydrate triggers (flags == Some(1)).
pub fn phase_insert_incremental_hydration_runtime(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let mut found_id = None;
        for id in unit.create.ids() {
            if let Some(CreateOp::Defer { flags, .. }) = unit.create.get(id) {
                if flags.is_some() {
                    found_id = Some(id);
                    break;
                }
            }
        }
        if let Some(id) = found_id {
            unit.create
                .insert_before(id, CreateOp::EnableIncrementalHydrationRuntime);
        }
    }
}
