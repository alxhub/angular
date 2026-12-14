//! Phase: Save and Restore View (port of upstream `phases/save_restore_view.ts`).
//!
//! When inside of a listener, we may need access to one or more enclosing views. Therefore, each
//! view should save the current view, and each listener must have the ability to restore the
//! appropriate view. We eagerly generate all save view variables; they will be optimized away
//! later.

use crate::compilation::{ComponentCompilationJob, ViewCompilationUnit, XrefIdAllocator};
use crate::ir::{
    visit_expressions_in_op_list, CreateOp, IrOp, OpArena, SemanticVariable, SemanticVariables,
    UpdateOp, VariableFlags, VariableOp, VisitorContextFlag, XrefId,
};
use crate::output::{IrArrowFunction, OutputExpr, OutputStmt, RestoreViewTarget};

pub fn phase_save_and_restore_view(job: &mut ComponentCompilationJob) {
    let root_xref = job.root.xref;
    let variables = &mut job.variables;
    let xref_ids = &mut job.xref_ids;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        let is_root = unit.xref == root_xref;
        save_and_restore_view_in_unit(unit, is_root, variables, xref_ids);
    }
}

fn save_and_restore_view_in_unit(
    unit: &mut ViewCompilationUnit,
    is_root: bool,
    variables: &mut SemanticVariables,
    xref_ids: &mut XrefIdAllocator,
) {
    let unit_xref = unit.xref;
    unit.for_each_function_mut(|func| {
        if needs_restore_view(is_root, &func.ops) {
            add_save_restore_view_operation(
                unit_xref,
                &mut func.ops,
                RestoreViewTarget::Dynamic(Box::new(OutputExpr::variable(
                    IrArrowFunction::CURRENT_VIEW_NAME,
                ))),
                variables,
                xref_ids,
            );
        }
    });

    let saved_view = variables.add(SemanticVariable::saved_view(unit_xref));
    unit.create.prepend(vec![CreateOp::Variable(VariableOp::new(
        xref_ids.allocate(),
        saved_view,
        OutputExpr::GetCurrentView,
        VariableFlags::NONE,
    ))]);

    for id in unit.create.ids() {
        let op = unit.create.get_mut(id).unwrap();
        if !op.is_listener_like() {
            continue;
        }
        let handler_ops = op.nested_ops_mut().unwrap();
        // Embedded views always need the save/restore view operation.
        if needs_restore_view(is_root, handler_ops) {
            add_save_restore_view_operation(
                unit_xref,
                handler_ops,
                RestoreViewTarget::Static(unit_xref),
                variables,
                xref_ids,
            );
        }
    }
}

/// Whether a listener or arrow function must restore its view (upstream `needsRestoreView`).
fn needs_restore_view(is_root: bool, op_list: &OpArena<UpdateOp>) -> bool {
    // Embedded views always need the save/restore view operation.
    let mut result = !is_root;

    // The root view might also need the operation if the listener references a local reference
    // or a `@let` declaration, because they rely on view-relative indexes.
    if !result {
        visit_expressions_in_op_list(
            op_list,
            &mut |expr, _flags| {
                if matches!(
                    expr,
                    OutputExpr::Reference { .. } | OutputExpr::ContextLetReference { .. }
                ) {
                    result = true;
                }
            },
            VisitorContextFlag::NONE,
        );
    }
    result
}

/// Upstream `addSaveRestoreViewOperation`.
fn add_save_restore_view_operation(
    unit_xref: XrefId,
    op_list: &mut OpArena<UpdateOp>,
    restore_view_target: RestoreViewTarget,
    variables: &mut SemanticVariables,
    xref_ids: &mut XrefIdAllocator,
) {
    let context = variables.add(SemanticVariable::context(unit_xref));
    op_list.prepend(vec![UpdateOp::from_variable(VariableOp::new(
        xref_ids.allocate(),
        context,
        OutputExpr::RestoreView(restore_view_target),
        VariableFlags::NONE,
    ))]);

    // The "restore view" operation in listeners requires a call to `resetView` to reset the
    // context prior to returning from the listener operation. Find any `return` statements in
    // the listener body and wrap them in a call to reset the view.
    op_list.for_each_mut(|_, handler_op| {
        if let UpdateOp::Statement(OutputStmt::ReturnStmt {
            value: Some(value), ..
        }) = handler_op
        {
            let taken = std::mem::take(value);
            *value = OutputExpr::ResetView(Box::new(taken));
        }
    });
}
