//! Phase: Remove Safe Navigation Migration (port of upstream
//! `phases/safe_navigation_migration.ts`).
//!
//! Finds all calls of the `$safeNavigationMigration` builtin function and replaces them with a
//! [`OutputExpr::SafeNavigationMigration`], whose contents `expand_safe_reads` expands with the
//! legacy (null-returning) semantics of safe navigation.

use crate::compilation::ComponentCompilationJob;
use crate::ir::VisitorContextFlag;
use crate::output::OutputExpr;

pub fn phase_remove_safe_navigation_migration(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.transform_ops(
            &mut |expr, _flags| convert_safe_navigation_migration_call(expr),
            VisitorContextFlag::NONE,
        );
    }
}

fn convert_safe_navigation_migration_call(e: OutputExpr) -> OutputExpr {
    match e {
        OutputExpr::InvokeFunctionExpr {
            fn_expr,
            mut args,
            optional,
        } => {
            if matches!(&*fn_expr, OutputExpr::LexicalRead(name) if name == "$safeNavigationMigration")
            {
                if args.len() != 1 {
                    panic!(
                        "The $safeNavigationMigration builtin function expects exactly one argument."
                    );
                }
                return OutputExpr::SafeNavigationMigration(Box::new(args.pop().unwrap()));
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
