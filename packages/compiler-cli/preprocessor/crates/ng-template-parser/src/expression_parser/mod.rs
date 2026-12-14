//! Angular expression lexer, AST, and parser (upstream `expression_parser/`).

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod serializer;

pub use ast::*;
pub use lexer::Lexer;
pub use parser::{
    InterpolatedToken, ParseFlags, Parser, SplitInterpolation, TemplateBindingParseResult,
};
