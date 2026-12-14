//! Phase: Resolve Dollar Event (port of upstream `phases/resolve_dollar_event.ts`).
//!
//! Any variable inside a listener with the name `$event` will be transformed into an output
//! lexical read immediately, and does not participate in any of the normal logic for handling
//! variables.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, IrOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_resolve_dollar_event(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_, op| {
            let consumes_event = match op {
                CreateOp::Listener { .. }
                | CreateOp::AnimateEnterListener { .. }
                | CreateOp::AnimateLeaveListener { .. } => true,
                CreateOp::TwoWayListener { .. } => false,
                _ => return,
            };
            let mut consumes_dollar_event = false;
            op.transform_expressions(
                &mut |expr, _flags| match expr {
                    OutputExpr::LexicalRead(name) if name == "$event" => {
                        consumes_dollar_event = true;
                        OutputExpr::variable(name)
                    }
                    other => other,
                },
                VisitorContextFlag::IN_CHILD_OPERATION,
            );
            if consumes_event && consumes_dollar_event {
                if let CreateOp::Listener {
                    has_event_param, ..
                }
                | CreateOp::AnimateEnterListener {
                    has_event_param, ..
                }
                | CreateOp::AnimateLeaveListener {
                    has_event_param, ..
                } = op
                {
                    *has_event_param = true;
                }
            }
        });
    }
}
