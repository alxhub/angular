//! Phase: Remove Illegal Track References (port of upstream
//! `phases/remove_illegal_track_references.ts`).
//!
//! It's not allowed to access a `@let` declaration or a local reference from within a `track`
//! expression, because the track function is pure and is called outside of any view. After
//! `resolve_names`, such reads are [`OutputExpr::ReadVariable`] expressions in the track
//! expression; they are replaced with [`OutputExpr::Invalid`] (an error is reported during type
//! checking).

use crate::compilation::ComponentCompilationJob;
use crate::ir::{transform_expressions_in_expression, CreateOp, VisitorContextFlag};
use crate::output::OutputExpr;

pub fn phase_remove_illegal_track_references(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_, op| {
            if let CreateOp::RepeaterCreate { track, .. } = op {
                transform_expressions_in_expression(
                    track,
                    &mut |expr, _flags| match expr {
                        OutputExpr::ReadVariable { .. } => OutputExpr::Invalid,
                        other => other,
                    },
                    VisitorContextFlag::NONE,
                );
            }
        });
    }
}
