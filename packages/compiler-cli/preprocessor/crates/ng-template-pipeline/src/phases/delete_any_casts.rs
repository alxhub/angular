//! Phase: Delete Any Casts (port of upstream `phases/any_cast.ts`).
//!
//! Find any function calls to `$any`, excluding `this.$any`, and delete them, since they have no
//! runtime effects.

use crate::compilation::ComponentCompilationJob;
use crate::ir::VisitorContextFlag;
use crate::output::OutputExpr;

pub fn phase_delete_any_casts(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.transform_ops(
            &mut |expr, _flags| remove_anys(expr),
            VisitorContextFlag::NONE,
        );
    }
}

fn remove_anys(e: OutputExpr) -> OutputExpr {
    match e {
        OutputExpr::InvokeFunctionExpr {
            fn_expr,
            mut args,
            optional,
        } => {
            if matches!(&*fn_expr, OutputExpr::LexicalRead(name) if name == "$any") {
                if args.len() != 1 {
                    panic!("The $any builtin function expects exactly one argument.");
                }
                return args.pop().unwrap();
            }
            OutputExpr::InvokeFunctionExpr {
                fn_expr,
                args,
                optional,
            }
        }
        other => other,
    }
}
