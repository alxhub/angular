//! Phase: Optimize Track Functions (port of upstream `phases/track_fn_optimization.ts`).
//!
//! `track` functions in `for` repeaters can sometimes be "optimized," i.e. transformed into
//! inline expressions, in lieu of an external function call. For example, tracking by `$index`
//! can be be optimized into an inline `trackByIndex` reference. This phase checks track
//! expressions for optimizable cases.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{
    transform_expressions_in_expression, CreateOp, OpArena, UpdateOp, VisitorContextFlag, XrefId,
};
use crate::output::{LeadingComment, OutputExpr, OutputStmt, ReadPropExpr};

pub fn phase_optimize_track_fns(job: &mut ComponentCompilationJob) {
    let root_xref = job.root.xref;
    for unit in job.units_mut() {
        let unit_xref = unit.xref;
        unit.create.for_each_mut(|_, op| {
            let CreateOp::RepeaterCreate {
                track,
                track_by_ops,
                track_by_fn,
                uses_component_instance,
                ..
            } = op
            else {
                return;
            };

            if matches!(track.unwrap_span(), OutputExpr::ReadVar(name) if name == "$index") {
                // Top-level access of `$index` uses the built in `repeaterTrackByIndex`.
                *track_by_fn = Some(OutputExpr::external("i0", "ɵɵrepeaterTrackByIndex"));
            } else if matches!(track.unwrap_span(), OutputExpr::ReadVar(name) if name == "$item") {
                // Top-level access of the item uses the built in `repeaterTrackByIdentity`.
                *track_by_fn = Some(OutputExpr::external("i0", "ɵɵrepeaterTrackByIdentity"));
            } else if let Some((context_view, method)) = track_by_function_call(root_xref, track) {
                // Mark the function as using the component instance to play it safe since the
                // method might be using `this` internally (see #53628).
                *uses_component_instance = true;

                // Top-level method calls in the form of `fn($index, item)` can be passed in
                // directly.
                if context_view == unit_xref {
                    // TODO: this may be wrong
                    let OutputExpr::InvokeFunctionExpr { fn_expr, .. } = track.unwrap_span() else {
                        unreachable!()
                    };
                    *track_by_fn = Some((**fn_expr).clone());
                } else {
                    // This is a plain method call, but not in the component's root view. We need
                    // to get the component instance, and then call the method on it.
                    let component_track_fn = OutputExpr::read_prop(
                        OutputExpr::call(OutputExpr::external("i0", "ɵɵcomponentInstance"), vec![]),
                        method,
                    );
                    *track_by_fn = Some(component_track_fn.clone());
                    // Because the context is not available (without a special function), we
                    // don't want to try to resolve it later. Let's get rid of it by overwriting
                    // the original track expression (which won't be used anyway).
                    *track = component_track_fn;
                }
            } else {
                // The track function could not be optimized. Replace context reads with a special
                // IR expression, since context reads in a track function are emitted specially.
                transform_expressions_in_expression(
                    track,
                    &mut |expr, _flags| match expr {
                        OutputExpr::PipeBind { .. } | OutputExpr::PipeBindVariadic { .. } => {
                            panic!("Illegal State: Pipes are not allowed in this context")
                        }
                        OutputExpr::Context(view) => {
                            *uses_component_instance = true;
                            OutputExpr::TrackContext(view)
                        }
                        other => other,
                    },
                    VisitorContextFlag::NONE,
                );

                // Also create an OpList for the tracking expression since it may need additional
                // ops when generating the final code (e.g. temporary variables).
                let mut track_op_list = OpArena::new();
                track_op_list.push_back(UpdateOp::Statement(OutputStmt::return_with_comments(
                    track.clone(),
                    // The return statement might have `this` expressions that are implicitly
                    // typed as `any`.
                    vec![LeadingComment::ts_ignore()],
                )));
                *track_by_ops = Some(track_op_list);
            }
        });
    }
}

/// Upstream `isTrackByFunctionCall`: a call `method($index)` or `method($index, $item)` of a
/// method of the root view's context. Returns the context's view and the method name.
fn track_by_function_call(root_view: XrefId, expr: &OutputExpr) -> Option<(XrefId, String)> {
    let OutputExpr::InvokeFunctionExpr { fn_expr, args, .. } = expr.unwrap_span() else {
        return None;
    };
    if args.is_empty() || args.len() > 2 {
        return None;
    }
    let OutputExpr::ReadProp(ReadPropExpr { receiver, name, .. }) = fn_expr.unwrap_span() else {
        return None;
    };
    let OutputExpr::Context(view) = receiver.unwrap_span() else {
        return None;
    };
    if *view != root_view {
        return None;
    }
    if !matches!(args[0].unwrap_span(), OutputExpr::ReadVar(name) if name == "$index") {
        return None;
    }
    if args.len() == 2
        && !matches!(args[1].unwrap_span(), OutputExpr::ReadVar(name) if name == "$item")
    {
        return None;
    }
    Some((*view, name.clone()))
}
