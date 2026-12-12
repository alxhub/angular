//! Whitespace removal.
//!
//! Port of `@angular/compiler/src/ml_parser/html_whitespaces.ts`.
//!
//! Upstream's `WhitespaceVisitor` builds new nodes and can record them in an `originalNodeMap`
//! keyed by node identity; Rust nodes have no identity, so that map is not ported (none of its
//! users are).

use super::ast::{Attribute, Block, Component, Element, Expansion, ExpansionCase, Node, Text};
use super::entities::NGSP_UNICODE;
use super::lexer::is_js_whitespace;
use super::parser::ParseTreeResult;
use super::tokens::{InterpolatedTextToken, Token, TokenType};

pub const PRESERVE_WS_ATTR_NAME: &str = "ngPreserveWhitespaces";

const SKIP_WS_TRIM_TAGS: &[&str] = &["pre", "template", "textarea", "script", "style"];

/// Upstream `WS_CHARS`: equivalent to `\s` with `\u00a0` (non-breaking space) excluded.
fn is_ws_char(c: char) -> bool {
    matches!(
        c,
        ' ' | '\u{C}' | '\n' | '\r' | '\t' | '\u{B}' | '\u{1680}' | '\u{180E}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn has_preserve_whitespaces_attr(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| attr.name == PRESERVE_WS_ATTR_NAME)
}

/// `&ngsp;` is a placeholder for non-removable space
/// `&ngsp;` is converted to the 0xE500 PUA (Private Use Areas) unicode character
/// and later on replaced by a space.
pub fn replace_ngsp(value: &str) -> String {
    // lexer is replacing the &ngsp; pseudo-entity with NGSP_UNICODE
    value.replace(NGSP_UNICODE, " ")
}

/// Upstream `SiblingVisitorContext`.
#[derive(Debug, Clone, Copy)]
pub struct SiblingVisitorContext<'a> {
    pub prev: Option<&'a Node>,
    pub next: Option<&'a Node>,
}

/// This visitor can walk HTML parse tree and remove / trim text nodes using the following rules:
/// - consider spaces, tabs and new lines as whitespace characters;
/// - drop text nodes consisting of whitespace characters only;
/// - for all other text nodes replace consecutive whitespace characters with one space;
/// - convert &ngsp; pseudo-entity to a single space;
///
/// Removal and trimming of whitespaces have positive performance impact (less code to generate
/// while compiling templates, faster view creation). At the same time it can be "destructive"
/// in some cases (whitespaces can influence layout). Because of the potential of breaking layout
/// this visitor is not activated by default in Angular 5 and people need to explicitly opt-in for
/// whitespace removal. The default option for whitespace removal will be revisited in Angular 6
/// and might be changed to "on" by default.
pub struct WhitespaceVisitor {
    /// How many ICU expansions which are currently being visited. ICUs can be nested, so this
    /// tracks the current depth of nesting. If this depth is greater than 0, then this visitor is
    /// currently processing content inside an ICU expansion.
    icu_expansion_depth: usize,
    preserve_significant_whitespace: bool,
    require_context: bool,
}

impl WhitespaceVisitor {
    pub fn new(preserve_significant_whitespace: bool, require_context: bool) -> Self {
        Self {
            icu_expansion_depth: 0,
            preserve_significant_whitespace,
            require_context,
        }
    }

    /// Upstream `ast.visit(visitor, context)` (after the `visit` hook, which only checks that a
    /// context is given when one is required).
    pub fn visit_node(
        &mut self,
        node: &Node,
        context: Option<SiblingVisitorContext<'_>>,
    ) -> Option<Node> {
        // `visitAllWithSiblings` provides context necessary for ICU messages to be handled
        // correctly. Prefer that over calling `html.visitAll` directly on this visitor.
        assert!(
            !(self.require_context && context.is_none()),
            "WhitespaceVisitor requires context. Visit via `visitAllWithSiblings` to get this context."
        );
        match node {
            Node::Element(element) => Some(Node::Element(self.visit_element(element))),
            Node::Text(text) => self.visit_text(text, context).map(Node::Text),
            Node::Comment(_) | Node::LetDeclaration(_) => Some(node.clone()),
            Node::Expansion(expansion) => Some(Node::Expansion(self.visit_expansion(expansion))),
            Node::Block(block) => Some(Node::Block(self.visit_block(block))),
            Node::Component(component) => Some(Node::Component(self.visit_component(component))),
        }
    }

    pub fn visit_element(&mut self, element: &Element) -> Element {
        if SKIP_WS_TRIM_TAGS.contains(&element.name.as_str())
            || has_preserve_whitespaces_attr(&element.attrs)
        {
            // don't descent into elements where we need to preserve whitespaces
            // but still visit all attributes to eliminate one used as a market to preserve WS
            return Element {
                attrs: self.visit_attributes(&element.attrs),
                ..element.clone()
            };
        }

        Element {
            children: visit_all_with_siblings(self, &element.children),
            ..element.clone()
        }
    }

    /// `visitAllWithSiblings(this, attrs)`: `visitAttribute` drops the attribute used as a
    /// marker to preserve whitespace.
    fn visit_attributes(&mut self, attrs: &[Attribute]) -> Vec<Attribute> {
        attrs
            .iter()
            .filter(|attribute| attribute.name != PRESERVE_WS_ATTR_NAME)
            .cloned()
            .collect()
    }

    pub fn visit_text(
        &mut self,
        text: &Text,
        context: Option<SiblingVisitorContext<'_>>,
    ) -> Option<Text> {
        let is_not_blank = text.value.chars().any(|c| !is_ws_char(c));
        let has_expansion_sibling = context.is_some_and(|context| {
            matches!(context.prev, Some(Node::Expansion(_)))
                || matches!(context.next, Some(Node::Expansion(_)))
        });

        // Do not trim whitespace within ICU expansions when preserving significant whitespace.
        // Historically, ICU whitespace was never trimmed and this is really a bug. However fixing
        // it would change message IDs which we can't easily do. Instead we only trim ICU
        // whitespace within ICU expansions when not preserving significant whitespace, which is
        // the new behavior where it most matters.
        let in_icu_expansion = self.icu_expansion_depth > 0;
        if in_icu_expansion && self.preserve_significant_whitespace {
            return Some(text.clone());
        }

        if is_not_blank || has_expansion_sibling {
            // Process the whitespace in the tokens of this Text node
            let mut tokens: Vec<InterpolatedTextToken> = text
                .tokens
                .iter()
                .map(|token| {
                    if token.type_ == TokenType::Text {
                        create_whitespace_processed_text_token(token)
                    } else {
                        token.clone()
                    }
                })
                .collect();

            // Fully trim message when significant whitespace is not preserved.
            if !self.preserve_significant_whitespace && !tokens.is_empty() {
                // The first token should only call `.trimStart()` and the last token
                // should only call `.trimEnd()`, but there might be only one token which
                // needs to call both.
                tokens[0] = trim_leading_whitespace(&tokens[0], context);

                let last = tokens.len() - 1; // Could be the same as the first token.
                tokens[last] = trim_trailing_whitespace(&tokens[last], context);
            }

            // Process the whitespace of the value of this Text node. Also trim the
            // leading/trailing whitespace when we don't need to preserve significant whitespace.
            let processed = process_whitespace(&text.value);
            let value = if self.preserve_significant_whitespace {
                processed
            } else {
                trim_leading_and_trailing_whitespace(&processed, context)
            };
            return Some(Text::new(
                value,
                text.source_span.clone(),
                tokens,
                text.i18n.clone(),
            ));
        }

        None
    }

    pub fn visit_expansion(&mut self, expansion: &Expansion) -> Expansion {
        self.icu_expansion_depth += 1;
        let cases = expansion
            .cases
            .iter()
            .map(|expansion_case| self.visit_expansion_case(expansion_case))
            .collect();
        self.icu_expansion_depth -= 1;

        Expansion {
            cases,
            ..expansion.clone()
        }
    }

    pub fn visit_expansion_case(&mut self, expansion_case: &ExpansionCase) -> ExpansionCase {
        ExpansionCase {
            value: expansion_case.value.clone(),
            expression: visit_all_with_siblings(self, &expansion_case.expression),
            source_span: expansion_case.source_span.clone(),
            value_source_span: expansion_case.value_source_span.clone(),
            exp_source_span: expansion_case.exp_source_span.clone(),
        }
    }

    pub fn visit_block(&mut self, block: &Block) -> Block {
        Block {
            name: block.name.clone(),
            parameters: block.parameters.clone(),
            children: visit_all_with_siblings(self, &block.children),
            source_span: block.source_span.clone(),
            name_span: block.name_span.clone(),
            start_source_span: block.start_source_span.clone(),
            end_source_span: block.end_source_span.clone(),
            // Upstream's `new html.Block(...)` does not pass `i18n` along.
            i18n: None,
        }
    }

    pub fn visit_component(&mut self, node: &Component) -> Component {
        if node
            .tag_name
            .as_deref()
            .is_some_and(|tag_name| SKIP_WS_TRIM_TAGS.contains(&tag_name))
            || has_preserve_whitespaces_attr(&node.attrs)
        {
            // don't descent into elements where we need to preserve whitespaces
            // but still visit all attributes to eliminate one used as a market to preserve WS
            return Component {
                attrs: self.visit_attributes(&node.attrs),
                ..node.clone()
            };
        }

        Component {
            children: visit_all_with_siblings(self, &node.children),
            ..node.clone()
        }
    }
}

fn trim_leading_whitespace(
    token: &InterpolatedTextToken,
    context: Option<SiblingVisitorContext<'_>>,
) -> InterpolatedTextToken {
    if token.type_ != TokenType::Text {
        return token.clone();
    }

    let is_first_token_in_tag = context.is_none_or(|context| context.prev.is_none());
    if !is_first_token_in_tag {
        return token.clone();
    }

    transform_text_token(token, |text| {
        text.trim_start_matches(is_js_whitespace).to_string()
    })
}

fn trim_trailing_whitespace(
    token: &InterpolatedTextToken,
    context: Option<SiblingVisitorContext<'_>>,
) -> InterpolatedTextToken {
    if token.type_ != TokenType::Text {
        return token.clone();
    }

    let is_last_token_in_tag = context.is_none_or(|context| context.next.is_none());
    if !is_last_token_in_tag {
        return token.clone();
    }

    transform_text_token(token, |text| {
        text.trim_end_matches(is_js_whitespace).to_string()
    })
}

fn trim_leading_and_trailing_whitespace(
    text: &str,
    context: Option<SiblingVisitorContext<'_>>,
) -> String {
    let is_first_token_in_tag = context.is_none_or(|context| context.prev.is_none());
    let is_last_token_in_tag = context.is_none_or(|context| context.next.is_none());

    let maybe_trimmed_start = if is_first_token_in_tag {
        text.trim_start_matches(is_js_whitespace)
    } else {
        text
    };
    let maybe_trimmed = if is_last_token_in_tag {
        maybe_trimmed_start.trim_end_matches(is_js_whitespace)
    } else {
        maybe_trimmed_start
    };
    maybe_trimmed.to_string()
}

fn create_whitespace_processed_text_token(token: &Token) -> Token {
    Token::new(
        token.type_,
        vec![process_whitespace(&token.parts[0])],
        token.source_span.clone(),
    )
}

fn transform_text_token(token: &Token, transform: impl Fn(&str) -> String) -> Token {
    // `TextToken` only ever has one part as defined in its type, so we just transform the first
    // element.
    Token::new(
        token.type_,
        vec![transform(&token.parts[0])],
        token.source_span.clone(),
    )
}

/// Upstream `processWhitespace`: `&ngsp;` becomes a space, then runs of two or more whitespace
/// characters become a single space (`WS_REPLACE_REGEXP`).
pub fn process_whitespace(text: &str) -> String {
    let text = replace_ngsp(text);
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !is_ws_char(c) {
            result.push(c);
            continue;
        }
        let mut run = 1;
        while chars.peek().is_some_and(|&next| is_ws_char(next)) {
            run += 1;
            chars.next();
        }
        if run >= 2 {
            result.push(' ');
        } else {
            result.push(c);
        }
    }
    result
}

/// Upstream `removeWhitespaces`.
pub fn remove_whitespaces(
    html_ast_with_errors: ParseTreeResult,
    preserve_significant_whitespace: bool,
) -> ParseTreeResult {
    ParseTreeResult {
        root_nodes: visit_all_with_siblings(
            &mut WhitespaceVisitor::new(preserve_significant_whitespace, true),
            &html_ast_with_errors.root_nodes,
        ),
        errors: html_ast_with_errors.errors,
    }
}

/// Upstream `visitAllWithSiblings`.
pub fn visit_all_with_siblings(visitor: &mut WhitespaceVisitor, nodes: &[Node]) -> Vec<Node> {
    let mut result = Vec::with_capacity(nodes.len());
    for (i, ast) in nodes.iter().enumerate() {
        let context = SiblingVisitorContext {
            prev: i.checked_sub(1).and_then(|prev| nodes.get(prev)),
            next: nodes.get(i + 1),
        };
        if let Some(ast_result) = visitor.visit_node(ast, Some(context)) {
            result.push(ast_result);
        }
    }
    result
}

/// `html.visitAll(visitor, nodes)` with a [`WhitespaceVisitor`] that does not require a context,
/// as `parseTemplate` runs it.
pub fn visit_all(visitor: &mut WhitespaceVisitor, nodes: &[Node]) -> Vec<Node> {
    nodes
        .iter()
        .filter_map(|ast| visitor.visit_node(ast, None))
        .collect()
}
