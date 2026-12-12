//! Converts `i18n` / `i18n-*` attributes into i18n metadata attached to the HTML AST, mirroring
//! Angular's `render3/view/i18n/meta.ts` (`I18nMetaVisitor`).

use std::sync::Arc;

use super::ast::{I18nMeta, Message, Node};
use super::digest::{compute_decimal_digest, compute_digest, decimal_digest};
use super::parser::{element_full_name, I18nMessageFactory};
use crate::ml_parser::ast as html;
use crate::ml_parser::html_whitespaces::{visit_all_with_siblings, WhitespaceVisitor};
use crate::parse_util::ParseError;

/// Name of the i18n attributes.
pub const I18N_ATTR: &str = "i18n";
pub const I18N_ATTR_PREFIX: &str = "i18n-";

/// Prefix of var expressions used in ICUs.
pub const I18N_ICU_VAR_PREFIX: &str = "VAR_";

/// Parsed i18n metadata (`I18nMeta` in `meta.ts`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct I18nMetaInfo {
    pub custom_id: String,
    pub meaning: String,
    pub description: String,
}

/// Parses i18n metas like `@@id`, `description[@@id]`, `meaning|description[@@id]`
/// (`parseI18nMeta`).
pub fn parse_i18n_meta(meta: &str) -> I18nMetaInfo {
    let meta = meta.trim();
    if meta.is_empty() {
        return I18nMetaInfo::default();
    }
    let (meaning_and_desc, custom_id) = match meta.find("@@") {
        Some(idx) => (&meta[..idx], &meta[idx + 2..]),
        None => (meta, ""),
    };
    let (meaning, description) = match meta.find('|') {
        Some(desc_idx) if desc_idx <= meaning_and_desc.len() => (
            &meaning_and_desc[..desc_idx],
            &meaning_and_desc[desc_idx + 1..],
        ),
        // Angular slices `meaningAndDesc` with the index of `|` in the full meta string.
        Some(desc_idx) => (
            meaning_and_desc,
            meaning_and_desc.get(desc_idx + 1..).unwrap_or(""),
        ),
        None => ("", meaning_and_desc),
    };
    I18nMetaInfo {
        custom_id: custom_id.to_string(),
        meaning: meaning.to_string(),
        description: description.to_string(),
    }
}

pub fn is_i18n_attribute(name: &str) -> bool {
    name == I18N_ATTR || name.starts_with(I18N_ATTR_PREFIX)
}

fn has_i18n_attrs(el: &html::Element) -> bool {
    el.attrs.iter().any(|a| is_i18n_attribute(&a.name))
}

/// Whether the attribute is a Trusted Types sink (`isTrustedTypesSink`).
fn is_trusted_types_sink(tag_name: &str, prop_name: &str) -> bool {
    let tag = tag_name.to_lowercase();
    let prop = prop_name.to_lowercase();
    matches!(
        format!("{}|{}", tag, prop).as_str(),
        "iframe|srcdoc" | "embed|src" | "iframe|src" | "object|codebase" | "object|data"
    ) || matches!(prop.as_str(), "innerhtml" | "outerhtml")
}

/// Whether the property name is a potential event handler (`isPossibleEventHandler`).
fn is_possible_event_handler(property_name: &str) -> bool {
    let name = property_name.to_lowercase();
    name.len() > 2 && name != "only" && name.starts_with("on")
}

/// The metadata source used to generate a message: a raw `i18n` attribute value, a message from
/// a previous pass, or an ICU placeholder.
enum MetaSource<'a> {
    String(&'a str),
    Message(Arc<Message>),
    IcuPlaceholder(Option<Arc<Message>>),
}

/// Walks the HTML AST and converts `i18n`/`i18n-*` attributes into i18n messages attached to the
/// nodes (`I18nMetaVisitor`).
pub struct I18nMetaVisitor<'s> {
    source: &'s str,
    keep_i18n_attrs: bool,
    enable_i18n_legacy_message_id_format: bool,
    retain_empty_tokens: bool,
    preserve_significant_whitespace: bool,
    /// Whether visited nodes contain i18n information.
    pub has_i18n_meta: bool,
    pub errors: Vec<ParseError>,
}

impl<'s> I18nMetaVisitor<'s> {
    pub fn new(
        source: &'s str,
        keep_i18n_attrs: bool,
        enable_i18n_legacy_message_id_format: bool,
        preserve_significant_whitespace: bool,
        retain_empty_tokens: bool,
    ) -> Self {
        Self {
            source,
            keep_i18n_attrs,
            enable_i18n_legacy_message_id_format,
            retain_empty_tokens,
            preserve_significant_whitespace,
            has_i18n_meta: false,
            errors: Vec::new(),
        }
    }

    fn factory(&self) -> I18nMessageFactory<'s> {
        I18nMessageFactory::new(
            self.source,
            self.retain_empty_tokens,
            self.preserve_significant_whitespace,
        )
    }

    fn parse_metadata(meta: &MetaSource) -> I18nMetaInfo {
        match meta {
            MetaSource::String(s) => parse_i18n_meta(s),
            MetaSource::Message(m) => I18nMetaInfo {
                custom_id: m.custom_id.clone(),
                meaning: m.meaning.clone(),
                description: m.description.clone(),
            },
            MetaSource::IcuPlaceholder(_) => I18nMetaInfo::default(),
        }
    }

    /// Fills in the message id (`_setMessageId`) and legacy ids (`_setLegacyIds`).
    fn finish_message(&self, message: &mut Message, meta: &MetaSource) {
        if message.id.is_empty() {
            message.id = match meta {
                MetaSource::Message(m) if !m.id.is_empty() => m.id.clone(),
                _ => decimal_digest(message),
            };
        }
        if self.enable_i18n_legacy_message_id_format {
            message.legacy_ids = vec![compute_digest(message), compute_decimal_digest(message)];
            return;
        }
        let previous = match meta {
            MetaSource::String(_) => return,
            MetaSource::Message(m) => Some(m.clone()),
            MetaSource::IcuPlaceholder(prev) => prev.clone(),
        };
        message.legacy_ids = previous.map(|p| p.legacy_ids.clone()).unwrap_or_default();
    }

    /// Visits root nodes (`visitAllWithErrors`).
    pub fn visit_all(&mut self, nodes: &mut [html::Node]) {
        for node in nodes.iter_mut() {
            self.visit(node, None, None);
        }
    }

    fn visit(
        &mut self,
        node: &mut html::Node,
        current_message: Option<&mut Message>,
        parent_name: Option<&str>,
    ) {
        match node {
            html::Node::Element(el) => self.visit_element(el, parent_name),
            html::Node::Expansion(exp) => self.visit_expansion(exp, current_message, parent_name),
            html::Node::Block(block) => {
                let mut current = current_message;
                for child in block.children.iter_mut() {
                    self.visit(child, current.as_deref_mut(), parent_name);
                }
            }
            html::Node::Text(_) | html::Node::Comment(_) | html::Node::LetDeclaration(_) => {}
            // The selectorless syntax is not enabled when parsing templates.
            // TODO: port `visitComponent`.
            html::Node::Component(_) => {}
        }
    }

    fn visit_expansion(
        &mut self,
        expansion: &mut html::Expansion,
        current_message: Option<&mut Message>,
        parent_name: Option<&str>,
    ) {
        self.has_i18n_meta = true;
        let meta = expansion.i18n.clone();
        let message =
            if let Some(Node::IcuPlaceholder(ph)) = meta.as_ref().and_then(|m| m.as_node()) {
                // Set the ICU placeholder name (e.g. "ICU_1"), generated while processing the root
                // element contents, so it can be referenced when outputting the translation.
                let name = ph.name.clone();
                let source = MetaSource::IcuPlaceholder(ph.previous_message.clone());
                let mut message = self.generate_expansion_message(expansion, &source, parent_name);
                if let Some(Node::Icu(icu)) = message.nodes.first_mut() {
                    icu.name = Some(name.clone());
                }
                let message = Arc::new(message);
                if let Some(current) = current_message {
                    // Also update the placeholderToMessage map with this new message.
                    current.placeholder_to_message.insert(name, message.clone());
                }
                message
            } else {
                // A top-level ICU: use metadata from the containing element if provided, falling back
                // to the ICU's own metadata.
                let source = match (current_message, meta) {
                    (Some(current), _) => MetaSource::Message(Arc::new(current.clone())),
                    (None, Some(I18nMeta::Message(m))) => MetaSource::Message(m),
                    (None, _) => MetaSource::String(""),
                };
                Arc::new(self.generate_expansion_message(expansion, &source, parent_name))
            };
        expansion.i18n = Some(I18nMeta::Message(message));
    }

    fn generate_expansion_message(
        &self,
        expansion: &mut html::Expansion,
        meta: &MetaSource,
        parent_name: Option<&str>,
    ) -> Message {
        let info = Self::parse_metadata(meta);
        let mut message = self.factory().expansion_to_i18n_message(
            expansion,
            &info.meaning,
            &info.description,
            &info.custom_id,
            parent_name,
        );
        self.finish_message(&mut message, meta);
        message
    }

    fn visit_element(&mut self, el: &mut html::Element, parent_name: Option<&str>) {
        let full_name = element_full_name(&el.name, parent_name);
        let mut message: Option<Message> = None;
        let mut processed_root_i18n = false;

        if has_i18n_attrs(el) {
            self.has_i18n_meta = true;
            let mut attrs_meta: Vec<(String, String)> = Vec::new();

            // Upstream visits `i18n` attributes in order and sets `node.i18n = message` on the
            // first non-empty one; subsequent `i18n` attributes see `node.i18n || attr.value` and
            // reuse the first attribute's metadata (meta.ts#L165). By contrast, `i18n-*` attributes
            // write `attrsMeta[name] = attr.value`, so a later duplicate overrides an earlier one.
            let i18n_attr_value = el
                .attrs
                .iter()
                .find(|a| a.name == I18N_ATTR)
                .map(|a| a.value.clone());
            for attr in &el.attrs {
                let Some(name) = attr.name.strip_prefix(I18N_ATTR_PREFIX) else {
                    continue;
                };
                if is_trusted_types_sink(&full_name, name) || is_possible_event_handler(name) {
                    // Upstream `_reportError(attr, ...)`.
                    self.errors.push(ParseError::new(
                        attr.source_span.clone(),
                        format!(
                            "Translating attribute '{name}' is disallowed for security reasons."
                        ),
                    ));
                } else {
                    attrs_meta.push((name.to_string(), attr.value.clone()));
                }
            }

            processed_root_i18n = i18n_attr_value.is_some();
            if let Some(attr_value) = i18n_attr_value {
                // Root `i18n` node attribute.
                let source = match &el.i18n {
                    Some(I18nMeta::Message(m)) => MetaSource::Message(m.clone()),
                    _ => MetaSource::String(&attr_value),
                };
                let info = Self::parse_metadata(&source);
                let mut msg = if self.preserve_significant_whitespace {
                    self.factory().to_i18n_message(
                        &mut el.children,
                        &info.meaning,
                        &info.description,
                        &info.custom_id,
                        true,
                        Some(&full_name),
                    )
                } else {
                    // The message is generated from a copy of the children with whitespace
                    // trimmed, and its i18n nodes are attached to the original, untrimmed
                    // children (`setI18nRefs(originalNodeMap)`), so that message ids are durable
                    // to whitespace changes while code generation keeps the content intact.
                    //
                    // `WhitespaceVisitor` removes *insignificant* whitespace as well as
                    // significant whitespace. Enabling this visitor should be conditional on
                    // `preserveWhitespace` rather than `preserveSignificantWhitespace`, however
                    // this would be a breaking change for existing behavior where
                    // `preserveWhitespace` was not respected correctly when generating message
                    // IDs. This is really a bug but one we need to keep to maintain backwards
                    // compatibility.
                    let mut trimmed = visit_all_with_siblings(
                        &mut WhitespaceVisitor::new(
                            /* preserve_significant_whitespace */ false, true,
                        ),
                        &el.children,
                    );
                    let msg = self.factory().to_i18n_message(
                        &mut trimmed,
                        &info.meaning,
                        &info.description,
                        &info.custom_id,
                        true,
                        Some(&full_name),
                    );
                    set_i18n_refs_on_originals(&trimmed, &mut el.children);
                    msg
                };
                self.finish_message(&mut msg, &source);
                // Ignore the message if it is empty.
                message = if msg.nodes.is_empty() {
                    None
                } else {
                    Some(msg)
                };
            }

            // Set i18n meta for attributes. Do not create translations for empty attributes.
            if !attrs_meta.is_empty() {
                for attr in el.attrs.iter_mut() {
                    if is_i18n_attribute(&attr.name) || attr.value.is_empty() {
                        continue;
                    }
                    let Some((_, meta)) = attrs_meta.iter().rfind(|(n, _)| *n == attr.name) else {
                        continue;
                    };
                    let source = match &attr.i18n {
                        Some(I18nMeta::Message(m)) => MetaSource::Message(m.clone()),
                        _ => MetaSource::String(meta),
                    };
                    let info = Self::parse_metadata(&source);
                    let mut msg = self.factory().attribute_to_i18n_message(
                        attr,
                        &info.meaning,
                        &info.description,
                        &info.custom_id,
                    );
                    self.finish_message(&mut msg, &source);
                    attr.i18n = Some(I18nMeta::Message(Arc::new(msg)));
                }
            }

            if !self.keep_i18n_attrs {
                // Keep only non-i18n related attributes.
                el.attrs.retain(|a| !is_i18n_attribute(&a.name));
            }
        }

        // Angular stores the message on the element before visiting its children; visiting ICUs
        // may then register additional sub-messages in its `placeholderToMessage` map. Here the
        // message is owned while visiting the children and attached afterwards.
        for child in el.children.iter_mut() {
            self.visit(child, message.as_mut(), Some(&full_name));
        }
        if processed_root_i18n {
            el.i18n = message.map(|m| I18nMeta::Message(Arc::new(m)));
        }
    }
}

/// Attaches the i18n nodes the message factory set on whitespace-trimmed nodes to the nodes
/// they were trimmed from (upstream's `setI18nRefs(originalNodeMap)`, where `WhitespaceVisitor`
/// records each new node's original in `originalNodeMap`).
///
/// The trimmed tree is the original with whitespace-only text nodes removed and every other node
/// copied with its source span, so each trimmed node is the next original node of the same kind
/// starting at the same offset. Trimmed nodes carry over the originals' `i18n`, so the factory
/// already saw an original ICU's message of a previous pass (`previousMessage`).
fn set_i18n_refs_on_originals(trimmed: &[html::Node], original: &mut [html::Node]) {
    let mut originals = original.iter_mut();
    for trimmed_node in trimmed {
        let start = trimmed_node.source_span().start.offset;
        let Some(original_node) = originals.by_ref().find(|original_node| {
            std::mem::discriminant(*original_node) == std::mem::discriminant(trimmed_node)
                && original_node.source_span().start.offset == start
        }) else {
            continue;
        };
        match (trimmed_node, original_node) {
            (html::Node::Element(t), html::Node::Element(o)) => {
                o.i18n = t.i18n.clone();
                set_i18n_refs_on_originals(&t.children, &mut o.children);
            }
            (html::Node::Text(t), html::Node::Text(o)) => o.i18n = t.i18n.clone(),
            (html::Node::Expansion(t), html::Node::Expansion(o)) => {
                o.i18n = t.i18n.clone();
                for (t_case, o_case) in t.cases.iter().zip(o.cases.iter_mut()) {
                    set_i18n_refs_on_originals(&t_case.expression, &mut o_case.expression);
                }
            }
            (html::Node::Block(t), html::Node::Block(o)) => {
                o.i18n = t.i18n.clone();
                set_i18n_refs_on_originals(&t.children, &mut o.children);
            }
            // Comments, `@let` declarations and (unparsed) selectorless components carry no i18n
            // node.
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::r3_ast;
    use crate::{parse_template, ParseTemplateOptions};

    fn parse_template_with_options(
        template: &str,
        options: &ParseTemplateOptions,
    ) -> Result<Vec<r3_ast::Node>, String> {
        let parsed = parse_template(template, "", options);
        match parsed.errors.first() {
            Some(error) => Err(error.to_string()),
            None => Ok(parsed.nodes),
        }
    }

    fn root_message(template: &str) -> std::sync::Arc<crate::i18n::Message> {
        let nodes =
            parse_template_with_options(template, &ParseTemplateOptions::default()).expect("parse");
        let r3_ast::Node::Element(el) = &nodes[0] else {
            panic!("expected element");
        };
        el.i18n.as_ref().unwrap().as_message().unwrap().clone()
    }

    #[test]
    fn computes_ids_for_icu_messages() {
        let template = "\n  <div i18n>\n    {gender, select, male {male - <b>male</b>} female {female <b>female</b>} other {<div class=\"other\"><i>other</i></div>}}\n    <b>Other content</b>\n    <div class=\"other\"><i>Another content</i></div>\n  </div>\n";
        let nodes =
            parse_template_with_options(template, &ParseTemplateOptions::default()).expect("parse");
        let r3_ast::Node::Element(el) = &nodes[0] else {
            panic!("expected element");
        };
        let msg = el.i18n.as_ref().unwrap().as_message().unwrap();
        assert_eq!(msg.id, "2500076286225379125");
        assert_eq!(
            msg.message_string,
            " {$ICU} {$START_BOLD_TEXT}Other content{$CLOSE_BOLD_TEXT}{$START_TAG_DIV}{$START_ITALIC_TEXT}Another content{$CLOSE_ITALIC_TEXT}{$CLOSE_TAG_DIV}"
        );
        let icu_msg = msg.placeholder_to_message.get("ICU").unwrap();
        assert_eq!(icu_msg.id, "2417296354340576868");
        let _ = root_message;
    }

    #[test]
    fn duplicate_i18n_attribute_uses_last_metadata() {
        let template =
            r#"<button i18n-title="First desc" title="Hello" i18n-title="Second desc"></button>"#;
        let nodes =
            parse_template_with_options(template, &ParseTemplateOptions::default()).expect("parse");
        let r3_ast::Node::Element(el) = &nodes[0] else {
            panic!("expected element");
        };
        let attr = el.attributes.iter().find(|a| a.name == "title").unwrap();
        let msg = attr.i18n.as_ref().unwrap().as_message().unwrap();
        assert_eq!(msg.description, "Second desc");
    }

    #[test]
    fn duplicate_root_i18n_attribute_uses_first_metadata() {
        let template = r#"<p i18n="First desc" i18n="Second desc">Hello</p>"#;
        let msg = root_message(template);
        assert_eq!(msg.description, "First desc");
    }
}
