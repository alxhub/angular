//! The XLIFF 2.0 message format, mirroring Angular's `i18n/serializers/xliff2.ts`.

use super::serializer::Serializer;
use super::xmb::visit_icu_with;
use super::xml_helper::{self as xml, Declaration, Node as XmlNode};
use crate::i18n::ast::{Message, Node};
use crate::i18n::digest::decimal_digest;

const VERSION: &str = "2.0";
const XMLNS: &str = "urn:oasis:names:tc:xliff:document:2.0";
// TODO(vicb): make this a param (s/_/-/)
const DEFAULT_SOURCE_LANG: &str = "en";
const PLACEHOLDER_TAG: &str = "ph";
const PLACEHOLDER_SPANNING_TAG: &str = "pc";

const XLIFF_TAG: &str = "xliff";
const SOURCE_TAG: &str = "source";
const UNIT_TAG: &str = "unit";

/// The XLIFF 2.0 serializer (`Xliff2`).
/// https://docs.oasis-open.org/xliff/xliff-core/v2.0/os/xliff-core-v2.0-os.html
#[derive(Debug, Default, Clone, Copy)]
pub struct Xliff2;

impl Serializer for Xliff2 {
    fn write(&self, messages: &[Message], locale: Option<&str>) -> String {
        let mut units = Vec::new();

        for message in messages {
            let mut notes = Vec::new();

            if !message.description.is_empty() {
                notes.push(XmlNode::cr(8));
                notes.push(XmlNode::tag(
                    "note",
                    &[("category", "description")],
                    vec![XmlNode::text(&message.description)],
                ));
            }

            if !message.meaning.is_empty() {
                notes.push(XmlNode::cr(8));
                notes.push(XmlNode::tag(
                    "note",
                    &[("category", "meaning")],
                    vec![XmlNode::text(&message.meaning)],
                ));
            }

            for source in &message.sources {
                let mut location = format!("{}:{}", source.file_path, source.start_line);
                if source.end_line != source.start_line {
                    location.push_str(&format!(",{}", source.end_line));
                }
                notes.push(XmlNode::cr(8));
                notes.push(XmlNode::tag(
                    "note",
                    &[("category", "location")],
                    vec![XmlNode::text(&location)],
                ));
            }

            notes.push(XmlNode::cr(6));

            let segment = XmlNode::tag(
                "segment",
                &[],
                vec![
                    XmlNode::cr(8),
                    XmlNode::tag(
                        SOURCE_TAG,
                        &[],
                        WriteVisitor::default().serialize(&message.nodes),
                    ),
                    XmlNode::cr(6),
                ],
            );

            let unit = XmlNode::tag(
                UNIT_TAG,
                &[("id", &message.id)],
                vec![
                    XmlNode::cr(6),
                    XmlNode::tag("notes", &[], notes),
                    XmlNode::cr(6),
                    segment,
                    XmlNode::cr(4),
                ],
            );

            units.push(XmlNode::cr(4));
            units.push(unit);
        }

        units.push(XmlNode::cr(2));
        let file = XmlNode::tag(
            "file",
            &[("original", "ng.template"), ("id", "ngi18n")],
            units,
        );

        let xliff = XmlNode::tag(
            XLIFF_TAG,
            &[
                ("version", VERSION),
                ("xmlns", XMLNS),
                (
                    "srcLang",
                    locale
                        .filter(|l| !l.is_empty())
                        .unwrap_or(DEFAULT_SOURCE_LANG),
                ),
            ],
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
        decimal_digest(message)
    }
}

/// `_WriteVisitor`: numbers the placeholders of a message.
#[derive(Default)]
struct WriteVisitor {
    next_placeholder_id: usize,
}

impl WriteVisitor {
    fn serialize(&mut self, nodes: &[Node]) -> Vec<XmlNode> {
        self.next_placeholder_id = 0;
        self.visit_all(nodes)
    }

    fn visit_all(&mut self, nodes: &[Node]) -> Vec<XmlNode> {
        let mut out = Vec::new();
        for node in nodes {
            out.extend(self.visit(node));
        }
        out
    }

    fn next_id(&mut self) -> String {
        let id = self.next_placeholder_id;
        self.next_placeholder_id += 1;
        id.to_string()
    }

    fn visit(&mut self, node: &Node) -> Vec<XmlNode> {
        match node {
            Node::Text(text) => vec![XmlNode::text(&text.value)],
            Node::Container(container) => self.visit_all(&container.children),
            Node::Icu(icu) => {
                // The cases are visited in order, sharing the placeholder counter.
                visit_icu_with(icu, |case| self.visit(case))
            }
            Node::TagPlaceholder(ph) => {
                let type_ = get_type_for_tag(&ph.tag);

                if ph.is_void {
                    let id = self.next_id();
                    return vec![XmlNode::tag(
                        PLACEHOLDER_TAG,
                        &[
                            ("id", &id),
                            ("equiv", &ph.start_name),
                            ("type", type_),
                            ("disp", &format!("<{}/>", ph.tag)),
                        ],
                        Vec::new(),
                    )];
                }

                let id = self.next_id();
                let attrs = [
                    ("id", id.as_str()),
                    ("equivStart", &ph.start_name),
                    ("equivEnd", &ph.close_name),
                    ("type", type_),
                    ("dispStart", &format!("<{}>", ph.tag)),
                    ("dispEnd", &format!("</{}>", ph.tag)),
                ];
                let children = self.visit_all(&ph.children);
                vec![spanning_placeholder(&attrs, children)]
            }
            Node::Placeholder(ph) => {
                let id = self.next_id();
                vec![XmlNode::tag(
                    PLACEHOLDER_TAG,
                    &[
                        ("id", &id),
                        ("equiv", &ph.name),
                        ("disp", &format!("{{{{{}}}}}", ph.value)),
                    ],
                    Vec::new(),
                )]
            }
            Node::BlockPlaceholder(ph) => {
                let id = self.next_id();
                let attrs = [
                    ("id", id.as_str()),
                    ("equivStart", &ph.start_name),
                    ("equivEnd", &ph.close_name),
                    ("type", "other"),
                    ("dispStart", &format!("@{}", ph.name)),
                    ("dispEnd", "}"),
                ];
                let children = self.visit_all(&ph.children);
                vec![spanning_placeholder(&attrs, children)]
            }
            Node::IcuPlaceholder(ph) => {
                let cases: Vec<String> = ph
                    .value
                    .cases
                    .keys()
                    .map(|value| format!("{value} {{...}}"))
                    .collect();
                let id = self.next_id();
                vec![XmlNode::tag(
                    PLACEHOLDER_TAG,
                    &[
                        ("id", &id),
                        ("equiv", &ph.name),
                        (
                            "disp",
                            &format!(
                                "{{{}, {}, {}}}",
                                ph.value.expression,
                                ph.value.icu_type,
                                cases.join(" ")
                            ),
                        ),
                    ],
                    Vec::new(),
                )]
            }
        }
    }
}

/// A `<pc>` element, holding an empty text when it has no children so that it is not
/// self-closed.
fn spanning_placeholder(attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    let children = if children.is_empty() {
        vec![XmlNode::text("")]
    } else {
        children
    };
    XmlNode::tag(PLACEHOLDER_SPANNING_TAG, attrs, children)
}

/// `getTypeForTag`.
fn get_type_for_tag(tag: &str) -> &'static str {
    match tag.to_lowercase().as_str() {
        "br" | "b" | "i" | "u" => "fmt",
        "img" => "image",
        "a" => "link",
        _ => "other",
    }
}
