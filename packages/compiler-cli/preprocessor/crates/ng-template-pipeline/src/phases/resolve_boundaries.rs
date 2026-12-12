//! Phase: Resolve Boundaries (port of upstream `phases/resolve_boundaries.ts`).
//!
//! Replaces each [`OutputExpr::BoundaryState`] with a read of the variable holding the state of
//! its boundary (declared by `generate_variables` as `ɵɵgetBoundary(slot)`).

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{IrOp, SemanticVariableKind, VisitorContextFlag, XrefId};
use crate::output::OutputExpr;

pub fn phase_resolve_boundaries(job: &mut ComponentCompilationJob) {
    let variables = &job.variables;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        let mut boundary_to_variable_map: HashMap<XrefId, XrefId> = HashMap::new();
        let mut collect = |op: &dyn Fn() -> Option<(XrefId, XrefId)>| {
            if let Some((boundary, variable)) = op() {
                boundary_to_variable_map.insert(boundary, variable);
            }
        };
        let boundary_of = |var: &crate::ir::VariableOp| match &variables.get(var.variable).kind {
            SemanticVariableKind::BoundaryState { boundary } => Some((*boundary, var.xref)),
            _ => None,
        };
        for func in unit.functions() {
            for op in func.ops.iter() {
                collect(&|| op.as_variable().and_then(boundary_of));
            }
        }
        for op in unit.create.iter() {
            collect(&|| op.as_variable().and_then(boundary_of));
            if let Some(nested) = op.nested_ops() {
                for nested_op in nested.iter() {
                    collect(&|| nested_op.as_variable().and_then(boundary_of));
                }
            }
        }
        for op in unit.update.iter() {
            collect(&|| op.as_variable().and_then(boundary_of));
        }

        unit.transform_ops(
            &mut |expr, _flags| match expr {
                OutputExpr::BoundaryState(boundary) => {
                    match boundary_to_variable_map.get(&boundary) {
                        Some(&xref) => OutputExpr::ReadVariable { xref, name: None },
                        None => panic!("Could not find variable for boundary {}", boundary),
                    }
                }
                other => other,
            },
            VisitorContextFlag::NONE,
        );
    }
}
