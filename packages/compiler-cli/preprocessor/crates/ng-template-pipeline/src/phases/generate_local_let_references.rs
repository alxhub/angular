//! Phase: Generate Local Let References (port of upstream
//! `phases/generate_local_let_references.ts`).
//!
//! Replaces the `StoreLet` ops with variable ops that can be used to reference the value within
//! the same view.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{SemanticVariable, UpdateOp, VariableFlags, VariableOp};
use crate::output::OutputExpr;

pub fn phase_generate_local_let_references(job: &mut ComponentCompilationJob) {
    let variables = &mut job.variables;
    let xref_ids = &mut job.xref_ids;
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        for id in unit.update.ids() {
            let Some(UpdateOp::StoreLet { .. }) = unit.update.get(id) else {
                continue;
            };
            let Some(UpdateOp::StoreLet {
                target,
                declared_name,
                value,
                source_span,
            }) = unit.update.replace(
                id,
                UpdateOp::Advance {
                    delta: 0,
                    source_span: crate::output::SourceSpan::NONE,
                },
            )
            else {
                unreachable!()
            };
            let variable = variables.add(SemanticVariable::identifier(declared_name, true));
            unit.update.replace(
                id,
                UpdateOp::Variable(VariableOp::new(
                    xref_ids.allocate(),
                    variable,
                    OutputExpr::StoreLet {
                        target,
                        value: Box::new(value),
                    }
                    .with_span(source_span),
                    VariableFlags::NONE,
                )),
            );
        }
    }
}
