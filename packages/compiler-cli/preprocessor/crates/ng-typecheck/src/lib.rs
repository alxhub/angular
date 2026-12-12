// Security policy: `unsafe` is disallowed by default. AI agents and contributors
// MUST NOT introduce new `unsafe` usage without receiving explicit human approval.
#![forbid(unsafe_code)]

//! Template type-checking code generation: a port of `@angular/compiler/src/typecheck/`, which
//! turns a bound template into a type check block (TCB), the TypeScript function whose
//! type-checking reports the template's type errors.
//!
//! https://github.com/angular/angular/tree/78b6c53/packages/compiler/src/typecheck

pub mod api;
pub mod by_address;
pub mod comments;
pub mod expression;
pub mod host_bindings;
pub mod oob;
pub mod ops;
pub mod schema;
pub mod type_check_block;
