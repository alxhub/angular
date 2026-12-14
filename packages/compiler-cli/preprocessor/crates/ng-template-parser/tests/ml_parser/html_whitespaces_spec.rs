//! Port of upstream `packages/compiler/test/ml_parser/html_whitespaces_spec.ts`.

mod remove_whitespaces {
    use ng_template_parser::ml_parser::entities::NGSP_UNICODE;
    use ng_template_parser::ml_parser::html_whitespaces::{
        remove_whitespaces, PRESERVE_WS_ATTR_NAME,
    };
    use ng_template_parser::ml_parser::{HtmlParser, TokenizeOptions};
    use serde_json::{json, Value};

    use crate::ast_spec_utils::humanize_dom;

    fn parse_and_remove_ws(template: &str, options: Option<&TokenizeOptions>) -> Value {
        humanize_dom(&remove_whitespaces(
            HtmlParser::new().parse(template, "TestComp", options),
            true, /* preserveSignificantWhitespace */
        ))
    }

    #[test]
    fn should_remove_blank_text_nodes() {
        assert_eq!(parse_and_remove_ws(" ", None), json!([]));
        assert_eq!(parse_and_remove_ws("\n", None), json!([]));
        assert_eq!(parse_and_remove_ws("\t", None), json!([]));
        assert_eq!(parse_and_remove_ws("    \t    \n ", None), json!([]));
    }

    #[test]
    fn should_remove_whitespaces_space_tab_new_line_between_elements() {
        assert_eq!(
            parse_and_remove_ws("<br>  <br>\t<br>\n<br>", None),
            json!([
                ["Element", "br", 0],
                ["Element", "br", 0],
                ["Element", "br", 0],
                ["Element", "br", 0],
            ])
        );
    }

    #[test]
    fn should_remove_whitespaces_from_child_text_nodes() {
        assert_eq!(
            parse_and_remove_ws("<div><span> </span></div>", None),
            json!([["Element", "div", 0], ["Element", "span", 1]])
        );
    }

    #[test]
    fn should_remove_whitespaces_from_the_beginning_and_end_of_a_template() {
        assert_eq!(
            parse_and_remove_ws(" <br>\t", None),
            json!([["Element", "br", 0]])
        );
    }

    #[test]
    fn should_convert_ngsp_to_a_space_and_preserve_it() {
        assert_eq!(
            parse_and_remove_ws("<div><span>foo</span>&ngsp;<span>bar</span></div>", None),
            json!([
                ["Element", "div", 0],
                ["Element", "span", 1],
                ["Text", "foo", 2, ["foo"]],
                [
                    "Text",
                    " ",
                    1,
                    [""],
                    [NGSP_UNICODE.to_string(), "&ngsp;"],
                    [""]
                ],
                ["Element", "span", 1],
                ["Text", "bar", 2, ["bar"]],
            ])
        );
    }

    #[test]
    fn should_replace_multiple_whitespaces_with_one_space() {
        assert_eq!(
            parse_and_remove_ws("\n\n\nfoo\t\t\t", None),
            json!([["Text", " foo ", 0, [" foo "]]])
        );
        assert_eq!(
            parse_and_remove_ws("   \n foo  \t ", None),
            json!([["Text", " foo ", 0, [" foo "]]])
        );
    }

    #[test]
    fn should_remove_whitespace_inside_of_blocks() {
        let markup = "@if (cond) {<br>  <br>\t<br>\n<br>}";

        assert_eq!(
            parse_and_remove_ws(markup, None),
            json!([
                ["Block", "if", 0],
                ["BlockParameter", "cond"],
                ["Element", "br", 1],
                ["Element", "br", 1],
                ["Element", "br", 1],
                ["Element", "br", 1],
            ])
        );
    }

    #[test]
    fn should_not_replace_nbsp() {
        assert_eq!(
            parse_and_remove_ws("&nbsp;", None),
            json!([["Text", "\u{00a0}", 0, [""], ["\u{00a0}", "&nbsp;"], [""]]])
        );
    }

    #[test]
    fn should_not_replace_sequences_of_nbsp() {
        assert_eq!(
            parse_and_remove_ws("&nbsp;&nbsp;foo&nbsp;&nbsp;", None),
            json!([[
                "Text",
                "\u{00a0}\u{00a0}foo\u{00a0}\u{00a0}",
                0,
                [""],
                ["\u{00a0}", "&nbsp;"],
                [""],
                ["\u{00a0}", "&nbsp;"],
                ["foo"],
                ["\u{00a0}", "&nbsp;"],
                [""],
                ["\u{00a0}", "&nbsp;"],
                [""],
            ]])
        );
    }

    #[test]
    fn should_not_replace_single_tab_and_newline_with_spaces() {
        assert_eq!(
            parse_and_remove_ws("\nfoo", None),
            json!([["Text", "\nfoo", 0, ["\nfoo"]]])
        );
        assert_eq!(
            parse_and_remove_ws("\tfoo", None),
            json!([["Text", "\tfoo", 0, ["\tfoo"]]])
        );
    }

    #[test]
    fn should_preserve_single_whitespaces_between_interpolations() {
        assert_eq!(
            parse_and_remove_ws("{{fooExp}} {{barExp}}", None),
            json!([[
                "Text",
                "{{fooExp}} {{barExp}}",
                0,
                [""],
                ["{{", "fooExp", "}}"],
                [" "],
                ["{{", "barExp", "}}"],
                [""],
            ]])
        );
        assert_eq!(
            parse_and_remove_ws("{{fooExp}}\t{{barExp}}", None),
            json!([[
                "Text",
                "{{fooExp}}\t{{barExp}}",
                0,
                [""],
                ["{{", "fooExp", "}}"],
                ["\t"],
                ["{{", "barExp", "}}"],
                [""],
            ]])
        );
        assert_eq!(
            parse_and_remove_ws("{{fooExp}}\n{{barExp}}", None),
            json!([[
                "Text",
                "{{fooExp}}\n{{barExp}}",
                0,
                [""],
                ["{{", "fooExp", "}}"],
                ["\n"],
                ["{{", "barExp", "}}"],
                [""],
            ]])
        );
    }

    #[test]
    fn should_preserve_whitespaces_around_interpolations() {
        assert_eq!(
            parse_and_remove_ws(" {{exp}} ", None),
            json!([["Text", " {{exp}} ", 0, [" "], ["{{", "exp", "}}"], [" "]]])
        );
    }

    #[test]
    fn should_preserve_whitespaces_around_icu_expansions() {
        assert_eq!(
            parse_and_remove_ws(
                "<span> {a, b, =4 {c}} </span>",
                Some(&TokenizeOptions {
                    tokenize_expansion_forms: true,
                    ..Default::default()
                }),
            ),
            json!([
                ["Element", "span", 0],
                ["Text", " ", 1, [" "]],
                ["Expansion", "a", "b", 1],
                ["ExpansionCase", "=4", 2],
                ["Text", " ", 1, [" "]],
            ])
        );
    }

    #[test]
    fn should_preserve_whitespaces_inside_pre_elements() {
        assert_eq!(
            parse_and_remove_ws(
                "<pre><strong>foo</strong>\n<strong>bar</strong></pre>",
                None
            ),
            json!([
                ["Element", "pre", 0],
                ["Element", "strong", 1],
                ["Text", "foo", 2, ["foo"]],
                ["Text", "\n", 1, ["\n"]],
                ["Element", "strong", 1],
                ["Text", "bar", 2, ["bar"]],
            ])
        );
    }

    #[test]
    fn should_skip_whitespace_trimming_in_textarea() {
        assert_eq!(
            parse_and_remove_ws("<textarea>foo\n\n  bar</textarea>", None),
            json!([
                ["Element", "textarea", 0],
                ["Text", "foo\n\n  bar", 1, ["foo\n\n  bar"]],
            ])
        );
    }

    #[test]
    fn should_preserve_whitespaces_inside_elements_annotated_with_preserve_ws_attr_name() {
        assert_eq!(
            parse_and_remove_ws(
                &format!("<div {PRESERVE_WS_ATTR_NAME}><img> <img></div>"),
                None
            ),
            json!([
                ["Element", "div", 0],
                ["Element", "img", 1],
                ["Text", " ", 1, [" "]],
                ["Element", "img", 1],
            ])
        );
    }
}
