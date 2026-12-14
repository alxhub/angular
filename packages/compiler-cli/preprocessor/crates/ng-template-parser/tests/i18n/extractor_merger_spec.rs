//! Port of upstream `packages/compiler/test/i18n/extractor_merger_spec.ts`.
//!
//! Only the `Extractor` suite (and the extraction-only `should console.warn if we use i18n
//! comments` case of the `Merger` suite) is ported: the merge mode of `extractor_merger.ts`
//! (`mergeTranslations`, `TranslationBundle`) is not ported.
//! TODO(parity): port the 14 remaining `Merger` cases with the merge mode.

use ng_template_parser::i18n::digest::serialize_nodes;
use ng_template_parser::i18n::extractor_merger::{extract_messages, ExtractionResult};
use ng_template_parser::ml_parser::{HtmlParser, TokenizeOptions};

use crate::i18n_parser_spec::{h, Humanized};

/// `parseHtml` + `extractMessages(…, preserveSignificantWhitespace = true)`.
fn extract_result(
    html: &str,
    implicit_tags: &[&str],
    implicit_attrs: &[(&str, &[&str])],
) -> ExtractionResult {
    let options = TokenizeOptions {
        tokenize_expansion_forms: true,
        ..TokenizeOptions::default()
    };
    let parse_result = HtmlParser::new().parse(html, "extractor spec", Some(&options));
    assert!(
        parse_result.errors.len() <= 1,
        "unexpected parse errors: {:?}",
        parse_result.errors
    );
    let implicit_tags: Vec<String> = implicit_tags.iter().map(|t| t.to_string()).collect();
    let implicit_attrs: Vec<(String, Vec<String>)> = implicit_attrs
        .iter()
        .map(|(tag, names)| {
            (
                tag.to_string(),
                names.iter().map(|n| n.to_string()).collect(),
            )
        })
        .collect();
    extract_messages(
        &parse_result.root_nodes,
        &implicit_tags,
        &implicit_attrs,
        /* preserve_significant_whitespace */ true,
        html,
        "extractor spec",
    )
}

/// `extract`.
fn extract_with(
    html: &str,
    implicit_tags: &[&str],
    implicit_attrs: &[(&str, &[&str])],
) -> Vec<Humanized> {
    let result = extract_result(html, implicit_tags, implicit_attrs);
    assert!(
        result.errors.is_empty(),
        "unexpected errors: {:?}",
        result.errors
    );
    result
        .messages
        .iter()
        .map(|message| {
            (
                serialize_nodes(&message.nodes),
                message.meaning.clone(),
                message.description.clone(),
                message.id.clone(),
            )
        })
        .collect()
}

fn extract(html: &str) -> Vec<Humanized> {
    extract_with(html, &[], &[])
}

/// `extractErrors`: `[msg, span.toString()]`.
fn extract_errors_with(html: &str, implicit_tags: &[&str]) -> Vec<(String, String)> {
    extract_result(html, implicit_tags, &[])
        .errors
        .iter()
        .map(|e| (e.msg.clone(), e.span.to_string()))
        .collect()
}

fn extract_errors(html: &str) -> Vec<(String, String)> {
    extract_errors_with(html, &[])
}

fn e(msg: &str, span: &str) -> (String, String) {
    (msg.to_string(), span.to_string())
}

mod extractor {
    use super::*;

    mod elements {
        use super::*;

        #[test]
        fn should_extract_from_elements() {
            assert_eq!(
                extract(r#"<div i18n="m|d|e">text<span>nested</span></div>"#),
                vec![h(
                    &[
                        "text",
                        r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#
                    ],
                    "m",
                    "d|e",
                    "",
                )]
            );
        }

        #[test]
        fn should_extract_from_attributes() {
            assert_eq!(
                extract(
                    r#"<div i18n="m1|d1"><span i18n-title="m2|d2" title="single child">nested</span></div>"#
                ),
                vec![
                    h(
                        &[r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#],
                        "m1",
                        "d1",
                        ""
                    ),
                    h(&["single child"], "m2", "d2", ""),
                ]
            );
        }

        #[test]
        fn should_extract_from_attributes_with_id() {
            assert_eq!(
                extract(
                    r#"<div i18n="m1|d1@@i1"><span i18n-title="m2|d2@@i2" title="single child">nested</span></div>"#
                ),
                vec![
                    h(
                        &[r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#],
                        "m1",
                        "d1",
                        "i1"
                    ),
                    h(&["single child"], "m2", "d2", "i2"),
                ]
            );
        }

        #[test]
        fn should_trim_whitespace_from_custom_ids_but_not_meanings() {
            assert_eq!(
                extract("<div i18n=\"\n   m1|d1@@i1\n   \">test</div>"),
                vec![h(&["test"], "\n   m1", "d1", "i1")]
            );
        }

        #[test]
        fn should_extract_from_attributes_without_meaning_and_with_id() {
            assert_eq!(
                extract(
                    r#"<div i18n="d1@@i1"><span i18n-title="d2@@i2" title="single child">nested</span></div>"#
                ),
                vec![
                    h(
                        &[r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#],
                        "",
                        "d1",
                        "i1"
                    ),
                    h(&["single child"], "", "d2", "i2"),
                ]
            );
        }

        #[test]
        fn should_extract_from_attributes_with_id_only() {
            assert_eq!(
                extract(
                    r#"<div i18n="@@i1"><span i18n-title="@@i2" title="single child">nested</span></div>"#
                ),
                vec![
                    h(
                        &[r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#],
                        "",
                        "",
                        "i1"
                    ),
                    h(&["single child"], "", "", "i2"),
                ]
            );
        }

        #[test]
        fn should_extract_from_icu_messages() {
            assert_eq!(
                extract(
                    r#"<div i18n="m|d">{count, plural, =0 { <p i18n-title i18n-desc title="title" desc="desc"></p>}}</div>"#
                ),
                vec![
                    h(
                        &[
                            r#"{count, plural, =0 {[<ph tag name="START_PARAGRAPH"></ph name="CLOSE_PARAGRAPH">]}}"#
                        ],
                        "m",
                        "d",
                        "",
                    ),
                    h(&["title"], "", "", ""),
                    h(&["desc"], "", "", ""),
                ]
            );
        }

        #[test]
        fn should_not_create_a_message_for_empty_elements() {
            assert_eq!(extract(r#"<div i18n="m|d"></div>"#), vec![]);
        }

        #[test]
        fn should_not_create_a_message_for_placeholder_only_elements() {
            assert_eq!(extract(r#"<div i18n="m|d">{{ foo }}</div>"#), vec![]);
        }

        #[test]
        fn should_ignore_implicit_elements_in_translatable_elements() {
            assert_eq!(
                extract_with(r#"<div i18n="m|d"><p></p></div>"#, &["p"], &[]),
                vec![h(
                    &[r#"<ph tag name="START_PARAGRAPH"></ph name="CLOSE_PARAGRAPH">"#],
                    "m",
                    "d",
                    ""
                )]
            );
        }
    }

    mod blocks {
        use super::*;

        #[test]
        fn should_extract_from_elements_inside_blocks() {
            assert_eq!(
                extract(concat!(
                    "@switch (value) {",
                    r#"@case (1) {<div i18n="a|b|c">one <span>nested</span></div>}"#,
                    r#"@case (2) {<strong i18n="d|e|f">two <span>nested</span></strong>}"#,
                    r#"@default {<strong i18n="g|h|i">default <span>nested</span></strong>}"#,
                    "}",
                )),
                vec![
                    h(
                        &[
                            "one ",
                            r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#
                        ],
                        "a",
                        "b|c",
                        "",
                    ),
                    h(
                        &[
                            "two ",
                            r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#
                        ],
                        "d",
                        "e|f",
                        "",
                    ),
                    h(
                        &[
                            "default ",
                            r#"<ph tag name="START_TAG_SPAN">nested</ph name="CLOSE_TAG_SPAN">"#
                        ],
                        "g",
                        "h|i",
                        "",
                    ),
                ]
            );
        }

        #[test]
        fn should_extract_from_i18n_comment_blocks_inside_blocks() {
            assert_eq!(
                extract(concat!(
                    "@switch (value) {",
                    "@case (1) {<!-- i18n: oneMeaning|oneDesc -->one message<!-- /i18n -->}",
                    "@case (2) {<!-- i18n: twoMeaning|twoDesc -->two message<!-- /i18n -->}",
                    "@default {<!-- i18n: defaultMeaning|defaultDesc -->default message<!-- /i18n -->}",
                    "}",
                )),
                vec![
                    h(&["one message"], "oneMeaning", "oneDesc", ""),
                    h(&["two message"], "twoMeaning", "twoDesc", ""),
                    h(&["default message"], "defaultMeaning", "defaultDesc", ""),
                ]
            );
        }

        #[test]
        fn should_extract_icus_from_elements_inside_blocks() {
            assert_eq!(
                extract(concat!(
                    "@switch (value) {",
                    r#"@case (1) {<div i18n="a|b">{count, plural, =0 {oneText}}</div>}"#,
                    r#"@case (2) {<div i18n="c|d">{count, plural, =0 {twoText}}</div>}"#,
                    r#"@default {<div i18n="e|f">{count, plural, =0 {defaultText}}</div>}"#,
                    "}",
                )),
                vec![
                    h(&["{count, plural, =0 {[oneText]}}"], "a", "b", ""),
                    h(&["{count, plural, =0 {[twoText]}}"], "c", "d", ""),
                    h(&["{count, plural, =0 {[defaultText]}}"], "e", "f", ""),
                ]
            );
        }

        #[test]
        fn should_not_extract_messages_from_icus_directly_inside_blocks() {
            let expression = "{count, plural, =0 {text}}";

            assert_eq!(
                extract(&format!(
                    "@switch (value) {{@case (1) {{{expression}}}@case (2) {{{expression}}}@default {{{expression}}}}}"
                )),
                vec![]
            );
        }

        #[test]
        fn should_handle_blocks_inside_of_translated_elements() {
            assert_eq!(
                extract(
                    r#"<span i18n="a|b|c">@if (cond) {main content} @else {else content}</span>`"#
                ),
                vec![h(
                    &[
                        r#"<ph block name="START_BLOCK_IF">main content</ph name="CLOSE_BLOCK_IF">"#,
                        " ",
                        r#"<ph block name="START_BLOCK_ELSE">else content</ph name="CLOSE_BLOCK_ELSE">"#,
                    ],
                    "a",
                    "b|c",
                    "",
                )]
            );
        }
    }

    mod i18n_comment_blocks {
        use super::*;

        #[test]
        fn should_extract_from_blocks() {
            assert_eq!(
                extract(
                    "<!-- i18n: meaning1|desc1 -->message1<!-- /i18n -->
         <!-- i18n: desc2 -->message2<!-- /i18n -->
         <!-- i18n -->message3<!-- /i18n -->
         <!-- i18n: meaning4|desc4@@id4 -->message4<!-- /i18n -->
         <!-- i18n: @@id5 -->message5<!-- /i18n -->"
                ),
                vec![
                    h(&["message1"], "meaning1", "desc1", ""),
                    h(&["message2"], "", "desc2", ""),
                    h(&["message3"], "", "", ""),
                    h(&["message4"], "meaning4", "desc4", "id4"),
                    h(&["message5"], "", "", "id5"),
                ]
            );
        }

        #[test]
        fn should_ignore_implicit_elements_in_blocks() {
            assert_eq!(
                extract_with("<!-- i18n:m|d --><p></p><!-- /i18n -->", &["p"], &[]),
                vec![h(
                    &[r#"<ph tag name="START_PARAGRAPH"></ph name="CLOSE_PARAGRAPH">"#],
                    "m",
                    "d",
                    ""
                )]
            );
        }

        #[test]
        fn should_extract_siblings() {
            assert_eq!(
                extract(
                    "<!-- i18n -->text<p>html<b>nested</b></p>{count, plural, =0 {<span>html</span>}}{{interp}}<!-- /i18n -->"
                ),
                vec![
                    h(
                        &[
                            r#"{count, plural, =0 {[<ph tag name="START_TAG_SPAN">html</ph name="CLOSE_TAG_SPAN">]}}"#
                        ],
                        "",
                        "",
                        "",
                    ),
                    h(
                        &[
                            "text",
                            concat!(
                                r#"<ph tag name="START_PARAGRAPH">html, <ph tag"#,
                                r#" name="START_BOLD_TEXT">nested</ph name="CLOSE_BOLD_TEXT"></ph name="CLOSE_PARAGRAPH">"#
                            ),
                            concat!(
                                r#"<ph icu name="ICU">{count, plural, =0 {[<ph tag"#,
                                r#" name="START_TAG_SPAN">html</ph name="CLOSE_TAG_SPAN">]}}</ph>"#
                            ),
                            r#"[<ph name="INTERPOLATION">interp</ph>]"#,
                        ],
                        "",
                        "",
                        "",
                    ),
                ]
            );
        }

        #[test]
        fn should_ignore_other_comments() {
            assert_eq!(
                extract("<!-- i18n: meaning1|desc1@@id1 --><!-- other -->message1<!-- /i18n -->"),
                vec![h(&["message1"], "meaning1", "desc1", "id1")]
            );
        }

        #[test]
        fn should_not_create_a_message_for_empty_blocks() {
            assert_eq!(
                extract("<!-- i18n: meaning1|desc1 --><!-- /i18n -->"),
                vec![]
            );
        }
    }

    mod icu_messages {
        use super::*;

        #[test]
        fn should_extract_icu_messages_from_translatable_elements() {
            // single message when ICU is the only children
            assert_eq!(
                extract(r#"<div i18n="m|d">{count, plural, =0 {text}}</div>"#),
                vec![h(&["{count, plural, =0 {[text]}}"], "m", "d", "")]
            );

            // single message when ICU is the only (implicit) children
            assert_eq!(
                extract_with("<div>{count, plural, =0 {text}}</div>", &["div"], &[]),
                vec![h(&["{count, plural, =0 {[text]}}"], "", "", "")]
            );

            // one message for the element content and one message for the ICU
            assert_eq!(
                extract(r#"<div i18n="m|d@@i">before{count, plural, =0 {text}}after</div>"#),
                vec![
                    h(
                        &[
                            "before",
                            r#"<ph icu name="ICU">{count, plural, =0 {[text]}}</ph>"#,
                            "after"
                        ],
                        "m",
                        "d",
                        "i",
                    ),
                    h(&["{count, plural, =0 {[text]}}"], "", "", ""),
                ]
            );
        }

        #[test]
        fn should_extract_icu_messages_from_translatable_block() {
            // single message when ICU is the only children
            assert_eq!(
                extract("<!-- i18n:m|d -->{count, plural, =0 {text}}<!-- /i18n -->"),
                vec![h(&["{count, plural, =0 {[text]}}"], "m", "d", "")]
            );

            // one message for the block content and one message for the ICU
            assert_eq!(
                extract("<!-- i18n:m|d -->before{count, plural, =0 {text}}after<!-- /i18n -->"),
                vec![
                    h(&["{count, plural, =0 {[text]}}"], "", "", ""),
                    h(
                        &[
                            "before",
                            r#"<ph icu name="ICU">{count, plural, =0 {[text]}}</ph>"#,
                            "after"
                        ],
                        "m",
                        "d",
                        ""
                    ),
                ]
            );
        }

        #[test]
        fn should_not_extract_icu_messages_outside_of_i18n_sections() {
            assert_eq!(extract("{count, plural, =0 {text}}"), vec![]);
        }

        #[test]
        fn should_ignore_nested_icu_messages() {
            assert_eq!(
                extract(r#"<div i18n="m|d">{count, plural, =0 { {sex, select, male {m}} }}</div>"#),
                vec![h(
                    &["{count, plural, =0 {[{sex, select, male {[m]}},  ]}}"],
                    "m",
                    "d",
                    ""
                )]
            );
        }

        #[test]
        fn should_ignore_implicit_elements_in_non_translatable_icu_messages() {
            assert_eq!(
                extract_with(
                    concat!(
                        r#"<div i18n="m|d@@i">{count, plural, =0 { {sex, select, male {<p>ignore</p>}}"#,
                        " }}</div>"
                    ),
                    &["p"],
                    &[],
                ),
                vec![h(
                    &[
                        r#"{count, plural, =0 {[{sex, select, male {[<ph tag name="START_PARAGRAPH">ignore</ph name="CLOSE_PARAGRAPH">]}},  ]}}"#
                    ],
                    "m",
                    "d",
                    "i",
                )]
            );
        }

        #[test]
        fn should_ignore_implicit_elements_in_non_translatable_icu_messages_2() {
            assert_eq!(
                extract_with(
                    "{count, plural, =0 { {sex, select, male {<p>ignore</p>}} }}",
                    &["p"],
                    &[]
                ),
                vec![]
            );
        }
    }

    mod attributes {
        use super::*;

        #[test]
        fn should_extract_from_attributes_outside_of_translatable_sections() {
            assert_eq!(
                extract(r#"<div i18n-title="m|d@@i" title="msg"></div>"#),
                vec![h(&["msg"], "m", "d", "i")]
            );
        }

        #[test]
        fn should_extract_from_attributes_in_translatable_elements() {
            assert_eq!(
                extract(r#"<div i18n><p><b i18n-title="m|d@@i" title="msg"></b></p></div>"#),
                vec![
                    h(
                        &[concat!(
                            r#"<ph tag name="START_PARAGRAPH"><ph tag name="START_BOLD_TEXT"></ph"#,
                            r#" name="CLOSE_BOLD_TEXT"></ph name="CLOSE_PARAGRAPH">"#
                        )],
                        "",
                        "",
                        "",
                    ),
                    h(&["msg"], "m", "d", "i"),
                ]
            );
        }

        #[test]
        fn should_extract_from_attributes_in_translatable_blocks() {
            assert_eq!(
                extract(
                    r#"<!-- i18n --><p><b i18n-title="m|d" title="msg"></b></p><!-- /i18n -->"#
                ),
                vec![
                    h(&["msg"], "m", "d", ""),
                    h(
                        &[concat!(
                            r#"<ph tag name="START_PARAGRAPH"><ph tag name="START_BOLD_TEXT"></ph"#,
                            r#" name="CLOSE_BOLD_TEXT"></ph name="CLOSE_PARAGRAPH">"#
                        )],
                        "",
                        "",
                        "",
                    ),
                ]
            );
        }

        #[test]
        fn should_extract_from_attributes_in_translatable_icus() {
            assert_eq!(
                extract(
                    r#"<!-- i18n -->{count, plural, =0 {<p><b i18n-title="m|d@@i"
                 title="msg"></b></p>}}<!-- /i18n -->"#
                ),
                vec![
                    h(&["msg"], "m", "d", "i"),
                    h(
                        &[concat!(
                            r#"{count, plural, =0 {[<ph tag name="START_PARAGRAPH"><ph tag"#,
                            r#" name="START_BOLD_TEXT"></ph name="CLOSE_BOLD_TEXT"></ph name="CLOSE_PARAGRAPH">]}}"#
                        )],
                        "",
                        "",
                        "",
                    ),
                ]
            );
        }

        #[test]
        fn should_extract_from_attributes_in_non_translatable_icus() {
            assert_eq!(
                extract(r#"{count, plural, =0 {<p><b i18n-title="m|d" title="msg"></b></p>}}"#),
                vec![h(&["msg"], "m", "d", "")]
            );
        }

        #[test]
        fn should_not_create_a_message_for_empty_attributes() {
            assert_eq!(extract(r#"<div i18n-title="m|d" title></div>"#), vec![]);
        }

        #[test]
        fn should_not_create_a_message_for_placeholder_only_attributes() {
            assert_eq!(
                extract(r#"<div i18n-title="m|d" title="{{ foo }}"></div>"#),
                vec![]
            );
        }
    }

    mod implicit_elements {
        use super::*;

        #[test]
        fn should_extract_from_implicit_elements() {
            assert_eq!(
                extract_with("<b>bold</b><i>italic</i>", &["b"], &[]),
                vec![h(&["bold"], "", "", "")]
            );
        }

        #[test]
        fn should_allow_nested_implicit_elements() {
            assert_eq!(
                extract_with("<div>outer<div>inner</div></div>", &["div"], &[]),
                vec![h(
                    &[
                        "outer",
                        r#"<ph tag name="START_TAG_DIV">inner</ph name="CLOSE_TAG_DIV">"#
                    ],
                    "",
                    "",
                    ""
                )]
            );
        }
    }

    mod implicit_attributes {
        use super::*;

        #[test]
        fn should_extract_implicit_attributes() {
            assert_eq!(
                extract_with(
                    r#"<b title="bb">bold</b><i title="ii">italic</i>"#,
                    &[],
                    &[("b", &["title"])]
                ),
                vec![h(&["bb"], "", "", "")]
            );
        }
    }

    mod errors {
        use super::*;

        mod elements {
            use super::*;

            #[test]
            fn should_report_nested_translatable_elements() {
                assert_eq!(
                    extract_errors("<p i18n><b i18n></b></p>"),
                    vec![e(
                        "Could not mark an element as translatable inside a translatable section",
                        "<b i18n></b>",
                    )]
                );
            }

            #[test]
            fn should_report_translatable_elements_in_implicit_elements() {
                assert_eq!(
                    extract_errors_with("<p><b i18n></b></p>", &["p"]),
                    vec![e(
                        "Could not mark an element as translatable inside a translatable section",
                        "<b i18n></b>",
                    )]
                );
            }

            #[test]
            fn should_report_translatable_elements_in_translatable_blocks() {
                assert_eq!(
                    extract_errors("<!-- i18n --><b i18n></b><!-- /i18n -->"),
                    vec![e(
                        "Could not mark an element as translatable inside a translatable section",
                        "<b i18n></b>",
                    )]
                );
            }
        }

        mod blocks {
            use super::*;

            #[test]
            fn should_report_nested_blocks() {
                assert_eq!(
                    extract_errors("<!-- i18n --><!-- i18n --><!-- /i18n --><!-- /i18n -->"),
                    vec![
                        e(
                            "Could not start a block inside a translatable section",
                            "<!-- i18n -->"
                        ),
                        e("Trying to close an unopened block", "<!-- /i18n -->"),
                    ]
                );
            }

            #[test]
            fn should_report_unclosed_blocks() {
                assert_eq!(
                    extract_errors("<!-- i18n -->"),
                    vec![e("Unclosed block", "<!-- i18n -->")]
                );
            }

            #[test]
            fn should_report_translatable_blocks_in_translatable_elements() {
                assert_eq!(
                    extract_errors("<p i18n><!-- i18n --><!-- /i18n --></p>"),
                    vec![
                        e(
                            "Could not start a block inside a translatable section",
                            "<!-- i18n -->"
                        ),
                        e("Trying to close an unopened block", "<!-- /i18n -->"),
                    ]
                );
            }

            #[test]
            fn should_report_translatable_blocks_in_implicit_elements() {
                assert_eq!(
                    extract_errors_with("<p><!-- i18n --><!-- /i18n --></p>", &["p"]),
                    vec![
                        e(
                            "Could not start a block inside a translatable section",
                            "<!-- i18n -->"
                        ),
                        e("Trying to close an unopened block", "<!-- /i18n -->"),
                    ]
                );
            }

            #[test]
            fn should_report_when_start_and_end_of_a_block_are_not_at_the_same_level() {
                assert_eq!(
                    extract_errors("<!-- i18n --><p><!-- /i18n --></p>"),
                    vec![
                        e(
                            "I18N blocks should not cross element boundaries",
                            "<!-- /i18n -->"
                        ),
                        e("Unclosed block", "<p><!-- /i18n --></p>"),
                    ]
                );

                assert_eq!(
                    extract_errors("<p><!-- i18n --></p><!-- /i18n -->"),
                    vec![
                        e(
                            "I18N blocks should not cross element boundaries",
                            "<!-- /i18n -->"
                        ),
                        e("Unclosed block", "<!-- /i18n -->"),
                    ]
                );
            }
        }
    }
}

mod merger {
    mod i18n_comment_blocks {
        use super::super::extract;

        #[test]
        fn should_console_warn_if_we_use_i18n_comments() {
            // TODO(ocombe): expect a warning message when we have a proper log service
            extract(r#"<!-- i18n --><p><b i18n-title="m|d" title="msg"></b></p><!-- /i18n -->"#);
        }
    }
}
