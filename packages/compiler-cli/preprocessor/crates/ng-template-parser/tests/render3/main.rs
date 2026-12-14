//! Ports of upstream `packages/compiler/test/render3/*_spec.ts`, translated `it` by `it` into
//! `#[test]`s (`describe` blocks become modules), with their helpers.

#[path = "../expression_parser/utils/mod.rs"]
#[allow(dead_code)]
mod expr_utils;

mod util_expression;
mod view_util;

mod binding_spec;
mod parse_template_options_spec;
mod r3_ast_absolute_span_spec;
mod r3_ast_spans_spec;
mod r3_ast_visitor_spec;
mod r3_template_transform_spec;
