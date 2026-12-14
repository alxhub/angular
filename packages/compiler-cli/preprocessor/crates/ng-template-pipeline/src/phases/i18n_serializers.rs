//! Serializers for i18n messages, mirroring Angular's `render3/view/i18n/{get_msg_utils.ts,
//! icu_serializer.ts, localize_utils.ts, util.ts}` and the `LocalizedString` raw-string
//! serialization of `output/output_ast.ts`.

#![forbid(unsafe_code)]

use crate::output::{
    escape_for_template_literal, escape_slashes, SourceSpan, TemplateLiteralElement,
};
use ng_template_parser::i18n::ast::{Icu, Message, Node};
use ng_template_parser::i18n::digest::compute_msg_id;
use ng_template_parser::parse_util::{ParseLocation, ParseSourceSpan};

/// Converts an internal placeholder name to its public name (`toPublicName` in `xmb.ts`):
/// uppercased, with any character other than `A-Z0-9_` replaced by `_`.
pub fn to_public_name(internal_name: &str) -> String {
    internal_name
        .to_uppercase()
        .chars()
        .map(|c| {
            if c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Converts internal placeholder names to public-facing format (`formatI18nPlaceholderName`),
/// e.g. `START_TAG_DIV_1` -> `startTagDiv_1` when `use_camel_case`, or `START_TAG_DIV_1`
/// otherwise.
pub fn format_i18n_placeholder_name(name: &str, use_camel_case: bool) -> String {
    let public_name = to_public_name(name);
    if !use_camel_case {
        return public_name;
    }
    let mut chunks: Vec<&str> = public_name.split('_').collect();
    if chunks.len() == 1 {
        // If no "_" was found, just lowercase the value.
        return name.to_lowercase();
    }
    // Eject the last element if it's a number.
    let postfix = match chunks.last() {
        Some(last) if !last.is_empty() && last.bytes().all(|b| b.is_ascii_digit()) => chunks.pop(),
        _ => None,
    };
    let mut raw = chunks.remove(0).to_lowercase();
    for chunk in chunks {
        let mut chars = chunk.chars();
        if let Some(first) = chars.next() {
            raw.extend(first.to_uppercase());
            raw.push_str(&chars.as_str().to_lowercase());
        }
    }
    match postfix {
        Some(p) => format!("{}_{}", raw, p),
        None => raw,
    }
}

/// Serializes an ICU node with placeholders in `{PLACEHOLDER}` format (`serializeIcuNode`).
pub fn serialize_icu_node(icu: &Icu) -> String {
    let cases: Vec<String> = icu
        .cases
        .iter()
        .map(|(k, v)| format!("{} {{{}}}", k, serialize_icu_part(v)))
        .collect();
    format!(
        "{{{}, {}, {}}}",
        icu.expression_placeholder.as_deref().unwrap_or("undefined"),
        icu.icu_type,
        cases.join(" ")
    )
}

fn serialize_icu_part(node: &Node) -> String {
    let format_ph = |name: &str| format!("{{{}}}", format_i18n_placeholder_name(name, false));
    match node {
        Node::Text(t) => t.value.clone(),
        Node::Container(c) => c.children.iter().map(serialize_icu_part).collect(),
        Node::Icu(icu) => serialize_icu_node(icu),
        Node::TagPlaceholder(ph) => {
            if ph.is_void {
                return format_ph(&ph.start_name);
            }
            let children: String = ph.children.iter().map(serialize_icu_part).collect();
            format!(
                "{}{}{}",
                format_ph(&ph.start_name),
                children,
                format_ph(&ph.close_name)
            )
        }
        Node::Placeholder(ph) => format_ph(&ph.name),
        Node::BlockPlaceholder(ph) => {
            let children: String = ph.children.iter().map(serialize_icu_part).collect();
            format!(
                "{}{}{}",
                format_ph(&ph.start_name),
                children,
                format_ph(&ph.close_name)
            )
        }
        Node::IcuPlaceholder(ph) => format_ph(&ph.name),
    }
}

/// Serializes a message for `goog.getMsg()`, with placeholders in `{$placeholder}` format
/// (`serializeI18nMessageForGetMsg`).
pub fn serialize_i18n_message_for_get_msg(message: &Message) -> String {
    message.nodes.iter().map(get_msg_part).collect()
}

fn get_msg_part(node: &Node) -> String {
    let format_ph = |name: &str| format!("{{${}}}", format_i18n_placeholder_name(name, true));
    match node {
        Node::Text(t) => t.value.clone(),
        Node::Container(c) => c.children.iter().map(get_msg_part).collect(),
        Node::Icu(icu) => serialize_icu_node(icu),
        Node::TagPlaceholder(ph) => {
            if ph.is_void {
                return format_ph(&ph.start_name);
            }
            let children: String = ph.children.iter().map(get_msg_part).collect();
            format!(
                "{}{}{}",
                format_ph(&ph.start_name),
                children,
                format_ph(&ph.close_name)
            )
        }
        Node::Placeholder(ph) => format_ph(&ph.name),
        Node::BlockPlaceholder(ph) => {
            let children: String = ph.children.iter().map(get_msg_part).collect();
            format!(
                "{}{}{}",
                format_ph(&ph.start_name),
                children,
                format_ph(&ph.close_name)
            )
        }
        Node::IcuPlaceholder(ph) => format_ph(&ph.name),
    }
}

/// A literal piece of a `$localize` message.
#[derive(Debug, Clone)]
pub struct LiteralPiece {
    /// The literal text.
    pub text: String,
    /// The source span of this literal piece in the template.
    pub source_span: Option<ParseSourceSpan>,
}

/// A placeholder piece of a `$localize` message.
#[derive(Debug, Clone)]
pub struct PlaceholderPiece {
    /// The public placeholder name.
    pub text: String,
    /// The source span of this placeholder in the template.
    pub source_span: Option<ParseSourceSpan>,
    /// The message associated with this placeholder (for ICU sub-messages).
    pub associated_message: Option<std::sync::Arc<Message>>,
}

enum MessagePiece {
    Literal(LiteralPiece),
    Placeholder(PlaceholderPiece),
}

/// Computes the full source span of an i18n message (`getSourceSpan` in `localize_utils.ts`).
pub fn get_i18n_message_source_span(message: &Message) -> Option<ParseSourceSpan> {
    let start_span = message.nodes.first()?.source_span()?;
    let end_span = message.nodes.last()?.source_span()?;
    Some(ParseSourceSpan {
        start: start_span.full_start.clone(),
        end: end_span.end.clone(),
        full_start: start_span.full_start.clone(),
        details: start_span.details.clone(),
    })
}

/// Serializes a message into literal message parts and placeholders for a `$localize` tagged
/// template (`serializeI18nMessageForLocalize`).
pub fn serialize_i18n_message_for_localize(
    message: &Message,
) -> (Vec<LiteralPiece>, Vec<PlaceholderPiece>) {
    let mut pieces = Vec::new();
    for node in &message.nodes {
        localize_visit(node, message, &mut pieces);
    }
    process_message_pieces(pieces)
}

fn localize_placeholder(
    name: &str,
    source_span: Option<ParseSourceSpan>,
    associated: Option<std::sync::Arc<Message>>,
) -> MessagePiece {
    MessagePiece::Placeholder(PlaceholderPiece {
        text: format_i18n_placeholder_name(name, false),
        source_span,
        associated_message: associated,
    })
}

fn localize_visit(node: &Node, message: &Message, pieces: &mut Vec<MessagePiece>) {
    match node {
        Node::Text(t) => {
            // Two literal pieces in a row means that there was some comment node in-between.
            if let Some(MessagePiece::Literal(prev)) = pieces.last_mut() {
                prev.text.push_str(&t.value);
            } else {
                let source_span = t.source_span.as_ref().map(|s| ParseSourceSpan {
                    start: s.full_start.clone(),
                    end: s.end.clone(),
                    full_start: s.full_start.clone(),
                    details: s.details.clone(),
                });
                pieces.push(MessagePiece::Literal(LiteralPiece {
                    text: t.value.clone(),
                    source_span,
                }));
            }
        }
        Node::Container(c) => {
            for child in &c.children {
                localize_visit(child, message, pieces);
            }
        }
        Node::Icu(icu) => pieces.push(MessagePiece::Literal(LiteralPiece {
            text: serialize_icu_node(icu),
            source_span: icu.source_span.clone(),
        })),
        Node::TagPlaceholder(ph) => {
            pieces.push(localize_placeholder(
                &ph.start_name,
                ph.start_source_span
                    .clone()
                    .or_else(|| ph.source_span.clone()),
                None,
            ));
            if !ph.is_void {
                for child in &ph.children {
                    localize_visit(child, message, pieces);
                }
                pieces.push(localize_placeholder(
                    &ph.close_name,
                    ph.end_source_span
                        .clone()
                        .or_else(|| ph.source_span.clone()),
                    None,
                ));
            }
        }
        Node::Placeholder(ph) => {
            pieces.push(localize_placeholder(&ph.name, ph.source_span.clone(), None))
        }
        Node::BlockPlaceholder(ph) => {
            pieces.push(localize_placeholder(
                &ph.start_name,
                ph.start_source_span
                    .clone()
                    .or_else(|| ph.source_span.clone()),
                None,
            ));
            for child in &ph.children {
                localize_visit(child, message, pieces);
            }
            pieces.push(localize_placeholder(
                &ph.close_name,
                ph.end_source_span
                    .clone()
                    .or_else(|| ph.source_span.clone()),
                None,
            ));
        }
        Node::IcuPlaceholder(ph) => {
            let associated = message.placeholder_to_message.get(&ph.name).cloned();
            pieces.push(localize_placeholder(
                &ph.name,
                ph.source_span.clone(),
                associated,
            ));
        }
    }
}

fn create_empty_message_part(location: Option<ParseLocation>) -> LiteralPiece {
    LiteralPiece {
        text: String::new(),
        source_span: location.map(|loc| ParseSourceSpan::new(loc.clone(), loc)),
    }
}

/// Converts the serialized message pieces into literal parts and placeholders, inserting empty
/// literal parts so that parts and placeholders alternate (`processMessagePieces`).
fn process_message_pieces(pieces: Vec<MessagePiece>) -> (Vec<LiteralPiece>, Vec<PlaceholderPiece>) {
    let mut message_parts = Vec::new();
    let mut placeholders = Vec::new();
    if let Some(MessagePiece::Placeholder(first_ph)) = pieces.first() {
        message_parts.push(create_empty_message_part(
            first_ph.source_span.as_ref().map(|s| s.start.clone()),
        ));
    }
    let mut prev_placeholder_end: Option<Option<ParseLocation>> = None;
    for piece in pieces {
        match piece {
            MessagePiece::Literal(lit) => {
                message_parts.push(lit);
                prev_placeholder_end = None;
            }
            MessagePiece::Placeholder(ph) => {
                let end_loc = ph.source_span.as_ref().map(|s| s.end.clone());
                placeholders.push(ph);
                if let Some(prev_end) = prev_placeholder_end {
                    // Two placeholders in a row: add an empty message part.
                    message_parts.push(create_empty_message_part(prev_end));
                }
                prev_placeholder_end = Some(end_loc);
            }
        }
    }
    if let Some(last_end) = prev_placeholder_end {
        message_parts.push(create_empty_message_part(last_end));
    }
    (message_parts, placeholders)
}

fn escape_starting_colon(s: &str) -> String {
    match s.strip_prefix(':') {
        Some(rest) => format!("\\:{}", rest),
        None => s.to_string(),
    }
}

fn escape_colons(s: &str) -> String {
    s.replace(':', "\\:")
}

/// Creates the cooked and raw template literal text for a meta block and message part
/// (`createCookedRawString`).
fn create_cooked_raw_string(
    meta_block: &str,
    message_part: &str,
    source_span: SourceSpan,
) -> TemplateLiteralElement {
    let elem = if meta_block.is_empty() {
        TemplateLiteralElement::with_raw_text(
            message_part.to_string(),
            escape_for_template_literal(&escape_starting_colon(&escape_slashes(message_part))),
        )
    } else {
        TemplateLiteralElement::with_raw_text(
            format!(":{meta_block}:{message_part}"),
            escape_for_template_literal(&format!(
                ":{}:{}",
                escape_colons(&escape_slashes(meta_block)),
                escape_slashes(message_part)
            )),
        )
    };
    elem.with_source_span(source_span)
}

const MEANING_SEPARATOR: &str = "|";
const ID_SEPARATOR: &str = "@@";
const LEGACY_ID_INDICATOR: &str = "\u{241F}";

/// The head of a `$localize` template: the message meta block and the first
/// message part (`LocalizedString.serializeI18nHead`).
pub fn serialize_i18n_head(
    message: &Message,
    first_part: Option<&LiteralPiece>,
    fallback_span: &SourceSpan,
) -> TemplateLiteralElement {
    let mut meta_block = message.description.clone();
    if !message.meaning.is_empty() {
        meta_block = format!("{}{}{}", message.meaning, MEANING_SEPARATOR, meta_block);
    }
    if !message.custom_id.is_empty() {
        meta_block = format!("{}{}{}", meta_block, ID_SEPARATOR, message.custom_id);
    }
    for legacy_id in &message.legacy_ids {
        meta_block = format!("{}{}{}", meta_block, LEGACY_ID_INDICATOR, legacy_id);
    }
    let text = first_part.map(|p| p.text.as_str()).unwrap_or("");
    let span = first_part
        .and_then(|p| p.source_span.clone())
        .map(SourceSpan::new)
        .unwrap_or_else(|| fallback_span.clone());
    create_cooked_raw_string(&meta_block, text, span)
}

/// A template part following a placeholder: the placeholder meta block and the
/// message part (`LocalizedString.serializeI18nTemplatePart`).
pub fn serialize_i18n_template_part(
    placeholder: &PlaceholderPiece,
    message_part: Option<&LiteralPiece>,
    fallback_span: &SourceSpan,
) -> TemplateLiteralElement {
    let mut meta_block = placeholder.text.clone();
    if let Some(associated) = &placeholder.associated_message {
        if associated.legacy_ids.is_empty() {
            meta_block = format!(
                "{}{}{}",
                meta_block,
                ID_SEPARATOR,
                compute_msg_id(&associated.message_string, &associated.meaning)
            );
        }
    }
    let text = message_part.map(|p| p.text.as_str()).unwrap_or("");
    let span = message_part
        .and_then(|p| p.source_span.clone())
        .map(SourceSpan::new)
        .unwrap_or_else(|| fallback_span.clone());
    create_cooked_raw_string(&meta_block, text, span)
}

/// Converts i18n meta information for a message (description, meaning) to a JSDoc comment as
/// expected by the Closure compiler (`i18nMetaToJSDoc`).
pub fn i18n_meta_to_jsdoc(message: &Message) -> String {
    let mut lines = vec!["/**".to_string()];
    if !message.description.is_empty() {
        let desc = message
            .description
            .replace('@', "\\@")
            .replace('\n', "\n * ");
        lines.push(format!(" * @desc {}", desc));
    } else {
        // Suppress the JSCompiler warning that a `@desc` was not given for this message.
        lines.push(" * @suppress {msgDescriptions}".to_string());
    }
    if !message.meaning.is_empty() {
        let meaning = message.meaning.replace('@', "\\@").replace('\n', "\n * ");
        lines.push(format!(" * @meaning {}", meaning));
    }
    lines.push(" */".to_string());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_placeholder_names() {
        assert_eq!(
            format_i18n_placeholder_name("START_TAG_DIV_1", true),
            "startTagDiv_1"
        );
        assert_eq!(
            format_i18n_placeholder_name("INTERPOLATION", true),
            "interpolation"
        );
        assert_eq!(format_i18n_placeholder_name("ICU_1", true), "icu_1");
        assert_eq!(
            format_i18n_placeholder_name("START_TAG_DIV_1", false),
            "START_TAG_DIV_1"
        );
        assert_eq!(
            format_i18n_placeholder_name("START_TAG_:XHTML:DIV", true),
            "startTagXhtmlDiv"
        );
    }

    #[test]
    fn prefixes_multiline_jsdoc_description_and_meaning() {
        let msg = Message::new(
            Vec::new(),
            Default::default(),
            Default::default(),
            "line 1\n  line 2".to_string(),
            "desc 1\n  desc 2".to_string(),
            String::new(),
        );
        assert_eq!(
            i18n_meta_to_jsdoc(&msg),
            "/**\n * @desc desc 1\n *   desc 2\n * @meaning line 1\n *   line 2\n */"
        );
    }

    #[test]
    fn escapes_at_signs_in_jsdoc_description_and_meaning() {
        let msg = Message::new(
            Vec::new(),
            Default::default(),
            Default::default(),
            "NDCG@10".to_string(),
            "Mention such as @portfolio-manager.".to_string(),
            String::new(),
        );
        assert_eq!(
            i18n_meta_to_jsdoc(&msg),
            "/**\n * @desc Mention such as \\@portfolio-manager.\n * @meaning NDCG\\@10\n */"
        );
    }
}
