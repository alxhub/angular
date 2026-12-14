//! Port of upstream `packages/compiler/test/ml_parser/lexer_spec.ts`.
//!
//! Every upstream `describe` is a `mod` and every `it` a `#[test]` named after it. Expected values
//! are copied verbatim; token types are humanized with their upstream `TokenType` names.

use ng_template_parser::ml_parser::html_tags::get_html_tag_definition_dyn;
use ng_template_parser::ml_parser::lexer::{tokenize, LexerRange, TokenizeOptions, TokenizeResult};
use ng_template_parser::ml_parser::tokens::{Token, TokenType};
use ng_template_parser::parse_util::{ParseError, ParseLocation, ParseSourceFile, ParseSourceSpan};
use serde_json::{json, Value};

/// `describe('HtmlLexer')`
mod html_lexer {
    use super::*;

    /// `describe('line/column numbers')`
    mod line_column_numbers {
        use super::*;

        /// `it('should work without newlines')`
        #[test]
        fn should_work_without_newlines() {
            assert_eq!(
                tokenize_and_humanize_line_column("<t>a</t>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "0:0"],
                    ["TAG_OPEN_END", "0:2"],
                    ["TEXT", "0:3"],
                    ["TAG_CLOSE", "0:4"],
                    ["EOF", "0:8"],
                ])
            );
        }

        /// `it('should work with one newline')`
        #[test]
        fn should_work_with_one_newline() {
            assert_eq!(
                tokenize_and_humanize_line_column("<t>\na</t>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "0:0"],
                    ["TAG_OPEN_END", "0:2"],
                    ["TEXT", "0:3"],
                    ["TAG_CLOSE", "1:1"],
                    ["EOF", "1:5"],
                ])
            );
        }

        /// `it('should work with multiple newlines')`
        #[test]
        fn should_work_with_multiple_newlines() {
            assert_eq!(
                tokenize_and_humanize_line_column("<t\n>\na</t>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "0:0"],
                    ["TAG_OPEN_END", "1:0"],
                    ["TEXT", "1:1"],
                    ["TAG_CLOSE", "2:1"],
                    ["EOF", "2:5"],
                ])
            );
        }

        /// `it('should work with CR and LF')`
        #[test]
        fn should_work_with_cr_and_lf() {
            assert_eq!(
                tokenize_and_humanize_line_column("<t\n>\r\na\r</t>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "0:0"],
                    ["TAG_OPEN_END", "1:0"],
                    ["TEXT", "1:1"],
                    ["TAG_CLOSE", "2:1"],
                    ["EOF", "2:5"],
                ])
            );
        }

        /// `it('should skip over leading trivia for source-span start')`
        #[test]
        fn should_skip_over_leading_trivia_for_source_span_start() {
            assert_eq!(
                tokenize_and_humanize_full_start(
                    "<t>\n \t a</t>",
                    &TokenizeOptions {
                        leading_trivia_chars: Some(vec!['\n', ' ', '\t']),
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "0:0", "0:0"],
                    ["TAG_OPEN_END", "0:2", "0:2"],
                    ["TEXT", "1:3", "0:3"],
                    ["TAG_CLOSE", "1:4", "1:4"],
                    ["EOF", "1:8", "1:8"],
                ])
            );
        }
    }

    /// `describe('content ranges')`
    mod content_ranges {
        use super::*;

        /// `it('should only process the text within the range')`
        #[test]
        fn should_only_process_the_text_within_the_range() {
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    "pre 1\npre 2\npre 3 `line 1\nline 2\nline 3` post 1\n post 2\n post 3",
                    &TokenizeOptions {
                        range: Some(LexerRange {
                            start_pos: 19,
                            start_line: 2,
                            start_col: 7,
                            end_pos: 39
                        }),
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "line 1\nline 2\nline 3"], ["EOF", ""],])
            );
        }

        /// `it('should take into account preceding (non-processed) lines and columns')`
        #[test]
        fn should_take_into_account_preceding_non_processed_lines_and_columns() {
            assert_eq!(
                tokenize_and_humanize_line_column(
                    "pre 1\npre 2\npre 3 `line 1\nline 2\nline 3` post 1\n post 2\n post 3",
                    &TokenizeOptions {
                        range: Some(LexerRange {
                            start_pos: 19,
                            start_line: 2,
                            start_col: 7,
                            end_pos: 39
                        }),
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "2:7"], ["EOF", "4:6"],])
            );
        }
    }

    /// `describe('comments')`
    mod comments {
        use super::*;

        /// `it('should parse comments')`
        #[test]
        fn should_parse_comments() {
            assert_eq!(
                tokenize_and_humanize_parts("<!--t\ne\rs\r\nt-->", &TokenizeOptions::default()),
                json!([
                    ["COMMENT_START"],
                    ["RAW_TEXT", "t\ne\ns\nt"],
                    ["COMMENT_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    "<!--t\ne\rs\r\nt-->",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["COMMENT_START", "<!--"],
                    ["RAW_TEXT", "t\ne\rs\r\nt"],
                    ["COMMENT_END", "-->"],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should report <!- without -')`
        #[test]
        fn should_report_without() {
            assert_eq!(
                tokenize_and_humanize_errors("<!-a", &TokenizeOptions::default()),
                json!([["Unexpected character \"a\"", "0:3"],])
            );
        }

        /// `it('should report missing end comment')`
        #[test]
        fn should_report_missing_end_comment() {
            assert_eq!(
                tokenize_and_humanize_errors("<!--", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:4"],])
            );
        }

        /// `it('should accept comments finishing by too many dashes (even number)')`
        #[test]
        fn should_accept_comments_finishing_by_too_many_dashes_even_number() {
            assert_eq!(
                tokenize_and_humanize_source_spans("<!-- test ---->", &TokenizeOptions::default()),
                json!([
                    ["COMMENT_START", "<!--"],
                    ["RAW_TEXT", " test --"],
                    ["COMMENT_END", "-->"],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should accept comments finishing by too many dashes (odd number)')`
        #[test]
        fn should_accept_comments_finishing_by_too_many_dashes_odd_number() {
            assert_eq!(
                tokenize_and_humanize_source_spans("<!-- test --->", &TokenizeOptions::default()),
                json!([
                    ["COMMENT_START", "<!--"],
                    ["RAW_TEXT", " test -"],
                    ["COMMENT_END", "-->"],
                    ["EOF", ""],
                ])
            );
        }
    }

    /// `describe('doctype')`
    mod doctype {
        use super::*;

        /// `it('should parse doctypes')`
        #[test]
        fn should_parse_doctypes() {
            assert_eq!(
                tokenize_and_humanize_parts("<!DOCTYPE html>", &TokenizeOptions::default()),
                json!([["DOC_TYPE", "DOCTYPE html"], ["EOF"],])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans("<!DOCTYPE html>", &TokenizeOptions::default()),
                json!([["DOC_TYPE", "<!DOCTYPE html>"], ["EOF", ""],])
            );
        }

        /// `it('should report missing end doctype')`
        #[test]
        fn should_report_missing_end_doctype() {
            assert_eq!(
                tokenize_and_humanize_errors("<!", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:2"],])
            );
        }
    }

    /// `describe('processing instructions')`
    mod processing_instructions {
        use super::*;

        /// `it('should parse a processing instruction')`
        #[test]
        fn should_parse_a_processing_instruction() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
                    &TokenizeOptions::default()
                ),
                json!([
                    [
                        "PROCESSING_INSTRUCTION",
                        "xml version=\"1.0\" encoding=\"UTF-8\""
                    ],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a processing instruction ending with > instead of ?>')`
        #[test]
        fn should_parse_a_processing_instruction_ending_with_instead_of() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\">",
                    &TokenizeOptions::default()
                ),
                json!([
                    [
                        "PROCESSING_INSTRUCTION",
                        "xml version=\"1.0\" encoding=\"UTF-8\""
                    ],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a processing instruction surrounded by other content')`
        #[test]
        fn should_parse_a_processing_instruction_surrounded_by_other_content() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<!DOCTYPE html>\n<?xml version=\"1.0\" encoding=\"UTF-8\"?> hello",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["DOC_TYPE", "DOCTYPE html"],
                    ["TEXT", "\n"],
                    [
                        "PROCESSING_INSTRUCTION",
                        "xml version=\"1.0\" encoding=\"UTF-8\""
                    ],
                    ["TEXT", " hello"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a processing instruction that contains question marks inside quoted content')`
        #[test]
        fn should_parse_a_processing_instruction_that_contains_question_marks_inside_quoted_content(
        ) {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<?xml version=\"?\" encoding=\"UTF?>-8\"?>",
                    &TokenizeOptions::default()
                ),
                json!([
                    [
                        "PROCESSING_INSTRUCTION",
                        "xml version=\"?\" encoding=\"UTF?>-8\""
                    ],
                    ["EOF"],
                ])
            );
        }

        /// `it('should store the location of a processing instruction')`
        #[test]
        fn should_store_the_location_of_a_processing_instruction() {
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
                    &TokenizeOptions::default()
                ),
                json!([
                    [
                        "PROCESSING_INSTRUCTION",
                        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>"
                    ],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should report missing end of a processing instruction')`
        #[test]
        fn should_report_missing_end_of_a_processing_instruction() {
            assert_eq!(
                tokenize_and_humanize_errors("<?", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:2"],])
            );
        }
    }

    /// `describe('CDATA')`
    mod cdata {
        use super::*;

        /// `it('should parse CDATA')`
        #[test]
        fn should_parse_cdata() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<![CDATA[t\ne\rs\r\nt]]>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["CDATA_START"],
                    ["RAW_TEXT", "t\ne\ns\nt"],
                    ["CDATA_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    "<![CDATA[t\ne\rs\r\nt]]>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["CDATA_START", "<![CDATA["],
                    ["RAW_TEXT", "t\ne\rs\r\nt"],
                    ["CDATA_END", "]]>"],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should report <![ without CDATA[')`
        #[test]
        fn should_report_without_cdata() {
            assert_eq!(
                tokenize_and_humanize_errors("<![a", &TokenizeOptions::default()),
                json!([["Unexpected character \"a\"", "0:3"],])
            );
        }

        /// `it('should report missing end cdata')`
        #[test]
        fn should_report_missing_end_cdata() {
            assert_eq!(
                tokenize_and_humanize_errors("<![CDATA[", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:9"],])
            );
        }
    }

    /// `describe('open tags')`
    mod open_tags {
        use super::*;

        /// `it('should parse open tags without prefix')`
        #[test]
        fn should_parse_open_tags_without_prefix() {
            assert_eq!(
                tokenize_and_humanize_parts("<test>", &TokenizeOptions::default()),
                json!([["TAG_OPEN_START", "", "test"], ["TAG_OPEN_END"], ["EOF"],])
            );
        }

        /// `it('should parse namespace prefix')`
        #[test]
        fn should_parse_namespace_prefix() {
            assert_eq!(
                tokenize_and_humanize_parts("<ns1:test>", &TokenizeOptions::default()),
                json!([["TAG_OPEN_START", "ns1", "test"], ["TAG_OPEN_END"], ["EOF"],])
            );
        }

        /// `it('should parse void tags')`
        #[test]
        fn should_parse_void_tags() {
            assert_eq!(
                tokenize_and_humanize_parts("<test/>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "test"],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should allow whitespace after the tag name')`
        #[test]
        fn should_allow_whitespace_after_the_tag_name() {
            assert_eq!(
                tokenize_and_humanize_parts("<test >", &TokenizeOptions::default()),
                json!([["TAG_OPEN_START", "", "test"], ["TAG_OPEN_END"], ["EOF"],])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans("<test>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "<test"],
                    ["TAG_OPEN_END", ">"],
                    ["EOF", ""],
                ])
            );
        }

        /// `describe('tags')`
        mod tags {
            use super::*;

            /// `it('terminated with EOF')`
            #[test]
            fn terminated_with_eof() {
                assert_eq!(
                    tokenize_and_humanize_source_spans("<div", &TokenizeOptions::default()),
                    json!([["INCOMPLETE_TAG_OPEN", "<div"], ["EOF", ""],])
                );
            }

            /// `it('after tag name')`
            #[test]
            fn after_tag_name() {
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        "<div<span><div</span>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["INCOMPLETE_TAG_OPEN", "<div"],
                        ["TAG_OPEN_START", "<span"],
                        ["TAG_OPEN_END", ">"],
                        ["INCOMPLETE_TAG_OPEN", "<div"],
                        ["TAG_CLOSE", "</span>"],
                        ["EOF", ""],
                    ])
                );
            }

            /// `it('in attribute')`
            #[test]
            fn in_attribute() {
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        "<div class=\"hi\" sty<span></span>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["INCOMPLETE_TAG_OPEN", "<div"],
                        ["ATTR_NAME", "class"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "hi"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "sty"],
                        ["TAG_OPEN_START", "<span"],
                        ["TAG_OPEN_END", ">"],
                        ["TAG_CLOSE", "</span>"],
                        ["EOF", ""],
                    ])
                );
            }

            /// `it('after quote')`
            #[test]
            fn after_quote() {
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        "<div \"<span></span>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["INCOMPLETE_TAG_OPEN", "<div"],
                        ["TEXT", "\""],
                        ["TAG_OPEN_START", "<span"],
                        ["TAG_OPEN_END", ">"],
                        ["TAG_CLOSE", "</span>"],
                        ["EOF", ""],
                    ])
                );
            }
        }

        /// `describe('component tags')`
        mod component_tags {
            use super::*;

            fn options() -> TokenizeOptions {
                TokenizeOptions {
                    selectorless_enabled: true,
                    ..Default::default()
                }
            }

            /// `it('should parse a basic component tag')`
            #[test]
            fn should_parse_a_basic_component_tag() {
                assert_eq!(
                    tokenize_and_humanize_parts("<MyComp>hello</MyComp>", &options()),
                    json!([
                        ["COMPONENT_OPEN_START", "MyComp", "", ""],
                        ["COMPONENT_OPEN_END"],
                        ["TEXT", "hello"],
                        ["COMPONENT_CLOSE", "MyComp", "", ""],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a component tag with a tag name')`
            #[test]
            fn should_parse_a_component_tag_with_a_tag_name() {
                assert_eq!(
                    tokenize_and_humanize_parts("<MyComp:button>hello</MyComp:button>", &options()),
                    json!([
                        ["COMPONENT_OPEN_START", "MyComp", "", "button"],
                        ["COMPONENT_OPEN_END"],
                        ["TEXT", "hello"],
                        ["COMPONENT_CLOSE", "MyComp", "", "button"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a component tag with a tag name and namespace')`
            #[test]
            fn should_parse_a_component_tag_with_a_tag_name_and_namespace() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<MyComp:svg:title>hello</MyComp:svg:title>",
                        &options()
                    ),
                    json!([
                        ["COMPONENT_OPEN_START", "MyComp", "svg", "title"],
                        ["COMPONENT_OPEN_END"],
                        ["TEXT", "hello"],
                        ["COMPONENT_CLOSE", "MyComp", "svg", "title"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a self-closing component tag')`
            #[test]
            fn should_parse_a_self_closing_component_tag() {
                assert_eq!(
                    tokenize_and_humanize_parts("<MyComp/>", &options()),
                    json!([
                        ["COMPONENT_OPEN_START", "MyComp", "", ""],
                        ["COMPONENT_OPEN_END_VOID"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should produce spans for component tags')`
            #[test]
            fn should_produce_spans_for_component_tags() {
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        "<MyComp:svg:title>hello</MyComp:svg:title>",
                        &options()
                    ),
                    json!([
                        ["COMPONENT_OPEN_START", "<MyComp:svg:title"],
                        ["COMPONENT_OPEN_END", ">"],
                        ["TEXT", "hello"],
                        ["COMPONENT_CLOSE", "</MyComp:svg:title>"],
                        ["EOF", ""],
                    ])
                );
            }

            /// `it('should parse an incomplete component open tag')`
            #[test]
            fn should_parse_an_incomplete_component_open_tag() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<MyComp:span class=\"hi\" sty<span></span>",
                        &options()
                    ),
                    json!([
                        ["INCOMPLETE_COMPONENT_OPEN", "MyComp", "", "span"],
                        ["ATTR_NAME", "", "class"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "hi"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "", "sty"],
                        ["TAG_OPEN_START", "", "span"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "span"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a component tag with raw text')`
            #[test]
            fn should_parse_a_component_tag_with_raw_text() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<MyComp:script>t\ne\rs\r\nt</MyComp:script>",
                        &options()
                    ),
                    json!([
                        ["COMPONENT_OPEN_START", "MyComp", "", "script"],
                        ["COMPONENT_OPEN_END"],
                        ["RAW_TEXT", "t\ne\ns\nt"],
                        ["COMPONENT_CLOSE", "MyComp", "", "script"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a component tag with escapable raw text')`
            #[test]
            fn should_parse_a_component_tag_with_escapable_raw_text() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<MyComp:title>t\ne\rs\r\nt</MyComp:title>",
                        &options()
                    ),
                    json!([
                        ["COMPONENT_OPEN_START", "MyComp", "", "title"],
                        ["COMPONENT_OPEN_END"],
                        ["ESCAPABLE_RAW_TEXT", "t\ne\ns\nt"],
                        ["COMPONENT_CLOSE", "MyComp", "", "title"],
                        ["EOF"],
                    ])
                );
            }
        }

        /// `describe('selectorless directives')`
        mod selectorless_directives {
            use super::*;

            fn options() -> TokenizeOptions {
                TokenizeOptions {
                    selectorless_enabled: true,
                    ..Default::default()
                }
            }

            /// `it('should parse a basic directive')`
            #[test]
            fn should_parse_a_basic_directive() {
                assert_eq!(
                    tokenize_and_humanize_parts("<div @MyDir></div>", &options()),
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["DIRECTIVE_NAME", "MyDir"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a directive with parentheses, but no attributes')`
            #[test]
            fn should_parse_a_directive_with_parentheses_but_no_attributes() {
                assert_eq!(
                    tokenize_and_humanize_parts("<div @MyDir()></div>", &options()),
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["DIRECTIVE_NAME", "MyDir"],
                        ["DIRECTIVE_OPEN"],
                        ["DIRECTIVE_CLOSE"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a directive with a single attribute without a value')`
            #[test]
            fn should_parse_a_directive_with_a_single_attribute_without_a_value() {
                assert_eq!(
                    tokenize_and_humanize_parts("<div @MyDir(foo)></div>", &options()),
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["DIRECTIVE_NAME", "MyDir"],
                        ["DIRECTIVE_OPEN"],
                        ["ATTR_NAME", "", "foo"],
                        ["DIRECTIVE_CLOSE"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a directive with attributes')`
            #[test]
            fn should_parse_a_directive_with_attributes() {
                let tokens = tokenize_and_humanize_parts("<div @MyDir(static=\"one\" [bound]=\"expr\" [(twoWay)]=\"expr\" #ref=\"name\" (click)=\"handler()\")></div>", &options());
                assert_eq!(
                    tokens,
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["DIRECTIVE_NAME", "MyDir"],
                        ["DIRECTIVE_OPEN"],
                        ["ATTR_NAME", "", "static"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "one"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "", "[bound]"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "expr"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "", "[(twoWay)]"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "expr"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "", "#ref"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "name"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "", "(click)"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "handler()"],
                        ["ATTR_QUOTE", "\""],
                        ["DIRECTIVE_CLOSE"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse a directive mixed in with other attributes')`
            #[test]
            fn should_parse_a_directive_mixed_in_with_other_attributes() {
                let tokens = tokenize_and_humanize_parts("<div before=\"value\" @OneDir([one]=\"1\" two=\"2\") middle @TwoDir @ThreeDir((three)=\"handleThree()\") after=\"value\"></div>", &options());
                assert_eq!(
                    tokens,
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["ATTR_NAME", "", "before"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "value"],
                        ["ATTR_QUOTE", "\""],
                        ["DIRECTIVE_NAME", "OneDir"],
                        ["DIRECTIVE_OPEN"],
                        ["ATTR_NAME", "", "[one]"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "1"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "", "two"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "2"],
                        ["ATTR_QUOTE", "\""],
                        ["DIRECTIVE_CLOSE"],
                        ["ATTR_NAME", "", "middle"],
                        ["DIRECTIVE_NAME", "TwoDir"],
                        ["DIRECTIVE_NAME", "ThreeDir"],
                        ["DIRECTIVE_OPEN"],
                        ["ATTR_NAME", "", "(three)"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "handleThree()"],
                        ["ATTR_QUOTE", "\""],
                        ["DIRECTIVE_CLOSE"],
                        ["ATTR_NAME", "", "after"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "value"],
                        ["ATTR_QUOTE", "\""],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should not pick up selectorless-like text inside a tag')`
            #[test]
            fn should_not_pick_up_selectorless_like_text_inside_a_tag() {
                assert_eq!(
                    tokenize_and_humanize_parts("<div>@MyDir()</div>", &options()),
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["TAG_OPEN_END"],
                        ["TEXT", "@MyDir()"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should not pick up selectorless-like text inside an attribute')`
            #[test]
            fn should_not_pick_up_selectorless_like_text_inside_an_attribute() {
                assert_eq!(
                    tokenize_and_humanize_parts("<div hello=\"@MyDir\"></div>", &options()),
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["ATTR_NAME", "", "hello"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "@MyDir"],
                        ["ATTR_QUOTE", "\""],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should produce spans for directives')`
            #[test]
            fn should_produce_spans_for_directives() {
                let tokens = tokenize_and_humanize_source_spans("<div @Empty @NoAttrs() @WithAttr([one]=\"1\" two=\"2\") @WithSimpleAttr(simple)></div>", &options());
                assert_eq!(
                    tokens,
                    json!([
                        ["TAG_OPEN_START", "<div"],
                        ["DIRECTIVE_NAME", "@Empty"],
                        ["DIRECTIVE_NAME", "@NoAttrs"],
                        ["DIRECTIVE_OPEN", "("],
                        ["DIRECTIVE_CLOSE", ")"],
                        ["DIRECTIVE_NAME", "@WithAttr"],
                        ["DIRECTIVE_OPEN", "("],
                        ["ATTR_NAME", "[one]"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "1"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "two"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "2"],
                        ["ATTR_QUOTE", "\""],
                        ["DIRECTIVE_CLOSE", ")"],
                        ["DIRECTIVE_NAME", "@WithSimpleAttr"],
                        ["DIRECTIVE_OPEN", "("],
                        ["ATTR_NAME", "simple"],
                        ["DIRECTIVE_CLOSE", ")"],
                        ["TAG_OPEN_END", ">"],
                        ["TAG_CLOSE", "</div>"],
                        ["EOF", ""],
                    ])
                );
            }

            /// `it('should not capture whitespace in directive spans')`
            #[test]
            fn should_not_capture_whitespace_in_directive_spans() {
                let tokens = tokenize_and_humanize_source_spans(
                    "<div    @Dir   (  one=\"1\"    (two)=\"handleTwo()\"     )     ></div>",
                    &options(),
                );
                assert_eq!(
                    tokens,
                    json!([
                        ["TAG_OPEN_START", "<div"],
                        ["DIRECTIVE_NAME", "@Dir"],
                        ["DIRECTIVE_OPEN", "("],
                        ["ATTR_NAME", "one"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "1"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "(two)"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "handleTwo()"],
                        ["ATTR_QUOTE", "\""],
                        ["DIRECTIVE_CLOSE", ")"],
                        ["TAG_OPEN_END", ">"],
                        ["TAG_CLOSE", "</div>"],
                        ["EOF", ""],
                    ])
                );
            }
        }

        /// `describe('escapable raw text')`
        mod escapable_raw_text {
            use super::*;

            /// `it('should parse text')`
            #[test]
            fn should_parse_text() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<title>t\ne\rs\r\nt</title>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "title"],
                        ["TAG_OPEN_END"],
                        ["ESCAPABLE_RAW_TEXT", "t\ne\ns\nt"],
                        ["TAG_CLOSE", "", "title"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should detect entities')`
            #[test]
            fn should_detect_entities() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<title>&amp;</title>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "title"],
                        ["TAG_OPEN_END"],
                        ["ESCAPABLE_RAW_TEXT", ""],
                        ["ENCODED_ENTITY", "&", "&amp;"],
                        ["ESCAPABLE_RAW_TEXT", ""],
                        ["TAG_CLOSE", "", "title"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should ignore other opening tags')`
            #[test]
            fn should_ignore_other_opening_tags() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<title>a<div></title>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "title"],
                        ["TAG_OPEN_END"],
                        ["ESCAPABLE_RAW_TEXT", "a<div>"],
                        ["TAG_CLOSE", "", "title"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should ignore other closing tags')`
            #[test]
            fn should_ignore_other_closing_tags() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<title>a</test></title>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "title"],
                        ["TAG_OPEN_END"],
                        ["ESCAPABLE_RAW_TEXT", "a</test>"],
                        ["TAG_CLOSE", "", "title"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should store the locations')`
            #[test]
            fn should_store_the_locations() {
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        "<title>a</title>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["TAG_OPEN_START", "<title"],
                        ["TAG_OPEN_END", ">"],
                        ["ESCAPABLE_RAW_TEXT", "a"],
                        ["TAG_CLOSE", "</title>"],
                        ["EOF", ""],
                    ])
                );
            }
        }

        /// `describe('parsable data')`
        mod parsable_data {
            use super::*;

            /// `it('should parse an SVG <title> tag')`
            #[test]
            fn should_parse_an_svg_title_tag() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<svg:title>test</svg:title>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["TAG_OPEN_START", "svg", "title"],
                        ["TAG_OPEN_END"],
                        ["TEXT", "test"],
                        ["TAG_CLOSE", "svg", "title"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse an SVG <title> tag with children')`
            #[test]
            fn should_parse_an_svg_title_tag_with_children() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<svg:title><f>test</f></svg:title>",
                        &TokenizeOptions::default()
                    ),
                    json!([
                        ["TAG_OPEN_START", "svg", "title"],
                        ["TAG_OPEN_END"],
                        ["TAG_OPEN_START", "", "f"],
                        ["TAG_OPEN_END"],
                        ["TEXT", "test"],
                        ["TAG_CLOSE", "", "f"],
                        ["TAG_CLOSE", "svg", "title"],
                        ["EOF"],
                    ])
                );
            }
        }

        /// `describe('expansion forms')`
        mod expansion_forms {
            use super::*;

            /// `it('should parse an expansion form')`
            #[test]
            fn should_parse_an_expansion_form() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "{one.two, three, =4 {four} =5 {five} foo {bar} }",
                        &TokenizeOptions {
                            tokenize_expansion_forms: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "one.two"],
                        ["RAW_TEXT", "three"],
                        ["EXPANSION_CASE_VALUE", "=4"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "four"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_CASE_VALUE", "=5"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "five"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_CASE_VALUE", "foo"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "bar"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse an expansion form with text elements surrounding it')`
            #[test]
            fn should_parse_an_expansion_form_with_text_elements_surrounding_it() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "before{one.two, three, =4 {four}}after",
                        &TokenizeOptions {
                            tokenize_expansion_forms: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TEXT", "before"],
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "one.two"],
                        ["RAW_TEXT", "three"],
                        ["EXPANSION_CASE_VALUE", "=4"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "four"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["TEXT", "after"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse an expansion form as a tag single child')`
            #[test]
            fn should_parse_an_expansion_form_as_a_tag_single_child() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<div><span>{a, b, =4 {c}}</span></div>",
                        &TokenizeOptions {
                            tokenize_expansion_forms: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["TAG_OPEN_END"],
                        ["TAG_OPEN_START", "", "span"],
                        ["TAG_OPEN_END"],
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "a"],
                        ["RAW_TEXT", "b"],
                        ["EXPANSION_CASE_VALUE", "=4"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "c"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["TAG_CLOSE", "", "span"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse an expansion form with whitespace surrounding it')`
            #[test]
            fn should_parse_an_expansion_form_with_whitespace_surrounding_it() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<div><span> {a, b, =4 {c}} </span></div>",
                        &TokenizeOptions {
                            tokenize_expansion_forms: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "div"],
                        ["TAG_OPEN_END"],
                        ["TAG_OPEN_START", "", "span"],
                        ["TAG_OPEN_END"],
                        ["TEXT", " "],
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "a"],
                        ["RAW_TEXT", "b"],
                        ["EXPANSION_CASE_VALUE", "=4"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "c"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["TEXT", " "],
                        ["TAG_CLOSE", "", "span"],
                        ["TAG_CLOSE", "", "div"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse an expansion forms with elements in it')`
            #[test]
            fn should_parse_an_expansion_forms_with_elements_in_it() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "{one.two, three, =4 {four <b>a</b>}}",
                        &TokenizeOptions {
                            tokenize_expansion_forms: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "one.two"],
                        ["RAW_TEXT", "three"],
                        ["EXPANSION_CASE_VALUE", "=4"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "four "],
                        ["TAG_OPEN_START", "", "b"],
                        ["TAG_OPEN_END"],
                        ["TEXT", "a"],
                        ["TAG_CLOSE", "", "b"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse an expansion forms containing an interpolation')`
            #[test]
            fn should_parse_an_expansion_forms_containing_an_interpolation() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "{one.two, three, =4 {four {{a}}}}",
                        &TokenizeOptions {
                            tokenize_expansion_forms: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "one.two"],
                        ["RAW_TEXT", "three"],
                        ["EXPANSION_CASE_VALUE", "=4"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "four "],
                        ["INTERPOLATION", "{{", "a", "}}"],
                        ["TEXT", ""],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse nested expansion forms')`
            #[test]
            fn should_parse_nested_expansion_forms() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "{one.two, three, =4 { {xx, yy, =x {one}} }}",
                        &TokenizeOptions {
                            tokenize_expansion_forms: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "one.two"],
                        ["RAW_TEXT", "three"],
                        ["EXPANSION_CASE_VALUE", "=4"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["EXPANSION_FORM_START"],
                        ["RAW_TEXT", "xx"],
                        ["RAW_TEXT", "yy"],
                        ["EXPANSION_CASE_VALUE", "=x"],
                        ["EXPANSION_CASE_EXP_START"],
                        ["TEXT", "one"],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["TEXT", " "],
                        ["EXPANSION_CASE_EXP_END"],
                        ["EXPANSION_FORM_END"],
                        ["EOF"],
                    ])
                );
            }

            /// `describe('[line ending normalization')`
            mod line_ending_normalization {
                use super::*;

                /// `describe('{escapedString: true}')`
                mod escaped_string_true {
                    use super::*;

                    /// `it('should normalize line-endings in expansion forms if `i18nNormalizeLineEndingsInICUs` is true')`
                    #[test]
                    fn should_normalize_line_endings_in_expansion_forms_if_i18n_normalize_line_endings_in_icus_is_true(
                    ) {
                        let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: true, i18n_normalize_line_endings_in_icus: true, ..Default::default() });
                        assert_eq!(
                            humanize_parts(&result.tokens),
                            json!([
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\n    messages.length"],
                                ["RAW_TEXT", "plural"],
                                ["EXPANSION_CASE_VALUE", "=0"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "You have \nno\n messages"],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_CASE_VALUE", "=1"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "One "],
                                ["INTERPOLATION", "{{", "message", "}}"],
                                ["TEXT", ""],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["TEXT", "\n"],
                                ["EOF"],
                            ])
                        );
                        assert!(result.non_normalized_icu_expressions.is_empty());
                    }

                    /// `it('should not normalize line-endings in ICU expressions when `i18nNormalizeLineEndingsInICUs` is not defined')`
                    #[test]
                    fn should_not_normalize_line_endings_in_icu_expressions_when_i18n_normalize_line_endings_in_icus_is_not_defined(
                    ) {
                        let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: true, ..Default::default() });
                        assert_eq!(
                            humanize_parts(&result.tokens),
                            json!([
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\r\n    messages.length"],
                                ["RAW_TEXT", "plural"],
                                ["EXPANSION_CASE_VALUE", "=0"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "You have \nno\n messages"],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_CASE_VALUE", "=1"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "One "],
                                ["INTERPOLATION", "{{", "message", "}}"],
                                ["TEXT", ""],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["TEXT", "\n"],
                                ["EOF"],
                            ])
                        );
                        assert_eq!(result.non_normalized_icu_expressions.len(), 1);
                        assert_eq!(
                            result.non_normalized_icu_expressions[0]
                                .source_span
                                .to_string(),
                            "\r\n    messages.length"
                        );
                    }

                    /// `it('should not normalize line endings in nested expansion forms when `i18nNormalizeLineEndingsInICUs` is not defined')`
                    #[test]
                    fn should_not_normalize_line_endings_in_nested_expansion_forms_when_i18n_normalize_line_endings_in_icus_is_not_defined(
                    ) {
                        let result = tokenize_without_errors("{\r\n  messages.length, plural,\r\n  =0 { zero \r\n       {\r\n         p.gender, select,\r\n         male {m}\r\n       }\r\n     }\r\n}", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: true, ..Default::default() });
                        assert_eq!(
                            humanize_parts(&result.tokens),
                            json!([
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\r\n  messages.length"],
                                ["RAW_TEXT", "plural"],
                                ["EXPANSION_CASE_VALUE", "=0"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "zero \n       "],
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\r\n         p.gender"],
                                ["RAW_TEXT", "select"],
                                ["EXPANSION_CASE_VALUE", "male"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "m"],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["TEXT", "\n     "],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["EOF"],
                            ])
                        );
                        assert_eq!(result.non_normalized_icu_expressions.len(), 2);
                        assert_eq!(
                            result.non_normalized_icu_expressions[0]
                                .source_span
                                .to_string(),
                            "\r\n  messages.length"
                        );
                        assert_eq!(
                            result.non_normalized_icu_expressions[1]
                                .source_span
                                .to_string(),
                            "\r\n         p.gender"
                        );
                    }
                }

                /// `describe('{escapedString: false}')`
                mod escaped_string_false {
                    use super::*;

                    /// `it('should normalize line-endings in expansion forms if `i18nNormalizeLineEndingsInICUs` is true')`
                    #[test]
                    fn should_normalize_line_endings_in_expansion_forms_if_i18n_normalize_line_endings_in_icus_is_true(
                    ) {
                        let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: false, i18n_normalize_line_endings_in_icus: true, ..Default::default() });
                        assert_eq!(
                            humanize_parts(&result.tokens),
                            json!([
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\n    messages.length"],
                                ["RAW_TEXT", "plural"],
                                ["EXPANSION_CASE_VALUE", "=0"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "You have \nno\n messages"],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_CASE_VALUE", "=1"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "One "],
                                ["INTERPOLATION", "{{", "message", "}}"],
                                ["TEXT", ""],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["TEXT", "\n"],
                                ["EOF"],
                            ])
                        );
                        assert!(result.non_normalized_icu_expressions.is_empty());
                    }

                    /// `it('should not normalize line-endings in ICU expressions when `i18nNormalizeLineEndingsInICUs` is not defined (escapedString:false)')`
                    #[test]
                    fn should_not_normalize_line_endings_in_icu_expressions_when_i18n_normalize_line_endings_in_icus_is_not_defined_escaped_string_false(
                    ) {
                        let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: false, ..Default::default() });
                        assert_eq!(
                            humanize_parts(&result.tokens),
                            json!([
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\r\n    messages.length"],
                                ["RAW_TEXT", "plural"],
                                ["EXPANSION_CASE_VALUE", "=0"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "You have \nno\n messages"],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_CASE_VALUE", "=1"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "One "],
                                ["INTERPOLATION", "{{", "message", "}}"],
                                ["TEXT", ""],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["TEXT", "\n"],
                                ["EOF"],
                            ])
                        );
                        assert_eq!(result.non_normalized_icu_expressions.len(), 1);
                        assert_eq!(
                            result.non_normalized_icu_expressions[0]
                                .source_span
                                .to_string(),
                            "\r\n    messages.length"
                        );
                    }

                    /// `it('should not normalize line endings in nested expansion forms when `i18nNormalizeLineEndingsInICUs` is not defined')`
                    #[test]
                    fn should_not_normalize_line_endings_in_nested_expansion_forms_when_i18n_normalize_line_endings_in_icus_is_not_defined(
                    ) {
                        let result = tokenize_without_errors("{\r\n  messages.length, plural,\r\n  =0 { zero \r\n       {\r\n         p.gender, select,\r\n         male {m}\r\n       }\r\n     }\r\n}", &TokenizeOptions { tokenize_expansion_forms: true, ..Default::default() });
                        assert_eq!(
                            humanize_parts(&result.tokens),
                            json!([
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\r\n  messages.length"],
                                ["RAW_TEXT", "plural"],
                                ["EXPANSION_CASE_VALUE", "=0"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "zero \n       "],
                                ["EXPANSION_FORM_START"],
                                ["RAW_TEXT", "\r\n         p.gender"],
                                ["RAW_TEXT", "select"],
                                ["EXPANSION_CASE_VALUE", "male"],
                                ["EXPANSION_CASE_EXP_START"],
                                ["TEXT", "m"],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["TEXT", "\n     "],
                                ["EXPANSION_CASE_EXP_END"],
                                ["EXPANSION_FORM_END"],
                                ["EOF"],
                            ])
                        );
                        assert_eq!(result.non_normalized_icu_expressions.len(), 2);
                        assert_eq!(
                            result.non_normalized_icu_expressions[0]
                                .source_span
                                .to_string(),
                            "\r\n  messages.length"
                        );
                        assert_eq!(
                            result.non_normalized_icu_expressions[1]
                                .source_span
                                .to_string(),
                            "\r\n         p.gender"
                        );
                    }
                }
            }
        }

        /// `describe('errors')`
        mod errors {
            use super::*;

            /// `it('should report unescaped "{" on error')`
            #[test]
            fn should_report_unescaped_on_error() {
                assert_eq!(
                    tokenize_and_humanize_errors("<p>before { after</p>", &TokenizeOptions { tokenize_expansion_forms: true, ..Default::default() }),
                    json!([
                        ["Unexpected character \"EOF\" (Do you have an unescaped \"{\" in your template? Use \"{{ '{' }}\") to escape it.)", "0:21"],
                    ])
                );
            }

            /// `it('should report unescaped "{" as an error, even after a prematurely terminated interpolation')`
            #[test]
            fn should_report_unescaped_as_an_error_even_after_a_prematurely_terminated_interpolation(
            ) {
                assert_eq!(
                    tokenize_and_humanize_errors("<code>{{b}<!---->}</code><pre>import {a} from 'a';</pre>", &TokenizeOptions { tokenize_expansion_forms: true, ..Default::default() }),
                    json!([
                        ["Unexpected character \"EOF\" (Do you have an unescaped \"{\" in your template? Use \"{{ '{' }}\") to escape it.)", "0:56"],
                    ])
                );
            }

            /// `it('should include 2 lines of context in message')`
            #[test]
            fn should_include_2_lines_of_context_in_message() {
                let src = "111\n222\n333\nE\n444\n555\n666\n";
                let file = ParseSourceFile::new(src, "file://");
                let location = ParseLocation::new(file, 12, 123, 456);
                let span = ParseSourceSpan::new(location.clone(), location);
                let error = ParseError::new(span, "**ERROR**");
                assert_eq!(
                    error.to_string(),
                    "**ERROR** (\"\n222\n333\n[ERROR ->]E\n444\n555\n\"): file://@123:456",
                );
            }
        }

        /// `describe('unicode characters')`
        mod unicode_characters {
            use super::*;

            /// `it('should support unicode characters')`
            #[test]
            fn should_support_unicode_characters() {
                assert_eq!(
                    tokenize_and_humanize_source_spans("<p>İ</p>", &TokenizeOptions::default()),
                    json!([
                        ["TAG_OPEN_START", "<p"],
                        ["TAG_OPEN_END", ">"],
                        ["TEXT", "İ"],
                        ["TAG_CLOSE", "</p>"],
                        ["EOF", ""],
                    ])
                );
            }
        }

        /// `describe('(processing escaped strings)')`
        mod processing_escaped_strings {
            use super::*;

            /// `it('should unescape standard escape sequences')`
            #[test]
            fn should_unescape_standard_escape_sequences() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\' \\' \\'",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "' ' '"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\\" \\\" \\\"",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\" \" \""], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\` \\` \\`",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "` ` `"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\\\ \\\\ \\\\",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\\ \\ \\"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\n \\n \\n",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\n \n \n"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\r{{\\r}}\\r",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        // post processing converts `\r` to `\n`
                        ["TEXT", "\n"],
                        ["INTERPOLATION", "{{", "\n", "}}"],
                        ["TEXT", "\n"],
                        ["EOF"],
                    ])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\v \\v \\v",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\u{B} \u{B} \u{B}"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\t \\t \\t",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\t \t \t"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\b \\b \\b",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\u{8} \u{8} \u{8}"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\f \\f \\f",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\u{C} \u{C} \u{C}"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\' \\\" \\` \\\\ \\n \\r \\v \\t \\b \\f",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "' \" ` \\ \n \n \u{B} \t \u{8} \u{C}"], ["EOF"],])
                );
            }

            /// `it('should unescape null sequences')`
            #[test]
            fn should_unescape_null_sequences() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\0",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["EOF"],])
                );
                // \09 is not an octal number so the \0 is taken as EOF
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\09",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["EOF"],])
                );
            }

            /// `it('should unescape octal sequences')`
            #[test]
            fn should_unescape_octal_sequences() {
                // \19 is read as an octal `\1` followed by a normal char `9`
                // \1234 is read as an octal `\123` followed by a normal char `4`
                // \999 is not an octal number so its backslash just gets removed.
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\001 \\01 \\1 \\12 \\223 \\19 \\2234 \\999",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TEXT", "\u{1} \u{1} \u{1} \n \u{93} \u{1}9 \u{93}4 999"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should unescape hex sequences')`
            #[test]
            fn should_unescape_hex_sequences() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\x12 \\x4F \\xDC",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\u{12} O Ü"], ["EOF"],])
                );
            }

            /// `it('should report an error on an invalid hex sequence')`
            #[test]
            fn should_report_an_error_on_an_invalid_hex_sequence() {
                assert_eq!(
                    tokenize_and_humanize_errors(
                        "\\xGG",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["Invalid hexadecimal escape sequence", "0:2"],])
                );
                assert_eq!(
                    tokenize_and_humanize_errors(
                        "abc \\x xyz",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["Invalid hexadecimal escape sequence", "0:6"],])
                );
                assert_eq!(
                    tokenize_and_humanize_errors(
                        "abc\\x",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["Unexpected character \"EOF\"", "0:5"],])
                );
            }

            /// `it('should unescape fixed length Unicode sequences')`
            #[test]
            fn should_unescape_fixed_length_unicode_sequences() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\u0123 \\uABCD",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "ģ ꯍ"], ["EOF"],])
                );
            }

            /// `it('should error on an invalid fixed length Unicode sequence')`
            #[test]
            fn should_error_on_an_invalid_fixed_length_unicode_sequence() {
                assert_eq!(
                    tokenize_and_humanize_errors(
                        "\\uGGGG",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["Invalid hexadecimal escape sequence", "0:2"],])
                );
            }

            /// `it('should unescape variable length Unicode sequences')`
            #[test]
            fn should_unescape_variable_length_unicode_sequences() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\u{01} \\u{ABC} \\u{1234} \\u{123AB}",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "\u{1} ઼ ሴ 𒎫"], ["EOF"],])
                );
            }

            /// `it('should error on an invalid variable length Unicode sequence')`
            #[test]
            fn should_error_on_an_invalid_variable_length_unicode_sequence() {
                assert_eq!(
                    tokenize_and_humanize_errors(
                        "\\u{GG}",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["Invalid hexadecimal escape sequence", "0:3"],])
                );
            }

            /// `it('should unescape line continuations')`
            #[test]
            fn should_unescape_line_continuations() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "abc\\\ndef",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "abcdef"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "\\\nx\\\ny\\\n",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "xy"], ["EOF"],])
                );
            }

            /// `it('should remove backslash from "non-escape" sequences')`
            #[test]
            fn should_remove_backslash_from_non_escape_sequences() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "a g ~",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "a g ~"], ["EOF"],])
                );
            }

            /// `it('should unescape sequences in plain text')`
            #[test]
            fn should_unescape_sequences_in_plain_text() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "abc\ndef\\nghi\\tjkl\\`\\'\\\"mno",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "abc\ndef\nghi\tjkl`'\"mno"], ["EOF"],])
                );
            }

            /// `it('should unescape sequences in raw text')`
            #[test]
            fn should_unescape_sequences_in_raw_text() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<script>abc\ndef\\nghi\\tjkl\\`\\'\\\"mno</script>",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "script"],
                        ["TAG_OPEN_END"],
                        ["RAW_TEXT", "abc\ndef\nghi\tjkl`'\"mno"],
                        ["TAG_CLOSE", "", "script"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should unescape sequences in escapable raw text')`
            #[test]
            fn should_unescape_sequences_in_escapable_raw_text() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<title>abc\ndef\\nghi\\tjkl\\`\\'\\\"mno</title>",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "title"],
                        ["TAG_OPEN_END"],
                        ["ESCAPABLE_RAW_TEXT", "abc\ndef\nghi\tjkl`'\"mno"],
                        ["TAG_CLOSE", "", "title"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse over escape sequences in tag definitions')`
            #[test]
            fn should_parse_over_escape_sequences_in_tag_definitions() {
                assert_eq!(
                    tokenize_and_humanize_parts(
                        "<t a=\\\"b\\\" \\n c=\\'d\\'>",
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "t"],
                        ["ATTR_NAME", "", "a"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "b"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_NAME", "", "c"],
                        ["ATTR_QUOTE", "'"],
                        ["ATTR_VALUE_TEXT", "d"],
                        ["ATTR_QUOTE", "'"],
                        ["TAG_OPEN_END"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse over escaped new line in tag definitions')`
            #[test]
            fn should_parse_over_escaped_new_line_in_tag_definitions() {
                let text = "<t\\n></t>";
                assert_eq!(
                    tokenize_and_humanize_parts(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "t"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "t"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse over escaped characters in tag definitions')`
            #[test]
            fn should_parse_over_escaped_characters_in_tag_definitions() {
                let text = "<t\u{13}></t>";
                assert_eq!(
                    tokenize_and_humanize_parts(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "t"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "t"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should unescape characters in tag names')`
            #[test]
            fn should_unescape_characters_in_tag_names() {
                let text = "<t\\x64></t\\x64>";
                assert_eq!(
                    tokenize_and_humanize_parts(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "td"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "td"],
                        ["EOF"],
                    ])
                );
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "<t\\x64"],
                        ["TAG_OPEN_END", ">"],
                        ["TAG_CLOSE", "</t\\x64>"],
                        ["EOF", ""],
                    ])
                );
            }

            /// `it('should unescape characters in attributes')`
            #[test]
            fn should_unescape_characters_in_attributes() {
                let text = "<t \\x64=\"\\x65\"></t>";
                assert_eq!(
                    tokenize_and_humanize_parts(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "t"],
                        ["ATTR_NAME", "", "d"],
                        ["ATTR_QUOTE", "\""],
                        ["ATTR_VALUE_TEXT", "e"],
                        ["ATTR_QUOTE", "\""],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "t"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should parse over escaped new line in attribute values')`
            #[test]
            fn should_parse_over_escaped_new_line_in_attribute_values() {
                let text = "<t a=b\\n></t>";
                assert_eq!(
                    tokenize_and_humanize_parts(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "t"],
                        ["ATTR_NAME", "", "a"],
                        ["ATTR_VALUE_TEXT", "b"],
                        ["TAG_OPEN_END"],
                        ["TAG_CLOSE", "", "t"],
                        ["EOF"],
                    ])
                );
            }

            /// `it('should tokenize the correct span when there are escape sequences')`
            #[test]
            fn should_tokenize_the_correct_span_when_there_are_escape_sequences() {
                let text = "selector: \"app-root\",\ntemplate: \"line 1\\n\\\"line 2\\\"\\nline 3\",\ninputs: []";
                let range = LexerRange {
                    start_pos: 33,
                    start_line: 1,
                    start_col: 10,
                    end_pos: 59,
                };
                assert_eq!(
                    tokenize_and_humanize_parts(
                        text,
                        &TokenizeOptions {
                            range: Some(range),
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "line 1\n\"line 2\"\nline 3"], ["EOF"],])
                );
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        text,
                        &TokenizeOptions {
                            range: Some(range),
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([["TEXT", "line 1\\n\\\"line 2\\\"\\nline 3"], ["EOF", ""],])
                );
            }

            /// `it('should account for escape sequences when computing source spans ')`
            #[test]
            fn should_account_for_escape_sequences_when_computing_source_spans() {
                let text = "<t>line 1</t>\n<t>line 2</t>\\n<t>line 3\\\n</t>";
                assert_eq!(
                    tokenize_and_humanize_parts(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "", "t"],
                        ["TAG_OPEN_END"],
                        ["TEXT", "line 1"],
                        ["TAG_CLOSE", "", "t"],
                        ["TEXT", "\n"],
                        ["TAG_OPEN_START", "", "t"],
                        ["TAG_OPEN_END"],
                        ["TEXT", "line 2"],
                        ["TAG_CLOSE", "", "t"],
                        ["TEXT", "\n"],
                        ["TAG_OPEN_START", "", "t"],
                        ["TAG_OPEN_END"],
                        ["TEXT", "line 3"],
                        // <- line continuation does not appear in token
                        ["TAG_CLOSE", "", "t"],
                        ["EOF"],
                    ])
                );
                assert_eq!(
                    tokenize_and_humanize_line_column(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "0:0"],
                        ["TAG_OPEN_END", "0:2"],
                        ["TEXT", "0:3"],
                        ["TAG_CLOSE", "0:9"],
                        ["TEXT", "0:13"],
                        // <- real newline increments the row
                        ["TAG_OPEN_START", "1:0"],
                        ["TAG_OPEN_END", "1:2"],
                        ["TEXT", "1:3"],
                        ["TAG_CLOSE", "1:9"],
                        ["TEXT", "1:13"],
                        // <- escaped newline does not increment the row
                        ["TAG_OPEN_START", "1:15"],
                        ["TAG_OPEN_END", "1:17"],
                        ["TEXT", "1:18"],
                        // <- the line continuation increments the row
                        ["TAG_CLOSE", "2:0"],
                        ["EOF", "2:4"],
                    ])
                );
                assert_eq!(
                    tokenize_and_humanize_source_spans(
                        text,
                        &TokenizeOptions {
                            escaped_string: true,
                            ..Default::default()
                        }
                    ),
                    json!([
                        ["TAG_OPEN_START", "<t"],
                        ["TAG_OPEN_END", ">"],
                        ["TEXT", "line 1"],
                        ["TAG_CLOSE", "</t>"],
                        ["TEXT", "\n"],
                        ["TAG_OPEN_START", "<t"],
                        ["TAG_OPEN_END", ">"],
                        ["TEXT", "line 2"],
                        ["TAG_CLOSE", "</t>"],
                        ["TEXT", "\\n"],
                        ["TAG_OPEN_START", "<t"],
                        ["TAG_OPEN_END", ">"],
                        ["TEXT", "line 3\\\n"],
                        ["TAG_CLOSE", "</t>"],
                        ["EOF", ""],
                    ])
                );
            }
        }
    }

    /// `describe('@let declarations')`
    mod let_declarations {
        use super::*;

        /// `it('should parse a @let declaration')`
        #[test]
        fn should_parse_a_let_declaration() {
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = 123 + 456;", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "123 + 456"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @let declarations with arbitrary number of spaces')`
        #[test]
        fn should_parse_let_declarations_with_arbitrary_number_of_spaces() {
            let expected = json!([
                ["LET_START", "foo"],
                ["LET_VALUE", "123 + 456"],
                ["LET_END"],
                ["EOF"],
            ]);
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let               foo       =          123 + 456;",
                    &TokenizeOptions::default()
                ),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo=123 + 456;", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo =123 + 456;", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo=   123 + 456;", &TokenizeOptions::default()),
                expected
            );
        }

        /// `it('should parse a @let declaration with newlines before/after its name')`
        #[test]
        fn should_parse_a_let_declaration_with_newlines_before_after_its_name() {
            let expected = json!([
                ["LET_START", "foo"],
                ["LET_VALUE", "123"],
                ["LET_END"],
                ["EOF"],
            ]);
            assert_eq!(
                tokenize_and_humanize_parts("@let\nfoo = 123;", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let    \nfoo = 123;", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let    \n              foo = 123;",
                    &TokenizeOptions::default()
                ),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo\n= 123;", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo\n       = 123;", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo   \n   = 123;", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let  \n   foo   \n   = 123;",
                    &TokenizeOptions::default()
                ),
                expected
            );
        }

        /// `it('should parse a @let declaration with new lines in its value')`
        #[test]
        fn should_parse_a_let_declaration_with_new_lines_in_its_value() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let foo = \n123 + \n 456 + \n789\n;",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "123 + \n 456 + \n789\n"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a @let declaration inside of a block')`
        #[test]
        fn should_parse_a_let_declaration_inside_of_a_block() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@defer {@let foo = 123 + 456;}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "defer"],
                    ["BLOCK_OPEN_END"],
                    ["LET_START", "foo"],
                    ["LET_VALUE", "123 + 456"],
                    ["LET_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @let declaration using semicolon inside of a string')`
        #[test]
        fn should_parse_let_declaration_using_semicolon_inside_of_a_string() {
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = 'a; b';", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "'a; b'"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = \"';'\";", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "\"';'\""],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @let declaration using escaped quotes in a string')`
        #[test]
        fn should_parse_let_declaration_using_escaped_quotes_in_a_string() {
            let markup = "@let foo = '\\';\\'' + \"\\\",\";";
            assert_eq!(
                tokenize_and_humanize_parts(markup, &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "'\\';\\'' + \"\\\",\""],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @let declaration using function calls in its value')`
        #[test]
        fn should_parse_let_declaration_using_function_calls_in_its_value() {
            let markup = "@let foo = fn(a, b) + fn2(c, d, e);";
            assert_eq!(
                tokenize_and_humanize_parts(markup, &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "fn(a, b) + fn2(c, d, e)"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @let declarations using array literals in their value')`
        #[test]
        fn should_parse_let_declarations_using_array_literals_in_their_value() {
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = [1, 2, 3];", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "[1, 2, 3]"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let foo = [0, [foo[1]], 3];",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "[0, [foo[1]], 3]"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @let declarations using object literals')`
        #[test]
        fn should_parse_let_declarations_using_object_literals() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let foo = {a: 1, b: {c: something + 2}};",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "{a: 1, b: {c: something + 2}}"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = {};", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "{}"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let foo = {foo: \";\"};",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "{foo: \";\"}"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a @let declaration containing complex expression')`
        #[test]
        fn should_parse_a_let_declaration_containing_complex_expression() {
            let markup = "@let foo = fn({a: 1, b: [otherFn([{c: \";\"}], 321, {d: [',']})]});";
            assert_eq!(
                tokenize_and_humanize_parts(markup, &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    [
                        "LET_VALUE",
                        "fn({a: 1, b: [otherFn([{c: \";\"}], 321, {d: [',']})]})"
                    ],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should handle @let declaration with invalid syntax in the value')`
        #[test]
        fn should_handle_let_declaration_with_invalid_syntax_in_the_value() {
            assert_eq!(
                tokenize_and_humanize_errors("@let foo = \";", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:13"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = {a: 1,;", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "{a: 1,"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = [1, ;", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "[1, "],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = fn(;", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", "fn("],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        // This case is a bit odd since an `@let` without a value is invalid,
        // but it will be validated further down in the parsing pipeline.
        /// `it('should parse a @let declaration without a value')`
        #[test]
        fn should_parse_a_let_declaration_without_a_value() {
            assert_eq!(
                tokenize_and_humanize_parts("@let foo =;", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "foo"],
                    ["LET_VALUE", ""],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should handle no space after @let')`
        #[test]
        fn should_handle_no_space_after_let() {
            assert_eq!(
                tokenize_and_humanize_parts("@letFoo = 123;", &TokenizeOptions::default()),
                json!([["INCOMPLETE_LET", "@let"], ["TEXT", "Foo = 123;"], ["EOF"],])
            );
        }

        /// `it('should handle unsupported characters in the name of @let')`
        #[test]
        fn should_handle_unsupported_characters_in_the_name_of_let() {
            assert_eq!(
                tokenize_and_humanize_parts("@let foo\\bar = 123;", &TokenizeOptions::default()),
                json!([["INCOMPLETE_LET", "foo"], ["TEXT", "\\bar = 123;"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let #foo = 123;", &TokenizeOptions::default()),
                json!([["INCOMPLETE_LET", ""], ["TEXT", "#foo = 123;"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let foo\nbar = 123;", &TokenizeOptions::default()),
                json!([["INCOMPLETE_LET", "foo"], ["TEXT", "bar = 123;"], ["EOF"],])
            );
        }

        /// `it('should handle digits in the name of an @let')`
        #[test]
        fn should_handle_digits_in_the_name_of_an_let() {
            assert_eq!(
                tokenize_and_humanize_parts("@let a123 = foo;", &TokenizeOptions::default()),
                json!([
                    ["LET_START", "a123"],
                    ["LET_VALUE", "foo"],
                    ["LET_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("@let 123a = 123;", &TokenizeOptions::default()),
                json!([["INCOMPLETE_LET", ""], ["TEXT", "123a = 123;"], ["EOF"],])
            );
        }

        /// `it('should handle an @let declaration without an ending token')`
        #[test]
        fn should_handle_an_let_declaration_without_an_ending_token() {
            assert_eq!(
                tokenize_and_humanize_parts("@let foo = 123 + 456", &TokenizeOptions::default()),
                json!([
                    ["INCOMPLETE_LET", "foo"],
                    ["LET_VALUE", "123 + 456"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let foo = 123 + 456                  ",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["INCOMPLETE_LET", "foo"],
                    ["LET_VALUE", "123 + 456                  "],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@let foo = 123, bar = 456",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["INCOMPLETE_LET", "foo"],
                    ["LET_VALUE", "123, bar = 456"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should not parse @let inside an interpolation')`
        #[test]
        fn should_not_parse_let_inside_an_interpolation() {
            assert_eq!(
                tokenize_and_humanize_parts("{{ @let foo = 123; }}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " @let foo = 123; ", "}}"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }
    }

    /// `describe('attributes')`
    mod attributes {
        use super::*;

        /// `it('should parse attributes without prefix')`
        #[test]
        fn should_parse_attributes_without_prefix() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with interpolation')`
        #[test]
        fn should_parse_attributes_with_interpolation() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<t a=\"{{v}}\" b=\"s{{m}}e\" c=\"s{{m//c}}e\">",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_VALUE_INTERPOLATION", "{{", "v", "}}"],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "b"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "s"],
                    ["ATTR_VALUE_INTERPOLATION", "{{", "m", "}}"],
                    ["ATTR_VALUE_TEXT", "e"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "c"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "s"],
                    ["ATTR_VALUE_INTERPOLATION", "{{", "m//c", "}}"],
                    ["ATTR_VALUE_TEXT", "e"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should end interpolation on an unescaped matching quote')`
        #[test]
        fn should_end_interpolation_on_an_unescaped_matching_quote() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<t a=\"{{ a \\\" ' b \">",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_VALUE_INTERPOLATION", "{{", " a \\\" ' b "],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("<t a='{{ a \" \\' b '>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "'"],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_VALUE_INTERPOLATION", "{{", " a \" \\' b "],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_QUOTE", "'"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with prefix')`
        #[test]
        fn should_parse_attributes_with_prefix() {
            assert_eq!(
                tokenize_and_humanize_parts("<t ns1:a>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "ns1", "a"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes whose prefix is not valid')`
        #[test]
        fn should_parse_attributes_whose_prefix_is_not_valid() {
            assert_eq!(
                tokenize_and_humanize_parts("<t (ns1:a)>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "(ns1:a)"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should not treat a leading colon as a namespace prefix separator')`
        #[test]
        fn should_not_treat_a_leading_colon_as_a_namespace_prefix_separator() {
            assert_eq!(
                tokenize_and_humanize_parts("<t :a ::b :[c]>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", ":a"],
                    ["ATTR_NAME", "", "::b"],
                    ["ATTR_NAME", "", ":[c]"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with single quote value')`
        #[test]
        fn should_parse_attributes_with_single_quote_value() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a='b'>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "'"],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["ATTR_QUOTE", "'"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with double quote value')`
        #[test]
        fn should_parse_attributes_with_double_quote_value() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a=\"b\">", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with unquoted value')`
        #[test]
        fn should_parse_attributes_with_unquoted_value() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a=b>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with unquoted interpolation value')`
        #[test]
        fn should_parse_attributes_with_unquoted_interpolation_value() {
            assert_eq!(
                tokenize_and_humanize_parts("<a a={{link.text}}>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "a"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_VALUE_INTERPOLATION", "{{", "link.text", "}}"],
                    ["ATTR_VALUE_TEXT", ""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse bound inputs with expressions containing newlines')`
        #[test]
        fn should_parse_bound_inputs_with_expressions_containing_newlines() {
            assert_eq!(
                tokenize_and_humanize_parts("<app-component\n        [attr]=\"[\n        {text: 'some text',url:'//www.google.com'},\n        {text:'other text',url:'//www.google.com'}]\">", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "app-component"],
                    ["ATTR_NAME", "", "[attr]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "[\n        {text: 'some text',url:'//www.google.com'},\n        {text:'other text',url:'//www.google.com'}]"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with empty quoted value')`
        #[test]
        fn should_parse_attributes_with_empty_quoted_value() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a=\"\">", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should allow whitespace')`
        #[test]
        fn should_allow_whitespace() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a = b >", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with entities in values')`
        #[test]
        fn should_parse_attributes_with_entities_in_values() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a=\"&#65;&#x41;\">", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ENCODED_ENTITY", "A", "&#65;"],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ENCODED_ENTITY", "A", "&#x41;"],
                    ["ATTR_VALUE_TEXT", ""],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should not decode entities without trailing ";"')`
        #[test]
        fn should_not_decode_entities_without_trailing() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<t a=\"&amp\" b=\"c&&d\">",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "&amp"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "b"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "c&&d"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse attributes with "&" in values')`
        #[test]
        fn should_parse_attributes_with_in_values() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a=\"b && c &\">", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "b && c &"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse values with CR and LF')`
        #[test]
        fn should_parse_values_with_cr_and_lf() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a='t\ne\rs\r\nt'>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "'"],
                    ["ATTR_VALUE_TEXT", "t\ne\ns\nt"],
                    ["ATTR_QUOTE", "'"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans("<t a=b>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "<t"],
                    ["ATTR_NAME", "a"],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["TAG_OPEN_END", ">"],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should report missing closing single quote')`
        #[test]
        fn should_report_missing_closing_single_quote() {
            assert_eq!(
                tokenize_and_humanize_errors("<t a='b>", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:8"],])
            );
        }

        /// `it('should report missing closing double quote')`
        #[test]
        fn should_report_missing_closing_double_quote() {
            assert_eq!(
                tokenize_and_humanize_errors("<t a=\"b>", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:8"],])
            );
        }

        /// `it('should permit more characters in square-bracketed attributes')`
        #[test]
        fn should_permit_more_characters_in_square_bracketed_attributes() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.text-primary/80]=\"expr\"/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.text-primary/80]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.data-active:text-green-300/80]=\"expr\"/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.data-active:text-green-300/80]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.data-[size='large']:p-8] = \"expr\"/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.data-[size='large']:p-8]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.data-[size='large']:p-8]/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.data-[size='large']:p-8]"],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.data-[size='hello white space']]=\"expr\"/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.data-[size='hello white space']]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("<foo [class.text-primary/80]=\"expr\" [class.data-active:text-green-300/80]=\"expr2\" [class.data-[size='large']:p-8] = \"expr3\" some-attr/>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.text-primary/80]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "[class.data-active:text-green-300/80]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr2"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "[class.data-[size='large']:p-8]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr3"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "some-attr"],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should allow mismatched square brackets in attribute name')`
        #[test]
        fn should_allow_mismatched_square_brackets_in_attribute_name() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.a]b]c]=\"expr\"/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.a]b]c]"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "expr"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.a[]][[]]b]][c]/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "foo"],
                    ["ATTR_NAME", "", "[class.a[]][[]]b]][c]"],
                    ["TAG_OPEN_END_VOID"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should stop permissive parsing of square brackets on new line')`
        #[test]
        fn should_stop_permissive_parsing_of_square_brackets_on_new_line() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<foo [class.text-\nprimary/80]=\"expr\"/>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["INCOMPLETE_TAG_OPEN", "", "foo"],
                    ["ATTR_NAME", "", "[class.text-"],
                    ["ATTR_NAME", "", "primary"],
                    ["TEXT", "80]=\"expr\"/>"],
                    ["EOF"],
                ])
            );
        }
    }

    /// `describe('closing tags')`
    mod closing_tags {
        use super::*;

        /// `it('should parse closing tags without prefix')`
        #[test]
        fn should_parse_closing_tags_without_prefix() {
            assert_eq!(
                tokenize_and_humanize_parts("</test>", &TokenizeOptions::default()),
                json!([["TAG_CLOSE", "", "test"], ["EOF"],])
            );
        }

        /// `it('should parse closing tags with prefix')`
        #[test]
        fn should_parse_closing_tags_with_prefix() {
            assert_eq!(
                tokenize_and_humanize_parts("</ns1:test>", &TokenizeOptions::default()),
                json!([["TAG_CLOSE", "ns1", "test"], ["EOF"],])
            );
        }

        /// `it('should allow whitespace')`
        #[test]
        fn should_allow_whitespace() {
            assert_eq!(
                tokenize_and_humanize_parts("</ test >", &TokenizeOptions::default()),
                json!([["TAG_CLOSE", "", "test"], ["EOF"],])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans("</test>", &TokenizeOptions::default()),
                json!([["TAG_CLOSE", "</test>"], ["EOF", ""],])
            );
        }

        /// `it('should report missing name after </')`
        #[test]
        fn should_report_missing_name_after() {
            assert_eq!(
                tokenize_and_humanize_errors("</", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:2"],])
            );
        }

        /// `it('should report missing >')`
        #[test]
        fn should_report_missing() {
            assert_eq!(
                tokenize_and_humanize_errors("</test", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:6"],])
            );
        }
    }

    /// `describe('entities')`
    mod entities {
        use super::*;

        /// `it('should parse named entities')`
        #[test]
        fn should_parse_named_entities() {
            assert_eq!(
                tokenize_and_humanize_parts("a&amp;b", &TokenizeOptions::default()),
                json!([
                    ["TEXT", "a"],
                    ["ENCODED_ENTITY", "&", "&amp;"],
                    ["TEXT", "b"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse named entities containing digits')`
        #[test]
        fn should_parse_named_entities_containing_digits() {
            assert_eq!(
                tokenize_and_humanize_parts("&sup1;", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "¹", "&sup1;"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("&frac12;", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "½", "&frac12;"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("&blk34;", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "▓", "&blk34;"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse hexadecimal entities')`
        #[test]
        fn should_parse_hexadecimal_entities() {
            assert_eq!(
                tokenize_and_humanize_parts("&#x41;&#X41;", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "A", "&#x41;"],
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "A", "&#X41;"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse decimal entities')`
        #[test]
        fn should_parse_decimal_entities() {
            assert_eq!(
                tokenize_and_humanize_parts("&#65;", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "A", "&#65;"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse entities with more than 4 hex digits')`
        #[test]
        fn should_parse_entities_with_more_than_4_hex_digits() {
            // Test 5 hex digit entity: &#x1F6C8; (🛈 - Circled Information Source)
            assert_eq!(
                tokenize_and_humanize_parts("&#x1F6C8;", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "🛈", "&#x1F6C8;"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse entities with more than 4 decimal digits')`
        #[test]
        fn should_parse_entities_with_more_than_4_decimal_digits() {
            // Test decimal entity: &#128712; (🛈 - Circled Information Source)
            assert_eq!(
                tokenize_and_humanize_parts("&#128712;", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["ENCODED_ENTITY", "🛈", "&#128712;"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans("a&amp;b", &TokenizeOptions::default()),
                json!([
                    ["TEXT", "a"],
                    ["ENCODED_ENTITY", "&amp;"],
                    ["TEXT", "b"],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should report malformed/unknown entities')`
        #[test]
        fn should_report_malformed_unknown_entities() {
            assert_eq!(
                tokenize_and_humanize_errors("&tbo;", &TokenizeOptions::default()),
                json!([[
                    "Unknown entity \"tbo\" - use the \"&#<decimal>;\" or  \"&#x<hex>;\" syntax",
                    "0:0"
                ],])
            );
            assert_eq!(
                tokenize_and_humanize_errors("&#3sdf;", &TokenizeOptions::default()),
                json!([
                    ["Unable to parse entity \"&#3s\" - decimal character reference entities must end with \";\"", "0:4"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_errors("&#xasdf;", &TokenizeOptions::default()),
                json!([
                    ["Unable to parse entity \"&#xas\" - hexadecimal character reference entities must end with \";\"", "0:5"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_errors("&#xABC", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:6"],])
            );
        }

        /// `it('should not parse js object methods')`
        #[test]
        fn should_not_parse_js_object_methods() {
            assert_eq!(
                tokenize_and_humanize_errors("&valueOf;", &TokenizeOptions::default()),
                json!([
                    ["Unknown entity \"valueOf\" - use the \"&#<decimal>;\" or  \"&#x<hex>;\" syntax", "0:0"],
                ])
            );
        }
    }

    /// `describe('regular text')`
    mod regular_text {
        use super::*;

        /// `it('should parse text')`
        #[test]
        fn should_parse_text() {
            assert_eq!(
                tokenize_and_humanize_parts("a", &TokenizeOptions::default()),
                json!([["TEXT", "a"], ["EOF"],])
            );
        }

        /// `it('should parse interpolation')`
        #[test]
        fn should_parse_interpolation() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "{{ a }}b{{ c // comment }}d{{ e \"}} ' \" f }}g{{ h // \" i }}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " a ", "}}"],
                    ["TEXT", "b"],
                    ["INTERPOLATION", "{{", " c // comment ", "}}"],
                    ["TEXT", "d"],
                    ["INTERPOLATION", "{{", " e \"}} ' \" f ", "}}"],
                    ["TEXT", "g"],
                    ["INTERPOLATION", "{{", " h // \" i ", "}}"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    "{{ a }}b{{ c // comment }}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{ a }}"],
                    ["TEXT", "b"],
                    ["INTERPOLATION", "{{ c // comment }}"],
                    ["TEXT", ""],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should handle CR & LF in text')`
        #[test]
        fn should_handle_cr_lf_in_text() {
            assert_eq!(
                tokenize_and_humanize_parts("t\ne\rs\r\nt", &TokenizeOptions::default()),
                json!([["TEXT", "t\ne\ns\nt"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans("t\ne\rs\r\nt", &TokenizeOptions::default()),
                json!([["TEXT", "t\ne\rs\r\nt"], ["EOF", ""],])
            );
        }

        /// `it('should handle CR & LF in interpolation')`
        #[test]
        fn should_handle_cr_lf_in_interpolation() {
            assert_eq!(
                tokenize_and_humanize_parts("{{t\ne\rs\r\nt}}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", "t\ne\ns\nt", "}}"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans("{{t\ne\rs\r\nt}}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{t\ne\rs\r\nt}}"],
                    ["TEXT", ""],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should parse entities')`
        #[test]
        fn should_parse_entities() {
            assert_eq!(
                tokenize_and_humanize_parts("a&amp;b", &TokenizeOptions::default()),
                json!([
                    ["TEXT", "a"],
                    ["ENCODED_ENTITY", "&", "&amp;"],
                    ["TEXT", "b"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans("a&amp;b", &TokenizeOptions::default()),
                json!([
                    ["TEXT", "a"],
                    ["ENCODED_ENTITY", "&amp;"],
                    ["TEXT", "b"],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should parse text starting with "&"')`
        #[test]
        fn should_parse_text_starting_with() {
            assert_eq!(
                tokenize_and_humanize_parts("a && b &", &TokenizeOptions::default()),
                json!([["TEXT", "a && b &"], ["EOF"],])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans("a", &TokenizeOptions::default()),
                json!([["TEXT", "a"], ["EOF", ""],])
            );
        }

        /// `it('should allow "<" in text nodes')`
        #[test]
        fn should_allow_in_text_nodes() {
            assert_eq!(
                tokenize_and_humanize_parts("{{ a < b ? c : d }}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " a < b ? c : d ", "}}"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans("<p>a<b</p>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "<p"],
                    ["TAG_OPEN_END", ">"],
                    ["TEXT", "a"],
                    ["INCOMPLETE_TAG_OPEN", "<b"],
                    ["TAG_CLOSE", "</p>"],
                    ["EOF", ""],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("< a>", &TokenizeOptions::default()),
                json!([["TEXT", "< a>"], ["EOF"],])
            );
        }

        /// `it('should break out of interpolation in text token on valid start tag')`
        #[test]
        fn should_break_out_of_interpolation_in_text_token_on_valid_start_tag() {
            assert_eq!(
                tokenize_and_humanize_parts("{{ a <b && c > d }}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " a "],
                    ["TEXT", ""],
                    ["TAG_OPEN_START", "", "b"],
                    ["ATTR_NAME", "", "&&"],
                    ["ATTR_NAME", "", "c"],
                    ["TAG_OPEN_END"],
                    ["TEXT", " d "],
                    ["BLOCK_CLOSE"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should break out of interpolation in text token on valid comment')`
        #[test]
        fn should_break_out_of_interpolation_in_text_token_on_valid_comment() {
            assert_eq!(
                tokenize_and_humanize_parts("{{ a }<!---->}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " a }"],
                    ["TEXT", ""],
                    ["COMMENT_START"],
                    ["RAW_TEXT", ""],
                    ["COMMENT_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should end interpolation on a valid closing tag')`
        #[test]
        fn should_end_interpolation_on_a_valid_closing_tag() {
            assert_eq!(
                tokenize_and_humanize_parts("<p>{{ a </p>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "p"],
                    ["TAG_OPEN_END"],
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " a "],
                    ["TEXT", ""],
                    ["TAG_CLOSE", "", "p"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should break out of interpolation in text token on valid CDATA')`
        #[test]
        fn should_break_out_of_interpolation_in_text_token_on_valid_cdata() {
            assert_eq!(
                tokenize_and_humanize_parts("{{ a }<![CDATA[]]>}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " a }"],
                    ["TEXT", ""],
                    ["CDATA_START"],
                    ["RAW_TEXT", ""],
                    ["CDATA_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should ignore invalid start tag in interpolation')`
        #[test]
        fn should_ignore_invalid_start_tag_in_interpolation() {
            // Note that if the `<=` is considered an "end of text" then the following `{` would
            // incorrectly be considered part of an ICU.
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<code>{{'<={'}}</code>",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "code"],
                    ["TAG_OPEN_END"],
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", "'<={'", "}}"],
                    ["TEXT", ""],
                    ["TAG_CLOSE", "", "code"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse start tags quotes in place of an attribute name as text')`
        #[test]
        fn should_parse_start_tags_quotes_in_place_of_an_attribute_name_as_text() {
            assert_eq!(
                tokenize_and_humanize_parts("<t \">", &TokenizeOptions::default()),
                json!([["INCOMPLETE_TAG_OPEN", "", "t"], ["TEXT", "\">"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts("<t '>", &TokenizeOptions::default()),
                json!([["INCOMPLETE_TAG_OPEN", "", "t"], ["TEXT", "'>"], ["EOF"],])
            );
        }

        /// `it('should parse start tags quotes in place of an attribute name (after a valid attribute)')`
        #[test]
        fn should_parse_start_tags_quotes_in_place_of_an_attribute_name_after_a_valid_attribute() {
            assert_eq!(
                tokenize_and_humanize_parts("<t a=\"b\" \">", &TokenizeOptions::default()),
                json!([
                    ["INCOMPLETE_TAG_OPEN", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["ATTR_QUOTE", "\""],
                    // TODO(ayazhafiz): the " symbol should be a synthetic attribute,
                    // allowing us to complete the opening tag correctly.
                    ["TEXT", "\">"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts("<t a='b' '>", &TokenizeOptions::default()),
                json!([
                    ["INCOMPLETE_TAG_OPEN", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "'"],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["ATTR_QUOTE", "'"],
                    // TODO(ayazhafiz): the ' symbol should be a synthetic attribute,
                    // allowing us to complete the opening tag correctly.
                    ["TEXT", "'>"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should be able to escape {')`
        #[test]
        fn should_be_able_to_escape() {
            assert_eq!(
                tokenize_and_humanize_parts("{{ \"{\" }}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " \"{\" ", "}}"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should be able to escape {{')`
        #[test]
        fn should_be_able_to_escape_2() {
            assert_eq!(
                tokenize_and_humanize_parts("{{ \"{{\" }}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " \"{{\" ", "}}"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should capture everything up to the end of file in the interpolation expression part if there are mismatched quotes')`
        #[test]
        fn should_capture_everything_up_to_the_end_of_file_in_the_interpolation_expression_part_if_there_are_mismatched_quotes(
        ) {
            assert_eq!(
                tokenize_and_humanize_parts("{{ \"{{a}}' }}", &TokenizeOptions::default()),
                json!([
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", " \"{{a}}' }}"],
                    ["TEXT", ""],
                    ["EOF"],
                ])
            );
        }

        /// `it('should treat expansion form as text when they are not parsed')`
        #[test]
        fn should_treat_expansion_form_as_text_when_they_are_not_parsed() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<span>{a, b, =4 {c}}</span>",
                    &TokenizeOptions {
                        tokenize_expansion_forms: false,
                        tokenize_blocks: Some(false),
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "span"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "{a, b, =4 {c}}"],
                    ["TAG_CLOSE", "", "span"],
                    ["EOF"],
                ])
            );
        }
    }

    /// `describe('raw text')`
    mod raw_text {
        use super::*;

        /// `it('should parse text')`
        #[test]
        fn should_parse_text() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<script>t\ne\rs\r\nt</script>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "script"],
                    ["TAG_OPEN_END"],
                    ["RAW_TEXT", "t\ne\ns\nt"],
                    ["TAG_CLOSE", "", "script"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should not detect entities')`
        #[test]
        fn should_not_detect_entities() {
            assert_eq!(
                tokenize_and_humanize_parts("<script>&amp;</SCRIPT>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "script"],
                    ["TAG_OPEN_END"],
                    ["RAW_TEXT", "&amp;"],
                    ["TAG_CLOSE", "", "script"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should ignore other opening tags')`
        #[test]
        fn should_ignore_other_opening_tags() {
            assert_eq!(
                tokenize_and_humanize_parts("<script>a<div></script>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "script"],
                    ["TAG_OPEN_END"],
                    ["RAW_TEXT", "a<div>"],
                    ["TAG_CLOSE", "", "script"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should ignore other closing tags')`
        #[test]
        fn should_ignore_other_closing_tags() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<script>a</test></script>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "script"],
                    ["TAG_OPEN_END"],
                    ["RAW_TEXT", "a</test>"],
                    ["TAG_CLOSE", "", "script"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    "<script>a</script>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "<script"],
                    ["TAG_OPEN_END", ">"],
                    ["RAW_TEXT", "a"],
                    ["TAG_CLOSE", "</script>"],
                    ["EOF", ""],
                ])
            );
        }
    }

    /// `describe('escapable raw text')`
    mod escapable_raw_text {
        use super::*;

        /// `it('should parse text')`
        #[test]
        fn should_parse_text() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<title>t\ne\rs\r\nt</title>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "title"],
                    ["TAG_OPEN_END"],
                    ["ESCAPABLE_RAW_TEXT", "t\ne\ns\nt"],
                    ["TAG_CLOSE", "", "title"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should detect entities')`
        #[test]
        fn should_detect_entities() {
            assert_eq!(
                tokenize_and_humanize_parts("<title>&amp;</title>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "title"],
                    ["TAG_OPEN_END"],
                    ["ESCAPABLE_RAW_TEXT", ""],
                    ["ENCODED_ENTITY", "&", "&amp;"],
                    ["ESCAPABLE_RAW_TEXT", ""],
                    ["TAG_CLOSE", "", "title"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should ignore other opening tags')`
        #[test]
        fn should_ignore_other_opening_tags() {
            assert_eq!(
                tokenize_and_humanize_parts("<title>a<div></title>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "title"],
                    ["TAG_OPEN_END"],
                    ["ESCAPABLE_RAW_TEXT", "a<div>"],
                    ["TAG_CLOSE", "", "title"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should ignore other closing tags')`
        #[test]
        fn should_ignore_other_closing_tags() {
            assert_eq!(
                tokenize_and_humanize_parts("<title>a</test></title>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "", "title"],
                    ["TAG_OPEN_END"],
                    ["ESCAPABLE_RAW_TEXT", "a</test>"],
                    ["TAG_CLOSE", "", "title"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should store the locations')`
        #[test]
        fn should_store_the_locations() {
            assert_eq!(
                tokenize_and_humanize_source_spans("<title>a</title>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "<title"],
                    ["TAG_OPEN_END", ">"],
                    ["ESCAPABLE_RAW_TEXT", "a"],
                    ["TAG_CLOSE", "</title>"],
                    ["EOF", ""],
                ])
            );
        }
    }

    /// `describe('parsable data')`
    mod parsable_data {
        use super::*;

        /// `it('should parse an SVG <title> tag')`
        #[test]
        fn should_parse_an_svg_title_tag() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<svg:title>test</svg:title>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "svg", "title"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "test"],
                    ["TAG_CLOSE", "svg", "title"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an SVG <title> tag with children')`
        #[test]
        fn should_parse_an_svg_title_tag_with_children() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<svg:title><f>test</f></svg:title>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "svg", "title"],
                    ["TAG_OPEN_END"],
                    ["TAG_OPEN_START", "", "f"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "test"],
                    ["TAG_CLOSE", "", "f"],
                    ["TAG_CLOSE", "svg", "title"],
                    ["EOF"],
                ])
            );
        }
    }

    /// `describe('expansion forms')`
    mod expansion_forms {
        use super::*;

        /// `it('should parse an expansion form')`
        #[test]
        fn should_parse_an_expansion_form() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "{one.two, three, =4 {four} =5 {five} foo {bar} }",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "one.two"],
                    ["RAW_TEXT", "three"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "four"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_CASE_VALUE", "=5"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "five"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_CASE_VALUE", "foo"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "bar"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an expansion form with text elements surrounding it')`
        #[test]
        fn should_parse_an_expansion_form_with_text_elements_surrounding_it() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "before{one.two, three, =4 {four}}after",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TEXT", "before"],
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "one.two"],
                    ["RAW_TEXT", "three"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "four"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["TEXT", "after"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an expansion form as a tag single child')`
        #[test]
        fn should_parse_an_expansion_form_as_a_tag_single_child() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<div><span>{a, b, =4 {c}}</span></div>",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "div"],
                    ["TAG_OPEN_END"],
                    ["TAG_OPEN_START", "", "span"],
                    ["TAG_OPEN_END"],
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "a"],
                    ["RAW_TEXT", "b"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "c"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["TAG_CLOSE", "", "span"],
                    ["TAG_CLOSE", "", "div"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an expansion form with whitespace surrounding it')`
        #[test]
        fn should_parse_an_expansion_form_with_whitespace_surrounding_it() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<div><span> {a, b, =4 {c}} </span></div>",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "div"],
                    ["TAG_OPEN_END"],
                    ["TAG_OPEN_START", "", "span"],
                    ["TAG_OPEN_END"],
                    ["TEXT", " "],
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "a"],
                    ["RAW_TEXT", "b"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "c"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["TEXT", " "],
                    ["TAG_CLOSE", "", "span"],
                    ["TAG_CLOSE", "", "div"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an expansion forms with elements in it')`
        #[test]
        fn should_parse_an_expansion_forms_with_elements_in_it() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "{one.two, three, =4 {four <b>a</b>}}",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "one.two"],
                    ["RAW_TEXT", "three"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "four "],
                    ["TAG_OPEN_START", "", "b"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "a"],
                    ["TAG_CLOSE", "", "b"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an expansion forms containing an interpolation')`
        #[test]
        fn should_parse_an_expansion_forms_containing_an_interpolation() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "{one.two, three, =4 {four {{a}}}}",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "one.two"],
                    ["RAW_TEXT", "three"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "four "],
                    ["INTERPOLATION", "{{", "a", "}}"],
                    ["TEXT", ""],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse nested expansion forms')`
        #[test]
        fn should_parse_nested_expansion_forms() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "{one.two, three, =4 { {xx, yy, =x {one}} }}",
                    &TokenizeOptions {
                        tokenize_expansion_forms: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "one.two"],
                    ["RAW_TEXT", "three"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "xx"],
                    ["RAW_TEXT", "yy"],
                    ["EXPANSION_CASE_VALUE", "=x"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "one"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["TEXT", " "],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["EOF"],
                ])
            );
        }

        /// `describe('[line ending normalization')`
        mod line_ending_normalization {
            use super::*;

            /// `describe('{escapedString: true}')`
            mod escaped_string_true {
                use super::*;

                /// `it('should normalize line-endings in expansion forms if `i18nNormalizeLineEndingsInICUs` is true')`
                #[test]
                fn should_normalize_line_endings_in_expansion_forms_if_i18n_normalize_line_endings_in_icus_is_true(
                ) {
                    let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: true, i18n_normalize_line_endings_in_icus: true, ..Default::default() });
                    assert_eq!(
                        humanize_parts(&result.tokens),
                        json!([
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\n    messages.length"],
                            ["RAW_TEXT", "plural"],
                            ["EXPANSION_CASE_VALUE", "=0"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "You have \nno\n messages"],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_CASE_VALUE", "=1"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "One "],
                            ["INTERPOLATION", "{{", "message", "}}"],
                            ["TEXT", ""],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["TEXT", "\n"],
                            ["EOF"],
                        ])
                    );
                    assert!(result.non_normalized_icu_expressions.is_empty());
                }

                /// `it('should not normalize line-endings in ICU expressions when `i18nNormalizeLineEndingsInICUs` is not defined')`
                #[test]
                fn should_not_normalize_line_endings_in_icu_expressions_when_i18n_normalize_line_endings_in_icus_is_not_defined(
                ) {
                    let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: true, ..Default::default() });
                    assert_eq!(
                        humanize_parts(&result.tokens),
                        json!([
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\r\n    messages.length"],
                            ["RAW_TEXT", "plural"],
                            ["EXPANSION_CASE_VALUE", "=0"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "You have \nno\n messages"],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_CASE_VALUE", "=1"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "One "],
                            ["INTERPOLATION", "{{", "message", "}}"],
                            ["TEXT", ""],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["TEXT", "\n"],
                            ["EOF"],
                        ])
                    );
                    assert_eq!(result.non_normalized_icu_expressions.len(), 1);
                    assert_eq!(
                        result.non_normalized_icu_expressions[0]
                            .source_span
                            .to_string(),
                        "\r\n    messages.length"
                    );
                }

                /// `it('should not normalize line endings in nested expansion forms when `i18nNormalizeLineEndingsInICUs` is not defined')`
                #[test]
                fn should_not_normalize_line_endings_in_nested_expansion_forms_when_i18n_normalize_line_endings_in_icus_is_not_defined(
                ) {
                    let result = tokenize_without_errors("{\r\n  messages.length, plural,\r\n  =0 { zero \r\n       {\r\n         p.gender, select,\r\n         male {m}\r\n       }\r\n     }\r\n}", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: true, ..Default::default() });
                    assert_eq!(
                        humanize_parts(&result.tokens),
                        json!([
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\r\n  messages.length"],
                            ["RAW_TEXT", "plural"],
                            ["EXPANSION_CASE_VALUE", "=0"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "zero \n       "],
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\r\n         p.gender"],
                            ["RAW_TEXT", "select"],
                            ["EXPANSION_CASE_VALUE", "male"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "m"],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["TEXT", "\n     "],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["EOF"],
                        ])
                    );
                    assert_eq!(result.non_normalized_icu_expressions.len(), 2);
                    assert_eq!(
                        result.non_normalized_icu_expressions[0]
                            .source_span
                            .to_string(),
                        "\r\n  messages.length"
                    );
                    assert_eq!(
                        result.non_normalized_icu_expressions[1]
                            .source_span
                            .to_string(),
                        "\r\n         p.gender"
                    );
                }
            }

            /// `describe('{escapedString: false}')`
            mod escaped_string_false {
                use super::*;

                /// `it('should normalize line-endings in expansion forms if `i18nNormalizeLineEndingsInICUs` is true')`
                #[test]
                fn should_normalize_line_endings_in_expansion_forms_if_i18n_normalize_line_endings_in_icus_is_true(
                ) {
                    let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: false, i18n_normalize_line_endings_in_icus: true, ..Default::default() });
                    assert_eq!(
                        humanize_parts(&result.tokens),
                        json!([
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\n    messages.length"],
                            ["RAW_TEXT", "plural"],
                            ["EXPANSION_CASE_VALUE", "=0"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "You have \nno\n messages"],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_CASE_VALUE", "=1"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "One "],
                            ["INTERPOLATION", "{{", "message", "}}"],
                            ["TEXT", ""],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["TEXT", "\n"],
                            ["EOF"],
                        ])
                    );
                    assert!(result.non_normalized_icu_expressions.is_empty());
                }

                /// `it('should not normalize line-endings in ICU expressions when `i18nNormalizeLineEndingsInICUs` is not defined (escapeString: false)')`
                #[test]
                fn should_not_normalize_line_endings_in_icu_expressions_when_i18n_normalize_line_endings_in_icus_is_not_defined_escape_string_false(
                ) {
                    let result = tokenize_without_errors("{\r\n    messages.length,\r\n    plural,\r\n    =0 {You have \r\nno\r\n messages}\r\n    =1 {One {{message}}}}\r\n", &TokenizeOptions { tokenize_expansion_forms: true, escaped_string: false, ..Default::default() });
                    assert_eq!(
                        humanize_parts(&result.tokens),
                        json!([
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\r\n    messages.length"],
                            ["RAW_TEXT", "plural"],
                            ["EXPANSION_CASE_VALUE", "=0"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "You have \nno\n messages"],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_CASE_VALUE", "=1"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "One "],
                            ["INTERPOLATION", "{{", "message", "}}"],
                            ["TEXT", ""],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["TEXT", "\n"],
                            ["EOF"],
                        ])
                    );
                    assert_eq!(result.non_normalized_icu_expressions.len(), 1);
                    assert_eq!(
                        result.non_normalized_icu_expressions[0]
                            .source_span
                            .to_string(),
                        "\r\n    messages.length"
                    );
                }

                /// `it('should not normalize line endings in nested expansion forms when `i18nNormalizeLineEndingsInICUs` is not defined')`
                #[test]
                fn should_not_normalize_line_endings_in_nested_expansion_forms_when_i18n_normalize_line_endings_in_icus_is_not_defined(
                ) {
                    let result = tokenize_without_errors("{\r\n  messages.length, plural,\r\n  =0 { zero \r\n       {\r\n         p.gender, select,\r\n         male {m}\r\n       }\r\n     }\r\n}", &TokenizeOptions { tokenize_expansion_forms: true, ..Default::default() });
                    assert_eq!(
                        humanize_parts(&result.tokens),
                        json!([
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\r\n  messages.length"],
                            ["RAW_TEXT", "plural"],
                            ["EXPANSION_CASE_VALUE", "=0"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "zero \n       "],
                            ["EXPANSION_FORM_START"],
                            ["RAW_TEXT", "\r\n         p.gender"],
                            ["RAW_TEXT", "select"],
                            ["EXPANSION_CASE_VALUE", "male"],
                            ["EXPANSION_CASE_EXP_START"],
                            ["TEXT", "m"],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["TEXT", "\n     "],
                            ["EXPANSION_CASE_EXP_END"],
                            ["EXPANSION_FORM_END"],
                            ["EOF"],
                        ])
                    );
                    assert_eq!(result.non_normalized_icu_expressions.len(), 2);
                    assert_eq!(
                        result.non_normalized_icu_expressions[0]
                            .source_span
                            .to_string(),
                        "\r\n  messages.length"
                    );
                    assert_eq!(
                        result.non_normalized_icu_expressions[1]
                            .source_span
                            .to_string(),
                        "\r\n         p.gender"
                    );
                }
            }
        }
    }

    /// `describe('errors')`
    mod errors {
        use super::*;

        /// `it('should report unescaped "{" on error')`
        #[test]
        fn should_report_unescaped_on_error() {
            assert_eq!(
                tokenize_and_humanize_errors("<p>before { after</p>", &TokenizeOptions { tokenize_expansion_forms: true, ..Default::default() }),
                json!([
                    ["Unexpected character \"EOF\" (Do you have an unescaped \"{\" in your template? Use \"{{ '{' }}\") to escape it.)", "0:21"],
                ])
            );
        }

        /// `it('should report unescaped "{" as an error, even after a prematurely terminated interpolation')`
        #[test]
        fn should_report_unescaped_as_an_error_even_after_a_prematurely_terminated_interpolation() {
            assert_eq!(
                tokenize_and_humanize_errors("<code>{{b}<!---->}</code><pre>import {a} from 'a';</pre>", &TokenizeOptions { tokenize_expansion_forms: true, ..Default::default() }),
                json!([
                    ["Unexpected character \"EOF\" (Do you have an unescaped \"{\" in your template? Use \"{{ '{' }}\") to escape it.)", "0:56"],
                ])
            );
        }

        /// `it('should include 2 lines of context in message')`
        #[test]
        fn should_include_2_lines_of_context_in_message() {
            let src = "111\n222\n333\nE\n444\n555\n666\n";
            let file = ParseSourceFile::new(src, "file://");
            let location = ParseLocation::new(file, 12, 123, 456);
            let span = ParseSourceSpan::new(location.clone(), location);
            let error = ParseError::new(span, "**ERROR**");
            assert_eq!(
                error.to_string(),
                "**ERROR** (\"\n222\n333\n[ERROR ->]E\n444\n555\n\"): file://@123:456",
            );
        }
    }

    /// `describe('unicode characters')`
    mod unicode_characters {
        use super::*;

        /// `it('should support unicode characters')`
        #[test]
        fn should_support_unicode_characters() {
            assert_eq!(
                tokenize_and_humanize_source_spans("<p>İ</p>", &TokenizeOptions::default()),
                json!([
                    ["TAG_OPEN_START", "<p"],
                    ["TAG_OPEN_END", ">"],
                    ["TEXT", "İ"],
                    ["TAG_CLOSE", "</p>"],
                    ["EOF", ""],
                ])
            );
        }
    }

    /// `describe('(processing escaped strings)')`
    mod processing_escaped_strings {
        use super::*;

        /// `it('should unescape standard escape sequences')`
        #[test]
        fn should_unescape_standard_escape_sequences() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\' \\' \\'",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "' ' '"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\\" \\\" \\\"",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\" \" \""], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\` \\` \\`",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "` ` `"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\\\ \\\\ \\\\",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\\ \\ \\"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\n \\n \\n",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\n \n \n"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\r{{\\r}}\\r",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    // post processing converts `\r` to `\n`
                    ["TEXT", "\n"],
                    ["INTERPOLATION", "{{", "\n", "}}"],
                    ["TEXT", "\n"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\v \\v \\v",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\u{B} \u{B} \u{B}"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\t \\t \\t",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\t \t \t"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\b \\b \\b",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\u{8} \u{8} \u{8}"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\f \\f \\f",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\u{C} \u{C} \u{C}"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\' \\\" \\` \\\\ \\n \\r \\v \\t \\b \\f",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "' \" ` \\ \n \n \u{B} \t \u{8} \u{C}"], ["EOF"],])
            );
        }

        /// `it('should unescape null sequences')`
        #[test]
        fn should_unescape_null_sequences() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\0",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["EOF"],])
            );
            // \09 is not an octal number so the \0 is taken as EOF
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\09",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["EOF"],])
            );
        }

        /// `it('should unescape octal sequences')`
        #[test]
        fn should_unescape_octal_sequences() {
            // \19 is read as an octal `\1` followed by a normal char `9`
            // \1234 is read as an octal `\123` followed by a normal char `4`
            // \999 is not an octal number so its backslash just gets removed.
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\001 \\01 \\1 \\12 \\223 \\19 \\2234 \\999",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TEXT", "\u{1} \u{1} \u{1} \n \u{93} \u{1}9 \u{93}4 999"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should unescape hex sequences')`
        #[test]
        fn should_unescape_hex_sequences() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\x12 \\x4F \\xDC",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\u{12} O Ü"], ["EOF"],])
            );
        }

        /// `it('should report an error on an invalid hex sequence')`
        #[test]
        fn should_report_an_error_on_an_invalid_hex_sequence() {
            assert_eq!(
                tokenize_and_humanize_errors(
                    "\\xGG",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["Invalid hexadecimal escape sequence", "0:2"],])
            );
            assert_eq!(
                tokenize_and_humanize_errors(
                    "abc \\x xyz",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["Invalid hexadecimal escape sequence", "0:6"],])
            );
            assert_eq!(
                tokenize_and_humanize_errors(
                    "abc\\x",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["Unexpected character \"EOF\"", "0:5"],])
            );
        }

        /// `it('should unescape fixed length Unicode sequences')`
        #[test]
        fn should_unescape_fixed_length_unicode_sequences() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\u0123 \\uABCD",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "ģ ꯍ"], ["EOF"],])
            );
        }

        /// `it('should error on an invalid fixed length Unicode sequence')`
        #[test]
        fn should_error_on_an_invalid_fixed_length_unicode_sequence() {
            assert_eq!(
                tokenize_and_humanize_errors(
                    "\\uGGGG",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["Invalid hexadecimal escape sequence", "0:2"],])
            );
        }

        /// `it('should unescape variable length Unicode sequences')`
        #[test]
        fn should_unescape_variable_length_unicode_sequences() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\u{01} \\u{ABC} \\u{1234} \\u{123AB}",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "\u{1} ઼ ሴ 𒎫"], ["EOF"],])
            );
        }

        /// `it('should error on an invalid variable length Unicode sequence')`
        #[test]
        fn should_error_on_an_invalid_variable_length_unicode_sequence() {
            assert_eq!(
                tokenize_and_humanize_errors(
                    "\\u{GG}",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["Invalid hexadecimal escape sequence", "0:3"],])
            );
        }

        /// `it('should unescape line continuations')`
        #[test]
        fn should_unescape_line_continuations() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "abc\\\ndef",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "abcdef"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "\\\nx\\\ny\\\n",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "xy"], ["EOF"],])
            );
        }

        /// `it('should remove backslash from "non-escape" sequences')`
        #[test]
        fn should_remove_backslash_from_non_escape_sequences() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "a g ~",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "a g ~"], ["EOF"],])
            );
        }

        /// `it('should unescape sequences in plain text')`
        #[test]
        fn should_unescape_sequences_in_plain_text() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "abc\ndef\\nghi\\tjkl\\`\\'\\\"mno",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "abc\ndef\nghi\tjkl`'\"mno"], ["EOF"],])
            );
        }

        /// `it('should unescape sequences in raw text')`
        #[test]
        fn should_unescape_sequences_in_raw_text() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<script>abc\ndef\\nghi\\tjkl\\`\\'\\\"mno</script>",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "script"],
                    ["TAG_OPEN_END"],
                    ["RAW_TEXT", "abc\ndef\nghi\tjkl`'\"mno"],
                    ["TAG_CLOSE", "", "script"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should unescape sequences in escapable raw text')`
        #[test]
        fn should_unescape_sequences_in_escapable_raw_text() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<title>abc\ndef\\nghi\\tjkl\\`\\'\\\"mno</title>",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "title"],
                    ["TAG_OPEN_END"],
                    ["ESCAPABLE_RAW_TEXT", "abc\ndef\nghi\tjkl`'\"mno"],
                    ["TAG_CLOSE", "", "title"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse over escape sequences in tag definitions')`
        #[test]
        fn should_parse_over_escape_sequences_in_tag_definitions() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<t a=\\\"b\\\" \\n c=\\'d\\'>",
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "c"],
                    ["ATTR_QUOTE", "'"],
                    ["ATTR_VALUE_TEXT", "d"],
                    ["ATTR_QUOTE", "'"],
                    ["TAG_OPEN_END"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse over escaped new line in tag definitions')`
        #[test]
        fn should_parse_over_escaped_new_line_in_tag_definitions() {
            let text = "<t\\n></t>";
            assert_eq!(
                tokenize_and_humanize_parts(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["TAG_OPEN_END"],
                    ["TAG_CLOSE", "", "t"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse over escaped characters in tag definitions')`
        #[test]
        fn should_parse_over_escaped_characters_in_tag_definitions() {
            let text = "<t\u{13}></t>";
            assert_eq!(
                tokenize_and_humanize_parts(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["TAG_OPEN_END"],
                    ["TAG_CLOSE", "", "t"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should unescape characters in tag names')`
        #[test]
        fn should_unescape_characters_in_tag_names() {
            let text = "<t\\x64></t\\x64>";
            assert_eq!(
                tokenize_and_humanize_parts(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "td"],
                    ["TAG_OPEN_END"],
                    ["TAG_CLOSE", "", "td"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "<t\\x64"],
                    ["TAG_OPEN_END", ">"],
                    ["TAG_CLOSE", "</t\\x64>"],
                    ["EOF", ""],
                ])
            );
        }

        /// `it('should unescape characters in attributes')`
        #[test]
        fn should_unescape_characters_in_attributes() {
            let text = "<t \\x64=\"\\x65\"></t>";
            assert_eq!(
                tokenize_and_humanize_parts(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "d"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "e"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["TAG_CLOSE", "", "t"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse over escaped new line in attribute values')`
        #[test]
        fn should_parse_over_escaped_new_line_in_attribute_values() {
            let text = "<t a=b\\n></t>";
            assert_eq!(
                tokenize_and_humanize_parts(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_VALUE_TEXT", "b"],
                    ["TAG_OPEN_END"],
                    ["TAG_CLOSE", "", "t"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should tokenize the correct span when there are escape sequences')`
        #[test]
        fn should_tokenize_the_correct_span_when_there_are_escape_sequences() {
            let text = "selector: \"app-root\",\ntemplate: \"line 1\\n\\\"line 2\\\"\\nline 3\",\ninputs: []";
            let range = LexerRange {
                start_pos: 33,
                start_line: 1,
                start_col: 10,
                end_pos: 59,
            };
            assert_eq!(
                tokenize_and_humanize_parts(
                    text,
                    &TokenizeOptions {
                        range: Some(range),
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "line 1\n\"line 2\"\nline 3"], ["EOF"],])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    text,
                    &TokenizeOptions {
                        range: Some(range),
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([["TEXT", "line 1\\n\\\"line 2\\\"\\nline 3"], ["EOF", ""],])
            );
        }

        /// `it('should account for escape sequences when computing source spans ')`
        #[test]
        fn should_account_for_escape_sequences_when_computing_source_spans() {
            let text = "<t>line 1</t>\n<t>line 2</t>\\n<t>line 3\\\n</t>";
            assert_eq!(
                tokenize_and_humanize_parts(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "", "t"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "line 1"],
                    ["TAG_CLOSE", "", "t"],
                    ["TEXT", "\n"],
                    ["TAG_OPEN_START", "", "t"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "line 2"],
                    ["TAG_CLOSE", "", "t"],
                    ["TEXT", "\n"],
                    ["TAG_OPEN_START", "", "t"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "line 3"],
                    // <- line continuation does not appear in token
                    ["TAG_CLOSE", "", "t"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_line_column(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "0:0"],
                    ["TAG_OPEN_END", "0:2"],
                    ["TEXT", "0:3"],
                    ["TAG_CLOSE", "0:9"],
                    ["TEXT", "0:13"],
                    // <- real newline increments the row
                    ["TAG_OPEN_START", "1:0"],
                    ["TAG_OPEN_END", "1:2"],
                    ["TEXT", "1:3"],
                    ["TAG_CLOSE", "1:9"],
                    ["TEXT", "1:13"],
                    // <- escaped newline does not increment the row
                    ["TAG_OPEN_START", "1:15"],
                    ["TAG_OPEN_END", "1:17"],
                    ["TEXT", "1:18"],
                    // <- the line continuation increments the row
                    ["TAG_CLOSE", "2:0"],
                    ["EOF", "2:4"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_source_spans(
                    text,
                    &TokenizeOptions {
                        escaped_string: true,
                        ..Default::default()
                    }
                ),
                json!([
                    ["TAG_OPEN_START", "<t"],
                    ["TAG_OPEN_END", ">"],
                    ["TEXT", "line 1"],
                    ["TAG_CLOSE", "</t>"],
                    ["TEXT", "\n"],
                    ["TAG_OPEN_START", "<t"],
                    ["TAG_OPEN_END", ">"],
                    ["TEXT", "line 2"],
                    ["TAG_CLOSE", "</t>"],
                    ["TEXT", "\\n"],
                    ["TAG_OPEN_START", "<t"],
                    ["TAG_OPEN_END", ">"],
                    ["TEXT", "line 3\\\n"],
                    ["TAG_CLOSE", "</t>"],
                    ["EOF", ""],
                ])
            );
        }
    }

    /// `describe('blocks')`
    mod blocks {
        use super::*;

        /// `it('should parse a block without parameters')`
        #[test]
        fn should_parse_a_block_without_parameters() {
            let expected = json!([
                ["BLOCK_OPEN_START", "if"],
                ["BLOCK_OPEN_END"],
                ["TEXT", "hello"],
                ["BLOCK_CLOSE"],
                ["EOF"],
            ]);
            assert_eq!(
                tokenize_and_humanize_parts("@if {hello}", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@if () {hello}", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts("@if(){hello}", &TokenizeOptions::default()),
                expected
            );
        }

        /// `it('should parse @default never;')`
        #[test]
        fn should_parse_default_never() {
            assert_eq!(
                tokenize_and_humanize_parts("@default never;", &TokenizeOptions::default()),
                json!([
                    ["BLOCK_OPEN_START", "default never"],
                    ["BLOCK_OPEN_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@default                  never;",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "default never"],
                    ["BLOCK_OPEN_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @default never(expr);')`
        #[test]
        fn should_parse_default_never_expr() {
            assert_eq!(
                tokenize_and_humanize_parts("@default never(expr);", &TokenizeOptions::default()),
                json!([
                    ["BLOCK_OPEN_START", "default never"],
                    ["BLOCK_PARAMETER", "expr"],
                    ["BLOCK_OPEN_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @default never ;')`
        #[test]
        fn should_parse_default_never_2() {
            assert_eq!(
                tokenize_and_humanize_parts("@default never ;", &TokenizeOptions::default()),
                json!([
                    ["BLOCK_OPEN_START", "default never"],
                    ["BLOCK_OPEN_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block with parameters')`
        #[test]
        fn should_parse_a_block_with_parameters() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@for (item of items; track item.id) {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "for"],
                    ["BLOCK_PARAMETER", "item of items"],
                    ["BLOCK_PARAMETER", "track item.id"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block with a trailing semicolon after the parameters')`
        #[test]
        fn should_parse_a_block_with_a_trailing_semicolon_after_the_parameters() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@for (item of items;) {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "for"],
                    ["BLOCK_PARAMETER", "item of items"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block with a space in its name')`
        #[test]
        fn should_parse_a_block_with_a_space_in_its_name() {
            assert_eq!(
                tokenize_and_humanize_parts("@else if {hello}", &TokenizeOptions::default()),
                json!([
                    ["BLOCK_OPEN_START", "else if"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@else if (foo !== 2) {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "else if"],
                    ["BLOCK_PARAMETER", "foo !== 2"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should normalize @else if block name with spaces')`
        #[test]
        fn should_normalize_else_if_block_name_with_spaces() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@else            if {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "else if"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block with an arbitrary amount of spaces around the parentheses')`
        #[test]
        fn should_parse_a_block_with_an_arbitrary_amount_of_spaces_around_the_parentheses() {
            let expected = json!([
                ["BLOCK_OPEN_START", "for"],
                ["BLOCK_PARAMETER", "a"],
                ["BLOCK_PARAMETER", "b"],
                ["BLOCK_PARAMETER", "c"],
                ["BLOCK_OPEN_END"],
                ["TEXT", "hello"],
                ["BLOCK_CLOSE"],
                ["EOF"],
            ]);
            assert_eq!(
                tokenize_and_humanize_parts("@for(a; b; c){hello}", &TokenizeOptions::default()),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@for      (a; b; c)      {hello}",
                    &TokenizeOptions::default()
                ),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@for(a; b; c)      {hello}",
                    &TokenizeOptions::default()
                ),
                expected
            );
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@for      (a; b; c){hello}",
                    &TokenizeOptions::default()
                ),
                expected
            );
        }

        /// `it('should parse a block with multiple trailing semicolons')`
        #[test]
        fn should_parse_a_block_with_multiple_trailing_semicolons() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@for (item of items;;;;;) {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "for"],
                    ["BLOCK_PARAMETER", "item of items"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block with trailing whitespace')`
        #[test]
        fn should_parse_a_block_with_trailing_whitespace() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@defer                        {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "defer"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block with no trailing semicolon')`
        #[test]
        fn should_parse_a_block_with_no_trailing_semicolon() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@for (item of items){hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "for"],
                    ["BLOCK_PARAMETER", "item of items"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should handle semicolons, braces and parentheses used in a block parameter')`
        #[test]
        fn should_handle_semicolons_braces_and_parentheses_used_in_a_block_parameter() {
            let input =
                "@for (a === \";\"; b === ')'; c === \"(\"; d === '}'; e === \"{\") {hello}";
            assert_eq!(
                tokenize_and_humanize_parts(input, &TokenizeOptions::default()),
                json!([
                    ["BLOCK_OPEN_START", "for"],
                    ["BLOCK_PARAMETER", "a === \";\""],
                    ["BLOCK_PARAMETER", "b === ')'"],
                    ["BLOCK_PARAMETER", "c === \"(\""],
                    ["BLOCK_PARAMETER", "d === '}'"],
                    ["BLOCK_PARAMETER", "e === \"{\""],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should handle object literals and function calls in block parameters')`
        #[test]
        fn should_handle_object_literals_and_function_calls_in_block_parameters() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@defer (on a({a: 1, b: 2}, false, {c: 3}); when b({d: 4})) {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "defer"],
                    ["BLOCK_PARAMETER", "on a({a: 1, b: 2}, false, {c: 3})"],
                    ["BLOCK_PARAMETER", "when b({d: 4})"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse block with unclosed parameters')`
        #[test]
        fn should_parse_block_with_unclosed_parameters() {
            assert_eq!(
                tokenize_and_humanize_parts("@if (a === b {hello}", &TokenizeOptions::default()),
                json!([
                    ["INCOMPLETE_BLOCK_OPEN", "if"],
                    ["BLOCK_PARAMETER", "a === b {hello}"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse block with stray parentheses in the parameter position')`
        #[test]
        fn should_parse_block_with_stray_parentheses_in_the_parameter_position() {
            assert_eq!(
                tokenize_and_humanize_parts("@if a === b) {hello}", &TokenizeOptions::default()),
                json!([
                    ["INCOMPLETE_BLOCK_OPEN", "if a"],
                    ["TEXT", "=== b) {hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should report invalid quotes in a parameter')`
        #[test]
        fn should_report_invalid_quotes_in_a_parameter() {
            assert_eq!(
                tokenize_and_humanize_errors("@if (a === \") {hello}", &TokenizeOptions::default()),
                json!([["Unexpected character \"EOF\"", "0:21"],])
            );
            assert_eq!(
                tokenize_and_humanize_errors(
                    "@if (a === \"hi') {hello}",
                    &TokenizeOptions::default()
                ),
                json!([["Unexpected character \"EOF\"", "0:24"],])
            );
        }

        /// `it('should report unclosed object literal inside a parameter')`
        #[test]
        fn should_report_unclosed_object_literal_inside_a_parameter() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@if ({invalid: true) hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["INCOMPLETE_BLOCK_OPEN", "if"],
                    ["BLOCK_PARAMETER", "{invalid: true"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should handle a semicolon used in a nested string inside a block parameter')`
        #[test]
        fn should_handle_a_semicolon_used_in_a_nested_string_inside_a_block_parameter() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@if (condition === \"';'\") {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_PARAMETER", "condition === \"';'\""],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should handle a semicolon next to an escaped quote used in a block parameter')`
        #[test]
        fn should_handle_a_semicolon_next_to_an_escaped_quote_used_in_a_block_parameter() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@if (condition === \"\\\";\") {hello}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_PARAMETER", "condition === \"\\\";\""],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse mixed text and html content in a block')`
        #[test]
        fn should_parse_mixed_text_and_html_content_in_a_block() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@if (a === 1) {foo <b>bar</b> baz}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_PARAMETER", "a === 1"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "foo "],
                    ["TAG_OPEN_START", "", "b"],
                    ["TAG_OPEN_END"],
                    ["TEXT", "bar"],
                    ["TAG_CLOSE", "", "b"],
                    ["TEXT", " baz"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse HTML tags with attributes containing curly braces inside blocks')`
        #[test]
        fn should_parse_html_tags_with_attributes_containing_curly_braces_inside_blocks() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@if (a === 1) {<div a=\"}\" b=\"{\"></div>}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_PARAMETER", "a === 1"],
                    ["BLOCK_OPEN_END"],
                    ["TAG_OPEN_START", "", "div"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "}"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_NAME", "", "b"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "{"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["TAG_CLOSE", "", "div"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse HTML tags with attribute containing block syntax')`
        #[test]
        fn should_parse_html_tags_with_attribute_containing_block_syntax() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "<div a=\"@if (foo) {}\"></div>",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TAG_OPEN_START", "", "div"],
                    ["ATTR_NAME", "", "a"],
                    ["ATTR_QUOTE", "\""],
                    ["ATTR_VALUE_TEXT", "@if (foo) {}"],
                    ["ATTR_QUOTE", "\""],
                    ["TAG_OPEN_END"],
                    ["TAG_CLOSE", "", "div"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse nested blocks')`
        #[test]
        fn should_parse_nested_blocks() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "@if (a) {hello a@if {hello unnamed@if (b) {hello b@if (c) {hello c}}}}",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_PARAMETER", "a"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello a"],
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello unnamed"],
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_PARAMETER", "b"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello b"],
                    ["BLOCK_OPEN_START", "if"],
                    ["BLOCK_PARAMETER", "c"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", "hello c"],
                    ["BLOCK_CLOSE"],
                    ["BLOCK_CLOSE"],
                    ["BLOCK_CLOSE"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block containing an expansion')`
        #[test]
        fn should_parse_a_block_containing_an_expansion() {
            let result = tokenize_and_humanize_parts(
                "@defer {{one.two, three, =4 {four} =5 {five} foo {bar} }}",
                &TokenizeOptions {
                    tokenize_expansion_forms: true,
                    ..Default::default()
                },
            );
            assert_eq!(
                result,
                json!([
                    ["BLOCK_OPEN_START", "defer"],
                    ["BLOCK_OPEN_END"],
                    ["EXPANSION_FORM_START"],
                    ["RAW_TEXT", "one.two"],
                    ["RAW_TEXT", "three"],
                    ["EXPANSION_CASE_VALUE", "=4"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "four"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_CASE_VALUE", "=5"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "five"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_CASE_VALUE", "foo"],
                    ["EXPANSION_CASE_EXP_START"],
                    ["TEXT", "bar"],
                    ["EXPANSION_CASE_EXP_END"],
                    ["EXPANSION_FORM_END"],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse a block containing an interpolation')`
        #[test]
        fn should_parse_a_block_containing_an_interpolation() {
            assert_eq!(
                tokenize_and_humanize_parts("@defer {{{message}}}", &TokenizeOptions::default()),
                json!([
                    ["BLOCK_OPEN_START", "defer"],
                    ["BLOCK_OPEN_END"],
                    ["TEXT", ""],
                    ["INTERPOLATION", "{{", "message", "}}"],
                    ["TEXT", ""],
                    ["BLOCK_CLOSE"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an incomplete block start without parameters with surrounding text')`
        #[test]
        fn should_parse_an_incomplete_block_start_without_parameters_with_surrounding_text() {
            assert_eq!(
                tokenize_and_humanize_parts("My email frodo@for.com", &TokenizeOptions::default()),
                json!([
                    ["TEXT", "My email frodo"],
                    ["INCOMPLETE_BLOCK_OPEN", "for"],
                    ["TEXT", ".com"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an incomplete block start at the end of the input')`
        #[test]
        fn should_parse_an_incomplete_block_start_at_the_end_of_the_input() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "My favorite console is @switch",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TEXT", "My favorite console is "],
                    ["INCOMPLETE_BLOCK_OPEN", "switch"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an incomplete block start with parentheses but without params')`
        #[test]
        fn should_parse_an_incomplete_block_start_with_parentheses_but_without_params() {
            assert_eq!(
                tokenize_and_humanize_parts("Use the @for() block", &TokenizeOptions::default()),
                json!([
                    ["TEXT", "Use the "],
                    ["INCOMPLETE_BLOCK_OPEN", "for"],
                    ["TEXT", "block"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse an incomplete block start with parentheses and params')`
        #[test]
        fn should_parse_an_incomplete_block_start_with_parentheses_and_params() {
            assert_eq!(
                tokenize_and_humanize_parts(
                    "This is the @if({alias: \"foo\"}) expression",
                    &TokenizeOptions::default()
                ),
                json!([
                    ["TEXT", "This is the "],
                    ["INCOMPLETE_BLOCK_OPEN", "if"],
                    ["BLOCK_PARAMETER", "{alias: \"foo\"}"],
                    ["TEXT", "expression"],
                    ["EOF"],
                ])
            );
        }

        /// `it('should parse @ as text')`
        #[test]
        fn should_parse_as_text() {
            assert_eq!(
                tokenize_and_humanize_parts("@", &TokenizeOptions::default()),
                json!([["TEXT", "@"], ["EOF"],])
            );
        }

        /// `it('should parse space followed by @ as text')`
        #[test]
        fn should_parse_space_followed_by_as_text() {
            assert_eq!(
                tokenize_and_humanize_parts(" @", &TokenizeOptions::default()),
                json!([["TEXT", " @"], ["EOF"],])
            );
        }

        /// `it('should parse @ followed by space as text')`
        #[test]
        fn should_parse_followed_by_space_as_text() {
            assert_eq!(
                tokenize_and_humanize_parts("@ ", &TokenizeOptions::default()),
                json!([["TEXT", "@ "], ["EOF"],])
            );
        }

        /// `it('should parse @ followed by newline and text as text')`
        #[test]
        fn should_parse_followed_by_newline_and_text_as_text() {
            assert_eq!(
                tokenize_and_humanize_parts("@\nfoo", &TokenizeOptions::default()),
                json!([["TEXT", "@\nfoo"], ["EOF"],])
            );
        }

        /// `it('should parse @ in the middle of text as text')`
        #[test]
        fn should_parse_in_the_middle_of_text_as_text() {
            assert_eq!(
                tokenize_and_humanize_parts("foo bar @ baz clink", &TokenizeOptions::default()),
                json!([["TEXT", "foo bar @ baz clink"], ["EOF"],])
            );
        }

        /// `it('should parse incomplete block with space, then name as text')`
        #[test]
        fn should_parse_incomplete_block_with_space_then_name_as_text() {
            assert_eq!(
                tokenize_and_humanize_parts("@ if", &TokenizeOptions::default()),
                json!([["TEXT", "@ if"], ["EOF"],])
            );
        }
    }
}

fn tokenize_without_errors(input: &str, options: &TokenizeOptions) -> TokenizeResult {
    let tokenize_result = tokenize(input, "someUrl", get_html_tag_definition_dyn, options);

    if !tokenize_result.errors.is_empty() {
        let error_string = tokenize_result
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        panic!("Unexpected parse errors:\n{error_string}");
    }

    tokenize_result
}

/// The upstream name of a `TokenType` enum member, which is what upstream's humanized output
/// shows (`TokenType` is a numeric enum there; the spec compares against the enum members).
fn token_type_name(type_: TokenType) -> &'static str {
    match type_ {
        TokenType::TagOpenStart => "TAG_OPEN_START",
        TokenType::TagOpenEnd => "TAG_OPEN_END",
        TokenType::TagOpenEndVoid => "TAG_OPEN_END_VOID",
        TokenType::TagClose => "TAG_CLOSE",
        TokenType::IncompleteTagOpen => "INCOMPLETE_TAG_OPEN",
        TokenType::Text => "TEXT",
        TokenType::EscapableRawText => "ESCAPABLE_RAW_TEXT",
        TokenType::RawText => "RAW_TEXT",
        TokenType::Interpolation => "INTERPOLATION",
        TokenType::EncodedEntity => "ENCODED_ENTITY",
        TokenType::CommentStart => "COMMENT_START",
        TokenType::CommentEnd => "COMMENT_END",
        TokenType::InElementComment => "IN_ELEMENT_COMMENT",
        TokenType::CdataStart => "CDATA_START",
        TokenType::CdataEnd => "CDATA_END",
        TokenType::AttrName => "ATTR_NAME",
        TokenType::AttrQuote => "ATTR_QUOTE",
        TokenType::AttrValueText => "ATTR_VALUE_TEXT",
        TokenType::AttrValueInterpolation => "ATTR_VALUE_INTERPOLATION",
        TokenType::DocType => "DOC_TYPE",
        TokenType::ExpansionFormStart => "EXPANSION_FORM_START",
        TokenType::ExpansionCaseValue => "EXPANSION_CASE_VALUE",
        TokenType::ExpansionCaseExpStart => "EXPANSION_CASE_EXP_START",
        TokenType::ExpansionCaseExpEnd => "EXPANSION_CASE_EXP_END",
        TokenType::ExpansionFormEnd => "EXPANSION_FORM_END",
        TokenType::BlockOpenStart => "BLOCK_OPEN_START",
        TokenType::BlockOpenEnd => "BLOCK_OPEN_END",
        TokenType::BlockClose => "BLOCK_CLOSE",
        TokenType::BlockParameter => "BLOCK_PARAMETER",
        TokenType::IncompleteBlockOpen => "INCOMPLETE_BLOCK_OPEN",
        TokenType::LetStart => "LET_START",
        TokenType::LetValue => "LET_VALUE",
        TokenType::LetEnd => "LET_END",
        TokenType::IncompleteLet => "INCOMPLETE_LET",
        TokenType::ComponentOpenStart => "COMPONENT_OPEN_START",
        TokenType::ComponentOpenEnd => "COMPONENT_OPEN_END",
        TokenType::ComponentOpenEndVoid => "COMPONENT_OPEN_END_VOID",
        TokenType::ComponentClose => "COMPONENT_CLOSE",
        TokenType::IncompleteComponentOpen => "INCOMPLETE_COMPONENT_OPEN",
        TokenType::DirectiveName => "DIRECTIVE_NAME",
        TokenType::DirectiveOpen => "DIRECTIVE_OPEN",
        TokenType::DirectiveClose => "DIRECTIVE_CLOSE",
        TokenType::ProcessingInstruction => "PROCESSING_INSTRUCTION",
        TokenType::Eof => "EOF",
    }
}

fn humanize_parts(tokens: &[Token]) -> Value {
    tokens
        .iter()
        .map(|token| {
            let mut parts = vec![Value::from(token_type_name(token.type_))];
            parts.extend(token.parts.iter().map(|part| Value::from(part.as_str())));
            Value::Array(parts)
        })
        .collect()
}

fn tokenize_and_humanize_parts(input: &str, options: &TokenizeOptions) -> Value {
    humanize_parts(&tokenize_without_errors(input, options).tokens)
}

fn tokenize_and_humanize_source_spans(input: &str, options: &TokenizeOptions) -> Value {
    tokenize_without_errors(input, options)
        .tokens
        .iter()
        .map(|token| json!([token_type_name(token.type_), token.source_span.to_string()]))
        .collect()
}

fn humanize_line_column(location: &ParseLocation) -> String {
    format!("{}:{}", location.line, location.col)
}

fn tokenize_and_humanize_line_column(input: &str, options: &TokenizeOptions) -> Value {
    tokenize_without_errors(input, options)
        .tokens
        .iter()
        .map(|token| {
            json!([
                token_type_name(token.type_),
                humanize_line_column(&token.source_span.start),
            ])
        })
        .collect()
}

fn tokenize_and_humanize_full_start(input: &str, options: &TokenizeOptions) -> Value {
    tokenize_without_errors(input, options)
        .tokens
        .iter()
        .map(|token| {
            json!([
                token_type_name(token.type_),
                humanize_line_column(&token.source_span.start),
                humanize_line_column(&token.source_span.full_start),
            ])
        })
        .collect()
}

fn tokenize_and_humanize_errors(input: &str, options: &TokenizeOptions) -> Value {
    tokenize(input, "someUrl", get_html_tag_definition_dyn, options)
        .errors
        .iter()
        .map(|e| json!([e.msg, humanize_line_column(&e.span.start)]))
        .collect()
}
