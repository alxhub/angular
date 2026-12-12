//! ngtsc hands `i18nPreserveWhitespaceForLegacyExtraction` both to the xi18n operation
//! (`MessageBundle`'s `preserveWhitespace`) and to the component handler
//! (`i18nPreserveSignificantWhitespace`, `parseTemplate`'s `preserveSignificantWhitespace`), so
//! that the ids compiled code uses (`MSG_EXTERNAL_<id>`) are the ids extracted for translation.
//! These check that invariant on the fixtures of `whitespace_sensitivity_spec`, in both modes.

use ng_template_parser::i18n::I18nMeta;
use ng_template_parser::r3_ast::Node;
use ng_template_parser::{parse_template, ParseTemplateOptions};

use super::whitespace_sensitivity_spec::*;

/// The ids of the root messages of the template's `i18n` elements, as the compile path computes
/// them.
fn compiled_ids(template: &str, preserve_significant_whitespace: bool) -> Vec<String> {
    let parsed = parse_template(
        template,
        "url",
        &ParseTemplateOptions {
            preserve_significant_whitespace: Some(preserve_significant_whitespace),
            ..Default::default()
        },
    );
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let mut ids = Vec::new();
    collect_element_message_ids(&parsed.nodes, &mut ids);
    ids
}

/// The ids of the root messages of `i18n` elements, in document order.
fn collect_element_message_ids(nodes: &[Node], ids: &mut Vec<String>) {
    for node in nodes {
        let Node::Element(el) = node else {
            continue;
        };
        if let Some(I18nMeta::Message(message)) = &el.i18n {
            ids.push(message.id.clone());
        }
        collect_element_message_ids(&el.children, ids);
    }
}

fn extracted_ids(template: &str, preserve_whitespace: bool) -> Vec<String> {
    extract_messages(template, preserve_whitespace)
        .into_iter()
        .map(|message| message.id)
        .collect()
}

const FIXTURES: &[&str] = &[
    ONE_LINE,
    MULTI_LINE,
    NOT_INDENTED,
    INDENTED,
    WRAPPED_INITIAL,
    WRAPPED_ADJUSTED,
    UNTRIMMED,
    TRIMMED,
];

#[test]
fn compiled_ids_are_the_extracted_ids_when_whitespace_is_not_preserved() {
    for fixture in FIXTURES {
        let template = fixture.trim();
        assert_eq!(
            compiled_ids(template, false),
            extracted_ids(template, false),
            "{template}"
        );
    }
}

#[test]
fn compiled_ids_are_the_extracted_ids_when_whitespace_is_preserved() {
    for fixture in FIXTURES {
        let template = fixture.trim();
        assert_eq!(
            compiled_ids(template, true),
            extracted_ids(template, true),
            "{template}"
        );
    }
}
