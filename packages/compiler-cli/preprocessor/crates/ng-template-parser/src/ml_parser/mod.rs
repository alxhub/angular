//! The HTML lexer and parser (upstream `ml_parser/`).

pub mod ast;
pub mod entities;
pub mod html_parser;
pub mod html_tags;
pub mod html_whitespaces;
pub mod lexer;
pub mod parser;
pub mod tags;
pub mod tokens;

pub use ast::{
    Attribute, Block, Comment, Element, Expansion, ExpansionCase, LetDeclaration, Node, Text,
};
pub use html_parser::HtmlParser;
pub use lexer::{tokenize, TokenizeOptions, TokenizeResult};
pub use parser::{ParseTreeError, ParseTreeResult, TreeError};
pub use tokens::{Token, TokenType};
