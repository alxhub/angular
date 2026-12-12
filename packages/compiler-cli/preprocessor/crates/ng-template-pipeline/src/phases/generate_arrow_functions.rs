//! Phase: Generate Arrow Functions (port of upstream `phases/generate_arrow_functions.ts`).
//!
//! Finds arrow functions written by the user in template expressions and extracts them into
//! [`OutputExpr::IrArrowFunction`]s, which own the ops of the function and are reified into a
//! factory that is passed to `ɵɵarrowFunction`. Arrow functions in listeners are left as they
//! are, and so are arrow functions nested in other arrow functions.

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit};
use crate::ir::{CreateOp, IrOp, OpArena, UpdateOp, VisitorContextFlag};
use crate::output::{IrArrowFunction, OutputExpr, OutputStmt};

pub fn phase_generate_arrow_functions(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        generate_arrow_functions_in_unit(unit);
    }
}

fn generate_arrow_functions_in_unit(unit: &mut ViewCompilationUnit) {
    // The position of each new function in the unit's functions (upstream `unit.functions`).
    let mut next_index = unit.functions().len();
    let mut add_arrow_functions = |expr: OutputExpr, flags: VisitorContextFlag| -> OutputExpr {
        // Keep nested arrow functions as is.
        if flags.contains(VisitorContextFlag::IN_CHILD_OPERATION) {
            return expr;
        }
        let OutputExpr::ArrowFunctionExpr { params, body, .. } = expr else {
            return expr;
        };
        if matches!(*body, OutputExpr::Block(_)) {
            panic!("AssertionError: unexpected multi-line arrow function");
        }
        let mut ops = OpArena::new();
        ops.push_back(UpdateOp::Statement(OutputStmt::return_expr(
            (*body).clone(),
        )));
        let index = next_index;
        next_index += 1;
        OutputExpr::IrArrowFunction(Box::new(IrArrowFunction {
            index,
            params,
            body: *body,
            ops,
            var_offset: None,
        }))
    };
    unit.create.for_each_mut(|_, op| {
        if op.is_listener_like()
            || matches!(
                op,
                CreateOp::Listener { .. } | CreateOp::RepeaterCreate { .. }
            )
        {
            return;
        }
        op.transform_expressions(&mut add_arrow_functions, VisitorContextFlag::NONE);
    });
    unit.update.for_each_mut(|_, op| {
        op.transform_expressions(&mut add_arrow_functions, VisitorContextFlag::NONE);
    });
}
