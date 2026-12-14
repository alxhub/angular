//! The XMB message format, mirroring Angular's `i18n/serializers/xmb.ts`.

use super::serializer::{PlaceholderMapper, Serializer, SimplePlaceholderMapper};
use super::xml_helper::{self as xml, Declaration, Doctype, Node as XmlNode};
use crate::i18n::ast::{Icu, Message, Node};
use crate::i18n::digest::decimal_digest;

/// Defines the `handler` value on the serialized XMB, indicating that Angular generated the
/// bundle. This is useful for analytics in Translation Console.
const XMB_HANDLER: &str = "angular";

const MESSAGES_TAG: &str = "messagebundle";
const MESSAGE_TAG: &str = "msg";
const PLACEHOLDER_TAG: &str = "ph";
const EXAMPLE_TAG: &str = "ex";
const SOURCE_TAG: &str = "source";

const DOCTYPE: &str = "<!ELEMENT messagebundle (msg)*>
<!ATTLIST messagebundle class CDATA #IMPLIED>

<!ELEMENT msg (#PCDATA|ph|source)*>
<!ATTLIST msg id CDATA #IMPLIED>
<!ATTLIST msg seq CDATA #IMPLIED>
<!ATTLIST msg name CDATA #IMPLIED>
<!ATTLIST msg desc CDATA #IMPLIED>
<!ATTLIST msg meaning CDATA #IMPLIED>
<!ATTLIST msg obsolete (obsolete) #IMPLIED>
<!ATTLIST msg xml:space (default|preserve) \"default\">
<!ATTLIST msg is_hidden CDATA #IMPLIED>

<!ELEMENT source (#PCDATA)>

<!ELEMENT ph (#PCDATA|ex)*>
<!ATTLIST ph name CDATA #REQUIRED>

<!ELEMENT ex (#PCDATA)>";

/// The XMB serializer (`Xmb`).
///
/// TODO(parity): upstream's `load` throws `Unsupported` too; translations come back as XTB.
#[derive(Debug, Default, Clone, Copy)]
pub struct Xmb;

impl Serializer for Xmb {
    fn write(&self, messages: &[Message], _locale: Option<&str>) -> String {
        let mut root_children = Vec::new();

        for message in messages {
            let mut attrs: Vec<(&str, &str)> = vec![("id", &message.id)];
            if !message.description.is_empty() {
                attrs.push(("desc", &message.description));
            }
            if !message.meaning.is_empty() {
                attrs.push(("meaning", &message.meaning));
            }

            let mut children: Vec<XmlNode> = message
                .sources
                .iter()
                .map(|source| {
                    let mut location = format!("{}:{}", source.file_path, source.start_line);
                    if source.end_line != source.start_line {
                        location.push_str(&format!(",{}", source.end_line));
                    }
                    XmlNode::tag(SOURCE_TAG, &[], vec![XmlNode::text(&location)])
                })
                .collect();
            children.extend(serialize_nodes(&message.nodes));

            root_children.push(XmlNode::cr(2));
            root_children.push(XmlNode::tag(MESSAGE_TAG, &attrs, children));
        }

        root_children.push(XmlNode::cr(0));
        let mut root = XmlNode::tag(MESSAGES_TAG, &[("handler", XMB_HANDLER)], root_children);
        add_default_examples(&mut root);

        xml::serialize(&[
            XmlNode::Declaration(Declaration::new(&[
                ("version", "1.0"),
                ("encoding", "UTF-8"),
            ])),
            XmlNode::cr(0),
            XmlNode::Doctype(Doctype {
                root_tag: MESSAGES_TAG.to_string(),
                dtd: DOCTYPE.to_string(),
            }),
            XmlNode::cr(0),
            root,
            XmlNode::cr(0),
        ])
    }

    fn digest(&self, message: &Message) -> String {
        digest(message)
    }

    fn create_name_mapper(&self, message: &Message) -> Option<Box<dyn PlaceholderMapper>> {
        Some(Box::new(SimplePlaceholderMapper::new(
            message,
            to_public_name,
        )))
    }
}

/// The XMB id of a message (`digest`): its custom id, else its decimal digest.
pub fn digest(message: &Message) -> String {
    decimal_digest(message)
}

/// XMB/XTB placeholders can only contain A-Z, 0-9 and _ (`toPublicName`). The replacement is per
/// UTF-16 code unit, as the JavaScript regex replaces.
pub fn to_public_name(internal_name: &str) -> String {
    let mut out = String::with_capacity(internal_name.len());
    for c in internal_name.chars().flat_map(char::to_uppercase) {
        if c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' {
            out.push(c);
        } else {
            out.extend(std::iter::repeat_n('_', c.len_utf16()));
        }
    }
    out
}

/// `_Visitor.serialize`.
fn serialize_nodes(nodes: &[Node]) -> Vec<XmlNode> {
    nodes.iter().flat_map(visit).collect()
}

fn visit(node: &Node) -> Vec<XmlNode> {
    match node {
        Node::Text(text) => vec![XmlNode::text(&text.value)],
        Node::Container(container) => serialize_nodes(&container.children),
        Node::Icu(icu) => visit_icu(icu),
        Node::TagPlaceholder(ph) => {
            let start_tag_as_text = format!("<{}>", ph.tag);
            // TC requires PH to have a non empty EX, and uses the text node to show the
            // "original" value.
            let start_tag_ph = placeholder(&ph.start_name, &start_tag_as_text);
            if ph.is_void {
                // void tags have no children nor closing tags
                return vec![start_tag_ph];
            }

            let close_tag_ph = placeholder(&ph.close_name, &format!("</{}>", ph.tag));
            let mut nodes = vec![start_tag_ph];
            nodes.extend(serialize_nodes(&ph.children));
            nodes.push(close_tag_ph);
            nodes
        }
        Node::Placeholder(ph) => {
            // Example tag needs to be not-empty for TC.
            vec![placeholder(&ph.name, &format!("{{{{{}}}}}", ph.value))]
        }
        Node::BlockPlaceholder(ph) => {
            let mut nodes = vec![placeholder(&ph.start_name, &format!("@{}", ph.name))];
            nodes.extend(serialize_nodes(&ph.children));
            nodes.push(placeholder(&ph.close_name, "}"));
            nodes
        }
        Node::IcuPlaceholder(ph) => {
            let icu_cases: Vec<String> = ph
                .value
                .cases
                .keys()
                .map(|value| format!("{value} {{...}}"))
                .collect();
            let icu_as_text = format!(
                "{{{}, {}, {}}}",
                ph.value.expression,
                ph.value.icu_type,
                icu_cases.join(" ")
            );
            vec![placeholder(&ph.name, &icu_as_text)]
        }
    }
}

/// `<ph name="…"><ex>text</ex>text</ph>`.
fn placeholder(name: &str, text: &str) -> XmlNode {
    let as_text = XmlNode::text(text);
    let example = XmlNode::tag(EXAMPLE_TAG, &[], vec![as_text.clone()]);
    XmlNode::tag(PLACEHOLDER_TAG, &[("name", name)], vec![example, as_text])
}

/// `visitIcu`, shared by the XMB and XLIFF writers.
pub(crate) fn visit_icu_with(
    icu: &Icu,
    mut visit_case: impl FnMut(&Node) -> Vec<XmlNode>,
) -> Vec<XmlNode> {
    let expression_placeholder = icu.expression_placeholder.as_deref().unwrap_or("undefined");
    let mut nodes = vec![XmlNode::text(&format!(
        "{{{}, {}, ",
        expression_placeholder, icu.icu_type
    ))];

    for (c, case) in icu.cases.iter() {
        nodes.push(XmlNode::text(&format!("{c} {{")));
        nodes.extend(visit_case(case));
        nodes.push(XmlNode::text("} "));
    }

    nodes.push(XmlNode::text("}"));
    nodes
}

fn visit_icu(icu: &Icu) -> Vec<XmlNode> {
    visit_icu_with(icu, visit)
}

/// TC requires at least one non-empty example on placeholders (`ExampleVisitor`).
fn add_default_examples(node: &mut XmlNode) {
    let XmlNode::Tag(tag) = node else {
        return;
    };
    if tag.name == PLACEHOLDER_TAG {
        if tag.children.is_empty() {
            let ex_text = XmlNode::text(tag.attr("name").unwrap_or("..."));
            tag.children = vec![XmlNode::tag(EXAMPLE_TAG, &[], vec![ex_text])];
        }
    } else {
        for child in &mut tag.children {
            add_default_examples(child);
        }
    }
}
