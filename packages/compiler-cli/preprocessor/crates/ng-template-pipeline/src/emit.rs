//! Template emission: transforms reified IR statements into an Output AST template function.

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit};
use crate::ir::{CreateOp, UpdateOp};
use crate::output::{BinaryOperator, FnParam, OutputExpr, OutputStmt};

/// Emits the compiled template function expression for a single view compilation unit.
pub fn emit_view_fn(unit: &ViewCompilationUnit) -> OutputExpr {
    let mut create_stmts = Vec::new();
    for op in unit.create.iter() {
        let CreateOp::Statement(stmt) = op else {
            panic!(
                "AssertionError: expected all create ops to have been compiled, but got {:?}",
                op.kind()
            );
        };
        create_stmts.push(stmt.clone());
    }

    let mut update_stmts = Vec::new();
    for op in unit.update.iter() {
        let UpdateOp::Statement(stmt) = op else {
            panic!(
                "AssertionError: expected all update ops to have been compiled, but got {:?}",
                op.kind()
            );
        };
        update_stmts.push(stmt.clone());
    }

    let mut body = Vec::new();

    if !create_stmts.is_empty() {
        body.push(OutputStmt::if_then(
            OutputExpr::binary(
                BinaryOperator::BitwiseAnd,
                OutputExpr::variable("rf"),
                OutputExpr::number(1.0),
            ),
            create_stmts,
        ));
    }

    if !update_stmts.is_empty() {
        body.push(OutputStmt::if_then(
            OutputExpr::binary(
                BinaryOperator::BitwiseAnd,
                OutputExpr::variable("rf"),
                OutputExpr::number(2.0),
            ),
            update_stmts,
        ));
    }

    OutputExpr::FunctionExpr {
        name: unit.fn_name.clone(),
        params: vec![
            FnParam {
                name: "rf".into(),
                type_name: Some("number".into()),
            },
            FnParam {
                name: "ctx".into(),
                type_name: Some("any".into()),
            },
        ],
        return_type: Some("any".into()),
        body,
    }
}

/// Emits the host bindings function of a host binding job (upstream `emitHostBindingFunction`),
/// or `None` when it has no statements at all.
pub fn emit_host_binding_function(job: &ComponentCompilationJob) -> Option<OutputExpr> {
    let has_statements = !job.root.create.is_empty() || !job.root.update.is_empty();
    has_statements.then(|| emit_view_fn(&job.root))
}

/// Emits the compiled template function expression for the component compilation job's root view.
pub fn emit_template_fn(job: &ComponentCompilationJob) -> OutputExpr {
    emit_view_fn(&job.root)
}

/// Emits both the root template function and all embedded view functions.
/// Emits both the root template function and all embedded view functions in depth-first post-order.
pub fn emit_all_template_fns(job: &ComponentCompilationJob) -> (OutputExpr, Vec<OutputExpr>) {
    let root_fn = emit_view_fn(&job.root);

    let mut ordered_xrefs = Vec::new();
    collect_views_post_order(job.root.xref, job, &mut ordered_xrefs);

    // If there are any orphaned views not caught by tree traversal, include them
    for xref in job.views.keys() {
        if !ordered_xrefs.contains(xref) {
            ordered_xrefs.push(*xref);
        }
    }

    let embedded_view_fns = ordered_xrefs
        .into_iter()
        .filter_map(|xref| job.views.get(&xref).map(emit_view_fn))
        .collect();

    (root_fn, embedded_view_fns)
}

fn collect_views_post_order(
    parent_xref: crate::ir::XrefId,
    job: &ComponentCompilationJob,
    result: &mut Vec<crate::ir::XrefId>,
) {
    let mut children: Vec<_> = job
        .views
        .values()
        .filter(|v| v.parent == Some(parent_xref))
        .collect();

    children.sort_by_key(|v| v.parent_slot.unwrap_or(0));

    for child in children {
        collect_views_post_order(child.xref, job, result);
        result.push(child.xref);
    }
}
