//! Phase: Generate Track Variables (port of upstream `phases/track_variables.ts`).
//!
//! Inside the `track` expression on a `for` repeater, the `$index` and `$item` variables are
//! ambiently available. In this phase, we find those variable usages, and replace them with the
//! appropriate output read.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{transform_expressions_in_expression, CreateOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_generate_track_variables(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_, op| {
            let CreateOp::RepeaterCreate {
                track, var_names, ..
            } = op
            else {
                return;
            };
            transform_expressions_in_expression(
                track,
                &mut |expr, _flags| match expr {
                    OutputExpr::LexicalRead(name) if var_names.index.contains(&name) => {
                        OutputExpr::variable("$index")
                    }
                    OutputExpr::LexicalRead(name) if name == var_names.implicit => {
                        OutputExpr::variable("$item")
                    }
                    // TODO: handle prohibited context variables (emit as globals?)
                    other => other,
                },
                VisitorContextFlag::NONE,
            );
        });
    }
}
