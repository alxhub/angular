//! Port of `packages/compiler/test/expression_parser/`: the upstream expression parser spec
//! suites, translated `it` by `it` into `#[test]`s, as the contract of the Rust port.

mod utils;

mod ast_spec;
mod lexer_spec;
mod parser_spec;
mod serializer_spec;
