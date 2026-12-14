use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

/// Phase: configure_defer_instructions
/// - Sets `enable_timer_scheduling` if any loading or placeholder timing parameters are present.
/// - Sets `flags = Some(1)` if hydrate triggers exist.
///
/// Timing config arrays (`loading_timing`, `placeholder_minimum`) are collected into `job.consts`
/// later during `phase_collect_const_expressions` (after `phase_collect_i18n_consts` and with
/// deduplication via `add_const`), matching upstream `defer_configs.ts` (`ConstCollectedExpr`) +
/// `const_collection.ts`.
pub fn phase_configure_defer_instructions(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_, op| {
            if let CreateOp::Defer {
                loading_timing,
                placeholder_minimum,
                enable_timer_scheduling,
                flags,
                ..
            } = op
            {
                let has_loading_timing =
                    matches!(loading_timing, Some((Some(_), _) | (_, Some(_))));
                if has_loading_timing || placeholder_minimum.is_some() {
                    *enable_timer_scheduling = true;
                }
                *flags = if flags.is_some() { Some(1) } else { None };
            }
        });
    }
}
