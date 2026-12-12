//! Phase: Resolve Contexts (port of upstream `phases/resolve_contexts.ts`).
//!
//! Resolves [`OutputExpr::Context`] expressions (which represent embedded view or component
//! contexts) to either the `ctx` parameter to component functions (for the current view context)
//! or to variables that store those contexts (for contexts accessed via the `nextContext()`
//! instruction).

use std::collections::HashMap;

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit};
use crate::ir::{
    IrOp, OpArena, SemanticVariableKind, SemanticVariables, VisitorContextFlag, XrefId,
};
use crate::output::OutputExpr;

/// The name of the context parameter of template functions (upstream `CONTEXT_NAME`).
pub const CONTEXT_NAME: &str = "ctx";

pub fn phase_resolve_contexts(job: &mut ComponentCompilationJob) {
    let root_xref = job.root.xref;
    let variables = &job.variables;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        resolve_contexts_in_unit(unit, variables, root_xref);
    }
}

fn resolve_contexts_in_unit(
    unit: &mut ViewCompilationUnit,
    variables: &SemanticVariables,
    root_xref: XrefId,
) {
    let unit_xref = unit.xref;
    unit.for_each_function_mut(|func| {
        process_lexical_scope(unit_xref, &mut func.ops, variables, root_xref);
    });
    process_lexical_scope(unit_xref, &mut unit.create, variables, root_xref);
    process_lexical_scope(unit_xref, &mut unit.update, variables, root_xref);
}

fn process_lexical_scope<T: IrOp>(
    view: XrefId,
    ops: &mut OpArena<T>,
    variables: &SemanticVariables,
    root_xref: XrefId,
) {
    // Track the expressions used to access all available contexts within the current view, by
    // the view `ir.XrefId`.
    let mut scope: HashMap<XrefId, OutputExpr> = HashMap::new();

    // The current view's context is accessible via the `ctx` parameter.
    scope.insert(view, OutputExpr::variable(CONTEXT_NAME));

    for id in ops.ids() {
        let op = ops.get_mut(id).unwrap();
        if let Some(var) = op.as_variable() {
            if let SemanticVariableKind::Context { view: var_view } =
                &variables.get(var.variable).kind
            {
                scope.insert(
                    *var_view,
                    OutputExpr::ReadVariable {
                        xref: var.xref,
                        name: None,
                    },
                );
            }
        } else if let Some(nested) = op.nested_ops_mut() {
            process_lexical_scope(view, nested, variables, root_xref);
        }
    }

    if view == root_xref {
        // Prefer `ctx` of the root view to any variables which happen to contain the root
        // context.
        scope.insert(view, OutputExpr::variable(CONTEXT_NAME));
    }

    for id in ops.ids() {
        let op = ops.get_mut(id).unwrap();
        op.transform_expressions(
            &mut |expr, _flags| match expr {
                OutputExpr::Context(context_view) => match scope.get(&context_view) {
                    Some(resolved) => resolved.clone(),
                    None => panic!(
                        "No context found for reference to view {} from view {}",
                        context_view, view
                    ),
                },
                other => other,
            },
            VisitorContextFlag::NONE,
        );
    }
}
