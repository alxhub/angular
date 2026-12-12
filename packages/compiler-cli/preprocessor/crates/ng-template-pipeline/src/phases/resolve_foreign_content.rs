//! Phase: Resolve Foreign Content (upstream `resolve_foreign_content.ts`).
//!
//! Upstream replaces each `ContentOp` of a foreign component with a `TemplateOp` and a variable
//! holding its render function, and passes that variable to the component as a prop. This
//! pipeline's ingest (`ingest_foreign_component`) creates those ops directly, so there is nothing
//! left to resolve here.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/resolve_foreign_content.ts

use crate::compilation::ComponentCompilationJob;

pub fn phase_resolve_foreign_content(_job: &mut ComponentCompilationJob) {}
