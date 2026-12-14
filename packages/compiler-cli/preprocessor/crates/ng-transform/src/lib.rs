// Security policy: `unsafe` is disallowed by default. AI agents and contributors
// MUST NOT introduce new `unsafe` usage without receiving explicit human approval.
#![forbid(unsafe_code)]

pub mod abstract_emitter;
pub mod adapter;
pub mod animations;
pub mod compiler_options;
pub mod component;
pub mod component_dependencies;
pub mod defer;
pub mod dependency_templates;
pub mod diagnostics;
pub mod directive;
pub mod directive_meta;
pub mod factory;
pub mod foreign_component;
pub mod hmr;
pub mod host;
pub mod host_bindings;
pub mod import_manager;
pub mod incremental;
pub mod indexing;
pub mod injectable;
pub mod lowering;
pub mod metadata;
pub mod module;
pub mod partial;
pub mod pipe;
pub mod project;
pub mod remote_scoping;
pub mod source_map;
pub mod transform;
pub mod ts_escape;
pub mod typecheck;
#[cfg(target_arch = "wasm32")]
pub mod wasm;
pub mod xi18n;

pub use ng_shadow_css as shadow_css;

/// CSS selector parsing and matching (upstream `directive_matching.ts`), ported in the template
/// parser crate.
pub use ng_template_parser::directive_matching;

pub use compiler_options::CompilationMode;
pub use transform::{
    transform_component_file, transform_component_file_local_with_options,
    transform_component_file_with_diagnostics, transform_component_file_with_options,
    TcbFileOutput, TcbTemplateTarget, TransformOptions, TransformOutput,
};
