//! Port of Angular's `packages/compiler/test/shadow_css/*_spec.ts`.
//!
//! One module per upstream spec file; one `#[test]` per upstream `it(...)`.
//! Expected strings are copied verbatim from upstream and are the contract.

mod at_rules_spec;
mod host_and_host_context_spec;
mod keyframes_spec;
mod nesting_spec;
mod ng_deep_spec;
mod process_rules_spec;
mod repeat_groups_spec;
mod shadow_css_spec;
mod utils;
