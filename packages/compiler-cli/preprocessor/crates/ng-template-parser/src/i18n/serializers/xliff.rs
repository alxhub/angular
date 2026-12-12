//! The XLIFF 1.2 message format, mirroring Angular's `i18n/serializers/xliff.ts`.

use super::serializer::Serializer;
use super::xmb::visit_icu_with;
use super::xml_helper::{self as xml, Declaration, Node as XmlNode};
use crate::i18n::ast::{Message, Node};

const VERSION: &str = "1.2";
const XMLNS: &str = "urn:oasis:names:tc:xliff:document:1.2";
// TODO(vicb): make this a param (s/_/-/)
const DEFAULT_SOURCE_LANG: &str = "en";
const PLACEHOLDER_TAG: &str = "x";

const SOURCE_TAG: &str = "source";
const UNIT_TAG: &str = "trans-unit";
const CONTEXT_GROUP_TAG: &str = "context-group";
const CONTEXT_TAG: &str = "context";

/// The XLIFF 1.2 serializer (`Xliff`).
/// https://docs.oasis-open.org/xliff/v1.2/os/xliff-core.html
/// https://docs.oasis-open.org/xliff/v1.2/xliff-profile-html/xliff-profile-html-1.2.html
#[derive(Debug, Default, Clone, Copy)]
pub struct Xliff;

impl Serializer for Xliff {
    fn write(&self, messages: &[Message], locale: Option<&str>) -> String {
        let mut trans_units = Vec::new();

        for message in messages {
            let mut context_tags = Vec::new();
            for source in &message.sources {
                let line = source.start_line.to_string();
                let context_group = XmlNode::tag(
                    CONTEXT_GROUP_TAG,
                    &[("purpose", "location")],
                    vec![
                        XmlNode::cr(10),
                        XmlNode::tag(
                            CONTEXT_TAG,
                            &[("context-type", "sourcefile")],
                            vec![XmlNode::text(&source.file_path)],
                        ),
                        XmlNode::cr(10),
                        XmlNode::tag(
                            CONTEXT_TAG,
                            &[("context-type", "linenumber")],
                            vec![XmlNode::text(&line)],
                        ),
                        XmlNode::cr(8),
                    ],
                );
                context_tags.push(XmlNode::cr(8));
                context_tags.push(context_group);
            }

            let mut children = vec![
                XmlNode::cr(8),
                XmlNode::tag(SOURCE_TAG, &[], serialize_nodes(&message.nodes)),
            ];
            children.extend(context_tags);

            if !message.description.is_empty() {
                children.push(XmlNode::cr(8));
                children.push(XmlNode::tag(
                    "note",
                    &[("priority", "1"), ("from", "description")],
                    vec![XmlNode::text(&message.description)],
                ));
            }

            if !message.meaning.is_empty() {
                children.push(XmlNode::cr(8));
                children.push(XmlNode::tag(
                    "note",
                    &[("priority", "1"), ("from", "meaning")],
                    vec![XmlNode::text(&message.meaning)],
                ));
            }

            children.push(XmlNode::cr(6));

            trans_units.push(XmlNode::cr(6));
            trans_units.push(XmlNode::tag(
                UNIT_TAG,
                &[("id", &message.id), ("datatype", "html")],
                children,
            ));
        }

        trans_units.push(XmlNode::cr(4));
        let body = XmlNode::tag("body", &[], trans_units);
        let file = XmlNode::tag(
            "file",
            &[
                (
                    "source-language",
                    locale
                        .filter(|l| !l.is_empty())
                        .unwrap_or(DEFAULT_SOURCE_LANG),
                ),
                ("datatype", "plaintext"),
                ("original", "ng2.template"),
            ],
            vec![XmlNode::cr(4), body, XmlNode::cr(2)],
        );
        let xliff = XmlNode::tag(
            "xliff",
            &[("version", VERSION), ("xmlns", XMLNS)],
            vec![XmlNode::cr(2), file, XmlNode::cr(0)],
        );

        xml::serialize(&[
            XmlNode::Declaration(Declaration::new(&[
                ("version", "1.0"),
                ("encoding", "UTF-8"),
            ])),
            XmlNode::cr(0),
            xliff,
            XmlNode::cr(0),
        ])
    }

    fn digest(&self, message: &Message) -> String {
        crate::i18n::digest::digest(message)
    }
}

/// `_WriteVisitor.serialize`.
fn serialize_nodes(nodes: &[Node]) -> Vec<XmlNode> {
    nodes.iter().flat_map(visit).collect()
}

fn visit(node: &Node) -> Vec<XmlNode> {
    match node {
        Node::Text(text) => vec![XmlNode::text(&text.value)],
        Node::Container(container) => serialize_nodes(&container.children),
        Node::Icu(icu) => visit_icu_with(icu, visit),
        Node::TagPlaceholder(ph) => {
            let ctype = get_ctype_for_tag(&ph.tag);

            if ph.is_void {
                // void tags have no children nor closing tags
                return vec![XmlNode::tag(
                    PLACEHOLDER_TAG,
                    &[
                        ("id", &ph.start_name),
                        ("ctype", &ctype),
                        ("equiv-text", &format!("<{}/>", ph.tag)),
                    ],
                    Vec::new(),
                )];
            }

            let start_tag_ph = XmlNode::tag(
                PLACEHOLDER_TAG,
                &[
                    ("id", &ph.start_name),
                    ("ctype", &ctype),
                    ("equiv-text", &format!("<{}>", ph.tag)),
                ],
                Vec::new(),
            );
            let close_tag_ph = XmlNode::tag(
                PLACEHOLDER_TAG,
                &[
                    ("id", &ph.close_name),
                    ("ctype", &ctype),
                    ("equiv-text", &format!("</{}>", ph.tag)),
                ],
                Vec::new(),
            );

            let mut nodes = vec![start_tag_ph];
            nodes.extend(serialize_nodes(&ph.children));
            nodes.push(close_tag_ph);
            nodes
        }
        Node::Placeholder(ph) => vec![XmlNode::tag(
            PLACEHOLDER_TAG,
            &[
                ("id", &ph.name),
                ("equiv-text", &format!("{{{{{}}}}}", ph.value)),
            ],
            Vec::new(),
        )],
        Node::BlockPlaceholder(ph) => {
            let ctype = format!("x-{}", block_ctype_name(&ph.name));
            let start_tag_ph = XmlNode::tag(
                PLACEHOLDER_TAG,
                &[
                    ("id", &ph.start_name),
                    ("ctype", &ctype),
                    ("equiv-text", &format!("@{}", ph.name)),
                ],
                Vec::new(),
            );
            let close_tag_ph = XmlNode::tag(
                PLACEHOLDER_TAG,
                &[
                    ("id", &ph.close_name),
                    ("ctype", &ctype),
                    ("equiv-text", "}"),
                ],
                Vec::new(),
            );

            let mut nodes = vec![start_tag_ph];
            nodes.extend(serialize_nodes(&ph.children));
            nodes.push(close_tag_ph);
            nodes
        }
        Node::IcuPlaceholder(ph) => {
            let cases: Vec<String> = ph
                .value
                .cases
                .keys()
                .map(|value| format!("{value} {{...}}"))
                .collect();
            let equiv_text = format!(
                "{{{}, {}, {}}}",
                ph.value.expression,
                ph.value.icu_type,
                cases.join(" ")
            );
            vec![XmlNode::tag(
                PLACEHOLDER_TAG,
                &[("id", &ph.name), ("equiv-text", &equiv_text)],
                Vec::new(),
            )]
        }
    }
}

/// `name.toLowerCase().replace(/[^a-z0-9]/g, '-')`, per UTF-16 code unit.
pub(crate) fn block_ctype_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else {
            out.extend(std::iter::repeat_n('-', c.len_utf16()));
        }
    }
    out
}

/// `getCtypeForTag`.
fn get_ctype_for_tag(tag: &str) -> String {
    match tag.to_lowercase().as_str() {
        "br" => "lb".to_string(),
        "img" => "image".to_string(),
        _ => format!("x-{tag}"),
    }
}
