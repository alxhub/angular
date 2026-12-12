//! Phase: Resolve Names (port of upstream `phases/resolve_names.ts`).
//!
//! Resolves lexical references in views ([`OutputExpr::LexicalRead`]) to either a target
//! variable or to property reads on the top-level component context.
//!
//! Also matches [`OutputExpr::RestoreView`] expressions with the variables of their corresponding
//! saved views.

use std::collections::HashMap;

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit};
use crate::ir::{
    visit_expressions_in_op_list, IrOp, OpArena, SemanticVariableKind, SemanticVariables,
    VisitorContextFlag, XrefId,
};
use crate::output::{OutputExpr, RestoreViewTarget};

pub fn phase_resolve_names(job: &mut ComponentCompilationJob) {
    let root_xref = job.root.xref;
    let variables = &job.variables;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        resolve_names_in_unit(unit, variables, root_xref);
    }
}

fn resolve_names_in_unit(
    unit: &mut ViewCompilationUnit,
    variables: &SemanticVariables,
    root_xref: XrefId,
) {
    let unit_xref = unit.xref;
    unit.for_each_function_mut(|func| {
        process_lexical_scope(unit_xref, &mut func.ops, None, variables, root_xref);
    });
    process_lexical_scope(unit_xref, &mut unit.create, None, variables, root_xref);
    process_lexical_scope(unit_xref, &mut unit.update, None, variables, root_xref);
}

/// A saved view: the view and the variable holding it.
#[derive(Clone, Copy)]
struct SavedView {
    view: XrefId,
    variable: XrefId,
}

fn process_lexical_scope<T: IrOp>(
    unit_xref: XrefId,
    ops: &mut OpArena<T>,
    mut saved_view: Option<SavedView>,
    variables: &SemanticVariables,
    root_xref: XrefId,
) {
    // Maps names defined in the lexical scope of this template to the `XrefId`s of the variable
    // declarations which represent those values.
    //
    // Since variables are generated in each view for the entire lexical scope (including any
    // identifiers from parent templates) only local variables need be considered here.
    let mut scope: HashMap<String, XrefId> = HashMap::new();

    // Symbols defined within the current scope. They take precedence over ones defined outside.
    let mut local_definitions: HashMap<String, XrefId> = HashMap::new();

    // First, step through the operations list and:
    // 1) build up the `scope` mapping
    // 2) recurse into any listener functions
    for id in ops.ids() {
        let op = ops.get_mut(id).unwrap();
        if let Some(var) = op.as_variable() {
            match &variables.get(var.variable).kind {
                SemanticVariableKind::Identifier { identifier, local } => {
                    if *local {
                        if local_definitions.contains_key(identifier) {
                            continue;
                        }
                        local_definitions.insert(identifier.clone(), var.xref);
                    } else if scope.contains_key(identifier) {
                        continue;
                    }
                    scope.insert(identifier.clone(), var.xref);
                }
                SemanticVariableKind::Alias { identifier, .. } => {
                    // This variable represents some kind of identifier which can be used in the
                    // template.
                    if scope.contains_key(identifier) {
                        continue;
                    }
                    scope.insert(identifier.clone(), var.xref);
                }
                SemanticVariableKind::SavedView { view } => {
                    // This variable represents a snapshot of the current view context, and can be
                    // used to restore that context within listener functions.
                    saved_view = Some(SavedView {
                        view: *view,
                        variable: var.xref,
                    });
                }
                SemanticVariableKind::Context { .. }
                | SemanticVariableKind::BoundaryState { .. } => {}
            }
        } else if let Some(nested) = op.nested_ops_mut() {
            // Listener functions (and `track` functions) have separate variable declarations, so
            // process them as a separate lexical scope.
            process_lexical_scope(unit_xref, nested, saved_view, variables, root_xref);
        }
    }

    // Next, use the `scope` mapping to match `LexicalRead` with defined names in the same scope.
    // Also, look for `RestoreView`s and match them with the snapshotted view context variable.
    for id in ops.ids() {
        let op = ops.get_mut(id).unwrap();
        if op.is_listener_like() {
            // Listeners were already processed above with their own scopes.
            continue;
        }
        op.transform_expressions(
            &mut |expr, _flags| match expr {
                OutputExpr::LexicalRead(name) => {
                    // `name` has been resolved.
                    if let Some(&xref) = local_definitions.get(&name) {
                        OutputExpr::ReadVariable { xref, name: None }
                    } else if let Some(&xref) = scope.get(&name) {
                        OutputExpr::ReadVariable { xref, name: None }
                    } else {
                        // Reading from the component context.
                        OutputExpr::read_prop(OutputExpr::context(root_xref), name)
                    }
                }
                OutputExpr::RestoreView(RestoreViewTarget::Static(view)) => {
                    // `RestoreView` operations with numeric references are matched with the
                    // corresponding snapshotted view context variable.
                    let Some(saved) = saved_view.filter(|saved| saved.view == view) else {
                        panic!(
                            "AssertionError: no saved view {} from view {}",
                            view, unit_xref
                        );
                    };
                    OutputExpr::RestoreView(RestoreViewTarget::Dynamic(Box::new(
                        OutputExpr::ReadVariable {
                            xref: saved.variable,
                            name: None,
                        },
                    )))
                }
                other => other,
            },
            VisitorContextFlag::NONE,
        );
    }

    visit_expressions_in_op_list(
        ops,
        &mut |expr, _flags| {
            if let OutputExpr::LexicalRead(name) = expr {
                panic!(
                    "AssertionError: no lexical reads should remain, but found read of {}",
                    name
                );
            }
        },
        VisitorContextFlag::NONE,
    );
}
