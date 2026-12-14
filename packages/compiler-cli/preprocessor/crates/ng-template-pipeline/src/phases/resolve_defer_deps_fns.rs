use crate::compilation::ComponentCompilationJob;
use crate::ir::CreateOp;

/// Resolve the dependency function of a deferred block (upstream `resolveDeferDepsFns`): a block
/// with its own dependency function references it through a shared constant named after the
/// unit's function, `<fnName without _Template>_Defer_<slot>_DepsFn`.
pub fn phase_resolve_defer_deps_fns(job: &mut ComponentCompilationJob) {
    let view_xrefs: Vec<_> = std::iter::once(job.root.xref)
        .chain(job.views.keys().copied())
        .collect();

    for vx in view_xrefs {
        let unit = job.get_view(vx).expect("view unit");
        let full_path_name = unit
            .fn_name
            .as_deref()
            .map(|name| name.replacen("_Template", "", 1));
        let pending: Vec<_> = unit
            .create
            .ids()
            .into_iter()
            .filter_map(|id| match unit.create.get(id) {
                Some(CreateOp::Defer {
                    slot,
                    own_resolver_fn: Some(own_resolver_fn),
                    resolver_fn: None,
                    ..
                }) => Some((id, *slot, own_resolver_fn.clone())),
                _ => None,
            })
            .collect();

        for (id, slot, own_resolver_fn) in pending {
            let prefix = format!(
                "{}_Defer_{}_DepsFn",
                full_path_name.as_deref().unwrap_or("undefined"),
                slot
            );
            // Don't use unique names for TDB compatibility.
            let reference = job
                .pool
                .get_shared_function_reference(own_resolver_fn, &prefix, false);
            let unit = job.get_view_mut(vx).expect("view unit");
            if let Some(CreateOp::Defer { resolver_fn, .. }) = unit.create.get_mut(id) {
                *resolver_fn = Some(reference);
            }
        }
    }
}
