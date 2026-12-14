//! Phase: Create Variadic Pipes (port of upstream `phases/pipe_variadic.ts`).
//!
//! Pipes that accept more than 4 arguments are variadic, and are handled with a different runtime
//! instruction (`ɵɵpipeBindV`), which takes the arguments as a single array. The array literal is
//! later turned into a pure function by `generate_pure_literal_structures`.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{IrOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_create_variadic_pipes(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.update.for_each_mut(|_, op| {
            op.transform_expressions(
                &mut |expr, _flags| {
                    let OutputExpr::PipeBind {
                        pipe_xref,
                        name,
                        slot,
                        var_offset,
                        exp,
                        args,
                    } = expr
                    else {
                        return expr;
                    };
                    // Pipes are variadic if they have more than 4 arguments (the piped value
                    // included, as the first of upstream's `args`).
                    let num_args = 1 + args.len();
                    if num_args <= 4 {
                        return OutputExpr::PipeBind {
                            pipe_xref,
                            name,
                            slot,
                            var_offset,
                            exp,
                            args,
                        };
                    }
                    let mut all_args = Vec::with_capacity(1 + args.len());
                    all_args.push(*exp);
                    all_args.extend(args);
                    OutputExpr::PipeBindVariadic {
                        pipe_xref,
                        name,
                        slot,
                        var_offset,
                        num_args: all_args.len(),
                        args_expr: Box::new(OutputExpr::array(all_args)),
                    }
                },
                VisitorContextFlag::NONE,
            );
        });
    }
}
