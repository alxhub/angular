// Security policy: `unsafe` is disallowed by default. AI agents and contributors
// MUST NOT introduce new `unsafe` usage without receiving explicit human approval.
#![forbid(unsafe_code)]

pub mod binding_parser;
pub mod chars;
pub mod combined_visitor;
pub mod core;
pub mod directive_matching;
pub mod expression_parser;
pub mod i18n;
pub mod ml_parser;
pub mod parse_util;
pub mod property_mapping;
pub mod render3;
pub mod schema;
pub mod template_preparser;
pub mod util;

/// The Render3 template AST (upstream `render3/r3_ast.ts`).
pub use render3::r3_ast;
/// Upstream `parseTemplate` (`render3/view/template.ts`), producing [`r3_ast`] nodes and the
/// parse errors as data.
pub use render3::view::template::{
    make_binding_parser, parse_template, ParseTemplateOptions, ParsedTemplate, LEADING_TRIVIA_CHARS,
};
