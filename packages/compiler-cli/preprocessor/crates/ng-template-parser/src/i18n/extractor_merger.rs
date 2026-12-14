//! Extracts the translatable messages of an HTML AST, mirroring the extraction mode of Angular's
//! `i18n/extractor_merger.ts` (the legacy message extractor `MessageBundle` and ngtsc's xi18n
//! operation run).
//!
//! TODO(parity): the merge mode (`mergeTranslations`), which translates a template from a
//! `TranslationBundle` for the View Engine/JIT runtime, is not ported: no compiler path here
//! consumes it.

use super::ast::{Message, Node as I18nNode};
use super::parser::I18nMessageFactory;
use crate::ml_parser::ast as html;
use crate::ml_parser::tokens::TokenType;
use crate::parse_util::{ParseError, ParseSourceSpan};

const I18N_ATTR: &str = "i18n";
const I18N_ATTR_PREFIX: &str = "i18n-";
const MEANING_SEPARATOR: char = '|';
const ID_SEPARATOR: &str = "@@";

/// The messages and errors of an extraction (`ExtractionResult`).
#[derive(Debug, Default)]
pub struct ExtractionResult {
    pub messages: Vec<Message>,
    pub errors: Vec<ParseError>,
}

/// Extracts the translatable messages from an HTML AST (`extractMessages`).
///
/// `source` and `url` are the content and url of the template the nodes were parsed from: the
/// messages record where they come from in their `sources`.
pub fn extract_messages(
    nodes: &[html::Node],
    implicit_tags: &[String],
    implicit_attrs: &[(String, Vec<String>)],
    preserve_significant_whitespace: bool,
    source: &str,
    url: &str,
) -> ExtractionResult {
    let factory = I18nMessageFactory::new(
        source,
        // When dropping significant whitespace we need to retain whitespace tokens or else we
        // won't be able to reuse source spans because empty tokens would be removed and cause a
        // mismatch.
        /* retain_empty_tokens */
        !preserve_significant_whitespace,
        /* preserve_expression_whitespace */ preserve_significant_whitespace,
    )
    .with_source_file(url);
    let visitor = Visitor {
        implicit_tags,
        implicit_attrs,
        factory,
        depth: 0,
        in_i18n_node: false,
        in_implicit_node: false,
        in_i18n_block: false,
        block_meaning_and_desc: String::new(),
        block_children: Vec::new(),
        block_start_depth: 0,
        in_icu: false,
        msg_count_at_section_start: None,
        errors: Vec::new(),
        messages: Vec::new(),
    };
    visitor.extract(nodes)
}

/// The extraction mode of upstream's `_Visitor`.
struct Visitor<'a> {
    implicit_tags: &'a [String],
    implicit_attrs: &'a [(String, Vec<String>)],
    factory: I18nMessageFactory<'a>,

    depth: usize,

    // <el i18n>...</el>
    in_i18n_node: bool,
    in_implicit_node: bool,

    // <!--i18n-->...<!--/i18n-->
    in_i18n_block: bool,
    block_meaning_and_desc: String,
    block_children: Vec<html::Node>,
    block_start_depth: usize,

    // {<icu message>}
    in_icu: bool,

    /// `None` when not in a section.
    msg_count_at_section_start: Option<usize>,
    errors: Vec<ParseError>,
    messages: Vec<Message>,
}

impl Visitor<'_> {
    fn extract(mut self, nodes: &[html::Node]) -> ExtractionResult {
        self.visit_all(nodes);

        if self.in_i18n_block {
            if let Some(last) = nodes.last() {
                self.report_error(last.source_span(), "Unclosed block");
            }
        }

        ExtractionResult {
            messages: self.messages,
            errors: self.errors,
        }
    }

    fn visit_all(&mut self, nodes: &[html::Node]) {
        for node in nodes {
            self.visit(node);
        }
    }

    fn visit(&mut self, node: &html::Node) {
        match node {
            html::Node::Element(el) => self.visit_element(el, node),
            html::Node::Text(_) => self.visit_text(node),
            html::Node::Comment(comment) => self.visit_comment(comment),
            html::Node::Expansion(icu) => self.visit_expansion(icu, node),
            html::Node::Block(block) => self.visit_all(&block.children),
            // `visitLetDeclaration` does nothing; the selectorless syntax (`html.Component`) is
            // not enabled when parsing templates for extraction.
            html::Node::LetDeclaration(_) | html::Node::Component(_) => {}
        }
    }

    fn visit_expansion(&mut self, icu: &html::Expansion, node: &html::Node) {
        self.may_be_add_block_children(node);

        let was_in_icu = self.in_icu;

        if !self.in_icu {
            // nested ICU messages should not be extracted but top-level translated as a whole
            if self.is_in_translatable_section() {
                self.add_message(std::slice::from_ref(node), None);
            }
            self.in_icu = true;
        }

        for icu_case in &icu.cases {
            // Parse cases for translatable html attributes (`visitExpansionCase`).
            self.visit_all(&icu_case.expression);
        }

        self.in_icu = was_in_icu;
    }

    fn visit_comment(&mut self, comment: &html::Comment) {
        let is_opening = is_opening_comment(comment);

        if is_opening && self.is_in_translatable_section() {
            self.report_error(
                &comment.source_span,
                "Could not start a block inside a translatable section",
            );
            return;
        }

        let is_closing = is_closing_comment(comment);

        if is_closing && !self.in_i18n_block {
            self.report_error(&comment.source_span, "Trying to close an unopened block");
            return;
        }

        if self.in_i18n_node || self.in_icu {
            return;
        }
        if !self.in_i18n_block {
            if is_opening {
                // Deprecated from v5: `<ng-container i18n>` replaces i18n comments. Upstream warns
                // about it once per process on the console; the extraction is the same.
                self.in_i18n_block = true;
                self.block_start_depth = self.depth;
                self.block_children = Vec::new();
                let value = comment.value.as_deref().unwrap_or_default();
                self.block_meaning_and_desc = strip_i18n_comment_prefix(value).trim().to_string();
                self.open_translatable_section(&comment.source_span);
            }
        } else if is_closing {
            if self.depth == self.block_start_depth {
                let block_children = std::mem::take(&mut self.block_children);
                self.close_translatable_section(&comment.source_span, &block_children);
                self.in_i18n_block = false;
                let meaning_and_desc = std::mem::take(&mut self.block_meaning_and_desc);
                // In extraction mode, translating the block yields no nodes to visit.
                self.add_message(&block_children, Some(&meaning_and_desc));
            } else {
                self.report_error(
                    &comment.source_span,
                    "I18N blocks should not cross element boundaries",
                );
            }
        }
    }

    fn visit_text(&mut self, node: &html::Node) {
        if self.is_in_translatable_section() {
            self.may_be_add_block_children(node);
        }
    }

    /// `_visitElementLike` in extraction mode.
    fn visit_element(&mut self, el: &html::Element, node: &html::Node) {
        self.may_be_add_block_children(node);
        self.depth += 1;
        let was_in_i18n_node = self.in_i18n_node;
        let was_in_implicit_node = self.in_implicit_node;

        // Extract:
        // - top level nodes with the (implicit) "i18n" attribute if not already in a section
        // - ICU messages
        let i18n_attr = get_i18n_attr(el);
        let i18n_meta = i18n_attr.map(|attr| attr.value.as_str());
        let is_implicit = self.implicit_tags.contains(&el.name)
            && !self.in_icu
            && !self.is_in_translatable_section();
        let is_top_level_implicit = !was_in_implicit_node && is_implicit;
        self.in_implicit_node = was_in_implicit_node || is_implicit;
        let is_translatable = i18n_attr.is_some() || is_top_level_implicit;

        if !self.is_in_translatable_section() && !self.in_icu {
            if is_translatable {
                self.in_i18n_node = true;
                self.add_message(&el.children, Some(i18n_meta.unwrap_or_default()));
            }

            if is_translatable {
                self.open_translatable_section(&el.source_span);
            }
            self.visit_all(&el.children);
            if is_translatable {
                self.close_translatable_section(&el.source_span, &el.children);
            }
        } else {
            if is_translatable {
                self.report_error(
                    &el.source_span,
                    "Could not mark an element as translatable inside a translatable section",
                );
            }

            // Descend into child nodes for extraction
            self.visit_all(&el.children);
        }

        self.visit_attributes_of(el);

        self.depth -= 1;
        self.in_i18n_node = was_in_i18n_node;
        self.in_implicit_node = was_in_implicit_node;
    }

    /// Looks for translatable attributes (`_visitAttributesOf`).
    fn visit_attributes_of(&mut self, el: &html::Element) {
        // `explicitAttrNameToValue`: a later `i18n-x` overrides an earlier one.
        let explicit_meta = |name: &str| {
            el.attrs
                .iter()
                .rev()
                .find(|attr| attr.name.strip_prefix(I18N_ATTR_PREFIX) == Some(name))
                .map(|attr| attr.value.as_str())
        };
        let implicit_attr_names: &[String] = self
            .implicit_attrs
            .iter()
            .find(|(tag, _)| *tag == el.name)
            .map_or(&[], |(_, names)| names.as_slice());

        for attr in &el.attrs {
            if let Some(meta) = explicit_meta(&attr.name) {
                self.add_attribute_message(attr, Some(meta));
            } else if implicit_attr_names.contains(&attr.name) {
                self.add_attribute_message(attr, None);
            }
        }
    }

    /// Adds a translatable message (`_addMessage`) for nodes of a children list.
    fn add_message(&mut self, ast: &[html::Node], msg_meta: Option<&str>) {
        if ast.is_empty() || is_placeholder_only_message(ast) {
            // Do not create empty messages
            return;
        }

        let meta = parse_message_meta(msg_meta);
        let mut nodes = ast.to_vec();
        let message = self.factory.to_i18n_message(
            &mut nodes,
            &meta.meaning,
            &meta.description,
            &meta.id,
            false,
            None,
        );
        self.messages.push(message);
    }

    /// Adds a translatable message (`_addMessage([attr], msgMeta)`) for an attribute.
    fn add_attribute_message(&mut self, attr: &html::Attribute, msg_meta: Option<&str>) {
        if is_empty_attribute_value(attr) || is_placeholder_only_attribute_value(attr) {
            // Do not create empty messages
            return;
        }

        let meta = parse_message_meta(msg_meta);
        let message = self.factory.attribute_to_i18n_message(
            attr,
            &meta.meaning,
            &meta.description,
            &meta.id,
        );
        self.messages.push(message);
    }

    /// Adds the node as a child of the block when:
    /// - we are in a block,
    /// - we are not inside a ICU message (those are handled separately),
    /// - the node is a "direct child" of the block
    fn may_be_add_block_children(&mut self, node: &html::Node) {
        if self.in_i18n_block && !self.in_icu && self.depth == self.block_start_depth {
            self.block_children.push(node.clone());
        }
    }

    /// Marks the start of a section, see `close_translatable_section`.
    fn open_translatable_section(&mut self, span: &ParseSourceSpan) {
        if self.is_in_translatable_section() {
            self.report_error(span, "Unexpected section start");
        } else {
            self.msg_count_at_section_start = Some(self.messages.len());
        }
    }

    /// A translatable section could be:
    /// - the content of translatable element,
    /// - nodes between `<!-- i18n -->` and `<!-- /i18n -->` comments
    fn is_in_translatable_section(&self) -> bool {
        self.msg_count_at_section_start.is_some()
    }

    /// Terminates a section.
    ///
    /// If a section has only one significant children (comments not significant) then we should
    /// not keep the message from this children:
    ///
    /// `<p i18n="meaning|description">{ICU message}</p>` would produce two messages:
    /// - one for the <p> content with meaning and description,
    /// - another one for the ICU message.
    ///
    /// In this case the last message is discarded as it contains less information (the AST is
    /// otherwise identical).
    ///
    /// Note that we should still keep messages extracted from attributes inside the section (ie
    /// in the ICU message here)
    fn close_translatable_section(
        &mut self,
        span: &ParseSourceSpan,
        direct_children: &[html::Node],
    ) {
        let Some(start_index) = self.msg_count_at_section_start else {
            self.report_error(span, "Unexpected section end");
            return;
        };

        let significant_children = direct_children
            .iter()
            .filter(|node| !matches!(node, html::Node::Comment(_)))
            .count();

        if significant_children == 1 {
            for i in (start_index..self.messages.len()).rev() {
                let ast = &self.messages[i].nodes;
                if !(ast.len() == 1 && matches!(ast[0], I18nNode::Text(_))) {
                    self.messages.remove(i);
                    break;
                }
            }
        }

        self.msg_count_at_section_start = None;
    }

    fn report_error(&mut self, span: &ParseSourceSpan, msg: &str) {
        self.errors.push(ParseError::new(span.clone(), msg));
    }
}

fn is_opening_comment(comment: &html::Comment) -> bool {
    comment
        .value
        .as_deref()
        .is_some_and(|value| !value.is_empty() && value.starts_with("i18n"))
}

fn is_closing_comment(comment: &html::Comment) -> bool {
    comment.value.as_deref() == Some("/i18n")
}

/// `value.replace(/^i18n:?/, '')`.
fn strip_i18n_comment_prefix(value: &str) -> &str {
    let Some(rest) = value.strip_prefix("i18n") else {
        return value;
    };
    rest.strip_prefix(':').unwrap_or(rest)
}

fn get_i18n_attr(el: &html::Element) -> Option<&html::Attribute> {
    el.attrs.iter().find(|attr| attr.name == I18N_ATTR)
}

/// The meaning, description and custom id of an `i18n` attribute or comment
/// (`_parseMessageMeta`).
struct MessageMeta {
    meaning: String,
    description: String,
    id: String,
}

fn parse_message_meta(i18n: Option<&str>) -> MessageMeta {
    let Some(i18n) = i18n.filter(|i18n| !i18n.is_empty()) else {
        return MessageMeta {
            meaning: String::new(),
            description: String::new(),
            id: String::new(),
        };
    };

    let (meaning_and_desc, id) = match i18n.find(ID_SEPARATOR) {
        Some(id_index) => (&i18n[..id_index], &i18n[id_index + ID_SEPARATOR.len()..]),
        None => (i18n, ""),
    };
    // Upstream looks for the meaning separator in the whole value, then slices the meaning and
    // description out of the part before the id with that index.
    let (meaning, description) = match i18n.find(MEANING_SEPARATOR) {
        Some(desc_index) => (
            js_slice(meaning_and_desc, 0, desc_index),
            js_slice(meaning_and_desc, desc_index + 1, meaning_and_desc.len()),
        ),
        None => ("", meaning_and_desc),
    };

    MessageMeta {
        meaning: meaning.to_string(),
        description: description.to_string(),
        id: id.trim().to_string(),
    }
}

/// `s.slice(start, end)` on byte indices, clamped to the string as JavaScript clamps them.
fn js_slice(s: &str, start: usize, end: usize) -> &str {
    let end = end.min(s.len());
    let start = start.min(end);
    &s[start..end]
}

/// Checks for cases like `<div i18n-title title="">` (`_isEmptyAttributeValue`).
fn is_empty_attribute_value(attr: &html::Attribute) -> bool {
    attr.value.trim().is_empty()
}

/// Checks for cases like `<div i18n-title title="{{ name }}">`
/// (`_isPlaceholderOnlyAttributeValue`).
fn is_placeholder_only_attribute_value(attr: &html::Attribute) -> bool {
    let tokens = attr.value_tokens.as_deref().unwrap_or_default();
    is_single_interpolation(
        tokens,
        TokenType::AttrValueInterpolation,
        TokenType::AttrValueText,
    )
}

/// Checks for cases like `<div i18n>{{ name }}</div>` (`_isPlaceholderOnlyMessage`).
fn is_placeholder_only_message(ast: &[html::Node]) -> bool {
    let [html::Node::Text(text)] = ast else {
        return false;
    };
    is_single_interpolation(&text.tokens, TokenType::Interpolation, TokenType::Text)
}

/// Whether there is a single interpolation and all text around it is empty.
fn is_single_interpolation(
    tokens: &[crate::ml_parser::tokens::Token],
    interpolation: TokenType,
    text: TokenType,
) -> bool {
    let interpolations = tokens.iter().filter(|t| t.type_ == interpolation).count();
    let plain_text_is_empty = tokens
        .iter()
        .filter(|t| t.type_ == text)
        // A text token always has exactly one part per its type.
        .all(|t| t.parts.first().is_none_or(|part| part.trim().is_empty()));
    interpolations == 1 && plain_text_is_empty
}
