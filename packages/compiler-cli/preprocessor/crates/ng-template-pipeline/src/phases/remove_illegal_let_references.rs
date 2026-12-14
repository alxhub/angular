//! Phase: Remove Illegal Let References (port of upstream
//! `phases/remove_illegal_let_references.ts`).
//!
//! It's not allowed to access a `@let` declaration before it has been defined. This is enforced
//! already via template type checking, however it can trip some of the assertions in the pipeline.
//! E.g. the naming phase can fail because we resolved the variable here, but the variable doesn't
//! exist anymore because the optimization phase removed it since it's invalid. To avoid surfacing
//! confusing errors to users in the case of template type checking being disabled, this phase
//! replaces such reads with an invalid expression (`ɵɵinvalid()`).

use crate::compilation::ComponentCompilationJob;
use crate::ir::{IrOp, SemanticVariableKind, UpdateOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_remove_illegal_let_references(job: &mut ComponentCompilationJob) {
    let variables = &job.variables;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        for id in unit.update.ids() {
            let Some(UpdateOp::Variable(var)) = unit.update.get(id) else {
                continue;
            };
            let SemanticVariableKind::Identifier { identifier, .. } =
                &variables.get(var.variable).kind
            else {
                continue;
            };
            if !matches!(var.initializer.unwrap_span(), OutputExpr::StoreLet { .. }) {
                continue;
            }
            let name = identifier.clone();

            // Walk back from the declaration (included), invalidating reads of the name.
            let mut current = Some(id);
            while let Some(current_id) = current {
                let op = unit.update.get_mut(current_id).unwrap();
                op.transform_expressions(
                    &mut |expr, _flags| match expr {
                        OutputExpr::LexicalRead(read) if read == name => OutputExpr::Invalid,
                        other => other,
                    },
                    VisitorContextFlag::NONE,
                );
                current = unit.update.prev_id(current_id);
            }
        }
    }
}
