//! Port of upstream `packages/compiler/test/ml_parser/html_parser_spec.ts`.

use ng_template_parser::ml_parser::ast::{self as html, Element, Expansion, Node, NodeRef};
use ng_template_parser::ml_parser::{HtmlParser, ParseTreeError, ParseTreeResult, TokenizeOptions};
use serde_json::{json, Value};

use crate::ast_spec_utils::{
    humanize_dom, humanize_dom_source_spans, humanize_line_column, humanize_nodes,
};

/// Upstream `parser.parse(input, url)` with a fresh `HtmlParser` (the spec's `beforeEach`).
fn parse(input: &str, url: &str) -> ParseTreeResult {
    HtmlParser::new().parse(input, url, None)
}

/// Upstream `parser.parse(input, url, options)`.
fn parse_with(input: &str, url: &str, options: &TokenizeOptions) -> ParseTreeResult {
    HtmlParser::new().parse(input, url, Some(options))
}

/// Upstream `{tokenizeExpansionForms: true}`.
fn expansion_forms() -> TokenizeOptions {
    TokenizeOptions {
        tokenize_expansion_forms: true,
        ..Default::default()
    }
}

/// Upstream `{selectorlessEnabled: true}`.
fn selectorless() -> TokenizeOptions {
    TokenizeOptions {
        selectorless_enabled: true,
        ..Default::default()
    }
}

/// Upstream `new ParseTreeResult(nodes, [])`.
fn tree(nodes: &[Node]) -> ParseTreeResult {
    ParseTreeResult {
        root_nodes: nodes.to_vec(),
        errors: vec![],
    }
}

/// Upstream `node as html.Element`.
fn as_element(node: &Node) -> &Element {
    match node {
        Node::Element(element) => element,
        other => panic!("expected an Element, got {other:?}"),
    }
}

/// Upstream `node as html.Expansion`.
fn as_expansion(node: &Node) -> &Expansion {
    match node {
        Node::Expansion(expansion) => expansion,
        other => panic!("expected an Expansion, got {other:?}"),
    }
}

/// Upstream `humanizeErrors`.
pub fn humanize_errors(errors: &[ParseTreeError]) -> Value {
    Value::Array(
        errors
            .iter()
            .map(|e| match e {
                // Parser errors
                ParseTreeError::Tree(e) => {
                    json!([e.element_name, e.msg, humanize_line_column(&e.span.start)])
                }
                // Tokenizer errors
                ParseTreeError::Tokenizer(e) => {
                    json!([e.msg, humanize_line_column(&e.span.start)])
                }
            })
            .collect(),
    )
}

mod html_parser {
    use super::*;

    mod parse {
        use super::*;

        mod text_nodes {
            use super::*;

            #[test]
            fn should_parse_root_level_text_nodes() {
                assert_eq!(
                    humanize_dom(&parse("a", "TestComp")),
                    json!([["Text", "a", 0, ["a"]]])
                );
            }

            #[test]
            fn should_parse_text_nodes_inside_regular_elements() {
                assert_eq!(
                    humanize_dom(&parse("<div>a</div>", "TestComp")),
                    json!([["Element", "div", 0], ["Text", "a", 1, ["a"]]])
                );
            }

            #[test]
            fn should_parse_text_nodes_inside_ng_template_elements() {
                assert_eq!(
                    humanize_dom(&parse("<ng-template>a</ng-template>", "TestComp")),
                    json!([["Element", "ng-template", 0], ["Text", "a", 1, ["a"]]])
                );
            }

            #[test]
            fn should_parse_cdata() {
                assert_eq!(
                    humanize_dom(&parse("<![CDATA[text]]>", "TestComp")),
                    json!([["Text", "text", 0, ["text"]]])
                );
            }

            #[test]
            fn should_parse_text_nodes_with_html_entities_5_hex_digits() {
                // Test with 🛈 (U+1F6C8 - Circled Information Source)
                assert_eq!(
                    humanize_dom(&parse("<div>&#x1F6C8;</div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        [
                            "Text",
                            "\u{1F6C8}",
                            1,
                            [""],
                            ["\u{1F6C8}", "&#x1F6C8;"],
                            [""]
                        ],
                    ])
                );
            }

            #[test]
            fn should_parse_text_nodes_with_decimal_html_entities_5_digits() {
                // Test with 🛈 (U+1F6C8 - Circled Information Source) as decimal 128712
                assert_eq!(
                    humanize_dom(&parse("<div>&#128712;</div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        [
                            "Text",
                            "\u{1F6C8}",
                            1,
                            [""],
                            ["\u{1F6C8}", "&#128712;"],
                            [""]
                        ],
                    ])
                );
            }

            #[test]
            fn should_parse_named_html_entities_containing_digits() {
                assert_eq!(
                    humanize_dom(&parse("<div>&sup1;</div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        ["Text", "\u{00B9}", 1, [""], ["\u{00B9}", "&sup1;"], [""]],
                    ])
                );
                assert_eq!(
                    humanize_dom(&parse("<div>&frac12;</div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        ["Text", "\u{00BD}", 1, [""], ["\u{00BD}", "&frac12;"], [""]],
                    ])
                );
            }

            #[test]
            fn should_normalize_line_endings_within_cdata() {
                let parsed = parse("<![CDATA[ line 1 \r\n line 2 ]]>", "TestComp");
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([["Text", " line 1 \n line 2 ", 0, [" line 1 \n line 2 "]]])
                );
                assert_eq!(parsed.errors, vec![]);
            }
        }

        mod elements {
            use super::*;

            #[test]
            fn should_parse_root_level_elements() {
                assert_eq!(
                    humanize_dom(&parse("<div></div>", "TestComp")),
                    json!([["Element", "div", 0]])
                );
            }

            #[test]
            fn should_parse_elements_inside_of_regular_elements() {
                assert_eq!(
                    humanize_dom(&parse("<div><span></span></div>", "TestComp")),
                    json!([["Element", "div", 0], ["Element", "span", 1]])
                );
            }

            #[test]
            fn should_parse_elements_inside_ng_template_elements() {
                assert_eq!(
                    humanize_dom(&parse(
                        "<ng-template><span></span></ng-template>",
                        "TestComp"
                    )),
                    json!([["Element", "ng-template", 0], ["Element", "span", 1]])
                );
            }

            #[test]
            fn should_support_void_elements() {
                assert_eq!(
                    humanize_dom(&parse(
                        "<link rel=\"author license\" href=\"/about\">",
                        "TestComp"
                    )),
                    json!([
                        ["Element", "link", 0],
                        ["Attribute", "rel", "author license", ["author license"]],
                        ["Attribute", "href", "/about", ["/about"]],
                    ])
                );
            }

            #[test]
            fn should_indicate_whether_an_element_is_void() {
                let nodes = parse("<input><div></div>", "TestComp").root_nodes;
                assert_eq!(as_element(&nodes[0]).name, "input");
                assert!(as_element(&nodes[0]).is_void);
                assert_eq!(as_element(&nodes[1]).name, "div");
                assert!(!as_element(&nodes[1]).is_void);
            }

            #[test]
            fn should_not_error_on_void_elements_from_html5_spec() {
                // https://html.spec.whatwg.org/multipage/syntax.html#syntax-elements without:
                // <base> - it can be present in head only
                // <meta> - it can be present in head only
                // <command> - obsolete
                // <keygen> - obsolete
                for html in [
                    "<map><area></map>",
                    "<div><br></div>",
                    "<colgroup><col></colgroup>",
                    "<div><embed></div>",
                    "<div><hr></div>",
                    "<div><img></div>",
                    "<div><input></div>",
                    "<object><param>/<object>",
                    "<audio><source></audio>",
                    "<audio><track></audio>",
                    "<p><wbr></p>",
                ] {
                    assert_eq!(parse(html, "TestComp").errors, vec![], "{html}");
                }
            }

            #[test]
            fn should_close_void_elements_on_text_nodes() {
                assert_eq!(
                    humanize_dom(&parse("<p>before<br>after</p>", "TestComp")),
                    json!([
                        ["Element", "p", 0],
                        ["Text", "before", 1, ["before"]],
                        ["Element", "br", 1],
                        ["Text", "after", 1, ["after"]],
                    ])
                );
            }

            #[test]
            fn should_support_optional_end_tags() {
                assert_eq!(
                    humanize_dom(&parse("<div><p>1<p>2</div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        ["Element", "p", 1],
                        ["Text", "1", 2, ["1"]],
                        ["Element", "p", 1],
                        ["Text", "2", 2, ["2"]],
                    ])
                );
            }

            #[test]
            fn should_support_nested_elements() {
                assert_eq!(
                    humanize_dom(&parse("<ul><li><ul><li></li></ul></li></ul>", "TestComp")),
                    json!([
                        ["Element", "ul", 0],
                        ["Element", "li", 1],
                        ["Element", "ul", 2],
                        ["Element", "li", 3],
                    ])
                );
            }

            /// Certain elements (like <tr> or <col>) require parent elements of a certain type
            /// (ex. <tr> can only be inside <tbody> / <thead>). The Angular HTML parser doesn't
            /// validate those HTML compliancy rules as "problematic" elements can be projected -
            /// in such case HTML (as written in an Angular template) might be "invalid"
            /// (spec-wise) but the resulting DOM will still be correct.
            #[test]
            fn should_not_wraps_elements_in_a_required_parent() {
                assert_eq!(
                    humanize_dom(&parse("<div><tr></tr></div>", "TestComp")),
                    json!([["Element", "div", 0], ["Element", "tr", 1]])
                );
            }

            #[test]
            fn should_support_explicit_namespace() {
                assert_eq!(
                    humanize_dom(&parse("<myns:div></myns:div>", "TestComp")),
                    json!([["Element", ":myns:div", 0]])
                );
            }

            #[test]
            fn should_support_implicit_namespace() {
                assert_eq!(
                    humanize_dom(&parse("<svg></svg>", "TestComp")),
                    json!([["Element", ":svg:svg", 0]])
                );
            }

            #[test]
            fn should_propagate_the_namespace() {
                assert_eq!(
                    humanize_dom(&parse("<myns:div><p></p></myns:div>", "TestComp")),
                    json!([["Element", ":myns:div", 0], ["Element", ":myns:p", 1]])
                );
            }

            #[test]
            fn should_match_closing_tags_case_sensitive() {
                let errors = parse("<DiV><P></p></dIv>", "TestComp").errors;
                assert_eq!(errors.len(), 2);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([
                        [
                            "p",
                            "Unexpected closing tag \"p\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
                            "0:8",
                        ],
                        [
                            "dIv",
                            "Unexpected closing tag \"dIv\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
                            "0:12",
                        ],
                    ])
                );
            }

            #[test]
            fn should_support_self_closing_void_elements() {
                assert_eq!(
                    humanize_dom(&parse("<input />", "TestComp")),
                    json!([["Element", "input", 0, "#selfClosing"]])
                );
            }

            #[test]
            fn should_support_self_closing_foreign_elements() {
                assert_eq!(
                    humanize_dom(&parse("<math />", "TestComp")),
                    json!([["Element", ":math:math", 0, "#selfClosing"]])
                );
            }

            #[test]
            fn should_ignore_lf_immediately_after_textarea_pre_and_listing() {
                assert_eq!(
                    humanize_dom(&parse(
                        "<p>\n</p><textarea>\n</textarea><pre>\n\n</pre><listing>\n\n</listing>",
                        "TestComp",
                    )),
                    json!([
                        ["Element", "p", 0],
                        ["Text", "\n", 1, ["\n"]],
                        ["Element", "textarea", 0],
                        ["Element", "pre", 0],
                        ["Text", "\n", 1, ["\n"]],
                        ["Element", "listing", 0],
                        ["Text", "\n", 1, ["\n"]],
                    ])
                );
            }

            #[test]
            fn should_normalize_line_endings_in_text() {
                let mut parsed: ParseTreeResult;
                parsed = parse("<title> line 1 \r\n line 2 </title>", "TestComp");
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "title", 0],
                        ["Text", " line 1 \n line 2 ", 1, [" line 1 \n line 2 "]],
                    ])
                );
                assert_eq!(parsed.errors, vec![]);

                parsed = parse("<script> line 1 \r\n line 2 </script>", "TestComp");
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "script", 0],
                        ["Text", " line 1 \n line 2 ", 1, [" line 1 \n line 2 "]],
                    ])
                );
                assert_eq!(parsed.errors, vec![]);

                parsed = parse("<div> line 1 \r\n line 2 </div>", "TestComp");
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "div", 0],
                        ["Text", " line 1 \n line 2 ", 1, [" line 1 \n line 2 "]],
                    ])
                );
                assert_eq!(parsed.errors, vec![]);

                parsed = parse("<span> line 1 \r\n line 2 </span>", "TestComp");
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "span", 0],
                        ["Text", " line 1 \n line 2 ", 1, [" line 1 \n line 2 "]],
                    ])
                );
                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_parse_element_with_javascript_keyword_tag_name() {
                assert_eq!(
                    humanize_dom(&parse("<constructor></constructor>", "TestComp")),
                    json!([["Element", "constructor", 0]])
                );
            }
        }

        mod attributes {
            use super::*;

            #[test]
            fn should_parse_attributes_on_regular_elements_case_sensitive() {
                assert_eq!(
                    humanize_dom(&parse("<div kEy=\"v\" key2=v2></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        ["Attribute", "kEy", "v", ["v"]],
                        ["Attribute", "key2", "v2", ["v2"]],
                    ])
                );
            }

            #[test]
            fn should_parse_attributes_containing_interpolation() {
                assert_eq!(
                    humanize_dom(&parse("<div foo=\"1{{message}}2\"></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        [
                            "Attribute",
                            "foo",
                            "1{{message}}2",
                            ["1"],
                            ["{{", "message", "}}"],
                            ["2"]
                        ],
                    ])
                );
            }

            #[test]
            fn should_parse_attributes_containing_unquoted_interpolation() {
                assert_eq!(
                    humanize_dom(&parse("<div foo={{message}}></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        [
                            "Attribute",
                            "foo",
                            "{{message}}",
                            [""],
                            ["{{", "message", "}}"],
                            [""]
                        ],
                    ])
                );
            }

            #[test]
            fn should_parse_bound_inputs_with_expressions_containing_newlines() {
                assert_eq!(
                    humanize_dom(&parse(
                        &("<app-component\n                        [attr]=\"[\n                        {text: 'some text',url:'//www.google.com'},\n                        {text:'other text',url:'//www.google.com'}]\">".to_owned()
                            + "</app-component>"),
                        "TestComp",
                    )),
                    json!([
                        ["Element", "app-component", 0],
                        [
                            "Attribute",
                            "[attr]",
                            "[\n                        {text: 'some text',url:'//www.google.com'},\n                        {text:'other text',url:'//www.google.com'}]",
                            [
                                "[\n                        {text: 'some text',url:'//www.google.com'},\n                        {text:'other text',url:'//www.google.com'}]",
                            ],
                        ],
                    ])
                );
            }

            #[test]
            fn should_parse_attributes_containing_encoded_entities() {
                assert_eq!(
                    humanize_dom(&parse("<div foo=\"&amp;\"></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        ["Attribute", "foo", "&", [""], ["&", "&amp;"], [""]],
                    ])
                );
            }

            #[test]
            fn should_parse_attributes_containing_encoded_entities_5_hex_digits() {
                // Test with 🛈 (U+1F6C8 - Circled Information Source)
                assert_eq!(
                    humanize_dom(&parse("<div foo=\"&#x1F6C8;\"></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        [
                            "Attribute",
                            "foo",
                            "\u{1F6C8}",
                            [""],
                            ["\u{1F6C8}", "&#x1F6C8;"],
                            [""]
                        ],
                    ])
                );
            }

            #[test]
            fn should_parse_attributes_containing_encoded_decimal_entities_5_digits() {
                // Test with 🛈 (U+1F6C8 - Circled Information Source) as decimal 128712
                assert_eq!(
                    humanize_dom(&parse("<div foo=\"&#128712;\"></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0],
                        [
                            "Attribute",
                            "foo",
                            "\u{1F6C8}",
                            [""],
                            ["\u{1F6C8}", "&#128712;"],
                            [""]
                        ],
                    ])
                );
            }

            #[test]
            fn should_decode_html_entities_in_interpolated_attributes() {
                // Note that the detail of decoding corner-cases is tested in the
                // "should decode HTML entities in interpolations" spec.
                assert_eq!(
                    humanize_dom_source_spans(&parse("<div foo=\"{{&amp;}}\"></div>", "TestComp")),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div foo=\"{{&amp;}}\"></div>",
                            "<div foo=\"{{&amp;}}\">",
                            "</div>",
                        ],
                        [
                            "Attribute",
                            "foo",
                            "{{&}}",
                            [""],
                            ["{{", "&amp;", "}}"],
                            [""],
                            "foo=\"{{&amp;}}\""
                        ],
                    ])
                );
            }

            #[test]
            fn should_avoid_walking_the_prototype_when_looking_up_entity_names() {
                assert_eq!(
                    humanize_dom(&parse("<p>{{ &constructor; }}</p>", "TestComp")),
                    json!([
                        ["Element", "p", 0],
                        [
                            "Text",
                            "{{ &constructor; }}",
                            1,
                            [""],
                            ["{{", " &constructor; ", "}}"],
                            [""]
                        ],
                    ])
                );
            }

            #[test]
            fn should_normalize_line_endings_within_attribute_values() {
                let result = parse(
                    "<div key=\"  \r\n line 1 \r\n   line 2  \"></div>",
                    "TestComp",
                );
                assert_eq!(
                    humanize_dom(&result),
                    json!([
                        ["Element", "div", 0],
                        [
                            "Attribute",
                            "key",
                            "  \n line 1 \n   line 2  ",
                            ["  \n line 1 \n   line 2  "]
                        ],
                    ])
                );
                assert_eq!(result.errors, vec![]);
            }

            #[test]
            fn should_parse_attributes_without_values() {
                assert_eq!(
                    humanize_dom(&parse("<div k></div>", "TestComp")),
                    json!([["Element", "div", 0], ["Attribute", "k", ""]])
                );
            }

            #[test]
            fn should_parse_attributes_on_svg_elements_case_sensitive() {
                assert_eq!(
                    humanize_dom(&parse("<svg viewBox=\"0\"></svg>", "TestComp")),
                    json!([
                        ["Element", ":svg:svg", 0],
                        ["Attribute", "viewBox", "0", ["0"]]
                    ])
                );
            }

            #[test]
            fn should_parse_attributes_on_ng_template_elements() {
                assert_eq!(
                    humanize_dom(&parse("<ng-template k=\"v\"></ng-template>", "TestComp")),
                    json!([
                        ["Element", "ng-template", 0],
                        ["Attribute", "k", "v", ["v"]]
                    ])
                );
            }

            #[test]
            fn should_support_namespace() {
                assert_eq!(
                    humanize_dom(&parse("<svg:use xlink:href=\"Port\" />", "TestComp")),
                    json!([
                        ["Element", ":svg:use", 0, "#selfClosing"],
                        ["Attribute", ":xlink:href", "Port", ["Port"]],
                    ])
                );
            }

            #[test]
            fn should_report_an_error_for_attributes_starting_with_a_colon() {
                let ParseTreeResult { errors, .. } = parse(
                    "<div :onclick=\"alert(1)\" :[onclick]=\"alert(1)\" :href=\"javascript:alert(1)\"></div>",
                    "TestComp",
                );
                assert_eq!(
                    humanize_errors(&errors),
                    json!([
                        [
                            ":onclick",
                            "Invalid attribute name ':onclick'. Attribute names cannot start with a colon.",
                            "0:5",
                        ],
                        [
                            ":[onclick]",
                            "Invalid attribute name ':[onclick]'. Attribute names cannot start with a colon.",
                            "0:25",
                        ],
                        [
                            ":href",
                            "Invalid attribute name ':href'. Attribute names cannot start with a colon.",
                            "0:47",
                        ],
                    ])
                );
            }

            #[test]
            fn should_support_a_prematurely_terminated_interpolation_in_attribute() {
                let ParseTreeResult { errors, root_nodes } =
                    parse("<div p=\"{{ abc\"><span></span>", "TestComp");
                assert_eq!(
                    humanize_nodes(&root_nodes, true),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div p=\"{{ abc\">",
                            "<div p=\"{{ abc\">",
                            null
                        ],
                        [
                            "Attribute",
                            "p",
                            "{{ abc",
                            [""],
                            ["{{", " abc"],
                            [""],
                            "p=\"{{ abc\""
                        ],
                        ["Element", "span", 1, "<span></span>", "<span>", "</span>"],
                    ])
                );
                assert_eq!(humanize_errors(&errors), json!([]));
            }

            mod animate_instructions {
                use super::*;

                #[test]
                fn should_parse_animate_enter_as_a_static_attribute() {
                    assert_eq!(
                        humanize_dom(&parse("<div animate.enter=\"foo\"></div>", "TestComp")),
                        json!([
                            ["Element", "div", 0],
                            ["Attribute", "animate.enter", "foo", ["foo"]],
                        ])
                    );
                }

                #[test]
                fn should_parse_animate_leave_as_a_static_attribute() {
                    assert_eq!(
                        humanize_dom(&parse("<div animate.leave=\"bar\"></div>", "TestComp")),
                        json!([
                            ["Element", "div", 0],
                            ["Attribute", "animate.leave", "bar", ["bar"]],
                        ])
                    );
                }

                #[test]
                fn should_not_parse_any_other_animate_prefix_binding_as_animate_leave() {
                    assert_eq!(
                        humanize_dom(&parse("<div animateAbc=\"bar\"></div>", "TestComp")),
                        json!([
                            ["Element", "div", 0],
                            ["Attribute", "animateAbc", "bar", ["bar"]],
                        ])
                    );
                }

                #[test]
                fn should_parse_both_animate_enter_and_animate_leave_as_static_attributes() {
                    assert_eq!(
                        humanize_dom(&parse(
                            "<div animate.enter=\"foo\" animate.leave=\"bar\"></div>",
                            "TestComp"
                        )),
                        json!([
                            ["Element", "div", 0],
                            ["Attribute", "animate.enter", "foo", ["foo"]],
                            ["Attribute", "animate.leave", "bar", ["bar"]],
                        ])
                    );
                }

                #[test]
                fn should_parse_animate_enter_as_a_property_binding() {
                    assert_eq!(
                        humanize_dom(&parse("<div [animate.enter]=\"'foo'\"></div>", "TestComp")),
                        json!([
                            ["Element", "div", 0],
                            ["Attribute", "[animate.enter]", "'foo'", ["'foo'"]],
                        ])
                    );
                }

                #[test]
                fn should_parse_animate_leave_as_a_property_binding_with_a_string_array() {
                    assert_eq!(
                        humanize_dom(&parse(
                            "<div [animate.leave]=\"['bar', 'baz']\"></div>",
                            "TestComp"
                        )),
                        json!([
                            ["Element", "div", 0],
                            [
                                "Attribute",
                                "[animate.leave]",
                                "['bar', 'baz']",
                                ["['bar', 'baz']"]
                            ],
                        ])
                    );
                }

                #[test]
                fn should_parse_animate_enter_as_an_event_binding() {
                    assert_eq!(
                        humanize_dom(&parse(
                            "<div (animate.enter)=\"onAnimation($event)\"></div>",
                            "TestComp"
                        )),
                        json!([
                            ["Element", "div", 0],
                            [
                                "Attribute",
                                "(animate.enter)",
                                "onAnimation($event)",
                                ["onAnimation($event)"]
                            ],
                        ])
                    );
                }

                #[test]
                fn should_parse_animate_leave_as_an_event_binding() {
                    assert_eq!(
                        humanize_dom(&parse(
                            "<div (animate.leave)=\"onAnimation($event)\"></div>",
                            "TestComp"
                        )),
                        json!([
                            ["Element", "div", 0],
                            [
                                "Attribute",
                                "(animate.leave)",
                                "onAnimation($event)",
                                ["onAnimation($event)"]
                            ],
                        ])
                    );
                }

                #[test]
                fn should_not_parse_other_animate_prefixes_as_animate_leave() {
                    assert_eq!(
                        humanize_dom(&parse(
                            "<div (animateXYZ)=\"onAnimation()\"></div>",
                            "TestComp"
                        )),
                        json!([
                            ["Element", "div", 0],
                            [
                                "Attribute",
                                "(animateXYZ)",
                                "onAnimation()",
                                ["onAnimation()"]
                            ],
                        ])
                    );
                }

                #[test]
                fn should_parse_a_combination_of_animate_property_and_event_bindings() {
                    assert_eq!(
                        humanize_dom(&parse(
                            "<div [animate.enter]=\"'foo'\" (animate.leave)=\"onAnimation($event)\"></div>",
                            "TestComp",
                        )),
                        json!([
                            ["Element", "div", 0],
                            ["Attribute", "[animate.enter]", "'foo'", ["'foo'"]],
                            ["Attribute", "(animate.leave)", "onAnimation($event)", ["onAnimation($event)"]],
                        ])
                    );
                }
            }

            #[test]
            fn should_parse_square_bracketed_attributes_more_permissively() {
                assert_eq!(
                    humanize_dom(&parse(
                        &("<foo [class.text-primary/80]=\"expr\" ".to_owned()
                            + "[class.data-active:text-green-300/80]=\"expr2\" "
                            + "[class.data-[size='large']:p-8] = \"expr3\" some-attr/>"),
                        "TestComp",
                    )),
                    json!([
                        ["Element", "foo", 0, "#selfClosing"],
                        ["Attribute", "[class.text-primary/80]", "expr", ["expr"]],
                        [
                            "Attribute",
                            "[class.data-active:text-green-300/80]",
                            "expr2",
                            ["expr2"]
                        ],
                        [
                            "Attribute",
                            "[class.data-[size='large']:p-8]",
                            "expr3",
                            ["expr3"]
                        ],
                        ["Attribute", "some-attr", ""],
                    ])
                );
            }
        }

        mod comments {
            use super::*;

            #[test]
            fn should_preserve_comments() {
                assert_eq!(
                    humanize_dom(&parse("<!-- comment --><div></div>", "TestComp")),
                    json!([["Comment", "comment", 0], ["Element", "div", 0]])
                );
            }

            #[test]
            fn should_normalize_line_endings_within_comments() {
                assert_eq!(
                    humanize_dom(&parse("<!-- line 1 \r\n line 2 -->", "TestComp")),
                    json!([["Comment", "line 1 \n line 2", 0]])
                );
            }
        }

        mod expansion_forms {
            use super::*;

            const ICU_TEMPLATE: &str = concat!(
                "<div>\r\n",
                "  {\r\n",
                "    messages.length,\r\n",
                "    plural,\r\n",
                "    =0 {You have \r\nno\r\n messages}\r\n",
                "    =1 {One {{message}}}}\r\n",
                "</div>",
            );

            const NESTED_ICU_TEMPLATE: &str = concat!(
                "{\r\n",
                "  messages.length, plural,\r\n",
                "  =0 { zero \r\n",
                "       {\r\n",
                "         p.gender, select,\r\n",
                "         male {m}\r\n",
                "       }\r\n",
                "     }\r\n",
                "}",
            );

            /// Upstream `(<any>parsed.rootNodes[0]).children[1].cases`.
            fn cases_of_second_child(parsed: &ParseTreeResult) -> &[html::ExpansionCase] {
                &as_expansion(&as_element(&parsed.root_nodes[0]).children[1]).cases
            }

            #[test]
            fn should_parse_out_expansion_forms_with_multiple_cases() {
                let parsed = parse_with(
                    "<div>before{messages.length, plural, =0 {You have <b>no</b> messages} =1 {One {{message}}}}after</div>",
                    "TestComp",
                    &expansion_forms(),
                );

                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "div", 0],
                        ["Text", "before", 1, ["before"]],
                        ["Expansion", "messages.length", "plural", 1],
                        ["ExpansionCase", "=0", 2],
                        ["ExpansionCase", "=1", 2],
                        ["Text", "after", 1, ["after"]],
                    ])
                );
                let cases = cases_of_second_child(&parsed);

                assert_eq!(
                    humanize_dom(&tree(&cases[0].expression)),
                    json!([
                        ["Text", "You have ", 0, ["You have "]],
                        ["Element", "b", 0],
                        ["Text", "no", 1, ["no"]],
                        ["Text", " messages", 0, [" messages"]],
                    ])
                );

                assert_eq!(
                    humanize_dom(&tree(&cases[1].expression)),
                    json!([[
                        "Text",
                        "One {{message}}",
                        0,
                        ["One "],
                        ["{{", "message", "}}"],
                        [""]
                    ]])
                );
            }

            #[test]
            fn should_normalize_line_endings_in_expansion_forms_in_inline_templates_if_i18n_normalize_line_endings_in_icus_is_true(
            ) {
                let parsed = parse_with(
                    ICU_TEMPLATE,
                    "TestComp",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        escaped_string: true,
                        i18n_normalize_line_endings_in_icus: true,
                        ..Default::default()
                    },
                );

                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "div", 0],
                        ["Text", "\n  ", 1, ["\n  "]],
                        ["Expansion", "\n    messages.length", "plural", 1],
                        ["ExpansionCase", "=0", 2],
                        ["ExpansionCase", "=1", 2],
                        ["Text", "\n", 1, ["\n"]],
                    ])
                );
                let cases = cases_of_second_child(&parsed);

                assert_eq!(
                    humanize_dom(&tree(&cases[0].expression)),
                    json!([[
                        "Text",
                        "You have \nno\n messages",
                        0,
                        ["You have \nno\n messages"]
                    ]])
                );

                assert_eq!(
                    humanize_dom(&tree(&cases[1].expression)),
                    json!([[
                        "Text",
                        "One {{message}}",
                        0,
                        ["One "],
                        ["{{", "message", "}}"],
                        [""]
                    ]])
                );

                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_not_normalize_line_endings_in_icu_expressions_in_external_templates_when_i18n_normalize_line_endings_in_icus_is_not_set(
            ) {
                let parsed = parse_with(
                    ICU_TEMPLATE,
                    "TestComp",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        escaped_string: true,
                        ..Default::default()
                    },
                );

                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "div", 0],
                        ["Text", "\n  ", 1, ["\n  "]],
                        ["Expansion", "\r\n    messages.length", "plural", 1],
                        ["ExpansionCase", "=0", 2],
                        ["ExpansionCase", "=1", 2],
                        ["Text", "\n", 1, ["\n"]],
                    ])
                );
                let cases = cases_of_second_child(&parsed);

                assert_eq!(
                    humanize_dom(&tree(&cases[0].expression)),
                    json!([[
                        "Text",
                        "You have \nno\n messages",
                        0,
                        ["You have \nno\n messages"]
                    ]])
                );

                assert_eq!(
                    humanize_dom(&tree(&cases[1].expression)),
                    json!([[
                        "Text",
                        "One {{message}}",
                        0,
                        ["One "],
                        ["{{", "message", "}}"],
                        [""]
                    ]])
                );

                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_normalize_line_endings_in_expansion_forms_in_external_templates_if_i18n_normalize_line_endings_in_icus_is_true(
            ) {
                let parsed = parse_with(
                    ICU_TEMPLATE,
                    "TestComp",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        escaped_string: false,
                        i18n_normalize_line_endings_in_icus: true,
                        ..Default::default()
                    },
                );

                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "div", 0],
                        ["Text", "\n  ", 1, ["\n  "]],
                        ["Expansion", "\n    messages.length", "plural", 1],
                        ["ExpansionCase", "=0", 2],
                        ["ExpansionCase", "=1", 2],
                        ["Text", "\n", 1, ["\n"]],
                    ])
                );
                let cases = cases_of_second_child(&parsed);

                assert_eq!(
                    humanize_dom(&tree(&cases[0].expression)),
                    json!([[
                        "Text",
                        "You have \nno\n messages",
                        0,
                        ["You have \nno\n messages"]
                    ]])
                );

                assert_eq!(
                    humanize_dom(&tree(&cases[1].expression)),
                    json!([[
                        "Text",
                        "One {{message}}",
                        0,
                        ["One "],
                        ["{{", "message", "}}"],
                        [""]
                    ]])
                );

                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_not_normalize_line_endings_in_icu_expressions_in_external_templates_when_i18n_normalize_line_endings_in_icus_is_not_set_escaped_string_false(
            ) {
                let parsed = parse_with(
                    ICU_TEMPLATE,
                    "TestComp",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        escaped_string: false,
                        ..Default::default()
                    },
                );

                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "div", 0],
                        ["Text", "\n  ", 1, ["\n  "]],
                        ["Expansion", "\r\n    messages.length", "plural", 1],
                        ["ExpansionCase", "=0", 2],
                        ["ExpansionCase", "=1", 2],
                        ["Text", "\n", 1, ["\n"]],
                    ])
                );
                let cases = cases_of_second_child(&parsed);

                assert_eq!(
                    humanize_dom(&tree(&cases[0].expression)),
                    json!([[
                        "Text",
                        "You have \nno\n messages",
                        0,
                        ["You have \nno\n messages"]
                    ]])
                );

                assert_eq!(
                    humanize_dom(&tree(&cases[1].expression)),
                    json!([[
                        "Text",
                        "One {{message}}",
                        0,
                        ["One "],
                        ["{{", "message", "}}"],
                        [""]
                    ]])
                );

                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_parse_out_expansion_forms() {
                let parsed = parse_with(
                    "<div><span>{a, plural, =0 {b}}</span></div>",
                    "TestComp",
                    &expansion_forms(),
                );

                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Element", "div", 0],
                        ["Element", "span", 1],
                        ["Expansion", "a", "plural", 2],
                        ["ExpansionCase", "=0", 3],
                    ])
                );
            }

            #[test]
            fn should_parse_out_nested_expansion_forms() {
                let parsed = parse_with(
                    "{messages.length, plural, =0 { {p.gender, select, male {m}} }}",
                    "TestComp",
                    &expansion_forms(),
                );
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Expansion", "messages.length", "plural", 0],
                        ["ExpansionCase", "=0", 1],
                    ])
                );

                let first_case = &as_expansion(&parsed.root_nodes[0]).cases[0];

                assert_eq!(
                    humanize_dom(&tree(&first_case.expression)),
                    json!([
                        ["Expansion", "p.gender", "select", 0],
                        ["ExpansionCase", "male", 1],
                        ["Text", " ", 0, [" "]],
                    ])
                );
            }

            #[test]
            fn should_normalize_line_endings_in_nested_expansion_forms_for_inline_templates_when_i18n_normalize_line_endings_in_icus_is_true(
            ) {
                let parsed = parse_with(
                    NESTED_ICU_TEMPLATE,
                    "TestComp",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        escaped_string: true,
                        i18n_normalize_line_endings_in_icus: true,
                        ..Default::default()
                    },
                );
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Expansion", "\n  messages.length", "plural", 0],
                        ["ExpansionCase", "=0", 1],
                    ])
                );

                let expansion = as_expansion(&parsed.root_nodes[0]);
                assert_eq!(
                    humanize_dom(&tree(&expansion.cases[0].expression)),
                    json!([
                        ["Text", "zero \n       ", 0, ["zero \n       "]],
                        ["Expansion", "\n         p.gender", "select", 0],
                        ["ExpansionCase", "male", 1],
                        ["Text", "\n     ", 0, ["\n     "]],
                    ])
                );

                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_not_normalize_line_endings_in_nested_expansion_forms_for_inline_templates_when_i18n_normalize_line_endings_in_icus_is_not_defined(
            ) {
                let parsed = parse_with(
                    NESTED_ICU_TEMPLATE,
                    "TestComp",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        escaped_string: true,
                        ..Default::default()
                    },
                );
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Expansion", "\r\n  messages.length", "plural", 0],
                        ["ExpansionCase", "=0", 1],
                    ])
                );

                let expansion = as_expansion(&parsed.root_nodes[0]);
                assert_eq!(
                    humanize_dom(&tree(&expansion.cases[0].expression)),
                    json!([
                        ["Text", "zero \n       ", 0, ["zero \n       "]],
                        ["Expansion", "\r\n         p.gender", "select", 0],
                        ["ExpansionCase", "male", 1],
                        ["Text", "\n     ", 0, ["\n     "]],
                    ])
                );

                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_not_normalize_line_endings_in_nested_expansion_forms_for_external_templates_when_i18n_normalize_line_endings_in_icus_is_not_set(
            ) {
                let parsed = parse_with(NESTED_ICU_TEMPLATE, "TestComp", &expansion_forms());
                assert_eq!(
                    humanize_dom(&parsed),
                    json!([
                        ["Expansion", "\r\n  messages.length", "plural", 0],
                        ["ExpansionCase", "=0", 1],
                    ])
                );

                let expansion = as_expansion(&parsed.root_nodes[0]);
                assert_eq!(
                    humanize_dom(&tree(&expansion.cases[0].expression)),
                    json!([
                        ["Text", "zero \n       ", 0, ["zero \n       "]],
                        ["Expansion", "\r\n         p.gender", "select", 0],
                        ["ExpansionCase", "male", 1],
                        ["Text", "\n     ", 0, ["\n     "]],
                    ])
                );

                assert_eq!(parsed.errors, vec![]);
            }

            #[test]
            fn should_error_when_expansion_form_is_not_closed() {
                let p = parse_with(
                    "{messages.length, plural, =0 {one}",
                    "TestComp",
                    &expansion_forms(),
                );
                assert_eq!(
                    humanize_errors(&p.errors),
                    json!([[null, "Invalid ICU message. Missing '}'.", "0:34"]])
                );
            }

            #[test]
            fn should_support_icu_expressions_with_cases_that_contain_numbers() {
                let p = parse_with(
                    "{sex, select, male {m} female {f} 0 {other}}",
                    "TestComp",
                    &expansion_forms(),
                );
                assert_eq!(p.errors.len(), 0);
            }

            #[test]
            fn should_support_icu_expressions_with_cases_that_contain_any_character_except_closing_brace(
            ) {
                let p = parse_with(
                    "{a, select, b {foo} % bar {% bar}}",
                    "TestComp",
                    &expansion_forms(),
                );
                assert_eq!(p.errors.len(), 0);
            }

            #[test]
            fn should_error_when_expansion_case_is_not_properly_closed() {
                let p = parse_with(
                    "{a, select, b {foo} % { bar {% bar}}",
                    "TestComp",
                    &expansion_forms(),
                );
                assert_eq!(
                    humanize_errors(&p.errors),
                    json!([
                        [
                            "Unexpected character \"EOF\" (Do you have an unescaped \"{\" in your template? Use \"{{ '{' }}\") to escape it.)",
                            "0:36",
                        ],
                        [null, "Invalid ICU message. Missing '}'.", "0:22"],
                    ])
                );
            }

            #[test]
            fn should_error_when_expansion_case_is_not_closed() {
                let p = parse_with(
                    "{messages.length, plural, =0 {one",
                    "TestComp",
                    &expansion_forms(),
                );
                assert_eq!(
                    humanize_errors(&p.errors),
                    json!([[null, "Invalid ICU message. Missing '}'.", "0:29"]])
                );
            }

            #[test]
            fn should_error_when_invalid_html_in_the_case() {
                let p = parse_with(
                    "{messages.length, plural, =0 {<b/>}",
                    "TestComp",
                    &expansion_forms(),
                );
                assert_eq!(
                    humanize_errors(&p.errors),
                    json!([[
                        "b",
                        "Only void, custom and foreign elements can be self closed \"b\"",
                        "0:30"
                    ]])
                );
            }
        }

        mod blocks {
            use super::*;

            #[test]
            fn should_parse_a_block() {
                assert_eq!(
                    humanize_dom(&parse("@defer (a b; c d){hello}", "TestComp")),
                    json!([
                        ["Block", "defer", 0],
                        ["BlockParameter", "a b"],
                        ["BlockParameter", "c d"],
                        ["Text", "hello", 1, ["hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_block_with_an_html_element() {
                assert_eq!(
                    humanize_dom(&parse("@defer {<my-cmp/>}", "TestComp")),
                    json!([
                        ["Block", "defer", 0],
                        ["Element", "my-cmp", 1, "#selfClosing"]
                    ])
                );
            }

            #[test]
            fn should_parse_a_block_containing_mixed_plain_text_and_html() {
                assert_eq!(
                    humanize_dom(&parse(
                        concat!(
                            "@switch (expr) {",
                            "@case (1) {hello<my-cmp/>there}",
                            "@case (two) {<p>Two...</p>}",
                            "@case (isThree(3)) {T<strong>htr<i>e</i>e</strong>!}",
                            "}",
                        ),
                        "TestComp",
                    )),
                    json!([
                        ["Block", "switch", 0],
                        ["BlockParameter", "expr"],
                        ["Block", "case", 1],
                        ["BlockParameter", "1"],
                        ["Text", "hello", 2, ["hello"]],
                        ["Element", "my-cmp", 2, "#selfClosing"],
                        ["Text", "there", 2, ["there"]],
                        ["Block", "case", 1],
                        ["BlockParameter", "two"],
                        ["Element", "p", 2],
                        ["Text", "Two...", 3, ["Two..."]],
                        ["Block", "case", 1],
                        ["BlockParameter", "isThree(3)"],
                        ["Text", "T", 2, ["T"]],
                        ["Element", "strong", 2],
                        ["Text", "htr", 3, ["htr"]],
                        ["Element", "i", 3],
                        ["Text", "e", 4, ["e"]],
                        ["Text", "e", 3, ["e"]],
                        ["Text", "!", 2, ["!"]],
                    ])
                );
            }

            #[test]
            fn should_parse_nested_blocks() {
                let markup = concat!(
                    "<root-sibling-one/>",
                    "@if (root) {",
                    "<outer-child-one/>",
                    "<outer-child-two>",
                    "@if (childParam === 1) {",
                    "@if (innerChild1 === foo) {",
                    "<inner-child-one/>",
                    "@switch (grandChild) {",
                    "@case (innerGrandChild) {",
                    "<inner-grand-child-one/>",
                    "}",
                    "@case (innerGrandChild) {",
                    "<inner-grand-child-two/>",
                    "}",
                    "}",
                    "}",
                    "@if (innerChild) {",
                    "<inner-child-two/>",
                    "}",
                    "}",
                    "</outer-child-two>",
                    "@for (outerChild1; outerChild2) {",
                    "<outer-child-three/>",
                    "}",
                    "} <root-sibling-two/>",
                );

                assert_eq!(
                    humanize_dom(&parse(markup, "TestComp")),
                    json!([
                        ["Element", "root-sibling-one", 0, "#selfClosing"],
                        ["Block", "if", 0],
                        ["BlockParameter", "root"],
                        ["Element", "outer-child-one", 1, "#selfClosing"],
                        ["Element", "outer-child-two", 1],
                        ["Block", "if", 2],
                        ["BlockParameter", "childParam === 1"],
                        ["Block", "if", 3],
                        ["BlockParameter", "innerChild1 === foo"],
                        ["Element", "inner-child-one", 4, "#selfClosing"],
                        ["Block", "switch", 4],
                        ["BlockParameter", "grandChild"],
                        ["Block", "case", 5],
                        ["BlockParameter", "innerGrandChild"],
                        ["Element", "inner-grand-child-one", 6, "#selfClosing"],
                        ["Block", "case", 5],
                        ["BlockParameter", "innerGrandChild"],
                        ["Element", "inner-grand-child-two", 6, "#selfClosing"],
                        ["Block", "if", 3],
                        ["BlockParameter", "innerChild"],
                        ["Element", "inner-child-two", 4, "#selfClosing"],
                        ["Block", "for", 1],
                        ["BlockParameter", "outerChild1"],
                        ["BlockParameter", "outerChild2"],
                        ["Element", "outer-child-three", 2, "#selfClosing"],
                        ["Text", " ", 0, [" "]],
                        ["Element", "root-sibling-two", 0, "#selfClosing"],
                    ])
                );
            }

            #[test]
            fn should_infer_namespace_through_block_boundary() {
                assert_eq!(
                    humanize_dom(&parse("<svg>@if (cond) {<circle/>}</svg>", "TestComp")),
                    json!([
                        ["Element", ":svg:svg", 0],
                        ["Block", "if", 1],
                        ["BlockParameter", "cond"],
                        ["Element", ":svg:circle", 2, "#selfClosing"],
                    ])
                );
            }

            #[test]
            fn should_parse_an_empty_block() {
                assert_eq!(
                    humanize_dom(&parse("@defer{}", "TestComp")),
                    json!([["Block", "defer", 0]])
                );
            }

            #[test]
            fn should_parse_a_block_with_void_elements() {
                assert_eq!(
                    humanize_dom(&parse("@defer {<br>}", "TestComp")),
                    json!([["Block", "defer", 0], ["Element", "br", 1]])
                );
            }

            #[test]
            fn should_parse_consecutive_case_statements() {
                assert_eq!(
                    humanize_dom(&parse(
                        "@switch (expr) {@case ('foo') @case ('bar') { <input> }}",
                        "TestComp"
                    )),
                    json!([
                        ["Block", "switch", 0],
                        ["BlockParameter", "expr"],
                        ["Block", "case", 1],
                        ["BlockParameter", "'foo'"],
                        ["Block", "case", 1],
                        ["BlockParameter", "'bar'"],
                        ["Text", " ", 2, [" "]],
                        ["Element", "input", 2],
                        ["Text", " ", 2, [" "]],
                    ])
                );
            }

            #[test]
            fn should_parse_empty_cases_in_a_switch_block() {
                assert_eq!(
                    humanize_dom(&parse(
                        "@switch (expr) {@case ('foo') {} @case ('bar') {bar} @case('baz') { baz }}",
                        "TestComp",
                    )),
                    json!([
                        ["Block", "switch", 0],
                        ["BlockParameter", "expr"],
                        ["Block", "case", 1],
                        ["BlockParameter", "'foo'"],
                        ["Text", " ", 1, [" "]],
                        ["Block", "case", 1],
                        ["BlockParameter", "'bar'"],
                        ["Text", "bar", 2, ["bar"]],
                        ["Text", " ", 1, [" "]],
                        ["Block", "case", 1],
                        ["BlockParameter", "'baz'"],
                        ["Text", " baz ", 2, [" baz "]],
                    ])
                );
            }

            #[test]
            fn should_parse_exhaustive_default_checks_in_a_switch_block() {
                assert_eq!(
                    humanize_dom(&parse(
                        "@switch (expr) {@case ('foo') {} @default never;}",
                        "TestComp"
                    )),
                    json!([
                        ["Block", "switch", 0],
                        ["BlockParameter", "expr"],
                        ["Block", "case", 1],
                        ["BlockParameter", "'foo'"],
                        ["Text", " ", 1, [" "]],
                        ["Block", "default never", 1],
                    ])
                );
            }

            #[test]
            fn should_close_void_elements_used_right_before_a_block() {
                assert_eq!(
                    humanize_dom(&parse("<img>@defer {hello}", "TestComp")),
                    json!([
                        ["Element", "img", 0],
                        ["Block", "defer", 0],
                        ["Text", "hello", 1, ["hello"]],
                    ])
                );
            }

            #[test]
            fn should_report_an_unclosed_block() {
                let errors = parse("@defer {hello", "TestComp").errors;
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([["defer", "Unclosed block \"defer\"", "0:0"]])
                );
            }

            #[test]
            fn should_report_an_unexpected_block_close() {
                let errors = parse("hello}", "TestComp").errors;
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([[
                        null,
                        "Unexpected closing block. The block may have been closed earlier. If you meant to write the `}` character, you should use the \"&#125;\" HTML entity instead.",
                        "0:5",
                    ]])
                );
            }

            #[test]
            fn should_report_unclosed_tags_inside_of_a_block() {
                let errors = parse("@defer {<strong>hello}", "TestComp").errors;
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([[
                        null,
                        "Unexpected closing block. The block may have been closed earlier. Did you forget to close the <strong> element? If you meant to write the `}` character, you should use the \"&#125;\" HTML entity instead.",
                        "0:21",
                    ]])
                );
            }

            #[test]
            fn should_report_an_unexpected_closing_tag_inside_a_block() {
                let errors = parse("<div>@if (cond) {hello</div>}", "TestComp").errors;
                assert_eq!(errors.len(), 2);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([
                        [
                            "div",
                            "Unexpected closing tag \"div\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
                            "0:22",
                        ],
                        [
                            null,
                            "Unexpected closing block. The block may have been closed earlier. If you meant to write the `}` character, you should use the \"&#125;\" HTML entity instead.",
                            "0:28",
                        ],
                    ])
                );
            }

            #[test]
            fn should_report_a_final_case_without_a_body() {
                let errors = parse("@switch (expr) {@case (1)}", "TestComp").errors;
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([[
                        "case",
                        "Incomplete block \"case\". If you meant to write the @ character, you should use the \"&#64;\" HTML entity instead.",
                        "0:16",
                    ]])
                );
            }

            #[test]
            fn should_store_the_source_locations_of_blocks() {
                let markup = concat!(
                    "@switch (expr) {",
                    "@case (1) {<div>hello</div>world}",
                    "@case (two) {Two}",
                    "@case (isThree(3)) {Placeholde<strong>r</strong>}",
                    "}",
                );

                assert_eq!(
                    humanize_dom_source_spans(&parse(markup, "TestComp")),
                    json!([
                        [
                            "Block",
                            "switch",
                            0,
                            "@switch (expr) {@case (1) {<div>hello</div>world}@case (two) {Two}@case (isThree(3)) {Placeholde<strong>r</strong>}}",
                            "@switch (expr) {",
                            "}",
                        ],
                        ["BlockParameter", "expr", "expr"],
                        ["Block", "case", 1, "@case (1) {<div>hello</div>world}", "@case (1) {", "}"],
                        ["BlockParameter", "1", "1"],
                        ["Element", "div", 2, "<div>hello</div>", "<div>", "</div>"],
                        ["Text", "hello", 3, ["hello"], "hello"],
                        ["Text", "world", 2, ["world"], "world"],
                        ["Block", "case", 1, "@case (two) {Two}", "@case (two) {", "}"],
                        ["BlockParameter", "two", "two"],
                        ["Text", "Two", 2, ["Two"], "Two"],
                        [
                            "Block",
                            "case",
                            1,
                            "@case (isThree(3)) {Placeholde<strong>r</strong>}",
                            "@case (isThree(3)) {",
                            "}",
                        ],
                        ["BlockParameter", "isThree(3)", "isThree(3)"],
                        ["Text", "Placeholde", 2, ["Placeholde"], "Placeholde"],
                        ["Element", "strong", 2, "<strong>r</strong>", "<strong>", "</strong>"],
                        ["Text", "r", 3, ["r"], "r"],
                    ])
                );
            }

            #[test]
            fn should_parse_an_incomplete_block_with_no_parameters() {
                let result = parse("This is the @if() block", "TestComp");

                assert_eq!(
                    humanize_nodes(&result.root_nodes, true),
                    json!([
                        ["Text", "This is the ", 0, ["This is the "], "This is the "],
                        ["Block", "if", 0, "@if() ", "@if() ", null],
                        ["Text", "block", 0, ["block"], "block"],
                    ])
                );

                assert_eq!(
                    humanize_errors(&result.errors),
                    json!([[
                        "if",
                        "Incomplete block \"if\". If you meant to write the @ character, you should use the \"&#64;\" HTML entity instead.",
                        "0:12",
                    ]])
                );
            }

            #[test]
            fn should_parse_an_incomplete_block_with_no_body() {
                let result = parse(
                    "This is the @if({alias: \"foo\"}) block with params",
                    "TestComp",
                );

                assert_eq!(
                    humanize_nodes(&result.root_nodes, true),
                    json!([
                        ["Text", "This is the ", 0, ["This is the "], "This is the "],
                        [
                            "Block",
                            "if",
                            0,
                            "@if({alias: \"foo\"}) ",
                            "@if({alias: \"foo\"}) ",
                            null
                        ],
                        ["BlockParameter", "{alias: \"foo\"}", "{alias: \"foo\"}"],
                        [
                            "Text",
                            "block with params",
                            0,
                            ["block with params"],
                            "block with params"
                        ],
                    ])
                );

                assert_eq!(
                    humanize_errors(&result.errors),
                    json!([[
                        "if",
                        "Incomplete block \"if\". If you meant to write the @ character, you should use the \"&#64;\" HTML entity instead.",
                        "0:12",
                    ]])
                );
            }
        }

        mod let_declaration {
            use super::*;

            #[test]
            fn should_parse_a_let_declaration() {
                assert_eq!(
                    humanize_dom(&parse("@let foo = 123;", "TestCmp")),
                    json!([["LetDeclaration", "foo", "123"]])
                );
            }

            #[test]
            fn should_parse_a_let_declaration_that_is_nested_in_a_parent() {
                assert_eq!(
                    humanize_dom(&parse("@defer {@if (true) {@let foo = 123;}}", "TestCmp")),
                    json!([
                        ["Block", "defer", 0],
                        ["Block", "if", 1],
                        ["BlockParameter", "true"],
                        ["LetDeclaration", "foo", "123"],
                    ])
                );
            }

            #[test]
            fn should_store_the_source_location_of_a_let_declaration() {
                assert_eq!(
                    humanize_dom_source_spans(&parse("@let foo = 123 + 456;", "TestCmp")),
                    json!([[
                        "LetDeclaration",
                        "foo",
                        "123 + 456",
                        "@let foo = 123 + 456;",
                        "foo",
                        "123 + 456"
                    ]])
                );
            }

            #[test]
            fn should_report_an_error_for_an_incomplete_let_declaration() {
                assert_eq!(
                    humanize_errors(&parse("@let foo =", "TestCmp").errors),
                    json!([[
                        "foo",
                        "Incomplete @let declaration \"foo\". @let declarations must be written as `@let <name> = <value>;`",
                        "0:0",
                    ]])
                );
            }

            #[test]
            fn should_store_the_locations_of_an_incomplete_let_declaration() {
                let mut parse_result = parse("@let foo =", "TestCmp");

                // It's expected that errors will be reported for the incomplete declaration,
                // but we still want to check the spans since they're important even for broken
                // templates.
                parse_result.errors = vec![];

                assert_eq!(
                    humanize_dom_source_spans(&parse_result),
                    json!([["LetDeclaration", "foo", "", "@let foo =", "foo =", ""]])
                );
            }
        }

        mod directive_nodes {
            use super::*;

            #[test]
            fn should_parse_a_directive_with_no_attributes() {
                let parsed = humanize_dom(&parse_with("<div @Dir></div>", "", &selectorless()));

                assert_eq!(parsed, json!([["Element", "div", 0], ["Directive", "Dir"]]));
            }

            #[test]
            fn should_parse_a_directive_with_attributes() {
                let parsed = humanize_dom(&parse_with(
                    "<div @Dir(a=\"1\" [b]=\"two\" (c)=\"c()\")></div>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Element", "div", 0],
                        ["Directive", "Dir"],
                        ["Attribute", "a", "1", ["1"]],
                        ["Attribute", "[b]", "two", ["two"]],
                        ["Attribute", "(c)", "c()", ["c()"]],
                    ])
                );
            }

            #[test]
            fn should_parse_directives_on_a_component_node() {
                let parsed = humanize_dom(&parse_with(
                    "<MyComp @Dir @OtherDir(a=\"1\" [b]=\"two\" (c)=\"c()\")></MyComp>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", null, "MyComp", 0],
                        ["Directive", "Dir"],
                        ["Directive", "OtherDir"],
                        ["Attribute", "a", "1", ["1"]],
                        ["Attribute", "[b]", "two", ["two"]],
                        ["Attribute", "(c)", "c()", ["c()"]],
                    ])
                );
            }

            #[test]
            fn should_report_a_missing_directive_closing_paren() {
                assert_eq!(
                    humanize_errors(
                        &parse_with("<div @Dir(a=\"1\" (b)=\"2\"></div>", "", &selectorless())
                            .errors
                    ),
                    json!([[null, "Unterminated directive definition", "0:5"]])
                );
                assert_eq!(
                    humanize_errors(
                        &parse_with("<MyComp @Dir(a=\"1\" (b)=\"2\"/>", "", &selectorless()).errors
                    ),
                    json!([[null, "Unterminated directive definition", "0:8"]])
                );
            }

            #[test]
            fn should_parse_a_directive_mixed_with_other_attributes() {
                let parsed = humanize_dom(&parse_with(
                    "<div before=\"foo\" @Dir middle @OtherDir([a]=\"a\" (b)=\"b()\") after=\"123\"></div>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Element", "div", 0],
                        ["Attribute", "before", "foo", ["foo"]],
                        ["Attribute", "middle", ""],
                        ["Attribute", "after", "123", ["123"]],
                        ["Directive", "Dir"],
                        ["Directive", "OtherDir"],
                        ["Attribute", "[a]", "a", ["a"]],
                        ["Attribute", "(b)", "b()", ["b()"]],
                    ])
                );
            }

            #[test]
            fn should_store_the_source_locations_of_directives() {
                let markup = "<div @Dir @OtherDir(a=\"1\" [b]=\"two\" (c)=\"c()\")></div>";

                assert_eq!(
                    humanize_dom_source_spans(&parse_with(markup, "", &selectorless())),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div @Dir @OtherDir(a=\"1\" [b]=\"two\" (c)=\"c()\")></div>",
                            "<div @Dir @OtherDir(a=\"1\" [b]=\"two\" (c)=\"c()\")>",
                            "</div>",
                        ],
                        ["Directive", "Dir", "@Dir", "@Dir", null],
                        [
                            "Directive",
                            "OtherDir",
                            "@OtherDir(a=\"1\" [b]=\"two\" (c)=\"c()\")",
                            "@OtherDir(",
                            ")"
                        ],
                        ["Attribute", "a", "1", ["1"], "a=\"1\""],
                        ["Attribute", "[b]", "two", ["two"], "[b]=\"two\""],
                        ["Attribute", "(c)", "c()", ["c()"], "(c)=\"c()\""],
                    ])
                );
            }
        }

        mod component_nodes {
            use super::*;

            #[test]
            fn should_parse_a_simple_component_node() {
                let parsed =
                    humanize_dom(&parse_with("<MyComp>Hello</MyComp>", "", &selectorless()));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", null, "MyComp", 0],
                        ["Text", "Hello", 1, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_self_closing_component_node() {
                let parsed = humanize_dom(&parse_with("<MyComp/>Hello", "", &selectorless()));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", null, "MyComp", 0, "#selfClosing"],
                        ["Text", "Hello", 0, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_component_node_with_a_tag_name() {
                let parsed = humanize_dom(&parse_with(
                    "<MyComp:button>Hello</MyComp:button>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", "button", "MyComp:button", 0],
                        ["Text", "Hello", 1, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_component_node_with_a_tag_name_and_namespace() {
                let parsed = humanize_dom(&parse_with(
                    "<MyComp:svg:title>Hello</MyComp:svg:title>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", ":svg:title", "MyComp:svg:title", 0],
                        ["Text", "Hello", 1, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_component_node_with_an_inferred_namespace_and_no_tag_name() {
                let parsed = humanize_dom(&parse_with(
                    "<svg><MyComp>Hello</MyComp></svg>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Element", ":svg:svg", 0],
                        [
                            "Component",
                            "MyComp",
                            ":svg:ng-component",
                            "MyComp:svg:ng-component",
                            1
                        ],
                        ["Text", "Hello", 2, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_component_node_with_an_inferred_namespace_and_a_tag_name() {
                let parsed = humanize_dom(&parse_with(
                    "<svg><MyComp:button>Hello</MyComp:button></svg>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Element", ":svg:svg", 0],
                        ["Component", "MyComp", ":svg:button", "MyComp:svg:button", 1],
                        ["Text", "Hello", 2, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_component_node_with_an_inferred_namespace_plus_an_explicit_namespace_and_tag_name(
            ) {
                let parsed = humanize_dom(&parse_with(
                    "<math><MyComp:svg:title>Hello</MyComp:svg:title></math>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Element", ":math:math", 0],
                        ["Component", "MyComp", ":svg:title", "MyComp:svg:title", 1],
                        ["Text", "Hello", 2, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_distinguish_components_with_tag_names_from_ones_without() {
                let parsed = humanize_dom(&parse_with(
                    "<MyComp:button><MyComp>Hello</MyComp></MyComp:button>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", "button", "MyComp:button", 0],
                        ["Component", "MyComp", null, "MyComp", 1],
                        ["Text", "Hello", 2, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_implicitly_close_a_component() {
                let parsed = humanize_dom(&parse_with("<MyComp>Hello", "", &selectorless()));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", null, "MyComp", 0],
                        ["Text", "Hello", 1, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_parse_a_component_tag_nested_within_other_markup() {
                let parsed = humanize_dom(&parse_with(
                    "@if (expr) {<div>Hello: <MyComp><span><OtherComp/></span></MyComp></div>}",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Block", "if", 0],
                        ["BlockParameter", "expr"],
                        ["Element", "div", 1],
                        ["Text", "Hello: ", 2, ["Hello: "]],
                        ["Component", "MyComp", null, "MyComp", 2],
                        ["Element", "span", 3],
                        [
                            "Component",
                            "OtherComp",
                            null,
                            "OtherComp",
                            4,
                            "#selfClosing"
                        ],
                    ])
                );
            }

            #[test]
            fn should_report_closing_tag_whose_tag_name_does_not_match_the_opening_tag() {
                assert_eq!(
                    humanize_errors(
                        &parse_with("<MyComp:button>Hello</MyComp>", "", &selectorless()).errors
                    ),
                    json!([[
                        "MyComp",
                        "Unexpected closing tag \"MyComp\", did you mean \"MyComp:button\"?",
                        "0:20"
                    ]])
                );
                assert_eq!(
                    humanize_errors(
                        &parse_with("<MyComp>Hello</MyComp:button>", "", &selectorless()).errors
                    ),
                    json!([[
                        "MyComp:button",
                        "Unexpected closing tag \"MyComp:button\", did you mean \"MyComp\"?",
                        "0:13",
                    ]])
                );
            }

            #[test]
            fn should_parse_a_component_node_with_attributes_and_directives() {
                let parsed = humanize_dom(&parse_with(
                    "<MyComp before=\"foo\" @Dir middle @OtherDir([a]=\"a\" (b)=\"b()\") after=\"123\">Hello</MyComp>",
                    "",
                    &selectorless(),
                ));

                assert_eq!(
                    parsed,
                    json!([
                        ["Component", "MyComp", null, "MyComp", 0],
                        ["Attribute", "before", "foo", ["foo"]],
                        ["Attribute", "middle", ""],
                        ["Attribute", "after", "123", ["123"]],
                        ["Directive", "Dir"],
                        ["Directive", "OtherDir"],
                        ["Attribute", "[a]", "a", ["a"]],
                        ["Attribute", "(b)", "b()", ["b()"]],
                        ["Text", "Hello", 1, ["Hello"]],
                    ])
                );
            }

            #[test]
            fn should_store_the_source_locations_of_a_component_with_attributes_and_content() {
                let markup = "<MyComp one=\"1\" two [three]=\"3\">Hello</MyComp>";

                assert_eq!(
                    humanize_dom_source_spans(&parse_with(markup, "", &selectorless())),
                    json!([
                        [
                            "Component",
                            "MyComp",
                            null,
                            "MyComp",
                            0,
                            "<MyComp one=\"1\" two [three]=\"3\">Hello</MyComp>",
                            "<MyComp one=\"1\" two [three]=\"3\">",
                            "</MyComp>",
                        ],
                        ["Attribute", "one", "1", ["1"], "one=\"1\""],
                        ["Attribute", "two", "", "two"],
                        ["Attribute", "[three]", "3", ["3"], "[three]=\"3\""],
                        ["Text", "Hello", 1, ["Hello"], "Hello"],
                    ])
                );
            }

            #[test]
            fn should_store_the_source_locations_of_self_closing_components() {
                let markup =
                    "<MyComp one=\"1\" two [three]=\"3\"/>Hello<MyOtherComp/><MyThirdComp:button/>";

                assert_eq!(
                    humanize_dom_source_spans(&parse_with(markup, "", &selectorless())),
                    json!([
                        [
                            "Component",
                            "MyComp",
                            null,
                            "MyComp",
                            0,
                            "<MyComp one=\"1\" two [three]=\"3\"/>",
                            "#selfClosing",
                            "<MyComp one=\"1\" two [three]=\"3\"/>",
                            "<MyComp one=\"1\" two [three]=\"3\"/>",
                        ],
                        ["Attribute", "one", "1", ["1"], "one=\"1\""],
                        ["Attribute", "two", "", "two"],
                        ["Attribute", "[three]", "3", ["3"], "[three]=\"3\""],
                        ["Text", "Hello", 0, ["Hello"], "Hello"],
                        [
                            "Component",
                            "MyOtherComp",
                            null,
                            "MyOtherComp",
                            0,
                            "<MyOtherComp/>",
                            "#selfClosing",
                            "<MyOtherComp/>",
                            "<MyOtherComp/>",
                        ],
                        [
                            "Component",
                            "MyThirdComp",
                            "button",
                            "MyThirdComp:button",
                            0,
                            "<MyThirdComp:button/>",
                            "#selfClosing",
                            "<MyThirdComp:button/>",
                            "<MyThirdComp:button/>",
                        ],
                    ])
                );
            }
        }

        mod ignored_syntax {
            use super::*;

            #[test]
            fn should_ignore_doctype_declaration() {
                assert_eq!(
                    humanize_dom(&parse("<!DOCTYPE html>hello", "TestComp")),
                    json!([["Text", "hello", 0, ["hello"]]])
                );
            }

            #[test]
            fn should_ignore_processing_instruction() {
                assert_eq!(
                    humanize_dom(&parse(
                        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>hello",
                        "TestComp"
                    )),
                    json!([["Text", "hello", 0, ["hello"]]])
                );
            }
        }

        mod source_spans {
            use super::*;

            #[test]
            fn should_store_the_location() {
                assert_eq!(
                    humanize_dom_source_spans(&parse(
                        "<div [prop]=\"v1\" (e)=\"do()\" attr=\"v2\" noValue>\na\n</div>",
                        " TestComp"
                    )),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div [prop]=\"v1\" (e)=\"do()\" attr=\"v2\" noValue>\na\n</div>",
                            "<div [prop]=\"v1\" (e)=\"do()\" attr=\"v2\" noValue>",
                            "</div>",
                        ],
                        ["Attribute", "[prop]", "v1", ["v1"], "[prop]=\"v1\""],
                        ["Attribute", "(e)", "do()", ["do()"], "(e)=\"do()\""],
                        ["Attribute", "attr", "v2", ["v2"], "attr=\"v2\""],
                        ["Attribute", "noValue", "", "noValue"],
                        ["Text", "\na\n", 1, ["\na\n"], "\na\n"],
                    ])
                );
            }

            #[test]
            fn should_set_the_start_and_end_source_spans() {
                let parsed = parse("<div>a</div>", "TestComp");
                let node = as_element(&parsed.root_nodes[0]);

                assert_eq!(node.start_source_span.start.offset, 0);
                assert_eq!(node.start_source_span.end.offset, 5);

                assert_eq!(node.end_source_span.as_ref().unwrap().start.offset, 6);
                assert_eq!(node.end_source_span.as_ref().unwrap().end.offset, 12);
            }

            // This checks backward compatibility with a previous version of the lexer, which would
            // treat interpolation expressions as regular HTML escapable text.
            #[test]
            fn should_decode_html_entities_in_interpolations() {
                assert_eq!(
                    humanize_dom_source_spans(&parse(
                        concat!(
                            "{{&amp;}}",
                            "{{&#x25BE;}}",
                            "{{&#9662;}}",
                            "{{&unknown;}}",
                            "{{&amp (no semi-colon)}}",
                            "{{&#xyz; (invalid hex)}}",
                            "{{&#25BE; (invalid decimal)}}",
                        ),
                        "TestComp",
                    )),
                    json!([[
                        "Text",
                        concat!(
                            "{{&}}",
                            "{{\u{25BE}}}",
                            "{{\u{25BE}}}",
                            "{{&unknown;}}",
                            "{{&amp (no semi-colon)}}",
                            "{{&#xyz; (invalid hex)}}",
                            "{{&#25BE; (invalid decimal)}}",
                        ),
                        0,
                        [""],
                        ["{{", "&amp;", "}}"],
                        [""],
                        ["{{", "&#x25BE;", "}}"],
                        [""],
                        ["{{", "&#9662;", "}}"],
                        [""],
                        ["{{", "&unknown;", "}}"],
                        [""],
                        ["{{", "&amp (no semi-colon)", "}}"],
                        [""],
                        ["{{", "&#xyz; (invalid hex)", "}}"],
                        [""],
                        ["{{", "&#25BE; (invalid decimal)", "}}"],
                        [""],
                        concat!(
                            "{{&amp;}}",
                            "{{&#x25BE;}}",
                            "{{&#9662;}}",
                            "{{&unknown;}}",
                            "{{&amp (no semi-colon)}}",
                            "{{&#xyz; (invalid hex)}}",
                            "{{&#25BE; (invalid decimal)}}",
                        ),
                    ]])
                );
            }

            #[test]
            fn should_decode_html_entities_with_5_hex_digits_in_interpolations() {
                // Test with 🛈 (U+1F6C8 - Circled Information Source)
                assert_eq!(
                    humanize_dom_source_spans(&parse(
                        concat!("{{&#x1F6C8;}}", "{{&#128712;}}"),
                        "TestComp"
                    )),
                    json!([[
                        "Text",
                        concat!("{{\u{1F6C8}}}", "{{\u{1F6C8}}}"),
                        0,
                        [""],
                        ["{{", "&#x1F6C8;", "}}"],
                        [""],
                        ["{{", "&#128712;", "}}"],
                        [""],
                        concat!("{{&#x1F6C8;}}", "{{&#128712;}}"),
                    ]])
                );
            }

            #[test]
            fn should_support_interpolations_in_text() {
                assert_eq!(
                    humanize_dom_source_spans(&parse(
                        "<div> pre {{ value }} post </div>",
                        "TestComp"
                    )),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div> pre {{ value }} post </div>",
                            "<div>",
                            "</div>"
                        ],
                        [
                            "Text",
                            " pre {{ value }} post ",
                            1,
                            [" pre "],
                            ["{{", " value ", "}}"],
                            [" post "],
                            " pre {{ value }} post ",
                        ],
                    ])
                );
            }

            #[test]
            fn should_not_set_the_end_source_span_for_void_elements() {
                assert_eq!(
                    humanize_dom_source_spans(&parse("<div><br></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0, "<div><br></div>", "<div>", "</div>"],
                        ["Element", "br", 1, "<br>", "<br>", null],
                    ])
                );
            }

            #[test]
            fn should_not_set_the_end_source_span_for_multiple_void_elements() {
                assert_eq!(
                    humanize_dom_source_spans(&parse("<div><br><hr></div>", "TestComp")),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div><br><hr></div>",
                            "<div>",
                            "</div>"
                        ],
                        ["Element", "br", 1, "<br>", "<br>", null],
                        ["Element", "hr", 1, "<hr>", "<hr>", null],
                    ])
                );
            }

            #[test]
            fn should_not_set_the_end_source_span_for_standalone_void_elements() {
                assert_eq!(
                    humanize_dom_source_spans(&parse("<br>", "TestComp")),
                    json!([["Element", "br", 0, "<br>", "<br>", null]])
                );
            }

            #[test]
            fn should_set_the_end_source_span_for_standalone_self_closing_elements() {
                assert_eq!(
                    humanize_dom_source_spans(&parse("<br/>", "TestComp")),
                    json!([[
                        "Element",
                        "br",
                        0,
                        "<br/>",
                        "#selfClosing",
                        "<br/>",
                        "<br/>"
                    ]])
                );
            }

            #[test]
            fn should_set_the_end_source_span_for_self_closing_elements() {
                assert_eq!(
                    humanize_dom_source_spans(&parse("<div><br/></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0, "<div><br/></div>", "<div>", "</div>"],
                        [
                            "Element",
                            "br",
                            1,
                            "<br/>",
                            "#selfClosing",
                            "<br/>",
                            "<br/>"
                        ],
                    ])
                );
            }

            #[test]
            fn should_not_include_leading_trivia_from_the_following_node_of_an_element_in_the_end_source(
            ) {
                assert_eq!(
                    humanize_dom_source_spans(&parse_with(
                        "<input type=\"text\" />\n\n\n  <span>\n</span>",
                        "TestComp",
                        &TokenizeOptions {
                            leading_trivia_chars: Some(vec![' ', '\n', '\r', '\t']),
                            ..Default::default()
                        },
                    )),
                    json!([
                        [
                            "Element",
                            "input",
                            0,
                            "<input type=\"text\" />",
                            "#selfClosing",
                            "<input type=\"text\" />",
                            "<input type=\"text\" />",
                        ],
                        ["Attribute", "type", "text", ["text"], "type=\"text\""],
                        ["Text", "\n\n\n  ", 0, ["\n\n\n  "], "", "\n\n\n  "],
                        ["Element", "span", 0, "<span>\n</span>", "<span>", "</span>"],
                        ["Text", "\n", 1, ["\n"], "", "\n"],
                    ])
                );
            }

            #[test]
            fn should_not_set_the_end_source_span_for_elements_that_are_implicitly_closed() {
                assert_eq!(
                    humanize_dom_source_spans(&parse("<div><p></div>", "TestComp")),
                    json!([
                        ["Element", "div", 0, "<div><p></div>", "<div>", "</div>"],
                        ["Element", "p", 1, "<p>", "<p>", null],
                    ])
                );
                assert_eq!(
                    humanize_dom_source_spans(&parse("<div><li>A<li>B</div>", "TestComp")),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div><li>A<li>B</div>",
                            "<div>",
                            "</div>"
                        ],
                        ["Element", "li", 1, "<li>", "<li>", null],
                        ["Text", "A", 2, ["A"], "A"],
                        ["Element", "li", 1, "<li>", "<li>", null],
                        ["Text", "B", 2, ["B"], "B"],
                    ])
                );
            }

            #[test]
            fn should_support_expansion_form() {
                assert_eq!(
                    humanize_dom_source_spans(&parse_with(
                        "<div>{count, plural, =0 {msg}}</div>",
                        "TestComp",
                        &expansion_forms(),
                    )),
                    json!([
                        [
                            "Element",
                            "div",
                            0,
                            "<div>{count, plural, =0 {msg}}</div>",
                            "<div>",
                            "</div>"
                        ],
                        [
                            "Expansion",
                            "count",
                            "plural",
                            1,
                            "{count, plural, =0 {msg}}"
                        ],
                        ["ExpansionCase", "=0", 2, "=0 {msg}"],
                    ])
                );
            }

            #[test]
            fn should_not_report_a_value_span_for_an_attribute_without_a_value() {
                let ast = parse("<div bar></div>", "TestComp");
                assert!(as_element(&ast.root_nodes[0]).attrs[0].value_span.is_none());
            }

            #[test]
            fn should_report_a_value_span_for_an_attribute_with_a_value() {
                let ast = parse("<div bar=\"12\"></div>", "TestComp");
                let attr = &as_element(&ast.root_nodes[0]).attrs[0];
                assert_eq!(attr.value_span.as_ref().unwrap().start.offset, 10);
                assert_eq!(attr.value_span.as_ref().unwrap().end.offset, 12);
            }

            #[test]
            fn should_report_a_value_span_for_an_unquoted_attribute_value() {
                let ast = parse("<div bar=12></div>", "TestComp");
                let attr = &as_element(&ast.root_nodes[0]).attrs[0];
                assert_eq!(attr.value_span.as_ref().unwrap().start.offset, 9);
                assert_eq!(attr.value_span.as_ref().unwrap().end.offset, 11);
            }
        }

        mod visitor {
            use super::*;
            use html::{
                Attribute, Block, BlockParameter, Comment, Component, Directive, ExpansionCase,
                LetDeclaration, Text, Visitor,
            };

            /// Upstream `node.constructor`: the class name of a node.
            fn constructor_name(node: NodeRef<'_>) -> &'static str {
                match node {
                    NodeRef::Attribute(_) => "Attribute",
                    NodeRef::Comment(_) => "Comment",
                    NodeRef::Element(_) => "Element",
                    NodeRef::Expansion(_) => "Expansion",
                    NodeRef::ExpansionCase(_) => "ExpansionCase",
                    NodeRef::Text(_) => "Text",
                    NodeRef::Block(_) => "Block",
                    NodeRef::BlockParameter(_) => "BlockParameter",
                    NodeRef::LetDeclaration(_) => "LetDeclaration",
                    NodeRef::Component(_) => "Component",
                    NodeRef::Directive(_) => "Directive",
                    NodeRef::StartTagComment(_) => "StartTagComment",
                }
            }

            #[test]
            fn should_visit_text_nodes() {
                let result = humanize_dom(&parse("text", "TestComp"));
                assert_eq!(result, json!([["Text", "text", 0, ["text"]]]));
            }

            #[test]
            fn should_visit_element_nodes() {
                let result = humanize_dom(&parse("<div></div>", "TestComp"));
                assert_eq!(result, json!([["Element", "div", 0]]));
            }

            #[test]
            fn should_visit_attribute_nodes() {
                let result = humanize_dom(&parse("<div id=\"foo\"></div>", "TestComp"));
                assert!(result.as_array().unwrap().contains(&json!([
                    "Attribute",
                    "id",
                    "foo",
                    ["foo"]
                ])));
            }

            #[test]
            fn should_visit_all_nodes() {
                let result = parse(
                    "<div id=\"foo\"><span id=\"bar\">a</span><span>b</span></div>",
                    "TestComp",
                );

                struct AccumulatingVisitor {
                    accumulator: Vec<&'static str>,
                }

                impl Visitor for AccumulatingVisitor {
                    type Result = ();

                    fn visit(&mut self, node: NodeRef<'_>) -> Option<()> {
                        self.accumulator.push(constructor_name(node));
                        None
                    }
                    fn visit_element(&mut self, element: &Element) -> Option<()> {
                        html::visit_all(self, &element.attrs);
                        html::visit_all(self, &element.directives);
                        html::visit_all(self, &element.children);
                        None
                    }
                    fn visit_attribute(&mut self, _attribute: &Attribute) -> Option<()> {
                        None
                    }
                    fn visit_text(&mut self, _text: &Text) -> Option<()> {
                        None
                    }
                    fn visit_comment(&mut self, _comment: &Comment) -> Option<()> {
                        None
                    }
                    fn visit_expansion(&mut self, expansion: &Expansion) -> Option<()> {
                        html::visit_all(self, &expansion.cases);
                        None
                    }
                    fn visit_expansion_case(
                        &mut self,
                        _expansion_case: &ExpansionCase,
                    ) -> Option<()> {
                        None
                    }
                    fn visit_block(&mut self, block: &Block) -> Option<()> {
                        html::visit_all(self, &block.parameters);
                        html::visit_all(self, &block.children);
                        None
                    }
                    fn visit_block_parameter(&mut self, _parameter: &BlockParameter) -> Option<()> {
                        None
                    }
                    fn visit_let_declaration(&mut self, _decl: &LetDeclaration) -> Option<()> {
                        None
                    }
                    fn visit_component(&mut self, component: &Component) -> Option<()> {
                        html::visit_all(self, &component.attrs);
                        html::visit_all(self, &component.directives);
                        html::visit_all(self, &component.children);
                        None
                    }
                    fn visit_directive(&mut self, directive: &Directive) -> Option<()> {
                        html::visit_all(self, &directive.attrs);
                        None
                    }
                }

                let mut visitor = AccumulatingVisitor {
                    accumulator: vec![],
                };
                html::visit_all(&mut visitor, &result.root_nodes);
                assert_eq!(
                    visitor.accumulator,
                    vec![
                        "Element",
                        "Attribute",
                        "Element",
                        "Attribute",
                        "Text",
                        "Element",
                        "Text"
                    ]
                );
            }

            #[test]
            fn should_skip_typed_visit_if_visit_returns_a_truthy_value() {
                struct SkippingVisitor;

                impl Visitor for SkippingVisitor {
                    type Result = bool;

                    fn visit(&mut self, _node: NodeRef<'_>) -> Option<bool> {
                        Some(true)
                    }
                    fn visit_element(&mut self, _element: &Element) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_attribute(&mut self, _attribute: &Attribute) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_text(&mut self, _text: &Text) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_comment(&mut self, _comment: &Comment) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_expansion(&mut self, _expansion: &Expansion) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_expansion_case(
                        &mut self,
                        _expansion_case: &ExpansionCase,
                    ) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_block(&mut self, _block: &Block) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_block_parameter(
                        &mut self,
                        _parameter: &BlockParameter,
                    ) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_let_declaration(&mut self, _decl: &LetDeclaration) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_component(&mut self, _component: &Component) -> Option<bool> {
                        panic!("Unexpected");
                    }
                    fn visit_directive(&mut self, _directive: &Directive) -> Option<bool> {
                        panic!("Unexpected");
                    }
                }

                let result = parse("<div id=\"foo\"></div><div id=\"bar\"></div>", "TestComp");
                let traversal = html::visit_all(&mut SkippingVisitor, &result.root_nodes);
                assert_eq!(traversal, vec![true, true]);
            }
        }

        mod errors {
            use super::*;

            #[test]
            fn should_report_unexpected_closing_tags() {
                let errors = parse("<div></p></div>", "TestComp").errors;
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([[
                        "p",
                        "Unexpected closing tag \"p\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
                        "0:5",
                    ]])
                );
            }

            #[test]
            fn gets_correct_close_tag_for_parent_when_a_child_is_not_closed() {
                let ParseTreeResult { errors, root_nodes } = parse("<div><span></div>", "TestComp");
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([[
                        "div",
                        "Unexpected closing tag \"div\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
                        "0:11",
                    ]])
                );
                assert_eq!(
                    humanize_nodes(&root_nodes, true),
                    json!([
                        ["Element", "div", 0, "<div><span></div>", "<div>", "</div>"],
                        ["Element", "span", 1, "<span>", "<span>", null],
                    ])
                );
            }

            mod incomplete_element_tag {
                use super::*;

                #[test]
                fn should_parse_and_report_incomplete_tags_after_the_tag_name() {
                    let ParseTreeResult { errors, root_nodes } =
                        parse("<div<span><div  </span>", "TestComp");

                    assert_eq!(
                        humanize_nodes(&root_nodes, true),
                        json!([
                            ["Element", "div", 0, "<div", "<div", null],
                            [
                                "Element",
                                "span",
                                0,
                                "<span><div  </span>",
                                "<span>",
                                "</span>"
                            ],
                            ["Element", "div", 1, "<div  ", "<div  ", null],
                        ])
                    );

                    assert_eq!(
                        humanize_errors(&errors),
                        json!([
                            ["div", "Opening tag \"div\" not terminated.", "0:0"],
                            ["div", "Opening tag \"div\" not terminated.", "0:10"],
                        ])
                    );
                }

                #[test]
                fn should_parse_and_report_incomplete_tags_after_attribute() {
                    let ParseTreeResult { errors, root_nodes } =
                        parse("<div class=\"hi\" sty<span></span>", "TestComp");

                    assert_eq!(
                        humanize_nodes(&root_nodes, true),
                        json!([
                            [
                                "Element",
                                "div",
                                0,
                                "<div class=\"hi\" sty",
                                "<div class=\"hi\" sty",
                                null
                            ],
                            ["Attribute", "class", "hi", ["hi"], "class=\"hi\""],
                            ["Attribute", "sty", "", "sty"],
                            ["Element", "span", 0, "<span></span>", "<span>", "</span>"],
                        ])
                    );

                    assert_eq!(
                        humanize_errors(&errors),
                        json!([["div", "Opening tag \"div\" not terminated.", "0:0"]])
                    );
                }

                #[test]
                fn should_parse_and_report_incomplete_tags_after_quote() {
                    let ParseTreeResult { errors, root_nodes } =
                        parse("<div \"<span></span>", "TestComp");

                    assert_eq!(
                        humanize_nodes(&root_nodes, true),
                        json!([
                            ["Element", "div", 0, "<div ", "<div ", null],
                            ["Text", "\"", 0, ["\""], "\""],
                            ["Element", "span", 0, "<span></span>", "<span>", "</span>"],
                        ])
                    );

                    assert_eq!(
                        humanize_errors(&errors),
                        json!([["div", "Opening tag \"div\" not terminated.", "0:0"]])
                    );
                }

                #[test]
                fn should_report_subsequent_open_tags_without_proper_close_tag() {
                    let errors = parse("<div</div>", "TestComp").errors;
                    assert_eq!(errors.len(), 2);
                    assert_eq!(
                        humanize_errors(&errors),
                        json!([
                            ["div", "Opening tag \"div\" not terminated.", "0:0"],
                            // TODO(ayazhafiz): the following error is unnecessary and can be pruned
                            // if we keep track of the incomplete tag names.
                            [
                                "div",
                                "Unexpected closing tag \"div\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
                                "0:4",
                            ],
                        ])
                    );
                }
            }

            #[test]
            fn should_report_closing_tag_for_void_elements() {
                let errors = parse("<input></input>", "TestComp").errors;
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([[
                        "input",
                        "Void elements do not have end tags \"input\"",
                        "0:7"
                    ]])
                );
            }

            #[test]
            fn should_report_self_closing_html_element() {
                let errors = parse("<p />", "TestComp").errors;
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([[
                        "p",
                        "Only void, custom and foreign elements can be self closed \"p\"",
                        "0:0"
                    ]])
                );
            }

            #[test]
            fn should_not_report_self_closing_custom_element() {
                assert_eq!(parse("<my-cmp />", "TestComp").errors, vec![]);
            }

            #[test]
            fn should_also_report_lexer_errors() {
                let errors = parse("<!-err--><div></p></div>", "TestComp").errors;
                assert_eq!(errors.len(), 2);
                assert_eq!(
                    humanize_errors(&errors),
                    json!([
                        ["Unexpected character \"e\"", "0:3"],
                        [
                            "p",
                            "Unexpected closing tag \"p\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
                            "0:14",
                        ],
                    ])
                );
            }
        }
    }
}
