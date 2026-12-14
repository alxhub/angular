//! Port of upstream `packages/compiler/test/i18n/i18n_ast_spec.ts`.

use ng_template_parser::i18n::I18nMessageFactory;
use ng_template_parser::ml_parser::ast::Node;
use ng_template_parser::ml_parser::{HtmlParser, TokenizeOptions};

/// `parseHtml`.
pub fn parse_html(html: &str) -> Vec<Node> {
    let options = TokenizeOptions {
        tokenize_expansion_forms: true,
        ..TokenizeOptions::default()
    };
    let parse_result = HtmlParser::new().parse(html, "i18n_ast spec", Some(&options));
    assert!(
        parse_result.errors.is_empty(),
        "unexpected parse errors: {:?}",
        parse_result.errors
    );
    parse_result.root_nodes
}

/// `createI18nMessageFactory(/* retainEmptyTokens */ false,
/// /* preserveExpressionWhitespace */ true)(parseHtml(html), '', '', '').messageString`.
fn message_string(html: &str) -> String {
    let message_factory = I18nMessageFactory::new(
        html, /* retain_empty_tokens */ false, /* preserve_expression_whitespace */ true,
    );
    let mut nodes = parse_html(html);
    message_factory
        .to_i18n_message(&mut nodes, "", "", "", false, None)
        .message_string
}

mod message {
    mod message_text {
        use super::super::message_string;

        #[test]
        fn should_serialize_simple_text() {
            assert_eq!(message_string("abc\ndef"), "abc\ndef");
        }

        #[test]
        fn should_serialize_text_with_interpolations() {
            assert_eq!(
                message_string("abc {{ 123 }}{{ 456 }} def"),
                "abc {$INTERPOLATION}{$INTERPOLATION_1} def"
            );
        }

        #[test]
        fn should_serialize_html_elements() {
            assert_eq!(
                message_string("abc <span>foo</span><span>bar</span> def"),
                "abc {$START_TAG_SPAN}foo{$CLOSE_TAG_SPAN}{$START_TAG_SPAN}bar{$CLOSE_TAG_SPAN} def"
            );
        }

        #[test]
        fn should_serialize_icu_placeholders() {
            assert_eq!(
                message_string(
                    "abc {value, select, case1 {value1} case2 {value2} case3 {value3}} def"
                ),
                "abc {$ICU} def"
            );
        }

        #[test]
        fn should_serialize_icu_expressions() {
            assert_eq!(
                message_string("{value, select, case1 {value1} case2 {value2} case3 {value3}}"),
                "{VAR_SELECT, select, case1 {value1} case2 {value2} case3 {value3}}"
            );
        }

        #[test]
        fn should_serialize_nested_icu_expressions() {
            assert_eq!(
                message_string(
                    "{gender, select,
            male {male of age: {age, select, 10 {ten} 20 {twenty} 30 {thirty} other {other}}}
            female {female}
            other {other}
          }"
                ),
                "{VAR_SELECT_1, select, male {male of age: {VAR_SELECT, select, 10 {ten} 20 {twenty} 30 {thirty} other {other}}} female {female} other {other}}"
            );
        }

        #[test]
        fn should_serialize_blocks() {
            assert_eq!(
                message_string("abc @if (foo) {foo} @else if (bar) {bar} @else {baz} def"),
                "abc {$START_BLOCK_IF}foo{$CLOSE_BLOCK_IF} {$START_BLOCK_ELSE_IF}bar{$CLOSE_BLOCK_ELSE_IF} {$START_BLOCK_ELSE}baz{$CLOSE_BLOCK_ELSE} def"
            );
        }
    }
}
