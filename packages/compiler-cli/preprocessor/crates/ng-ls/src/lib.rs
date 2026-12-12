//! Native Rust Angular Language Service (`ng-ls`), replacing the Node + TS6 prototype in
//! `packages/compiler-cli/preprocessor/language-service` and `ngp-vscode-ng-language-service`.
//!
//! Powered in-process by `ng-transform::incremental`, `ng-typecheck`, `ng-template-parser`, and
//! `oxc_parser`, with a pluggable [`tsgo_backend::TsGoBackend`] targeting TypeScript 7 (`tsgo`).

#![forbid(unsafe_code)]

pub mod attribute_completions;
pub mod compiler_session;
pub mod completions;
pub mod definitions;
pub mod diagnostics;
pub mod document_features;
pub mod hover;
pub mod jsonrpc;
pub mod language_service;
pub mod lsp_types;
pub mod project_manager;
pub mod quick_info_built_ins;
pub mod references_and_rename;
pub mod server;
pub mod signature_help;
pub mod tcb;
pub mod tcb_ast;
pub mod template_target;
pub mod text;
pub mod tsgo_backend;
