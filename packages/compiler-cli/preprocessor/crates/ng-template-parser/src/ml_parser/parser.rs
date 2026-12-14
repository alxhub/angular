//! The HTML tree builder.
//!
//! Port of `@angular/compiler/src/ml_parser/parser.ts`.
//!
//! Upstream adds a container node (element, block, component) to its parent as soon as its start
//! is consumed and keeps mutating it while it is on the container stack. Here the stack owns the
//! open containers, and a container is added to its parent when it is popped; since only the top
//! of the stack receives children, the resulting order is the same.

use std::fmt;
use std::ops::Deref;

use super::ast::{
    Attribute, Block, BlockParameter, Comment, Component, Directive, Element, Expansion,
    ExpansionCase, LetDeclaration, Node, StartTagComment, Text,
};
use super::entities::named_entity;
use super::lexer::{
    combine_surrogates, from_code_point, js_trim, parse_int, tokenize, TokenizeOptions,
};
use super::tags::{
    get_ns_prefix, merge_ns_and_name, split_ns_name, GetTagDefinition, TagDefinition,
};
use super::tokens::{InterpolatedAttributeToken, Token, TokenType};
use crate::parse_util::{ParseError, ParseLocation, ParseSourceSpan};

/// Upstream `TreeError`: a [`ParseError`] reported by the tree builder.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeError {
    pub element_name: Option<String>,
    pub error: ParseError,
}

impl TreeError {
    pub fn create(
        element_name: Option<String>,
        span: ParseSourceSpan,
        msg: impl Into<String>,
    ) -> Self {
        Self {
            element_name,
            error: ParseError::new(span, msg),
        }
    }
}

impl Deref for TreeError {
    type Target = ParseError;

    fn deref(&self) -> &ParseError {
        &self.error
    }
}

/// An error of [`ParseTreeResult::errors`]: upstream's `ParseError[]` holds both the lexer's
/// `ParseError`s and the tree builder's `TreeError`s (a `ParseError` subclass).
#[derive(Debug, Clone, PartialEq)]
pub enum ParseTreeError {
    /// An error reported by the lexer.
    Tokenizer(ParseError),
    /// An error reported by the tree builder.
    Tree(TreeError),
}

impl ParseTreeError {
    /// The underlying [`ParseError`].
    pub fn parse_error(&self) -> &ParseError {
        match self {
            ParseTreeError::Tokenizer(error) => error,
            ParseTreeError::Tree(error) => &error.error,
        }
    }

    /// Converts into the underlying [`ParseError`].
    pub fn into_parse_error(self) -> ParseError {
        match self {
            ParseTreeError::Tokenizer(error) => error,
            ParseTreeError::Tree(error) => error.error,
        }
    }
}

impl Deref for ParseTreeError {
    type Target = ParseError;

    fn deref(&self) -> &ParseError {
        self.parse_error()
    }
}

impl fmt::Display for ParseTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.parse_error().fmt(f)
    }
}

/// Upstream `ParseTreeResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct ParseTreeResult {
    pub root_nodes: Vec<Node>,
    pub errors: Vec<ParseTreeError>,
}

/// Upstream `Parser`.
#[derive(Clone, Copy)]
pub struct Parser {
    pub get_tag_definition: GetTagDefinition,
}

impl Parser {
    pub fn new(get_tag_definition: GetTagDefinition) -> Self {
        Self { get_tag_definition }
    }

    pub fn parse(
        &self,
        source: &str,
        url: &str,
        options: Option<&TokenizeOptions>,
    ) -> ParseTreeResult {
        let default_options = TokenizeOptions::default();
        let tokenize_result = tokenize(
            source,
            url,
            self.get_tag_definition,
            options.unwrap_or(&default_options),
        );
        let mut parser = TreeBuilder::new(tokenize_result.tokens, self.get_tag_definition);
        parser.build();
        let mut errors: Vec<ParseTreeError> = tokenize_result
            .errors
            .into_iter()
            .map(ParseTreeError::Tokenizer)
            .collect();
        errors.extend(parser.errors.into_iter().map(ParseTreeError::Tree));
        ParseTreeResult {
            root_nodes: parser.root_nodes,
            errors,
        }
    }
}

/// Nodes that can contain other nodes (upstream `NodeContainer`).
#[derive(Debug)]
enum NodeContainer {
    Element(Element),
    Block(Block),
    Component(Component),
}

/// Upstream `NodeContainerConstructor`, the `expectedType` of `_popContainer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NodeContainerType {
    Element,
    Block,
    Component,
}

impl NodeContainer {
    fn container_type(&self) -> NodeContainerType {
        match self {
            NodeContainer::Element(_) => NodeContainerType::Element,
            NodeContainer::Block(_) => NodeContainerType::Block,
            NodeContainer::Component(_) => NodeContainerType::Component,
        }
    }

    fn children(&self) -> &Vec<Node> {
        match self {
            NodeContainer::Element(n) => &n.children,
            NodeContainer::Block(n) => &n.children,
            NodeContainer::Component(n) => &n.children,
        }
    }

    fn children_mut(&mut self) -> &mut Vec<Node> {
        match self {
            NodeContainer::Element(n) => &mut n.children,
            NodeContainer::Block(n) => &mut n.children,
            NodeContainer::Component(n) => &mut n.children,
        }
    }

    /// `node instanceof html.Component ? node.fullName : node.name`.
    fn name(&self) -> &str {
        match self {
            NodeContainer::Element(n) => &n.name,
            NodeContainer::Block(n) => &n.name,
            NodeContainer::Component(n) => &n.full_name,
        }
    }

    fn set_end_source_span(&mut self, end_source_span: Option<ParseSourceSpan>) {
        let (source_span, end) = match self {
            NodeContainer::Element(n) => (&mut n.source_span, &mut n.end_source_span),
            NodeContainer::Block(n) => (&mut n.source_span, &mut n.end_source_span),
            NodeContainer::Component(n) => (&mut n.source_span, &mut n.end_source_span),
        };
        if let Some(end_source_span) = &end_source_span {
            source_span.end = end_source_span.end.clone();
        }
        *end = end_source_span;
    }

    fn into_node(self) -> Node {
        match self {
            NodeContainer::Element(n) => Node::Element(n),
            NodeContainer::Block(n) => Node::Block(n),
            NodeContainer::Component(n) => Node::Component(n),
        }
    }
}

/// An `html.Element | html.Component` on the container stack (`_getClosestElementLikeParent`).
enum ElementLike<'n> {
    Element(&'n Element),
    Component(&'n Component),
}

/// Upstream `_TreeBuilder`.
struct TreeBuilder {
    tokens: Vec<Token>,
    index: usize,
    container_stack: Vec<NodeContainer>,
    tag_definition_resolver: GetTagDefinition,

    root_nodes: Vec<Node>,
    errors: Vec<TreeError>,
}

impl TreeBuilder {
    fn new(tokens: Vec<Token>, tag_definition_resolver: GetTagDefinition) -> Self {
        Self {
            tokens,
            index: 0,
            container_stack: Vec::new(),
            tag_definition_resolver,
            root_nodes: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// Upstream `_peek`.
    fn peek(&self) -> &Token {
        &self.tokens[self.index]
    }

    fn peek_type(&self) -> TokenType {
        self.peek().type_
    }

    fn build(&mut self) {
        while self.peek_type() != TokenType::Eof {
            match self.peek_type() {
                TokenType::TagOpenStart | TokenType::IncompleteTagOpen => {
                    let token = self.advance();
                    self.consume_element_start_tag(token);
                }
                TokenType::TagClose => {
                    let token = self.advance();
                    self.consume_element_end_tag(token);
                }
                TokenType::CdataStart => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_cdata(token);
                }
                TokenType::CommentStart => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_comment(token);
                }
                TokenType::Text | TokenType::RawText | TokenType::EscapableRawText => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_text(token);
                }
                TokenType::ExpansionFormStart => {
                    let token = self.advance();
                    self.consume_expansion(token);
                }
                TokenType::BlockOpenStart => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_block_open(token);
                }
                TokenType::BlockClose => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_block_close(token);
                }
                TokenType::IncompleteBlockOpen => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_incomplete_block(token);
                }
                TokenType::LetStart => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_let(token);
                }
                TokenType::IncompleteLet => {
                    self.close_void_element();
                    let token = self.advance();
                    self.consume_incomplete_let(token);
                }
                TokenType::ComponentOpenStart | TokenType::IncompleteComponentOpen => {
                    let token = self.advance();
                    self.consume_component_start_tag(token);
                }
                TokenType::ComponentClose => {
                    let token = self.advance();
                    self.consume_component_end_tag(token);
                }
                _ => {
                    // Skip all other tokens...
                    self.advance();
                }
            }
        }

        for leftover_container in &self.container_stack {
            // Unlike HTML elements, blocks aren't closed implicitly by the end of the file.
            if let NodeContainer::Block(block) = leftover_container {
                self.errors.push(TreeError::create(
                    Some(block.name.clone()),
                    block.source_span.clone(),
                    format!("Unclosed block \"{}\"", block.name),
                ));
            }
        }
        while !self.container_stack.is_empty() {
            self.pop_and_attach();
        }
    }

    fn advance(&mut self) -> Token {
        let prev = self.tokens[self.index].clone();
        if self.index < self.tokens.len() - 1 {
            // Note: there is always an EOF token at the end
            self.index += 1;
        }
        prev
    }

    fn advance_if(&mut self, type_: TokenType) -> Option<Token> {
        if self.peek_type() == type_ {
            return Some(self.advance());
        }
        None
    }

    fn consume_cdata(&mut self, _start_token: Token) {
        let token = self.advance();
        self.consume_text(token);
        self.advance_if(TokenType::CdataEnd);
    }

    fn consume_comment(&mut self, token: Token) {
        let text = self.advance_if(TokenType::RawText);
        let end_token = self.advance_if(TokenType::CommentEnd);
        let value = text.map(|text| js_trim(&text.parts[0]).to_string());
        let source_span = match end_token {
            None => token.source_span,
            Some(end_token) => ParseSourceSpan::with_full_start(
                token.source_span.start,
                end_token.source_span.end,
                token.source_span.full_start,
                None,
            ),
        };
        self.add_to_parent(Node::Comment(Comment { value, source_span }));
    }

    fn consume_expansion(&mut self, token: Token) {
        let switch_value = self.advance();

        let type_ = self.advance();
        let mut cases: Vec<ExpansionCase> = Vec::new();

        // read =
        while self.peek_type() == TokenType::ExpansionCaseValue {
            let Some(exp_case) = self.parse_expansion_case() else {
                return; // error
            };
            cases.push(exp_case);
        }

        // read the final }
        if self.peek_type() != TokenType::ExpansionFormEnd {
            self.errors.push(TreeError::create(
                None,
                self.peek().source_span.clone(),
                "Invalid ICU message. Missing '}'.",
            ));
            return;
        }
        let source_span = ParseSourceSpan::with_full_start(
            token.source_span.start,
            self.peek().source_span.end.clone(),
            token.source_span.full_start,
            None,
        );
        self.add_to_parent(Node::Expansion(Expansion {
            switch_value: switch_value.parts[0].clone(),
            type_: type_.parts[0].clone(),
            cases,
            source_span,
            switch_value_source_span: switch_value.source_span,
            i18n: None,
        }));

        self.advance();
    }

    fn parse_expansion_case(&mut self) -> Option<ExpansionCase> {
        let value = self.advance();

        // read {
        if self.peek_type() != TokenType::ExpansionCaseExpStart {
            self.errors.push(TreeError::create(
                None,
                self.peek().source_span.clone(),
                "Invalid ICU message. Missing '{'.",
            ));
            return None;
        }

        // read until }
        let start = self.advance();

        let mut exp = self.collect_expansion_exp_tokens(&start)?;

        let end = self.advance();
        exp.push(Token::new(
            TokenType::Eof,
            Vec::new(),
            end.source_span.clone(),
        ));

        // parse everything in between { and }
        let mut expansion_case_parser = TreeBuilder::new(exp, self.tag_definition_resolver);
        expansion_case_parser.build();
        if !expansion_case_parser.errors.is_empty() {
            self.errors.append(&mut expansion_case_parser.errors);
            return None;
        }

        let source_span = ParseSourceSpan::with_full_start(
            value.source_span.start.clone(),
            end.source_span.end.clone(),
            value.source_span.full_start.clone(),
            None,
        );
        let exp_source_span = ParseSourceSpan::with_full_start(
            start.source_span.start,
            end.source_span.end,
            start.source_span.full_start,
            None,
        );
        Some(ExpansionCase {
            value: value.parts[0].clone(),
            expression: expansion_case_parser.root_nodes,
            source_span,
            value_source_span: value.source_span,
            exp_source_span,
        })
    }

    fn collect_expansion_exp_tokens(&mut self, start: &Token) -> Option<Vec<Token>> {
        let mut exp: Vec<Token> = Vec::new();
        let mut expansion_form_stack = vec![TokenType::ExpansionCaseExpStart];

        loop {
            if self.peek_type() == TokenType::ExpansionFormStart
                || self.peek_type() == TokenType::ExpansionCaseExpStart
            {
                expansion_form_stack.push(self.peek_type());
            }

            if self.peek_type() == TokenType::ExpansionCaseExpEnd {
                if last_on_stack(&expansion_form_stack, TokenType::ExpansionCaseExpStart) {
                    expansion_form_stack.pop();
                    if expansion_form_stack.is_empty() {
                        return Some(exp);
                    }
                } else {
                    self.errors.push(TreeError::create(
                        None,
                        start.source_span.clone(),
                        "Invalid ICU message. Missing '}'.",
                    ));
                    return None;
                }
            }

            if self.peek_type() == TokenType::ExpansionFormEnd {
                if last_on_stack(&expansion_form_stack, TokenType::ExpansionFormStart) {
                    expansion_form_stack.pop();
                } else {
                    self.errors.push(TreeError::create(
                        None,
                        start.source_span.clone(),
                        "Invalid ICU message. Missing '}'.",
                    ));
                    return None;
                }
            }

            if self.peek_type() == TokenType::Eof {
                self.errors.push(TreeError::create(
                    None,
                    start.source_span.clone(),
                    "Invalid ICU message. Missing '}'.",
                ));
                return None;
            }

            exp.push(self.advance());
        }
    }

    fn consume_text(&mut self, token: Token) {
        let start_span = token.source_span.clone();
        let mut text = token.parts[0].clone();
        let mut first_token = token;
        if text.starts_with('\n') {
            let ignore_first_lf = self.get_container().is_some_and(|parent| {
                parent.children().is_empty()
                    && self
                        .get_tag_definition_of_container(parent)
                        .is_some_and(|def| def.ignore_first_lf())
            });
            if ignore_first_lf {
                text = text[1..].to_string();
                first_token = Token::new(
                    first_token.type_,
                    vec![text.clone()],
                    first_token.source_span,
                );
            }
        }
        let mut end_span = first_token.source_span.clone();
        let mut tokens = vec![first_token];

        while self.peek_type() == TokenType::Interpolation
            || self.peek_type() == TokenType::Text
            || self.peek_type() == TokenType::EncodedEntity
        {
            let token = self.advance();
            if token.type_ == TokenType::Interpolation {
                // For backward compatibility we decode HTML entities that appear in interpolation
                // expressions. This is arguably a bug, but it could be a considerable breaking
                // change to fix it. It should be addressed in a larger project to refactor the
                // entire parser/lexer chain after View Engine has been removed.
                text.push_str(&decode_entities(&token.parts.concat()));
            } else if token.type_ == TokenType::EncodedEntity {
                text.push_str(&token.parts[0]);
            } else {
                text.push_str(&token.parts.concat());
            }
            end_span = token.source_span.clone();
            tokens.push(token);
        }

        if !text.is_empty() {
            self.add_to_parent(Node::Text(Text::new(
                text,
                ParseSourceSpan::with_full_start(
                    start_span.start,
                    end_span.end,
                    start_span.full_start,
                    start_span.details,
                ),
                tokens,
                None,
            )));
        }
    }

    fn close_void_element(&mut self) {
        let is_void = self
            .get_container()
            .and_then(|el| self.get_tag_definition_of_container(el))
            .is_some_and(|def| def.is_void());
        if is_void {
            self.pop_and_attach();
        }
    }

    fn consume_element_start_tag(&mut self, start_tag_token: Token) {
        let mut attrs: Vec<Attribute> = Vec::new();
        let mut directives: Vec<Directive> = Vec::new();
        let mut comments: Vec<StartTagComment> = Vec::new();
        self.consume_attributes_and_directives(&mut attrs, &mut directives, &mut comments);

        let full_name =
            self.get_element_full_name(&start_tag_token, self.get_closest_element_like_parent());
        let tag_def = self.get_tag_definition(&full_name);
        let mut self_closing = false;
        // Note: There could have been a tokenizer error
        // so that we don't get a token for the end tag...
        if self.peek_type() == TokenType::TagOpenEndVoid {
            self.advance();
            self_closing = true;
            if !(tag_def.can_self_close()
                || get_ns_prefix(Some(&full_name)).is_ok_and(|prefix| prefix.is_some())
                || tag_def.is_void())
            {
                self.errors.push(TreeError::create(
                    Some(full_name.clone()),
                    start_tag_token.source_span.clone(),
                    format!(
                        "Only void, custom and foreign elements can be self closed \"{}\"",
                        start_tag_token.parts[1]
                    ),
                ));
            }
        } else if self.peek_type() == TokenType::TagOpenEnd {
            self.advance();
            self_closing = false;
        }
        let end = self.peek().source_span.full_start.clone();
        let span = ParseSourceSpan::with_full_start(
            start_tag_token.source_span.start.clone(),
            end.clone(),
            start_tag_token.source_span.full_start.clone(),
            None,
        );
        // Create a separate `startSpan` because `span` will be modified when there is an `end`
        // span.
        let start_span = ParseSourceSpan::with_full_start(
            start_tag_token.source_span.start.clone(),
            end,
            start_tag_token.source_span.full_start.clone(),
            None,
        );
        let el = Element {
            name: full_name.clone(),
            attrs,
            directives,
            children: Vec::new(),
            is_self_closing: self_closing,
            source_span: span.clone(),
            start_source_span: start_span,
            end_source_span: None,
            is_void: tag_def.is_void(),
            i18n: None,
            comments,
        };
        let is_closed_by_child = self
            .get_container()
            .and_then(|parent| self.get_tag_definition_of_container(parent))
            .is_some_and(|def| def.is_closed_by_child(&el.name));
        self.push_container(NodeContainer::Element(el), is_closed_by_child);

        if self_closing {
            // Elements that are self-closed have their `endSourceSpan` set to the full span, as
            // the element start tag also represents the end tag.
            self.pop_container(Some(&full_name), NodeContainerType::Element, Some(span));
        } else if start_tag_token.type_ == TokenType::IncompleteTagOpen {
            // We already know the opening tag is not complete, so it is unlikely it has a
            // corresponding close tag. Let's optimistically parse it as a full element and emit
            // an error.
            self.pop_container(Some(&full_name), NodeContainerType::Element, None);
            self.errors.push(TreeError::create(
                Some(full_name.clone()),
                span,
                format!("Opening tag \"{full_name}\" not terminated."),
            ));
        }
    }

    fn consume_component_start_tag(&mut self, start_token: Token) {
        let component_name = start_token.parts[0].clone();
        let mut attrs: Vec<Attribute> = Vec::new();
        let mut directives: Vec<Directive> = Vec::new();
        let mut comments: Vec<StartTagComment> = Vec::new();
        self.consume_attributes_and_directives(&mut attrs, &mut directives, &mut comments);

        let closest_element = self.get_closest_element_like_parent();
        let tag_name = self.get_component_tag_name(&start_token, closest_element);
        let closest_element = self.get_closest_element_like_parent();
        let full_name = self.get_component_full_name(&start_token, closest_element);
        let self_closing = self.peek_type() == TokenType::ComponentOpenEndVoid;
        self.advance();

        let end = self.peek().source_span.full_start.clone();
        let span = ParseSourceSpan::with_full_start(
            start_token.source_span.start.clone(),
            end.clone(),
            start_token.source_span.full_start.clone(),
            None,
        );
        let start_span = ParseSourceSpan::with_full_start(
            start_token.source_span.start.clone(),
            end,
            start_token.source_span.full_start.clone(),
            None,
        );
        let node = Component {
            component_name,
            tag_name,
            full_name: full_name.clone(),
            attrs,
            directives,
            children: Vec::new(),
            is_self_closing: self_closing,
            source_span: span.clone(),
            start_source_span: start_span,
            end_source_span: None,
            i18n: None,
            comments,
        };
        let is_closed_by_child = match (&node.tag_name, self.get_container()) {
            (Some(tag_name), Some(parent)) => self
                .get_tag_definition_of_container(parent)
                .is_some_and(|def| def.is_closed_by_child(tag_name)),
            _ => false,
        };
        self.push_container(NodeContainer::Component(node), is_closed_by_child);

        if self_closing {
            self.pop_container(Some(&full_name), NodeContainerType::Component, Some(span));
        } else if start_token.type_ == TokenType::IncompleteComponentOpen {
            self.pop_container(Some(&full_name), NodeContainerType::Component, None);
            self.errors.push(TreeError::create(
                Some(full_name.clone()),
                span,
                format!("Opening tag \"{full_name}\" not terminated."),
            ));
        }
    }

    fn consume_attributes_and_directives(
        &mut self,
        attributes_result: &mut Vec<Attribute>,
        directives_result: &mut Vec<Directive>,
        comments_result: &mut Vec<StartTagComment>,
    ) {
        while self.peek_type() == TokenType::AttrName
            || self.peek_type() == TokenType::DirectiveName
            || self.peek_type() == TokenType::InElementComment
        {
            if self.peek_type() == TokenType::DirectiveName {
                let name_token = self.peek().clone();
                directives_result.push(self.consume_directive(name_token));
            } else if self.peek_type() == TokenType::AttrName {
                let attr_name = self.advance();
                attributes_result.push(self.consume_attr(attr_name));
            } else {
                let comment_token = self.advance();
                let mut parts = comment_token.parts.into_iter();
                comments_result.push(StartTagComment {
                    value: parts.next().unwrap_or_default(),
                    type_: parts.next().unwrap_or_default(),
                    source_span: comment_token.source_span,
                });
            }
        }
    }

    fn consume_component_end_tag(&mut self, end_token: Token) {
        let full_name =
            self.get_component_full_name(&end_token, self.get_closest_element_like_parent());

        if !self.pop_container(
            Some(&full_name),
            NodeContainerType::Component,
            Some(end_token.source_span.clone()),
        ) {
            let suffix = match self.container_stack.last() {
                Some(NodeContainer::Component(container))
                    if container.component_name == end_token.parts[0] =>
                {
                    format!(", did you mean \"{}\"?", container.full_name)
                }
                _ => ". It may happen when the tag has already been closed by another tag."
                    .to_string(),
            };

            let err_msg = format!("Unexpected closing tag \"{full_name}\"{suffix}");
            self.errors.push(TreeError::create(
                Some(full_name),
                end_token.source_span,
                err_msg,
            ));
        }
    }

    /// Upstream `_getTagDefinition` with a tag name.
    fn get_tag_definition(&self, name: &str) -> &'static dyn TagDefinition {
        (self.tag_definition_resolver)(name)
    }

    /// Upstream `_getTagDefinition` with a node.
    fn get_tag_definition_of_container(
        &self,
        node: &NodeContainer,
    ) -> Option<&'static dyn TagDefinition> {
        match node {
            NodeContainer::Element(el) => Some((self.tag_definition_resolver)(&el.name)),
            NodeContainer::Component(component) => component
                .tag_name
                .as_deref()
                .map(|tag_name| (self.tag_definition_resolver)(tag_name)),
            NodeContainer::Block(_) => None,
        }
    }

    fn push_container(&mut self, node: NodeContainer, is_closed_by_child: bool) {
        if is_closed_by_child {
            self.pop_and_attach();
        }

        self.container_stack.push(node);
    }

    /// Pops the top of the container stack and adds it to its parent (upstream adds it when it
    /// is pushed).
    fn pop_and_attach(&mut self) {
        if let Some(node) = self.container_stack.pop() {
            self.add_to_parent(node.into_node());
        }
    }

    fn consume_element_end_tag(&mut self, end_tag_token: Token) {
        let full_name =
            self.get_element_full_name(&end_tag_token, self.get_closest_element_like_parent());

        if self.get_tag_definition(&full_name).is_void() {
            self.errors.push(TreeError::create(
                Some(full_name),
                end_tag_token.source_span.clone(),
                format!(
                    "Void elements do not have end tags \"{}\"",
                    end_tag_token.parts[1]
                ),
            ));
        } else if !self.pop_container(
            Some(&full_name),
            NodeContainerType::Element,
            Some(end_tag_token.source_span.clone()),
        ) {
            let err_msg = format!(
                "Unexpected closing tag \"{full_name}\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags"
            );
            self.errors.push(TreeError::create(
                Some(full_name),
                end_tag_token.source_span,
                err_msg,
            ));
        }
    }

    /// Closes the nearest element with the tag name `expected_name` in the parse tree.
    /// `end_source_span` is the span of the closing tag, or `None` if the element does
    /// not have a closing tag (for example, this happens when an incomplete
    /// opening tag is recovered).
    fn pop_container(
        &mut self,
        expected_name: Option<&str>,
        expected_type: NodeContainerType,
        end_source_span: Option<ParseSourceSpan>,
    ) -> bool {
        let mut unexpected_close_tag_detected = false;
        for stack_index in (0..self.container_stack.len()).rev() {
            let node = &self.container_stack[stack_index];

            if (expected_name.is_none() || expected_name == Some(node.name()))
                && node.container_type() == expected_type
            {
                // Record the parse span with the element that is being closed. Any elements that
                // are removed from the element stack at this point are closed implicitly, so they
                // won't get an end source span (as there is no explicit closing element).
                self.container_stack[stack_index].set_end_source_span(end_source_span);
                while self.container_stack.len() > stack_index {
                    self.pop_and_attach();
                }
                return !unexpected_close_tag_detected;
            }

            // Blocks and most elements are not self closing.
            if matches!(node, NodeContainer::Block(_))
                || !self
                    .get_tag_definition_of_container(node)
                    .is_some_and(|def| def.closed_by_parent())
            {
                // Note that we encountered an unexpected close tag but continue processing the
                // element stack so we can assign an `endSourceSpan` if there is a corresponding
                // start tag for this end tag in the stack.
                unexpected_close_tag_detected = true;
            }
        }
        false
    }

    fn consume_attr(&mut self, attr_name: Token) -> Attribute {
        let full_name = merge_ns_and_name(&attr_name.parts[0], &attr_name.parts[1]);
        if attr_name.parts[0].is_empty() && attr_name.parts[1].starts_with(':') {
            self.errors.push(TreeError::create(
                Some(attr_name.parts[1].clone()),
                attr_name.source_span.clone(),
                format!(
                    "Invalid attribute name '{}'. Attribute names cannot start with a colon.",
                    attr_name.parts[1]
                ),
            ));
        }
        let mut attr_end = attr_name.source_span.end.clone();

        // Consume any quote
        if self.peek_type() == TokenType::AttrQuote {
            self.advance();
        }

        // Consume the attribute value
        let mut value = String::new();
        let mut value_tokens: Vec<InterpolatedAttributeToken> = Vec::new();
        let mut value_start_span: Option<ParseSourceSpan> = None;
        let mut value_end: Option<ParseLocation> = None;
        if self.peek_type() == TokenType::AttrValueText {
            value_start_span = Some(self.peek().source_span.clone());
            value_end = Some(self.peek().source_span.end.clone());
            while self.peek_type() == TokenType::AttrValueText
                || self.peek_type() == TokenType::AttrValueInterpolation
                || self.peek_type() == TokenType::EncodedEntity
            {
                let value_token = self.advance();
                if value_token.type_ == TokenType::AttrValueInterpolation {
                    // For backward compatibility we decode HTML entities that appear in
                    // interpolation expressions. This is arguably a bug, but it could be a
                    // considerable breaking change to fix it. It should be addressed in a larger
                    // project to refactor the entire parser/lexer chain after View Engine has
                    // been removed.
                    value.push_str(&decode_entities(&value_token.parts.concat()));
                } else if value_token.type_ == TokenType::EncodedEntity {
                    value.push_str(&value_token.parts[0]);
                } else {
                    value.push_str(&value_token.parts.concat());
                }
                attr_end = value_token.source_span.end.clone();
                value_end = Some(attr_end.clone());
                value_tokens.push(value_token);
            }
        }

        // Consume any quote
        if self.peek_type() == TokenType::AttrQuote {
            let quote_token = self.advance();
            attr_end = quote_token.source_span.end;
        }

        let value_span = match (value_start_span, value_end) {
            (Some(value_start_span), Some(value_end)) => Some(ParseSourceSpan::with_full_start(
                value_start_span.start,
                value_end,
                value_start_span.full_start,
                None,
            )),
            _ => None,
        };
        Attribute {
            name: full_name,
            value,
            source_span: ParseSourceSpan::with_full_start(
                attr_name.source_span.start.clone(),
                attr_end,
                attr_name.source_span.full_start.clone(),
                None,
            ),
            key_span: Some(attr_name.source_span),
            value_span,
            value_tokens: if value_tokens.is_empty() {
                None
            } else {
                Some(value_tokens)
            },
            i18n: None,
        }
    }

    fn consume_directive(&mut self, name_token: Token) -> Directive {
        let mut attributes: Vec<Attribute> = Vec::new();
        let mut start_source_span_end = name_token.source_span.end.clone();
        let mut end_source_span: Option<ParseSourceSpan> = None;
        self.advance();

        if self.peek_type() == TokenType::DirectiveOpen {
            // Capture the opening token in the start span.
            start_source_span_end = self.peek().source_span.end.clone();
            self.advance();

            while self.peek_type() == TokenType::AttrName {
                let attr_name = self.advance();
                attributes.push(self.consume_attr(attr_name));
            }

            if self.peek_type() == TokenType::DirectiveClose {
                end_source_span = Some(self.peek().source_span.clone());
                self.advance();
            } else {
                self.errors.push(TreeError::create(
                    None,
                    name_token.source_span.clone(),
                    "Unterminated directive definition",
                ));
            }
        }

        let start_source_span = ParseSourceSpan::with_full_start(
            name_token.source_span.start.clone(),
            start_source_span_end,
            name_token.source_span.full_start.clone(),
            None,
        );

        let source_span = ParseSourceSpan::with_full_start(
            start_source_span.start.clone(),
            match &end_source_span {
                None => name_token.source_span.end.clone(),
                Some(end_source_span) => end_source_span.end.clone(),
            },
            start_source_span.full_start.clone(),
            None,
        );

        Directive {
            name: name_token.parts[0].clone(),
            attrs: attributes,
            source_span,
            start_source_span,
            end_source_span,
        }
    }

    fn consume_block_open(&mut self, token: Token) {
        let mut parameters: Vec<BlockParameter> = Vec::new();

        while self.peek_type() == TokenType::BlockParameter {
            let param_token = self.advance();
            parameters.push(BlockParameter {
                expression: param_token.parts[0].clone(),
                source_span: param_token.source_span,
            });
        }

        if self.peek_type() == TokenType::BlockOpenEnd {
            self.advance();
        }

        let end = self.peek().source_span.full_start.clone();
        let span = ParseSourceSpan::with_full_start(
            token.source_span.start.clone(),
            end.clone(),
            token.source_span.full_start.clone(),
            None,
        );
        // Create a separate `startSpan` because `span` will be modified when there is an `end`
        // span.
        let start_span = ParseSourceSpan::with_full_start(
            token.source_span.start.clone(),
            end,
            token.source_span.full_start.clone(),
            None,
        );
        let block = Block {
            name: token.parts[0].clone(),
            parameters,
            children: Vec::new(),
            source_span: span,
            name_span: token.source_span,
            start_source_span: start_span,
            end_source_span: None,
            i18n: None,
        };
        self.push_container(NodeContainer::Block(block), false);
    }

    fn consume_block_close(&mut self, token: Token) {
        let initial_stack_length = self.container_stack.len();
        let top_node_name = self
            .container_stack
            .last()
            .map(|top_node| top_node.name().to_string());
        if !self.pop_container(
            None,
            NodeContainerType::Block,
            Some(token.source_span.clone()),
        ) {
            if self.container_stack.len() < initial_stack_length {
                let node_name = top_node_name.unwrap_or_default();
                self.errors.push(TreeError::create(
                    None,
                    token.source_span,
                    format!(
                        "Unexpected closing block. The block may have been closed earlier. Did you forget to close the <{node_name}> element? If you meant to write the `}}` character, you should use the \"&#125;\" HTML entity instead."
                    ),
                ));
                return;
            }

            self.errors.push(TreeError::create(
                None,
                token.source_span,
                "Unexpected closing block. The block may have been closed earlier. If you meant to write the `}` character, you should use the \"&#125;\" HTML entity instead.",
            ));
        }
    }

    fn consume_incomplete_block(&mut self, token: Token) {
        let mut parameters: Vec<BlockParameter> = Vec::new();

        while self.peek_type() == TokenType::BlockParameter {
            let param_token = self.advance();
            parameters.push(BlockParameter {
                expression: param_token.parts[0].clone(),
                source_span: param_token.source_span,
            });
        }

        let end = self.peek().source_span.full_start.clone();
        let span = ParseSourceSpan::with_full_start(
            token.source_span.start.clone(),
            end.clone(),
            token.source_span.full_start.clone(),
            None,
        );
        // Create a separate `startSpan` because `span` will be modified when there is an `end`
        // span.
        let start_span = ParseSourceSpan::with_full_start(
            token.source_span.start.clone(),
            end,
            token.source_span.full_start.clone(),
            None,
        );
        let name = token.parts[0].clone();
        let block = Block {
            name: name.clone(),
            parameters,
            children: Vec::new(),
            source_span: span.clone(),
            name_span: token.source_span,
            start_source_span: start_span,
            end_source_span: None,
            i18n: None,
        };
        self.push_container(NodeContainer::Block(block), false);

        // Incomplete blocks don't have children so we close them immediately and report an
        // error.
        self.pop_container(None, NodeContainerType::Block, None);

        self.errors.push(TreeError::create(
            Some(name.clone()),
            span,
            format!(
                "Incomplete block \"{name}\". If you meant to write the @ character, you should use the \"&#64;\" HTML entity instead."
            ),
        ));
    }

    fn consume_let(&mut self, start_token: Token) {
        let name = start_token.parts[0].clone();

        if self.peek_type() != TokenType::LetValue {
            self.errors.push(TreeError::create(
                Some(start_token.parts[0].clone()),
                start_token.source_span,
                format!("Invalid @let declaration \"{name}\". Declaration must have a value."),
            ));
            return;
        }
        let value_token = self.advance();

        if self.peek_type() != TokenType::LetEnd {
            self.errors.push(TreeError::create(
                Some(start_token.parts[0].clone()),
                start_token.source_span,
                format!(
                    "Unterminated @let declaration \"{name}\". Declaration must be terminated with a semicolon."
                ),
            ));
            return;
        }
        let end_token = self.advance();

        let end = end_token.source_span.end;
        let span = ParseSourceSpan::with_full_start(
            start_token.source_span.start.clone(),
            end,
            start_token.source_span.full_start.clone(),
            None,
        );

        // The start token usually captures the `@let`. Construct a name span by
        // offsetting the start by the length of any text before the name.
        let name_span = name_span_of(&start_token.source_span, &name);
        let node = LetDeclaration {
            name,
            value: value_token.parts[0].clone(),
            source_span: span,
            name_span,
            value_span: value_token.source_span,
        };

        self.add_to_parent(Node::LetDeclaration(node));
    }

    fn consume_incomplete_let(&mut self, token: Token) {
        // Incomplete `@let` declaration may end up with an empty name.
        let name = token.parts.first().cloned().unwrap_or_default();
        let name_string = if name.is_empty() {
            String::new()
        } else {
            format!(" \"{name}\"")
        };

        // If there's at least a name, we can salvage an AST node that can be used for
        // completions.
        if !name.is_empty() {
            let name_span = name_span_of(&token.source_span, &name);
            let value_span = ParseSourceSpan::new(
                token.source_span.start.clone(),
                token.source_span.start.move_by(0),
            );
            let node = LetDeclaration {
                name: name.clone(),
                value: String::new(),
                source_span: token.source_span.clone(),
                name_span,
                value_span,
            };
            self.add_to_parent(Node::LetDeclaration(node));
        }

        self.errors.push(TreeError::create(
            token.parts.first().cloned(),
            token.source_span,
            format!(
                "Incomplete @let declaration{name_string}. @let declarations must be written as `@let <name> = <value>;`"
            ),
        ));
    }

    fn get_container(&self) -> Option<&NodeContainer> {
        self.container_stack.last()
    }

    fn get_closest_element_like_parent(&self) -> Option<ElementLike<'_>> {
        self.container_stack
            .iter()
            .rev()
            .find_map(|current| match current {
                NodeContainer::Element(el) => Some(ElementLike::Element(el)),
                NodeContainer::Component(component) => Some(ElementLike::Component(component)),
                NodeContainer::Block(_) => None,
            })
    }

    fn add_to_parent(&mut self, node: Node) {
        match self.container_stack.last_mut() {
            None => self.root_nodes.push(node),
            Some(parent) => parent.children_mut().push(node),
        }
    }

    fn get_element_full_name(&self, token: &Token, parent: Option<ElementLike<'_>>) -> String {
        let prefix = self.get_prefix(token, parent);
        merge_ns_and_name(&prefix, &token.parts[1])
    }

    fn get_component_full_name(&self, token: &Token, parent: Option<ElementLike<'_>>) -> String {
        let component_name = &token.parts[0];
        let tag_name = self.get_component_tag_name(token, parent);

        match tag_name {
            None => component_name.clone(),
            Some(tag_name) if tag_name.starts_with(':') => format!("{component_name}{tag_name}"),
            Some(tag_name) => format!("{component_name}:{tag_name}"),
        }
    }

    fn get_component_tag_name(
        &self,
        token: &Token,
        parent: Option<ElementLike<'_>>,
    ) -> Option<String> {
        let prefix = self.get_prefix(token, parent);
        let tag_name = &token.parts[2];

        if prefix.is_empty() && tag_name.is_empty() {
            None
        } else if prefix.is_empty() && !tag_name.is_empty() {
            Some(tag_name.clone())
        } else {
            // TODO(crisbeto): re-evaluate this fallback. Maybe base it off the class name?
            Some(merge_ns_and_name(
                &prefix,
                if tag_name.is_empty() {
                    "ng-component"
                } else {
                    tag_name
                },
            ))
        }
    }

    fn get_prefix(&self, token: &Token, parent: Option<ElementLike<'_>>) -> String {
        let (mut prefix, tag_name) = if matches!(
            token.type_,
            TokenType::ComponentOpenStart
                | TokenType::IncompleteComponentOpen
                | TokenType::ComponentClose
        ) {
            (token.parts[1].clone(), token.parts[2].as_str())
        } else {
            (token.parts[0].clone(), token.parts[1].as_str())
        };

        if prefix.is_empty() {
            prefix = self
                .get_tag_definition(tag_name)
                .implicit_namespace_prefix()
                .unwrap_or_default()
                .to_string();
        }

        if prefix.is_empty() {
            if let Some(parent) = parent {
                let parent_name = match parent {
                    ElementLike::Element(el) => Some(el.name.as_str()),
                    ElementLike::Component(component) => component.tag_name.as_deref(),
                };
                if let Some(parent_name) = parent_name {
                    // Upstream's fatal `splitNsName` cannot fail on a parsed element name.
                    let parent_tag_name =
                        split_ns_name(parent_name, true).map_or(parent_name, |(_, name)| name);
                    let parent_tag_definition = self.get_tag_definition(parent_tag_name);
                    if !parent_tag_definition.prevent_namespace_inheritance() {
                        prefix = get_ns_prefix(Some(parent_name))
                            .ok()
                            .flatten()
                            .unwrap_or_default()
                            .to_string();
                    }
                }
            }
        }

        prefix
    }
}

/// The name span of a `@let` start token: `start.moveBy(sourceSpan.toString().lastIndexOf(name))`
/// to the end of the token.
fn name_span_of(source_span: &ParseSourceSpan, name: &str) -> ParseSourceSpan {
    let start_offset = source_span
        .to_string()
        .rfind(name)
        .map_or(-1, |offset| offset as isize);
    let name_start = source_span.start.move_by(start_offset);
    ParseSourceSpan::new(name_start, source_span.end.clone())
}

fn last_on_stack(stack: &[TokenType], element: TokenType) -> bool {
    stack.last() == Some(&element)
}

/// `text.replace(/&([^;]+);/g, decodeEntity)`, combining adjacent UTF-16 surrogate-pair numeric
/// entities (e.g. `&#xD83E;&#xDD16;` or decimal equivalents) into a single Unicode scalar value.
fn decode_entities(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        let after_amp = &rest[amp + 1..];
        match after_amp.find(';') {
            // `[^;]+` needs at least one character.
            Some(0) => {
                result.push_str(&rest[..=amp]);
                rest = after_amp;
            }
            Some(semicolon) => {
                result.push_str(&rest[..amp]);
                let entity = &after_amp[..semicolon];
                let matched = &rest[amp..amp + 1 + semicolon + 1];
                let next_rest = &after_amp[semicolon + 1..];
                if let Some(hi) =
                    parse_numeric_entity_code_point(entity).filter(|&c| (0xD800..=0xDBFF).contains(&c))
                {
                    if let Some(after_next_amp) = next_rest.strip_prefix('&') {
                        if let Some(next_semi) = after_next_amp.find(';').filter(|&s| s > 0) {
                            let next_entity = &after_next_amp[..next_semi];
                            if let Some(lo) = parse_numeric_entity_code_point(next_entity)
                                .filter(|&c| (0xDC00..=0xDFFF).contains(&c))
                            {
                                result.push(combine_surrogates(hi, lo));
                                rest = &after_next_amp[next_semi + 1..];
                                continue;
                            }
                        }
                    }
                    result.push(char::REPLACEMENT_CHARACTER);
                    rest = next_rest;
                    continue;
                }
                result.push_str(&decode_entity(matched, entity));
                rest = next_rest;
            }
            None => break,
        }
    }
    result.push_str(rest);
    result
}

fn parse_numeric_entity_code_point(entity: &str) -> Option<u32> {
    // `/^#x[a-f0-9]+$/i`
    if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
        .filter(|hex| !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit()))
    {
        return parse_int(hex, 16)
            .and_then(|c| u32::try_from(c).ok())
            .filter(|&c| c <= 0x10FFFF);
    }
    // `/^#\d+$/`
    if let Some(dec) = entity
        .strip_prefix('#')
        .filter(|dec| !dec.is_empty() && dec.chars().all(|c| c.is_ascii_digit()))
    {
        return parse_int(dec, 10)
            .and_then(|c| u32::try_from(c).ok())
            .filter(|&c| c <= 0x10FFFF);
    }
    None
}

/// Decode the `entity` string, which we believe is the contents of an HTML entity.
///
/// If the string is not actually a valid/known entity then just return the original `matched`
/// string.
fn decode_entity(matched: &str, entity: &str) -> String {
    if let Some(resolved) = named_entity(entity).filter(|resolved| !resolved.is_empty()) {
        return resolved.to_string();
    }
    if let Some(code) = parse_numeric_entity_code_point(entity) {
        if let Some(ch) = from_code_point(u64::from(code)) {
            return ch.to_string();
        }
    }
    matched.to_string()
}
