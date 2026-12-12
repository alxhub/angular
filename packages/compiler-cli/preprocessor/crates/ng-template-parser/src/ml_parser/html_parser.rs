//! The HTML parser.
//!
//! Port of `@angular/compiler/src/ml_parser/html_parser.ts`.

use super::html_tags::get_html_tag_definition_dyn;
use super::lexer::TokenizeOptions;
use super::parser::{ParseTreeResult, Parser};

/// Upstream `HtmlParser`: a [`Parser`] using the HTML tag definitions.
#[derive(Clone, Copy)]
pub struct HtmlParser {
    parser: Parser,
}

impl Default for HtmlParser {
    fn default() -> Self {
        Self::new()
    }
}

impl HtmlParser {
    pub fn new() -> Self {
        Self {
            parser: Parser::new(get_html_tag_definition_dyn),
        }
    }

    pub fn parse(
        &self,
        source: &str,
        url: &str,
        options: Option<&TokenizeOptions>,
    ) -> ParseTreeResult {
        self.parser.parse(source, url, options)
    }
}
