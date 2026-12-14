//! Port of upstream `packages/compiler/test/i18n/message_bundle_spec.ts`.

use ng_template_parser::i18n::digest::serialize_nodes;
use ng_template_parser::i18n::serializers::Serializer;
use ng_template_parser::i18n::{Message, MessageBundle};

/// `_TestSerializer`.
struct TestSerializer;

impl Serializer for TestSerializer {
    fn write(&self, messages: &[Message], _locale: Option<&str>) -> String {
        messages
            .iter()
            .map(|msg| {
                // `${serializeNodes(msg.nodes)}` joins the array with commas.
                format!(
                    "{} ({}|{})",
                    serialize_nodes(&msg.nodes).join(","),
                    msg.meaning,
                    msg.description
                )
            })
            .collect::<Vec<_>>()
            .join("//")
    }

    fn digest(&self, msg: &Message) -> String {
        if msg.id.is_empty() {
            "default".to_string()
        } else {
            msg.id.clone()
        }
    }
}

/// `humanizeMessages`.
fn humanize_messages(catalog: &MessageBundle) -> Vec<String> {
    catalog
        .write(&TestSerializer, None)
        .split("//")
        .map(str::to_string)
        .collect()
}

mod messages {
    use super::*;

    /// `beforeEach`: `new MessageBundle(new HtmlParser(), [], {})`.
    fn new_messages() -> MessageBundle {
        MessageBundle::new(vec![], vec![], None, true)
    }

    #[test]
    fn should_extract_the_message_to_the_catalog() {
        let mut messages = new_messages();
        messages.update_from_template(r#"<p i18n="m|d">Translate Me</p>"#, "url");
        assert_eq!(humanize_messages(&messages), vec!["Translate Me (m|d)"]);
    }

    #[test]
    fn should_extract_and_dedup_messages() {
        let mut messages = new_messages();
        messages.update_from_template(
            r#"<p i18n="m|d@@1">Translate Me</p><p i18n="@@2">Translate Me</p><p i18n="@@2">Translate Me</p>"#,
            "url",
        );
        assert_eq!(
            humanize_messages(&messages),
            vec!["Translate Me (m|d)", "Translate Me (|)"]
        );
    }
}
