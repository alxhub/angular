//! Port of the `deferred blocks` describe of
//! `packages/compiler/test/render3/r3_template_transform_spec.ts`.

use serde_json::json;

use super::{expect_from_html, expect_from_r3_nodes};
use crate::view_util::{parse_r3_with, ParseR3Options};

mod deferred_blocks {
    use super::*;

    #[test]
    fn should_parse_a_simple_deferred_block() {
        assert_eq!(
            expect_from_html("@defer{hello}"),
            json!([["DeferredBlock"], ["Text", "hello"]])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_a_when_trigger() {
        assert_eq!(
            expect_from_html("@defer (when isVisible() && loaded){hello}"),
            json!([
                ["DeferredBlock"],
                ["BoundDeferredTrigger", "isVisible() && loaded"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_a_single_on_trigger() {
        assert_eq!(
            expect_from_html("@defer (on idle){hello}"),
            json!([
                ["DeferredBlock"],
                ["IdleDeferredTrigger"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_multiple_on_triggers() {
        assert_eq!(
            expect_from_html("@defer (on idle, viewport(button)){hello}"),
            json!([
                ["DeferredBlock"],
                ["IdleDeferredTrigger"],
                ["ViewportDeferredTrigger", "button"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_a_non_parenthesized_trigger_at_the_end() {
        assert_eq!(
            expect_from_html("@defer (on idle, viewport(button), immediate){hello}"),
            json!([
                ["DeferredBlock"],
                ["IdleDeferredTrigger"],
                ["ViewportDeferredTrigger", "button"],
                ["ImmediateDeferredTrigger"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_when_and_on_triggers() {
        let template = "@defer (when isVisible(); on timer(100ms), idle, viewport(button)){hello}";

        assert_eq!(
            expect_from_html(template),
            json!([
                ["DeferredBlock"],
                ["BoundDeferredTrigger", "isVisible()"],
                ["TimerDeferredTrigger", 100],
                ["IdleDeferredTrigger"],
                ["ViewportDeferredTrigger", "button"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_allow_new_line_after_trigger_name() {
        let template =
            "@defer(\nwhen\nisVisible(); on\ntimer(100ms),\nidle, viewport(button)){hello}";

        assert_eq!(
            expect_from_html(template),
            json!([
                ["DeferredBlock"],
                ["BoundDeferredTrigger", "isVisible()"],
                ["TimerDeferredTrigger", 100],
                ["IdleDeferredTrigger"],
                ["ViewportDeferredTrigger", "button"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_a_timer_set_in_seconds() {
        assert_eq!(
            expect_from_html("@defer (on timer(10s)){hello}"),
            json!([
                ["DeferredBlock"],
                ["TimerDeferredTrigger", 10000],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_a_timer_with_a_decimal_point() {
        assert_eq!(
            expect_from_html("@defer (on timer(1.5s)){hello}"),
            json!([
                ["DeferredBlock"],
                ["TimerDeferredTrigger", 1500],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_a_timer_that_has_no_units() {
        assert_eq!(
            expect_from_html("@defer (on timer(100)){hello}"),
            json!([
                ["DeferredBlock"],
                ["TimerDeferredTrigger", 100],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_a_hover_trigger() {
        assert_eq!(
            expect_from_html("@defer (on hover(button)){hello}"),
            json!([
                ["DeferredBlock"],
                ["HoverDeferredTrigger", "button"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_an_interaction_trigger() {
        assert_eq!(
            expect_from_html("@defer (on interaction(button)){hello}"),
            json!([
                ["DeferredBlock"],
                ["InteractionDeferredTrigger", "button"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_connected_blocks() {
        assert_eq!(
            expect_from_html(concat!(
                "@defer {<calendar-cmp [date]=\"current\"/>}",
                "@loading {Loading...}",
                "@placeholder {Placeholder content!}",
                "@error {Loading failed :(}",
            )),
            json!([
                ["DeferredBlock"],
                ["Element", "calendar-cmp", "#selfClosing"],
                ["BoundAttribute", 0, "date", "current"],
                ["DeferredBlockPlaceholder"],
                ["Text", "Placeholder content!"],
                ["DeferredBlockLoading"],
                ["Text", "Loading..."],
                ["DeferredBlockError"],
                ["Text", "Loading failed :("],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_comments_between_the_connected_blocks() {
        assert_eq!(
            expect_from_html(concat!(
                "@defer {<calendar-cmp [date]=\"current\"/>}",
                "<!-- Show this while loading --> @loading {Loading...}",
                "<!-- Show this on the server --> @placeholder {Placeholder content!}",
                "<!-- Show this on error --> @error {Loading failed :(}",
            )),
            json!([
                ["DeferredBlock"],
                ["Element", "calendar-cmp", "#selfClosing"],
                ["BoundAttribute", 0, "date", "current"],
                ["DeferredBlockPlaceholder"],
                ["Text", "Placeholder content!"],
                ["DeferredBlockLoading"],
                ["Text", "Loading..."],
                ["DeferredBlockError"],
                ["Text", "Loading failed :("],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_connected_blocks_that_have_an_arbitrary_amount_of_whitespace_between_them_when_preserve_whitespaces_is_enabled(
    ) {
        let template = concat!(
            "@defer {<calendar-cmp [date]=\"current\"/>}",
            "           @loading {Loading...}       ",
            "\n\n @placeholder {Placeholder content!} \n\n",
            "@error {Loading failed :(}",
        );

        let res = parse_r3_with(
            template,
            ParseR3Options {
                preserve_whitespaces: true,
                ..Default::default()
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            expect_from_r3_nodes(&res.nodes),
            json!([
                // Note: we also expect the whitespace nodes between the blocks to be ignored here.
                ["DeferredBlock"],
                ["Element", "calendar-cmp", "#selfClosing"],
                ["BoundAttribute", 0, "date", "current"],
                ["DeferredBlockPlaceholder"],
                ["Text", "Placeholder content!"],
                ["DeferredBlockLoading"],
                ["Text", "Loading..."],
                ["DeferredBlockError"],
                ["Text", "Loading failed :("],
            ])
        );
    }

    #[test]
    fn should_parse_a_loading_block_with_parameters() {
        assert_eq!(
            expect_from_html(concat!(
                "@defer{<calendar-cmp [date]=\"current\"/>}",
                "@loading (after 100ms; minimum 1.5s){Loading...}",
            )),
            json!([
                ["DeferredBlock"],
                ["Element", "calendar-cmp", "#selfClosing"],
                ["BoundAttribute", 0, "date", "current"],
                ["DeferredBlockLoading", "after 100ms", "minimum 1500ms"],
                ["Text", "Loading..."],
            ])
        );
    }

    #[test]
    fn should_parse_a_placeholder_block_with_parameters() {
        assert_eq!(
            expect_from_html(concat!(
                "@defer {<calendar-cmp [date]=\"current\"/>}",
                "@placeholder (minimum 1.5s){Placeholder...}",
            )),
            json!([
                ["DeferredBlock"],
                ["Element", "calendar-cmp", "#selfClosing"],
                ["BoundAttribute", 0, "date", "current"],
                ["DeferredBlockPlaceholder", "minimum 1500ms"],
                ["Text", "Placeholder..."],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_prefetch_triggers() {
        let html = "@defer (on idle; prefetch on viewport(button), hover(button); prefetch when shouldPrefetch()){hello}";

        assert_eq!(
            expect_from_html(html),
            json!([
                ["DeferredBlock"],
                ["IdleDeferredTrigger"],
                ["ViewportDeferredTrigger", "button"],
                ["HoverDeferredTrigger", "button"],
                ["BoundDeferredTrigger", "shouldPrefetch()"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_prefetch_on_idle_100_trigger_and_preserve_timeout() {
        let html = "@defer (on idle; prefetch on idle(100)){hello}";

        assert_eq!(
            expect_from_html(html),
            json!([
                ["DeferredBlock"],
                ["IdleDeferredTrigger"],
                ["IdleDeferredTrigger", 100],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_hydrate_on_idle_100_trigger_and_preserve_timeout() {
        let html = "@defer (on idle; hydrate on idle(100)){hello}";

        assert_eq!(
            expect_from_html(html),
            json!([
                ["DeferredBlock"],
                ["IdleDeferredTrigger", 100],
                ["IdleDeferredTrigger"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_allow_arbitrary_number_of_spaces_after_the_prefetch_keyword() {
        let html = "@defer (on idle; prefetch         on viewport(button), hover(button); prefetch    when shouldPrefetch()){hello}";

        assert_eq!(
            expect_from_html(html),
            json!([
                ["DeferredBlock"],
                ["IdleDeferredTrigger"],
                ["ViewportDeferredTrigger", "button"],
                ["HoverDeferredTrigger", "button"],
                ["BoundDeferredTrigger", "shouldPrefetch()"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_the_hydrate_specific_never_trigger() {
        let html = "@defer (on idle; hydrate never){hello}";

        assert_eq!(
            expect_from_html(html),
            json!([
                ["DeferredBlock"],
                ["NeverDeferredTrigger"],
                ["IdleDeferredTrigger"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_deferred_block_with_hydrate_triggers() {
        let html = "@defer (on idle; hydrate on viewport, hover, timer(500); hydrate when shouldHydrate()){hello}";

        assert_eq!(
            expect_from_html(html),
            json!([
                ["DeferredBlock"],
                ["ViewportDeferredTrigger", null],
                ["HoverDeferredTrigger", null],
                ["TimerDeferredTrigger", 500],
                ["BoundDeferredTrigger", "shouldHydrate()"],
                ["IdleDeferredTrigger"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_allow_arbitrary_number_of_spaces_after_the_hydrate_keyword() {
        let html = "@defer (on idle; hydrate         on viewport, hover; hydrate    when shouldHydrate()){hello}";

        assert_eq!(
            expect_from_html(html),
            json!([
                ["DeferredBlock"],
                ["ViewportDeferredTrigger", null],
                ["HoverDeferredTrigger", null],
                ["BoundDeferredTrigger", "shouldHydrate()"],
                ["IdleDeferredTrigger"],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_complete_example() {
        assert_eq!(
            expect_from_html(concat!(
                "@defer (when isVisible() && foo; on hover(button), timer(10s), idle, immediate, ",
                "interaction(button), viewport(container); prefetch on immediate; ",
                "prefetch when isDataLoaded(); hydrate when shouldHydrate(); hydrate on viewport){",
                "<calendar-cmp [date]=\"current\"/>}@loading (minimum 1s; after 100ms){Loading...}",
                "@placeholder (minimum 500){Placeholder content!}",
                "@error {Loading failed :(}",
            )),
            json!([
                ["DeferredBlock"],
                ["BoundDeferredTrigger", "shouldHydrate()"],
                ["ViewportDeferredTrigger", null],
                ["BoundDeferredTrigger", "isVisible() && foo"],
                ["HoverDeferredTrigger", "button"],
                ["TimerDeferredTrigger", 10000],
                ["IdleDeferredTrigger"],
                ["ImmediateDeferredTrigger"],
                ["InteractionDeferredTrigger", "button"],
                ["ViewportDeferredTrigger", "container"],
                ["ImmediateDeferredTrigger"],
                ["BoundDeferredTrigger", "isDataLoaded()"],
                ["Element", "calendar-cmp", "#selfClosing"],
                ["BoundAttribute", 0, "date", "current"],
                ["DeferredBlockPlaceholder", "minimum 500ms"],
                ["Text", "Placeholder content!"],
                ["DeferredBlockLoading", "after 100ms", "minimum 1000ms"],
                ["Text", "Loading..."],
                ["DeferredBlockError"],
                ["Text", "Loading failed :("],
            ])
        );
    }

    #[test]
    fn should_treat_blocks_as_plain_text_inside_ng_non_bindable() {
        assert_eq!(
            expect_from_html(concat!(
                "<div ngNonBindable>",
                "@defer (when isVisible() && foo; on hover(button), timer(10s), idle, immediate, ",
                "interaction(button), viewport(container); prefetch on immediate; ",
                "prefetch when isDataLoaded(); hydrate when shouldHydrate(); hydrate on viewport){",
                "<calendar-cmp [date]=\"current\"/>}@loading (minimum 1s; after 100ms){Loading...}",
                "@placeholder (minimum 500){Placeholder content!}",
                "@error {Loading failed :(}",
                "</div>",
            )),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                [
                    "Text",
                    concat!(
                        "@defer (when isVisible() && foo; on hover(button), timer(10s), idle, immediate, ",
                        "interaction(button), viewport(container); prefetch on immediate; ",
                        "prefetch when isDataLoaded(); hydrate when shouldHydrate(); hydrate on viewport){",
                    ),
                ],
                ["Element", "calendar-cmp", "#selfClosing"],
                ["TextAttribute", "[date]", "current"],
                ["Text", "}"],
                ["Text", "@loading (minimum 1s; after 100ms){"],
                ["Text", "Loading..."],
                ["Text", "}"],
                ["Text", "@placeholder (minimum 500){"],
                ["Text", "Placeholder content!"],
                ["Text", "}"],
                ["Text", "@error {"],
                ["Text", "Loading failed :("],
                ["Text", "}"],
            ])
        );
    }

    #[test]
    fn should_parse_triggers_with_implied_target_elements() {
        assert_eq!(
            expect_from_html(concat!(
                "@defer (on hover, interaction, viewport; prefetch on hover, interaction, viewport) {hello}",
                "@placeholder {<implied-trigger/>}",
            )),
            json!([
                ["DeferredBlock"],
                ["HoverDeferredTrigger", null],
                ["InteractionDeferredTrigger", null],
                ["ViewportDeferredTrigger", null],
                ["HoverDeferredTrigger", null],
                ["InteractionDeferredTrigger", null],
                ["ViewportDeferredTrigger", null],
                ["Text", "hello"],
                ["DeferredBlockPlaceholder"],
                ["Element", "implied-trigger", "#selfClosing"],
            ])
        );
    }

    #[test]
    fn should_parse_a_viewport_trigger_with_an_options_parameter() {
        assert_eq!(
            expect_from_html(
                "@defer (on viewport({trigger: foo, rootMargin: \"123px\", scrollMargin: \"456px\", threshold: [1, 2, 3]})){hello}",
            ),
            json!([
                ["DeferredBlock"],
                [
                    "ViewportDeferredTrigger",
                    "foo",
                    "{rootMargin: \"123px\", scrollMargin: \"456px\", threshold: [1, 2, 3]}",
                ],
                ["Text", "hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_viewport_trigger_with_an_options_parameter_but_without_a_trigger() {
        assert_eq!(
            expect_from_html("@defer (on viewport({rootMargin: \"123px\"})){hello}"),
            json!([
                ["DeferredBlock"],
                ["ViewportDeferredTrigger", null, "{rootMargin: \"123px\"}"],
                ["Text", "hello"],
            ])
        );
        assert_eq!(
            expect_from_html("@defer (on viewport({rootMargin: \"123px\"})){hello}"),
            json!([
                ["DeferredBlock"],
                ["ViewportDeferredTrigger", null, "{rootMargin: \"123px\"}"],
                ["Text", "hello"],
            ])
        );
    }

    mod block_validations {
        use super::super::super::{expect_from_html, expect_no_parse_error, expect_parse_error};
        use super::*;

        /// Upstream `expect(() => parse(html)).not.toThrowError(pattern)`: passes when the parse
        /// does not throw, or throws an error whose message does not match `pattern`.
        #[track_caller]
        fn expect_no_parse_error_matching(html: &str, pattern: &str) {
            let regex = regex::Regex::new(pattern).expect("valid pattern");
            if let Err(message) = parse_r3_with(html, ParseR3Options::default()) {
                assert!(
                    !regex.is_match(&message),
                    "expected {html:?} not to throw an error matching {pattern:?}, got:\n{message}"
                );
            }
        }

        #[test]
        fn should_report_syntax_error_in_when_trigger() {
            expect_parse_error(
                "@defer (when isVisible#){hello}",
                r"Invalid character \[#\]",
            );
        }

        #[test]
        fn should_report_unrecognized_trigger() {
            expect_parse_error("@defer (unknown visible()){hello}", r"Unrecognized trigger");
        }

        #[test]
        fn should_report_content_before_a_connected_block() {
            expect_parse_error(
                "@defer {hello} <br> @placeholder {placeholder}",
                r"@placeholder block can only be used after an @defer block",
            );
        }

        #[test]
        fn should_report_connected_defer_blocks_used_without_a_defer_block() {
            expect_parse_error(
                "@placeholder {placeholder}",
                r"@placeholder block can only be used after an @defer block",
            );
            expect_parse_error(
                "@loading {loading}",
                r"@loading block can only be used after an @defer block",
            );
            expect_parse_error(
                "@error {error}",
                r"@error block can only be used after an @defer or @boundary block",
            );
        }

        #[test]
        fn should_report_multiple_placeholder_blocks() {
            expect_parse_error(
                "@defer {hello} @placeholder {p1} @placeholder {p2}",
                r"@defer block can only have one @placeholder block",
            );
        }

        #[test]
        fn should_report_multiple_loading_blocks() {
            expect_parse_error(
                "@defer {hello} @loading {l1} @loading {l2}",
                r"@defer block can only have one @loading block",
            );
        }

        #[test]
        fn should_report_multiple_error_blocks() {
            expect_parse_error(
                "@defer {hello} @error {e1} @error {e2}",
                r"@defer block can only have one @error block",
            );
        }

        #[test]
        fn should_report_unrecognized_parameter_in_placeholder_block() {
            expect_parse_error(
                "@defer {hello} @placeholder (unknown 100ms) {hi}",
                r#"Unrecognized parameter in @placeholder block: "unknown 100ms""#,
            );
        }

        #[test]
        fn should_report_unrecognized_parameter_in_loading_block() {
            expect_parse_error(
                "@defer {hello} @loading (unknown 100ms) {hi}",
                r#"Unrecognized parameter in @loading block: "unknown 100ms""#,
            );
        }

        #[test]
        fn should_report_any_parameter_usage_in_error_block() {
            expect_parse_error(
                "@defer {hello} @error (foo) {hi}",
                r"@error block cannot have parameters",
            );
        }

        #[test]
        fn should_report_if_minimum_placeholder_time_cannot_be_parsed() {
            expect_parse_error(
                "@defer {hello} @placeholder (minimum 123abc) {hi}",
                r#"Could not parse time value of parameter "minimum""#,
            );
        }

        #[test]
        fn should_report_if_minimum_loading_time_cannot_be_parsed() {
            expect_parse_error(
                "@defer {hello} @loading (minimum 123abc) {hi}",
                r#"Could not parse time value of parameter "minimum""#,
            );
        }

        #[test]
        fn should_report_if_after_loading_time_cannot_be_parsed() {
            expect_parse_error(
                "@defer {hello} @loading (after 123abc) {hi}",
                r#"Could not parse time value of parameter "after""#,
            );
        }

        #[test]
        fn should_report_unrecognized_on_trigger() {
            expect_parse_error(
                "@defer (on foo) {hello}",
                r#"Unrecognized trigger type "foo""#,
            );
        }

        #[test]
        fn should_report_missing_comma_after_unparametarized_on_trigger() {
            expect_parse_error("@defer (on hover idle) {hello}", r"Unexpected token");
        }

        #[test]
        fn should_report_missing_comma_after_parametarized_on_trigger() {
            expect_parse_error(
                "@defer (on viewport(button) idle) {hello}",
                r"Unexpected token",
            );
        }

        #[test]
        fn should_report_mutliple_commas_after_between_on_triggers() {
            expect_parse_error(
                "@defer (on viewport(button), , idle) {hello}",
                r"Unexpected token",
            );
        }

        #[test]
        fn should_report_unclosed_parenthesis_in_on_trigger() {
            expect_parse_error(
                "@defer (on viewport(button) {hello}",
                r#"Incomplete block "defer""#,
            );
        }

        #[test]
        fn should_report_incorrect_closing_parenthesis_in_on_trigger() {
            expect_parse_error("@defer (on viewport(but)ton) {hello}", r"Unexpected token");
        }

        #[test]
        fn should_report_stray_closing_parenthesis_in_on_trigger() {
            expect_parse_error("@defer (on idle)) {hello}", r#"Unexpected character "EOF""#);
        }

        #[test]
        fn should_report_non_identifier_token_usage_in_on_trigger() {
            expect_parse_error("@defer (on 123) {hello}", r"Unexpected token");
        }

        #[test]
        fn should_report_if_identifier_is_not_followed_by_an_opening_parenthesis() {
            expect_parse_error("@defer (on viewport[]) {hello}", r"Unexpected token");
        }

        #[test]
        fn should_allow_optional_parameter_on_idle_trigger_and_parse_timeout() {
            assert_eq!(
                expect_from_html("@defer (on idle(1)) {hello}"),
                json!([
                    ["DeferredBlock"],
                    ["IdleDeferredTrigger", 1],
                    ["Text", "hello"],
                ])
            );
        }

        #[test]
        fn should_report_if_idle_trigger_value_cannot_be_parsed() {
            expect_parse_error(
                "@defer (on idle(123abc)) {hello}",
                r#"Could not parse time value of trigger "idle""#,
            );
        }

        #[test]
        fn should_report_if_idle_trigger_has_more_than_one_parameter() {
            expect_parse_error(
                "@defer (on idle(a, b)) {hello}",
                r#""idle" trigger can only have zero or one parameters"#,
            );
        }

        #[test]
        fn should_report_if_no_parameters_are_passed_into_timer_trigger() {
            expect_parse_error(
                "@defer (on timer) {hello}",
                r#""timer" trigger must have exactly one parameter"#,
            );
        }

        #[test]
        fn should_report_if_timer_trigger_value_cannot_be_parsed() {
            expect_parse_error(
                "@defer (on timer(123abc)) {hello}",
                r#"Could not parse time value of trigger "timer""#,
            );
        }

        #[test]
        fn should_report_if_interaction_trigger_has_more_than_one_parameter() {
            expect_parse_error(
                "@defer (on interaction(a, b)) {hello}",
                r#""interaction" trigger can only have zero or one parameters"#,
            );
        }

        #[test]
        fn should_report_if_parameters_are_passed_to_immediate_trigger() {
            expect_parse_error(
                "@defer (on immediate(1)) {hello}",
                r#""immediate" trigger cannot have parameters"#,
            );
        }

        #[test]
        fn should_report_if_hover_trigger_has_more_than_one_parameter() {
            expect_parse_error(
                "@defer (on hover(a, b)) {hello}",
                r#""hover" trigger can only have zero or one parameters"#,
            );
        }

        #[test]
        fn should_report_if_viewport_trigger_has_more_than_one_parameter() {
            expect_parse_error(
                "@defer (on viewport(a, b)) {hello}",
                r#""viewport" trigger can only have zero or one parameters"#,
            );
        }

        #[test]
        fn should_report_if_viewport_trigger_with_an_object_literal_parameter_has_a_trigger_that_is_not_an_identifier(
        ) {
            expect_parse_error(
                "@defer (on viewport({trigger: \"str\"})) {hello}",
                r#""trigger" option of the "viewport" trigger must be an identifier"#,
            );
        }

        #[test]
        fn should_report_if_viewport_trigger_has_a_variable_options_parameter() {
            expect_parse_error(
                "@defer (on viewport({threshold: [1, someVar, 3]})) {hello}",
                r#"Options of the "viewport" trigger must be an object literal containing only literal values"#,
            );
        }

        #[test]
        fn should_report_if_viewport_trigger_options_parameter_contains_the_root_property() {
            expect_parse_error(
                "@defer (on viewport({root: foo})) {hello}",
                r#"The "root" option is not supported in the options parameter of the "viewport" trigger"#,
            );
        }

        #[test]
        fn should_report_duplicate_when_triggers() {
            expect_parse_error(
                "@defer (when isVisible(); when somethingElse()) {hello}",
                r#"Duplicate "when" trigger is not allowed"#,
            );
        }

        #[test]
        fn should_report_duplicate_on_triggers() {
            expect_parse_error(
                "@defer (on idle; when isVisible(); on timer(10), idle) {hello}",
                r#"Duplicate "idle" trigger is not allowed"#,
            );
        }

        #[test]
        fn should_report_duplicate_prefetch_when_triggers() {
            expect_parse_error(
                "@defer (prefetch when isVisible(); prefetch when somethingElse()) {hello}",
                r#"Duplicate "when" trigger is not allowed"#,
            );
        }

        #[test]
        fn should_report_duplicate_prefetch_on_triggers() {
            expect_parse_error(
                "@defer (prefetch on idle; prefetch when isVisible(); prefetch on timer(10), idle) {hello}",
                r#"Duplicate "idle" trigger is not allowed"#,
            );
        }

        #[test]
        fn should_report_multiple_minimum_parameters_on_a_placeholder_block() {
            expect_parse_error(
                "@defer {hello} @placeholder (minimum 1s; minimum 500ms) {placeholder}",
                r#"@placeholder block can only have one "minimum" parameter"#,
            );
        }

        #[test]
        fn should_report_multiple_minimum_parameters_on_a_loading_block() {
            expect_parse_error(
                "@defer {hello} @loading (minimum 1s; minimum 500ms) {loading}",
                r#"@loading block can only have one "minimum" parameter"#,
            );
        }

        #[test]
        fn should_report_multiple_after_parameters_on_a_loading_block() {
            expect_parse_error(
                "@defer {hello} @loading (after 1s; after 500ms) {loading}",
                r#"@loading block can only have one "after" parameter"#,
            );
        }

        #[test]
        fn should_report_parameter_passed_to_hydrate_trigger_with_reference_based_equivalent() {
            expect_parse_error(
                "@defer (on interaction(button); hydrate on interaction(button)) {hello}",
                r#"Hydration trigger "interaction" cannot have parameters"#,
            );
        }

        #[test]
        fn should_not_report_missing_reference_on_hydrate_trigger() {
            expect_no_parse_error("@defer (on immediate; hydrate on viewport) {hello}");
        }

        #[test]
        fn should_report_never_trigger_used_without_hydrate() {
            expect_parse_error(
                "@defer (on immediate; never) {hello}",
                r"Unrecognized trigger",
            );
            expect_parse_error(
                "@defer (on immediate; prefetch never) {hello}",
                r"Unrecognized trigger",
            );
        }

        #[test]
        fn should_report_hydrate_never_used_with_additonal_characters() {
            expect_parse_error(
                "@defer (hydrate never, and thank you) {hello}",
                r"Unrecognized trigger",
            );
        }

        #[test]
        fn should_not_report_an_error_when_hydrate_never_is_used_with_additonal_blocks() {
            expect_no_parse_error_matching(
                "@defer (hydrate never; on idle;) {hello}",
                r"Unrecognized trigger",
            );
        }

        #[test]
        fn should_not_report_an_error_when_hydrate_never_is_used_with_spaces() {
            expect_no_parse_error_matching(
                "@defer(hydrate never ; on idle ;) {hello}",
                r"Unrecognized trigger",
            );
        }

        #[test]
        fn should_not_report_an_error_when_hydrate_never_is_used_after_another_block() {
            expect_no_parse_error_matching(
                "@defer(\n        on idle;\n        hydrate never) {hello}",
                r"Unrecognized trigger",
            );
        }

        #[test]
        fn should_report_when_hydrate_never_is_used_together_with_another_hydrate_trigger() {
            // Extra trigger after `hydrate never`.
            expect_parse_error(
                "@defer (hydrate never; hydrate when shouldHydrate()) {hello}",
                r"Cannot specify additional `hydrate` triggers if `hydrate never` is present",
            );

            // Extra trigger before `hydrate never`.
            expect_parse_error(
                "@defer (hydrate when shouldHydrate(); hydrate never) {hello}",
                r"Cannot specify additional `hydrate` triggers if `hydrate never` is present",
            );
        }
    }
}
