//! Port of upstream `packages/compiler/test/i18n/serializers/xml_helper_spec.ts`.

use ng_template_parser::i18n::serializers::xml_helper::{self as xml, Declaration, Node};

#[test]
fn should_serialize_xml_declaration() {
    assert_eq!(
        xml::serialize(&[Node::Declaration(Declaration::new(&[("version", "1.0")]))]),
        r#"<?xml version="1.0" ?>"#
    );
}

#[test]
fn should_serialize_text_node() {
    assert_eq!(xml::serialize(&[Node::text("foo bar")]), "foo bar");
}

#[test]
fn should_escape_text_nodes() {
    assert_eq!(xml::serialize(&[Node::text("<>")]), "&lt;&gt;");
}

#[test]
fn should_serialize_xml_nodes_without_children() {
    assert_eq!(
        xml::serialize(&[Node::tag("el", &[("foo", "bar")], vec![])]),
        r#"<el foo="bar"/>"#
    );
}

#[test]
fn should_serialize_xml_nodes_with_children() {
    assert_eq!(
        xml::serialize(&[Node::tag(
            "parent",
            &[],
            vec![Node::tag("child", &[], vec![Node::text("content")])]
        )]),
        "<parent><child>content</child></parent>"
    );
}

#[test]
fn should_serialize_node_lists() {
    assert_eq!(
        xml::serialize(&[
            Node::tag("el", &[("order", "0")], vec![]),
            Node::tag("el", &[("order", "1")], vec![])
        ]),
        r#"<el order="0"/><el order="1"/>"#
    );
}

#[test]
fn should_escape_attribute_values() {
    assert_eq!(
        xml::serialize(&[Node::tag("el", &[("foo", r#"<">"#)], vec![])]),
        r#"<el foo="&lt;&quot;&gt;"/>"#
    );
}
