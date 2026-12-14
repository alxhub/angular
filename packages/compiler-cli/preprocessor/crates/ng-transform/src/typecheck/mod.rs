//! The implementations of the interfaces the type check block generator (`ng-typecheck`)
//! reports diagnostics through (ports of ngp's `src/diagnostic.ts`, `src/dom_schema_checker.ts`
//! and `src/oob.ts`), and the template checks that run with it (`src/template_semantics.ts` and
//! `src/extended_diagnostics/`).

pub mod diagnostic;
pub mod dom_schema_checker;
pub mod extended_diagnostics;
pub mod oob;
pub mod selectorless;
pub mod tcb;
pub mod tcb_adapter;
pub mod tcb_util;
pub mod template_semantics;
