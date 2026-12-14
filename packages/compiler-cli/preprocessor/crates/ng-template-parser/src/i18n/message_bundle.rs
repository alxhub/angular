//! A container for the messages extracted from templates, mirroring Angular's
//! `i18n/message_bundle.ts`.

use std::sync::Arc;

use super::ast::{JsMap, Message, Node};
use super::extractor_merger::extract_messages;
use super::serializers::{PlaceholderMapper, Serializer};
use crate::ml_parser::html_parser::HtmlParser;
use crate::ml_parser::html_whitespaces::{visit_all_with_siblings, WhitespaceVisitor};
use crate::ml_parser::lexer::TokenizeOptions;
use crate::parse_util::ParseError;

/// The messages extracted from templates (`MessageBundle`), which ngtsc's xi18n operation fills
/// from every component template (`Xi18nContext`).
#[derive(Debug)]
pub struct MessageBundle {
    messages: Vec<Message>,
    implicit_tags: Vec<String>,
    implicit_attrs: Vec<(String, Vec<String>)>,
    locale: Option<String>,
    preserve_whitespace: bool,
}

impl MessageBundle {
    /// `new MessageBundle(htmlParser, implicitTags, implicitAttrs, locale, preserveWhitespace)`.
    /// Upstream's `preserveWhitespace` defaults to `true`, which an `undefined` argument (an
    /// unset `i18nPreserveWhitespaceForLegacyExtraction`) also selects.
    pub fn new(
        implicit_tags: Vec<String>,
        implicit_attrs: Vec<(String, Vec<String>)>,
        locale: Option<String>,
        preserve_whitespace: bool,
    ) -> Self {
        Self {
            messages: Vec::new(),
            implicit_tags,
            implicit_attrs,
            locale,
            preserve_whitespace,
        }
    }

    /// Captures the messages of a template (`updateFromTemplate`). A template that does not
    /// parse, or whose messages cannot be extracted, contributes no message; its errors are
    /// returned.
    pub fn update_from_template(&mut self, source: &str, url: &str) -> Vec<ParseError> {
        let options = TokenizeOptions {
            tokenize_expansion_forms: true,
            ..TokenizeOptions::default()
        };
        let html_parser_result = HtmlParser::new().parse(source, url, Some(&options));

        if !html_parser_result.errors.is_empty() {
            return html_parser_result
                .errors
                .into_iter()
                .map(|error| error.into_parse_error())
                .collect();
        }

        // Trim unnecessary whitespace from extracted messages if requested. This makes the
        // messages more durable to trivial whitespace changes without affected message IDs.
        let root_nodes = if self.preserve_whitespace {
            html_parser_result.root_nodes
        } else {
            visit_all_with_siblings(
                &mut WhitespaceVisitor::new(/* preserve_significant_whitespace */ false, true),
                &html_parser_result.root_nodes,
            )
        };

        let i18n_parser_result = extract_messages(
            &root_nodes,
            &self.implicit_tags,
            &self.implicit_attrs,
            /* preserve_significant_whitespace */ self.preserve_whitespace,
            source,
            url,
        );

        if !i18n_parser_result.errors.is_empty() {
            return i18n_parser_result.errors;
        }

        self.messages.extend(i18n_parser_result.messages);
        Vec::new()
    }

    /// The messages in the internal format (`getMessages`). The public (serialized) format might
    /// be different, see [`Self::write`].
    pub fn get_messages(&self) -> &[Message] {
        &self.messages
    }

    /// Serializes the messages (`write`): messages are deduplicated by their id in `serializer`'s
    /// format, the first occurrence collecting the sources of the others, and their placeholders
    /// are renamed with the serializer's name mapper. `filter_sources` rewrites the file path of
    /// every source.
    pub fn write(
        &self,
        serializer: &dyn Serializer,
        filter_sources: Option<&dyn Fn(&str) -> String>,
    ) -> String {
        // Deduplicate messages based on their ID. The ids key an object upstream, so integer-like
        // ids enumerate first.
        let mut messages: JsMap<Message> = JsMap::new();
        for message in &self.messages {
            let id = serializer.digest(message);
            match messages.get_mut(&id) {
                Some(first) => first.sources.extend(message.sources.iter().cloned()),
                None => messages.insert(id, message.clone()),
            }
        }

        // Transform placeholder names using the serializer mapping
        let msg_list: Vec<Message> = messages
            .iter()
            .map(|(id, src)| {
                let mapper = serializer.create_name_mapper(src);
                let nodes = match &mapper {
                    Some(mapper) => map_placeholder_names(&src.nodes, mapper.as_ref()),
                    None => src.nodes.clone(),
                };
                let mut transformed = Message::new(
                    nodes,
                    JsMap::new(),
                    JsMap::new(),
                    src.meaning.clone(),
                    src.description.clone(),
                    id.clone(),
                );
                transformed.sources = src.sources.clone();
                if let Some(filter_sources) = filter_sources {
                    for source in &mut transformed.sources {
                        source.file_path = filter_sources(&source.file_path);
                    }
                }
                transformed
            })
            .collect();

        serializer.write(&msg_list, self.locale.as_deref())
    }
}

/// Renames the placeholder nodes of an i18n AST with the given mapper (`MapPlaceholderNames`, a
/// `CloneVisitor`).
pub fn map_placeholder_names(nodes: &[Node], mapper: &dyn PlaceholderMapper) -> Vec<Node> {
    nodes.iter().map(|node| map_node(node, mapper)).collect()
}

/// `mapper.toPublicName(name)!`: upstream asserts the name is mapped; an unmapped one would read
/// `null` when serialized.
fn public_name(mapper: &dyn PlaceholderMapper, name: &str) -> String {
    mapper
        .to_public_name(name)
        .unwrap_or_else(|| "null".to_string())
}

fn map_node(node: &Node, mapper: &dyn PlaceholderMapper) -> Node {
    match node {
        Node::Text(_) => node.clone(),
        Node::Container(container) => {
            let mut container = container.clone();
            container.children = map_placeholder_names(&container.children, mapper);
            Node::Container(container)
        }
        Node::Icu(icu) => {
            let mut icu = icu.clone();
            for (_, case) in icu.cases.iter_mut() {
                *case = map_node(case, mapper);
            }
            Node::Icu(icu)
        }
        Node::TagPlaceholder(ph) => {
            let mut ph = ph.clone();
            ph.start_name = public_name(mapper, &ph.start_name);
            if !ph.close_name.is_empty() {
                ph.close_name = public_name(mapper, &ph.close_name);
            }
            ph.children = map_placeholder_names(&ph.children, mapper);
            Node::TagPlaceholder(ph)
        }
        Node::BlockPlaceholder(ph) => {
            let mut ph = ph.clone();
            ph.start_name = public_name(mapper, &ph.start_name);
            if !ph.close_name.is_empty() {
                ph.close_name = public_name(mapper, &ph.close_name);
            }
            ph.children = map_placeholder_names(&ph.children, mapper);
            Node::BlockPlaceholder(ph)
        }
        Node::Placeholder(ph) => {
            let mut ph = ph.clone();
            ph.name = public_name(mapper, &ph.name);
            Node::Placeholder(ph)
        }
        Node::IcuPlaceholder(ph) => {
            // The ICU itself is kept as is (`new IcuPlaceholder(ph.value, …)`), without the
            // message of a previous pass.
            let mut ph = ph.clone();
            ph.name = public_name(mapper, &ph.name);
            ph.previous_message = None::<Arc<Message>>;
            Node::IcuPlaceholder(ph)
        }
    }
}
