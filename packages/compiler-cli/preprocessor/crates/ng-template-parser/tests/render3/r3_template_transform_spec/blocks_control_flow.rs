//! Port of `r3_template_transform_spec.ts`: the `switch blocks`, `for loop blocks`, `if blocks`,
//! `@let declarations`, `component nodes`, `directives` and `@content blocks` describes, and the
//! `ng-container` attribute binding cases between them.

use serde_json::json;

use super::{expect_from_html, expect_from_r3_nodes, expect_parse_error};
use crate::view_util::{parse_r3_with, ParseR3Options};

fn parse_ignoring_errors(
    html: &str,
) -> ng_template_parser::render3::r3_template_transform::Render3ParseResult {
    parse_r3_with(
        html,
        ParseR3Options {
            ignore_error: true,
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

mod switch_blocks {
    use super::*;

    #[test]
    fn should_parse_a_switch_block() {
        assert_eq!(
            expect_from_html(
                "
          @switch (cond.kind) {
            @case (x()) { X case }
            @case ('hello') {<button>Y case</button>}
            @case (42) { Z case }
            @default { No case matched }
          }
        "
            ),
            json!([
                ["SwitchBlock", "cond.kind"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "x()"],
                ["Text", " X case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"hello\""],
                ["Element", "button"],
                ["Text", "Y case"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "42"],
                ["Text", " Z case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", null],
                ["Text", " No case matched "],
            ])
        );
    }

    #[test]
    fn should_parse_a_switch_block_with_a_default_never_case() {
        assert_eq!(
            expect_from_html(
                "
        @switch (cond.kind) {
          @default never;
        }
      "
            ),
            json!([["SwitchBlock", "cond.kind"], ["SwitchExhaustiveCheck"]])
        );

        assert_eq!(
            expect_from_html(
                "
        @switch (cond.kind) {
          @default                              never;
        }
      "
            ),
            json!([["SwitchBlock", "cond.kind"], ["SwitchExhaustiveCheck"]])
        );
    }

    // This is a special case for `switch` blocks, because `preserveWhitespaces` will cause
    // some text nodes with whitespace to be preserve in the primary block.
    #[test]
    fn should_parse_a_switch_block_when_preserve_whitespaces_is_enabled() {
        let template = "
        @switch (cond.kind) {
          @case (x()) {
            X case
          }
          @case ('hello') {
            <button>Y case</button>
          }
          @case (42) {
            Z case
          }
          @default {
            No case matched
          }
        }
      ";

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
                ["Text", "\n        "],
                ["SwitchBlock", "cond.kind"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "x()"],
                ["Text", "\n            X case\n          "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"hello\""],
                ["Text", "\n            "],
                ["Element", "button"],
                ["Text", "Y case"],
                ["Text", "\n          "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "42"],
                ["Text", "\n            Z case\n          "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", null],
                ["Text", "\n            No case matched\n          "],
                ["Text", "\n      "],
            ])
        );
    }

    #[test]
    fn should_parse_a_switch_block_with_optional_parentheses() {
        assert_eq!(
            expect_from_html(
                "
          @switch ((cond.kind)) {
            @case ((x())) { X case }
            @case (('hello')) {<button>Y case</button>}
            @case ((42)) { Z case }
            @default { No case matched }
          }
        "
            ),
            json!([
                ["SwitchBlock", "(cond.kind)"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "(x())"],
                ["Text", " X case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "(\"hello\")"],
                ["Element", "button"],
                ["Text", "Y case"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "(42)"],
                ["Text", " Z case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", null],
                ["Text", " No case matched "],
            ])
        );
    }

    #[test]
    fn should_parse_a_nested_switch_block() {
        assert_eq!(
            expect_from_html(
                "
          @switch (cond) {
            @case ('a') {
              @switch (innerCond) {
                @case ('innerA') { Inner A }
                @case ('innerB') { Inner B }
              }
            }
            @case ('b') {<button>Y case</button>}
            @case ('c') { Z case }
            @default {
              @switch (innerCond) {
                @case ('innerC') { Inner C }
                @case ('innerD') { Inner D }
                @default {
                  @switch (innerInnerCond) {
                    @case ('innerInnerA') { Inner inner A }
                    @case ('innerInnerA') { Inner inner B }
                  }
                }
              }
            }
          }
        "
            ),
            json!([
                ["SwitchBlock", "cond"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"a\""],
                ["SwitchBlock", "innerCond"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"innerA\""],
                ["Text", " Inner A "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"innerB\""],
                ["Text", " Inner B "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"b\""],
                ["Element", "button"],
                ["Text", "Y case"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"c\""],
                ["Text", " Z case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", null],
                ["SwitchBlock", "innerCond"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"innerC\""],
                ["Text", " Inner C "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"innerD\""],
                ["Text", " Inner D "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", null],
                ["SwitchBlock", "innerInnerCond"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"innerInnerA\""],
                ["Text", " Inner inner A "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"innerInnerA\""],
                ["Text", " Inner inner B "],
            ])
        );
    }

    #[test]
    fn should_parse_a_switch_block_containing_comments() {
        assert_eq!(
            expect_from_html(
                "
          @switch (cond.kind) {
            <!-- X case -->
            @case (x) { X case }

            <!-- default case -->
            @default { No case matched }
          }
        "
            ),
            json!([
                ["SwitchBlock", "cond.kind"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "x"],
                ["Text", " X case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", null],
                ["Text", " No case matched "],
            ])
        );
    }

    #[test]
    fn should_parse_multiple_case_blocks_in_a_switch_block() {
        assert_eq!(
            expect_from_html(
                "
          @switch (cond) {
            @case ('a') @case('b') @case('c') @case('d') { ABCD case }
            @case ('z') { Z case }
            @default { No case matched }
          }
        "
            ),
            json!([
                ["SwitchBlock", "cond"],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"a\""],
                ["SwitchBlockCase", "\"b\""],
                ["SwitchBlockCase", "\"c\""],
                ["SwitchBlockCase", "\"d\""],
                ["Text", " ABCD case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", "\"z\""],
                ["Text", " Z case "],
                ["SwitchBlockCaseGroup"],
                ["SwitchBlockCase", null],
                ["Text", " No case matched "],
            ])
        );
    }

    mod validations {
        use super::*;
        use ng_template_parser::r3_ast as t;

        #[test]
        fn should_report_syntax_error_in_switch_expression() {
            expect_parse_error(
                "
          @switch (cond/.kind) {
            @case (x()) {X case}
            @default {No case matched}
          }
        ",
                r"Parser Error: Unexpected token \.",
            );
        }

        #[test]
        fn should_report_syntax_error_in_case_expression() {
            expect_parse_error(
                "
          @switch (cond) {
            @case (x/.y) {X case}
          }
        ",
                r"Parser Error: Unexpected token \.",
            );
        }

        #[test]
        fn should_report_if_a_block_different_from_case_and_default_is_used_in_a_switch() {
            let result = parse_ignoring_errors(
                "
              @switch (cond) {
                @case (x()) {X case}
                @if (true) {Foo}
              }
            ",
            );

            let t::Node::SwitchBlock(switch_node) = &result.nodes[0] else {
                panic!("expected a SwitchBlock");
            };
            assert_eq!(
                result
                    .errors
                    .iter()
                    .map(|e| e.msg.as_str())
                    .collect::<Vec<_>>(),
                vec!["@switch block can only contain @case and @default blocks"]
            );
            assert_eq!(
                switch_node
                    .unknown_blocks
                    .iter()
                    .map(|b| b.name.as_str())
                    .collect::<Vec<_>>(),
                vec!["if"]
            );
        }

        #[test]
        fn should_report_if_case_or_default_is_used_outside_of_a_switch_block() {
            expect_parse_error("@case (foo) {}", r"Unrecognized block @case");
            expect_parse_error("@default {}", r"Unrecognized block @default");
        }

        #[test]
        fn should_report_if_a_switch_has_no_parameters() {
            expect_parse_error(
                "
          @switch {
            @case (1) {case}
          }
        ",
                r"@switch block must have exactly one parameter",
            );
        }

        #[test]
        fn should_report_if_a_switch_has_more_than_one_parameter() {
            expect_parse_error(
                "
          @switch (foo; bar) {
            @case (1) {case}
          }
        ",
                r"@switch block must have exactly one parameter",
            );
        }

        #[test]
        fn should_report_if_a_case_has_no_parameters() {
            expect_parse_error(
                "
          @switch (cond) {
            @case {case}
          }
        ",
                r"@case block must have exactly one parameter",
            );
            expect_parse_error(
                "
          @switch (cond) {
            @case (            ) {case}
          }
        ",
                r"@case block must have exactly one parameter",
            );
        }

        #[test]
        fn should_report_if_a_case_has_more_than_one_parameter() {
            expect_parse_error(
                "
          @switch (cond) {
            @case (foo; bar) {case}
          }
        ",
                r"@case block must have exactly one parameter",
            );
        }

        #[test]
        fn should_report_if_a_switch_has_multiple_default_blocks() {
            expect_parse_error(
                "
          @switch (cond) {
            @case (foo) {foo}
            @default {one}
            @default {two}
          }
        ",
                r"@switch block can only have one @default block",
            );
        }

        #[test]
        fn should_report_if_a_default_block_has_parameters() {
            expect_parse_error(
                "
          @switch (cond) {
            @case (foo) {foo}
            @default (bar) {bar}
          }
        ",
                r"@default block cannot have parameters",
            );
        }

        #[test]
        fn should_report_if_in_a_switch_block_a_default_never_block_has_a_body() {
            expect_parse_error(
                "
          @switch (cond) {
            @default never {nope}
          }
        ",
                r#"@default block with "never" parameter cannot have a body"#,
            );
        }

        #[test]
        fn should_report_if_a_switch_fallthrough_case_is_followed_by_a_default_never_block() {
            expect_parse_error(
                "
          @switch (cond) {
            @case (foo)
            @default never;
          }
        ",
                r#"A @case block with no body cannot be followed by a @default block with "never" parameter"#,
            );
        }

        #[test]
        fn should_throw_if_default_never_is_not_the_last_case_in_a_switch_block() {
            expect_parse_error(
                "
          @switch (cond) {
            @default never;
            @case (foo) {foo}
          }
        ",
                r#"@default block with "never" parameter must be the last case in a switch"#,
            );
        }

        #[test]
        fn should_throw_if_a_semicolon_is_missing_after_default_never() {
            expect_parse_error(
                "
          @switch (cond) {
            @default never
          }
        ",
                r#"Incomplete block "default never""#,
            );
        }
    }
}

mod for_loop_blocks {
    use super::*;

    #[test]
    fn should_parse_a_for_loop_block() {
        assert_eq!(
            expect_from_html(
                "
        @for (item of items.foo.bar; track item.id) {
          {{ item }}
        } @empty {
          There were no items in the list.
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["BoundText", " {{ item }} "],
                ["ForLoopBlockEmpty"],
                ["Text", " There were no items in the list. "],
            ])
        );
    }

    #[test]
    fn should_parse_a_for_loop_block_with_optional_parentheses() {
        assert_eq!(
            expect_from_html(
                "
        @for ((item of items.foo.bar); track item.id){
          {{ item }}
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["BoundText", " {{ item }} "],
            ])
        );

        assert_eq!(
            expect_from_html(
                "
        @for ((item of items.foo.bar()); track item.id) {
          {{ item }}
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar()", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["BoundText", " {{ item }} "],
            ])
        );

        assert_eq!(
            expect_from_html(
                "
        @for ((   ( (item of items.foo.bar()) )   ); track item.id) {
          {{ item }}
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar()", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["BoundText", " {{ item }} "],
            ])
        );
    }

    #[test]
    fn should_parse_a_for_loop_block_with_let_parameters() {
        assert_eq!(
            expect_from_html(
                "
        @for (item of items.foo.bar; track item.id; let idx = $index, f = $first, c = $count; let l = $last, ev = $even, od = $odd) {
          {{ item }}
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["Variable", "idx", "$index"],
                ["Variable", "f", "$first"],
                ["Variable", "c", "$count"],
                ["Variable", "l", "$last"],
                ["Variable", "ev", "$even"],
                ["Variable", "od", "$odd"],
                ["BoundText", " {{ item }} "],
            ])
        );
    }

    #[test]
    fn should_parse_a_for_loop_block_with_newlines_in_its_let_parameters() {
        assert_eq!(
            expect_from_html(
                "
        @for (item of items.foo.bar; track item.id; let\nidx = $index,\nf = $first,\nc = $count,\nl = $last,\nev = $even,\nod = $odd) {
          {{ item }}
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["Variable", "idx", "$index"],
                ["Variable", "f", "$first"],
                ["Variable", "c", "$count"],
                ["Variable", "l", "$last"],
                ["Variable", "ev", "$even"],
                ["Variable", "od", "$odd"],
                ["BoundText", " {{ item }} "],
            ])
        );
    }

    #[test]
    fn should_parse_nested_for_loop_blocks() {
        assert_eq!(
            expect_from_html(
                "
        @for (item of items.foo.bar; track item.id) {
          {{ item }}

          <div>
            @for (subitem of item.items; track subitem.id) {<h1>{{subitem}}</h1>}
          </div>
        } @empty {
          There were no items in the list.
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["BoundText", " {{ item }} "],
                ["Element", "div"],
                ["ForLoopBlock", "item.items", "subitem.id"],
                ["Variable", "subitem", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["Element", "h1"],
                ["BoundText", "{{ subitem }}"],
                ["ForLoopBlockEmpty"],
                ["Text", " There were no items in the list. "],
            ])
        );
    }

    #[test]
    fn should_parse_a_for_loop_block_with_a_function_call_in_the_track_expression() {
        assert_eq!(
            expect_from_html(
                "
        @for (item of items.foo.bar; track trackBy(item.id, 123)) {
          {{ item }}
        }
      "
            ),
            json!([
                ["ForLoopBlock", "items.foo.bar", "trackBy(item.id, 123)"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["BoundText", " {{ item }} "],
            ])
        );
    }

    #[test]
    fn should_parse_a_for_loop_block_with_newlines_in_its_expression() {
        let expected_result = json!([
            ["ForLoopBlock", "items.foo.bar", "item.id + foo"],
            ["Variable", "item", "$implicit"],
            ["Variable", "$index", "$index"],
            ["Variable", "$first", "$first"],
            ["Variable", "$last", "$last"],
            ["Variable", "$even", "$even"],
            ["Variable", "$odd", "$odd"],
            ["Variable", "$count", "$count"],
            ["BoundText", "{{ item }}"],
        ]);
        let expected_extra_parens_result = json!([
            ["ForLoopBlock", "items.foo.bar", "(item.id + foo)"],
            ["Variable", "item", "$implicit"],
            ["Variable", "$index", "$index"],
            ["Variable", "$first", "$first"],
            ["Variable", "$last", "$last"],
            ["Variable", "$even", "$even"],
            ["Variable", "$odd", "$odd"],
            ["Variable", "$count", "$count"],
            ["BoundText", "{{ item }}"],
        ]);

        assert_eq!(
            expect_from_html(
                "
        @for (item\nof\nitems.foo.bar; track item.id +\nfoo) {{{ item }}}
      "
            ),
            expected_result
        );
        assert_eq!(
            expect_from_html(
                "
        @for ((item\nof\nitems.foo.bar); track (item.id +\nfoo)) {{{ item }}}
      "
            ),
            expected_extra_parens_result
        );
    }

    #[test]
    fn should_parse_for_loop_block_expression_containing_new_lines() {
        assert_eq!(
            expect_from_html(
                "
        @for (item of [
          { id: 1 },
          { id: 2 }
        ]; track item.id) {
          {{ item }}
        }
      "
            ),
            json!([
                ["ForLoopBlock", "[{id: 1}, {id: 2}]", "item.id"],
                ["Variable", "item", "$implicit"],
                ["Variable", "$index", "$index"],
                ["Variable", "$first", "$first"],
                ["Variable", "$last", "$last"],
                ["Variable", "$even", "$even"],
                ["Variable", "$odd", "$odd"],
                ["Variable", "$count", "$count"],
                ["BoundText", " {{ item }} "],
            ])
        );
    }

    mod validations {
        use super::*;

        #[test]
        fn should_report_if_for_loop_does_not_have_an_expression() {
            expect_parse_error("@for {hello}", r"@for loop does not have an expression");
        }

        #[test]
        fn should_report_if_for_loop_does_not_have_a_tracking_expression() {
            expect_parse_error(
                "@for (a of b) {hello}",
                r#"@for loop must have a "track" expression"#,
            );
            expect_parse_error(
                "@for (a of b; track      ) {hello}",
                r#"@for loop must have a "track" expression"#,
            );
        }

        #[test]
        fn should_report_mismatching_optional_parentheses_around_for_loop_expression() {
            expect_parse_error(
                "@for ((a of b; track c) {hello}",
                r"Unclosed parentheses in expression",
            );
            expect_parse_error(
                "@for ((a of b(); track c) {hello}",
                r"Unexpected end of expression: b\(",
            );
            expect_parse_error(
                "@for (a of b); track c) {hello}",
                r#"Unexpected character "EOF""#,
            );
        }

        #[test]
        fn should_report_unrecognized_for_loop_parameters() {
            expect_parse_error(
                "@for (a of b; foo bar) {hello}",
                r#"Unrecognized @for loop parameter "foo bar""#,
            );
        }

        #[test]
        fn should_report_multiple_track_parameters() {
            expect_parse_error(
                "@for (a of b; track c; track d) {hello}",
                r#"@for loop can only have one "track" expression"#,
            );
        }

        #[test]
        fn should_report_invalid_for_loop_expression() {
            let error_pattern = r#"Cannot parse expression\. @for loop expression must match the pattern "<identifier> of <expression>""#;

            expect_parse_error("@for (//invalid of items) {hello}", error_pattern);
            expect_parse_error("@for (item) {hello}", error_pattern);
            expect_parse_error("@for (item in items) {hello}", error_pattern);
            expect_parse_error("@for (item of    ) {hello}", error_pattern);
        }

        #[test]
        fn should_report_syntax_error_in_for_loop_expression() {
            expect_parse_error(
                "@for (item of items#foo) {hello}",
                r"Unexpected token '#foo'",
            );
        }

        #[test]
        fn should_report_for_loop_with_multiple_empty_blocks() {
            expect_parse_error(
                "
          @for (a of b; track a) {
            Main
          } @empty {
            Empty one
          } @empty {
            Empty two
          }
        ",
                r"@for loop can only have one @empty block",
            );
        }

        #[test]
        fn should_report_empty_block_with_parameters() {
            expect_parse_error(
                "
          @for (a of b; track a) {
            main
          } @empty (foo) {
            empty
          }
        ",
                r"@empty block cannot have parameters",
            );
        }

        #[test]
        fn should_content_between_for_and_empty_blocks() {
            expect_parse_error(
                "
          @for (a of b; track a) {
            main
          } <div></div> @empty {
            empty
          }
        ",
                r"@empty block can only be used after an @for block",
            );
        }

        #[test]
        fn should_report_an_empty_block_used_without_a_for_loop_block() {
            expect_parse_error(
                "@empty {hello}",
                r"@empty block can only be used after an @for block",
            );
        }

        #[test]
        fn should_report_a_pipe_in_a_track_expression() {
            expect_parse_error(
                "@for (item of items; track item.id | json) {}",
                r"Cannot use pipes in track expressions",
            );
        }

        #[test]
        fn should_report_an_empty_let_parameter() {
            expect_parse_error(
                "@for (item of items.foo.bar; track item.id; let ) {}",
                r#"Invalid @for loop "let" parameter. Parameter should match the pattern "<name> = <variable name>""#,
            );
        }

        #[test]
        fn should_report_an_invalid_let_parameter() {
            expect_parse_error(
                "@for (item of items.foo.bar; track item.id; let i = $index, $odd) {}",
                r#"Invalid @for loop "let" parameter\. Parameter should match the pattern "<name> = <variable name>""#,
            );
        }

        #[test]
        fn should_an_unknown_variable_in_a_let_parameter() {
            expect_parse_error(
                "@for (item of items.foo.bar; track item.id; let foo = $foo) {}",
                r#"Unknown "let" parameter variable "\$foo"\. The allowed variables are:"#,
            );
        }

        #[test]
        fn should_report_duplicate_let_parameter_variables() {
            expect_parse_error(
                "@for (item of items.foo.bar; track item.id; let i = $index, f = $first, i = $index) {}",
                r#"Duplicate "let" parameter variable "\$index""#,
            );
            expect_parse_error(
                "@for (item of items.foo.bar; track item.id; let $index = $index) {}",
                r#"Duplicate "let" parameter variable "\$index""#,
            );
        }

        #[test]
        fn should_report_an_item_name_that_conflicts_with_the_implicit_context_variables() {
            for var_name in ["$index", "$count", "$first", "$last", "$even", "$odd"] {
                expect_parse_error(
                    &format!("@for ({var_name} of items; track $index) {{}}"),
                    r"@for loop item name cannot be one of \$index, \$first, \$last, \$even, \$odd, \$count",
                );
            }
        }

        #[test]
        fn should_report_a_context_variable_alias_that_is_the_same_as_the_variable_name() {
            expect_parse_error(
                "@for (item of items; let item = $index; track $index) {}",
                r#"Invalid @for loop "let" parameter. Variable cannot be called "item""#,
            );
        }
    }
}

mod if_blocks {
    use super::*;

    #[test]
    fn should_parse_an_if_block() {
        assert_eq!(
            expect_from_html(
                "
        @if (cond.expr; as foo) {
          Main case was true!
        } @else if (other.expr) {
          Extra case was true!
        } @else {
          False case!
        }
        "
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "cond.expr"],
                ["Variable", "foo", "foo"],
                ["Text", " Main case was true! "],
                ["IfBlockBranch", "other.expr"],
                ["Text", " Extra case was true! "],
                ["IfBlockBranch", null],
                ["Text", " False case! "],
            ])
        );
    }

    #[test]
    fn should_parse_an_if_block_with_optional_parentheses() {
        assert_eq!(
            expect_from_html(
                "
        @if ((cond.expr)) {
          Main case was true!
        } @else if ((other.expr)) {
          Extra case was true!
        } @else {
          False case!
        }
        "
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "(cond.expr)"],
                ["Text", " Main case was true! "],
                ["IfBlockBranch", "(other.expr)"],
                ["Text", " Extra case was true! "],
                ["IfBlockBranch", null],
                ["Text", " False case! "],
            ])
        );
    }

    #[test]
    fn should_parse_nested_if_blocks() {
        assert_eq!(
            expect_from_html(
                "
        @if (a) {
          @if (a1) {
            a1
          } @else {
            b1
          }
        }
        @else if (b) {
          b
        } @else {
          @if (c1) {
            c1
          } @else if (c2) {
            c2
          } @else {
            c3
          }
        }
        "
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "a"],
                ["IfBlock"],
                ["IfBlockBranch", "a1"],
                ["Text", " a1 "],
                ["IfBlockBranch", null],
                ["Text", " b1 "],
                ["IfBlockBranch", "b"],
                ["Text", " b "],
                ["IfBlockBranch", null],
                ["IfBlock"],
                ["IfBlockBranch", "c1"],
                ["Text", " c1 "],
                ["IfBlockBranch", "c2"],
                ["Text", " c2 "],
                ["IfBlockBranch", null],
                ["Text", " c3 "],
            ])
        );
    }

    #[test]
    fn should_parse_an_else_if_block_with_multiple_spaces() {
        assert_eq!(
            expect_from_html(
                "
        @if (cond.expr; as foo) {
          Main case was true!
        } @else        if (other.expr) {
          Other case was true!
        }
        "
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "cond.expr"],
                ["Variable", "foo", "foo"],
                ["Text", " Main case was true! "],
                ["IfBlockBranch", "other.expr"],
                ["Text", " Other case was true! "],
            ])
        );
    }

    #[test]
    fn should_parse_an_else_if_block_with_a_tab_between_else_and_if() {
        assert_eq!(
            expect_from_html(
                "
        @if (cond.expr; as foo) {
          Main case was true!
        } @else\tif (other.expr) {
          Other case was true!
        }
        "
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "cond.expr"],
                ["Variable", "foo", "foo"],
                ["Text", " Main case was true! "],
                ["IfBlockBranch", "other.expr"],
                ["Text", " Other case was true! "],
            ])
        );
    }

    #[test]
    fn should_parse_an_if_block_containing_comments_between_the_branches() {
        assert_eq!(
            expect_from_html(
                "
        @if (cond.expr; as foo) {
          Main case was true!
        }
        <!-- Extra case -->
        @else if (other.expr) {
          Extra case was true!
        }
        <!-- False case -->
        @else {
          False case!
        }
        "
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "cond.expr"],
                ["Variable", "foo", "foo"],
                ["Text", " Main case was true! "],
                ["IfBlockBranch", "other.expr"],
                ["Text", " Extra case was true! "],
                ["IfBlockBranch", null],
                ["Text", " False case! "],
            ])
        );
    }

    #[test]
    fn should_parse_an_else_if_block_with_an_aliased_expression() {
        assert_eq!(
            expect_from_html(
                "
        @if (cond.expr; as foo) {
          Main case was true!
        } @else if (other.expr; as bar) {
          Other case was true!
        }
        "
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "cond.expr"],
                ["Variable", "foo", "foo"],
                ["Text", " Main case was true! "],
                ["IfBlockBranch", "other.expr"],
                ["Variable", "bar", "bar"],
                ["Text", " Other case was true! "],
            ])
        );
    }

    mod validations {
        use super::*;

        #[test]
        fn should_report_an_if_block_without_a_condition() {
            expect_parse_error(
                "
          @if {hello}
        ",
                r"Conditional block does not have an expression",
            );
            expect_parse_error(
                "
          @if (      ) {hello}
        ",
                r"Conditional block does not have an expression",
            );
        }

        #[test]
        fn should_report_an_unknown_parameter_in_an_if_block() {
            expect_parse_error(
                "
          @if (foo; bar) {hello}
        ",
                r#"Unrecognized conditional parameter "bar""#,
            );
        }

        #[test]
        fn should_report_an_unknown_parameter_in_an_else_if_block() {
            expect_parse_error(
                "
          @if (foo) {hello} @else if (bar; baz) {goodbye}
        ",
                r#"Unrecognized conditional parameter "baz""#,
            );
        }

        #[test]
        fn should_report_an_if_block_that_has_multiple_as_expressions() {
            expect_parse_error(
                "
          @if (foo; as foo; as bar) {hello}
        ",
                r#"Conditional can only have one "as" expression"#,
            );
        }

        #[test]
        fn should_report_an_else_if_block_with_a_newline_in_the_name() {
            expect_parse_error(
                "
          @if (foo) {hello} @else\nif (bar) {goodbye}
        ",
                r"Unrecognized block @else\nif",
            );
        }

        #[test]
        fn should_report_an_else_if_block_used_without_an_if_block() {
            expect_parse_error(
                "@else if (foo) {hello}",
                r"@else if block can only be used after an @if or @else if block",
            );
        }

        #[test]
        fn should_report_an_else_block_used_without_an_if_block() {
            expect_parse_error(
                "@else (foo) {hello}",
                r"@else block can only be used after an @if or @else if block",
            );
        }

        #[test]
        fn should_report_content_between_an_if_and_else_if_block() {
            expect_parse_error(
                "@if (foo) {hello} <div></div> @else if (bar) {goodbye}",
                r"@else if block can only be used after an @if or @else if block",
            );
        }

        #[test]
        fn should_report_content_between_an_if_and_else_block() {
            expect_parse_error(
                "@if (foo) {hello} <div></div> @else {goodbye}",
                r"@else block can only be used after an @if or @else if block",
            );
        }

        #[test]
        fn should_report_an_else_block_with_parameters() {
            expect_parse_error(
                "
          @if (foo) {hello} @else (bar) {goodbye}
        ",
                r"@else block cannot have parameters",
            );
        }

        #[test]
        fn should_report_a_conditional_with_multiple_else_blocks() {
            expect_parse_error(
                "
          @if (foo) {hello} @else {goodbye} @else {goodbye again}
        ",
                r"Conditional can only have one @else block",
            );
        }

        #[test]
        fn should_report_an_else_if_block_after_an_else_block() {
            expect_parse_error(
                "
          @if (foo) {hello} @else {goodbye} @else (if bar) {goodbye again}
        ",
                r"@else block must be last inside the conditional",
            );
        }

        #[test]
        fn should_throw_if_as_expression_is_not_a_valid_identifier() {
            expect_parse_error(
                "
          @if (foo; as foo && bar) {hello}
        ",
                r#""as" expression must be a valid JavaScript identifier"#,
            );
        }

        #[test]
        fn should_report_consecutive_if_statements_without_a_block_in_between() {
            expect_parse_error(
                "
          @if (foo) @if (bar) {hello}
        ",
                r#"Incomplete block "if""#,
            );
        }
    }
}

mod let_declarations {
    use super::*;

    #[test]
    fn should_parse_a_let_declaration() {
        assert_eq!(
            expect_from_html("@let foo = 123 + 456;"),
            json!([["LetDeclaration", "foo", "123 + 456"]])
        );
    }

    #[test]
    fn should_report_syntax_errors_in_the_let_declaration_value() {
        expect_parse_error(
            "@let foo = {one: 1;",
            r"Parser Error: Missing expected } at the end of the expression \[\{one: 1]",
        );
    }

    #[test]
    fn should_report_a_let_declaration_with_no_value() {
        expect_parse_error("@let foo =  ;", r"@let declaration value cannot be empty");
    }

    #[test]
    fn should_produce_a_text_node_when_let_is_used_inside_ng_non_bindable() {
        assert_eq!(
            expect_from_html("<div ngNonBindable>@let foo = 123;</div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Text", "@let foo = 123;"],
            ])
        );
    }
}

/// Upstream `expectSelectorless(html, ignoreError)` of the `component nodes` and `directives`
/// describes.
fn expect_selectorless(html: &str) -> serde_json::Value {
    super::expect_from_html_with(html, false, true)
}

/// Upstream `parseSelectorless(html)` expected to throw an error matching `pattern`.
#[track_caller]
fn expect_selectorless_parse_error(html: &str, pattern: &str) {
    super::expect_parse_error_with(
        html,
        ParseR3Options {
            selectorless_enabled: true,
            ..Default::default()
        },
        pattern,
    );
}

mod component_nodes {
    use super::*;

    #[test]
    fn should_parse_a_simple_component_node() {
        assert_eq!(
            expect_selectorless("<MyComp>Hello</MyComp>"),
            json!([["Component", "MyComp", null, "MyComp"], ["Text", "Hello"]])
        );
    }

    #[test]
    fn should_parse_a_component_node_with_a_tag_name() {
        assert_eq!(
            expect_selectorless("<MyComp:button>Hello</MyComp:button>"),
            json!([
                ["Component", "MyComp", "button", "MyComp:button"],
                ["Text", "Hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_component_tag_nested_within_other_markup() {
        assert_eq!(
            expect_selectorless(
                "@if (expr) {<div>Hello: <MyComp><span><OtherComp/></span></MyComp></div>}"
            ),
            json!([
                ["IfBlock"],
                ["IfBlockBranch", "expr"],
                ["Element", "div"],
                ["Text", "Hello: "],
                ["Component", "MyComp", null, "MyComp"],
                ["Element", "span"],
                ["Component", "OtherComp", null, "OtherComp", "#selfClosing"],
            ])
        );
    }

    #[test]
    fn should_parse_a_component_node_with_attributes_and_directives() {
        assert_eq!(
            expect_selectorless(
                "<MyComp before=\"foo\" @Dir middle @OtherDir([a]=\"a\" (b)=\"b()\") after=\"123\">Hello</MyComp>"
            ),
            json!([
                ["Component", "MyComp", null, "MyComp"],
                ["TextAttribute", "before", "foo"],
                ["TextAttribute", "middle", ""],
                ["TextAttribute", "after", "123"],
                ["Directive", "Dir"],
                ["Directive", "OtherDir"],
                ["BoundAttribute", 0, "a", "a"],
                ["BoundEvent", 0, "b", null, "b()"],
                ["Text", "Hello"],
            ])
        );
    }

    #[test]
    fn should_parse_a_component_node_with_directives() {
        assert_eq!(
            expect_selectorless("<MyComp *ngIf=\"expr\">Hello</MyComp>"),
            json!([
                ["Template"],
                ["BoundAttribute", 0, "ngIf", "expr"],
                ["Component", "MyComp", null, "MyComp"],
                ["Text", "Hello"],
            ])
        );
    }

    #[test]
    fn should_not_pick_up_attributes_from_directives_when_using_syntax() {
        assert_eq!(
            expect_selectorless(
                "<MyComp *ngIf=\"true\" @Dir(static=\"1\" [bound]=\"expr\" (event)=\"fn()\")/>"
            ),
            json!([
                ["Template"],
                ["BoundAttribute", 0, "ngIf", "true"],
                ["Component", "MyComp", null, "MyComp", "#selfClosing"],
                ["Directive", "Dir"],
                ["TextAttribute", "static", "1"],
                ["BoundAttribute", 0, "bound", "expr"],
                ["BoundEvent", 0, "event", null, "fn()"],
            ])
        );
    }

    #[test]
    fn should_treat_components_as_elements_inside_ng_non_bindable() {
        assert_eq!(
            expect_selectorless(
                "<div ngNonBindable><MyComp foo=\"bar\" @Dir(some=\"attr\")></MyComp></div>"
            ),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Element", "MyComp"],
                ["TextAttribute", "foo", "bar"],
            ])
        );
    }

    #[test]
    fn should_not_allow_a_selectorless_component_with_an_unsupported_tag_name() {
        let unsupported_tags = [
            "link",
            "style",
            "script",
            "ng-template",
            "ng-container",
            "ng-content",
        ];

        for name in unsupported_tags {
            expect_selectorless_parse_error(
                &format!("<MyComp:{name}></MyComp:{name}>"),
                &format!("Tag name \"{name}\" cannot be used as a component tag"),
            );
        }
    }
}

mod directives {
    use super::super::bt;
    use super::*;
    use ng_template_parser::expression_parser::BindingType;

    #[test]
    fn should_parse_a_directive_with_no_attributes() {
        assert_eq!(
            expect_selectorless("<div @Dir></div>"),
            json!([["Element", "div"], ["Directive", "Dir"]])
        );
    }

    #[test]
    fn should_parse_a_directive_with_attributes() {
        assert_eq!(
            expect_selectorless("<div @Dir(a=\"1\" [b]=\"two\" (c)=\"c()\" [(d)]=\"d\")></div>"),
            json!([
                ["Element", "div"],
                ["Directive", "Dir"],
                ["TextAttribute", "a", "1"],
                ["BoundAttribute", 0, "b", "two"],
                ["BoundAttribute", bt(BindingType::TwoWay), "d", "d"],
                ["BoundEvent", 0, "c", null, "c()"],
                ["BoundEvent", 2, "dChange", null, "d"],
            ])
        );
    }

    #[test]
    fn should_parse_a_directive_mixed_with_other_attributes() {
        assert_eq!(
            expect_selectorless(
                "<div before=\"foo\" @Dir middle @OtherDir([a]=\"a\" (b)=\"b()\") after=\"123\"></div>"
            ),
            json!([
                ["Element", "div"],
                ["TextAttribute", "before", "foo"],
                ["TextAttribute", "middle", ""],
                ["TextAttribute", "after", "123"],
                ["Directive", "Dir"],
                ["Directive", "OtherDir"],
                ["BoundAttribute", 0, "a", "a"],
                ["BoundEvent", 0, "b", null, "b()"],
            ])
        );
    }

    #[test]
    fn should_remove_directives_inside_ng_non_bindable() {
        assert_eq!(
            expect_selectorless(
                "<div ngNonBindable><span @EmptyDir @WithAttrs(foo=\"123\" [bar]=\"321\")></span></div>"
            ),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Element", "span"],
            ])
        );
    }

    #[test]
    fn should_pick_up_attributes_from_selectorless_directives_when_using_syntax() {
        assert_eq!(
            expect_selectorless(
                "<div *ngIf=\"true\" @Dir(static=\"1\" [bound]=\"expr\" (event)=\"fn()\")></div>"
            ),
            json!([
                ["Template"],
                ["BoundAttribute", 0, "ngIf", "true"],
                ["Element", "div"],
                ["Directive", "Dir"],
                ["TextAttribute", "static", "1"],
                ["BoundAttribute", 0, "bound", "expr"],
                ["BoundEvent", 0, "event", null, "fn()"],
            ])
        );
    }

    mod validations {
        use super::*;

        #[test]
        fn should_not_allow_syntax_inside_directives() {
            expect_selectorless_parse_error(
                "<div @Dir(*ngIf=\"true\")></div>",
                r#"Shorthand template syntax "\*ngIf" is not supported inside a directive context"#,
            );
        }

        #[test]
        fn should_not_allow_ng_project_as_inside_directive_syntax() {
            expect_selectorless_parse_error(
                "<div @Dir(ngProjectAs=\"foo\")></div>",
                r#"Attribute "ngProjectAs" is not supported in a directive context"#,
            );
        }

        #[test]
        fn should_not_allow_ng_non_bindable_inside_directive_syntax() {
            expect_selectorless_parse_error(
                "<div @Dir(ngNonBindable)></div>",
                r#"Attribute "ngNonBindable" is not supported in a directive context"#,
            );
        }

        #[test]
        fn should_not_allow_the_same_directive_to_be_applied_multiple_times() {
            expect_selectorless_parse_error(
                "<div @One @Two @One(input=\"123\")></div>",
                r#"Cannot apply directive "One" multiple times on the same element"#,
            );
        }

        #[test]
        fn should_not_allow_class_bindings_inside_directives() {
            expect_selectorless_parse_error(
                "<div @Dir([class.foo]=\"expr\")></div>",
                r"Binding is not supported in a directive context",
            );
        }

        #[test]
        fn should_not_allow_style_bindings_inside_directives() {
            expect_selectorless_parse_error(
                "<div @Dir([style.foo]=\"expr\")></div>",
                r"Binding is not supported in a directive context",
            );
        }

        #[test]
        fn should_not_allow_attribute_bindings_inside_directives() {
            expect_selectorless_parse_error(
                "<div @Dir([attr.foo]=\"expr\")></div>",
                r"Binding is not supported in a directive context",
            );
        }

        #[test]
        fn should_not_allow_animation_bindings_inside_directives() {
            expect_selectorless_parse_error(
                "<div @Dir([@animation]=\"expr\")></div>",
                r"Binding is not supported in a directive context",
            );
        }

        #[test]
        fn should_not_allow_named_references() {
            let pattern = r"Cannot specify a value for a local reference in this context";
            expect_selectorless_parse_error("<MyComp #foo=\"bar\"/>", pattern);
            expect_selectorless_parse_error("<div @Dir(#foo=\"bar\")></div>", pattern);
        }

        #[test]
        fn should_not_allow_duplicate_references() {
            let pattern = r"Duplicate reference names are not allowed";
            expect_selectorless_parse_error("<MyComp #foo #foo/>", pattern);
            expect_selectorless_parse_error("<div @Dir(#foo #foo)></div>", pattern);
        }
    }
}

#[test]
fn should_report_an_error_for_attribute_bindings_on_ng_container() {
    let template = "<ng-container [attr.title]=\"'test'\"></ng-container>";
    let errors = parse_ignoring_errors(template).errors;
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].msg,
        "Attribute bindings are not supported on ng-container. Use property bindings instead."
    );
}

#[test]
fn should_not_report_an_error_on_non_attr_bindings_on_ng_container() {
    let template = "<ng-container *ngIf\"test\" [ngTemplateOutlet]=\"foo\"></ng-container>";
    let errors = parse_ignoring_errors(template).errors;
    assert_eq!(errors.len(), 0);
}

mod content_blocks {
    use super::*;

    #[test]
    fn should_parse_a_valid_content_block() {
        assert_eq!(
            expect_from_html(
                "
        @content(icon) {
          <span>Icon content</span>
        }
      "
            ),
            json!([
                ["ContentBlock", "icon"],
                ["Element", "span"],
                ["Text", "Icon content"],
            ])
        );
    }

    #[test]
    fn should_error_on_invalid_name() {
        expect_parse_error(
            "@content(inv-alid) {}",
            r"@content name must be a valid JavaScript identifier",
        );
    }

    #[test]
    fn should_error_if_content_block_has_missing_parameter() {
        expect_parse_error(
            "@content {}",
            r"@content block must have one or two parameters",
        );
    }

    #[test]
    fn should_error_if_content_block_has_multiple_parameters() {
        expect_parse_error(
            "@content(icon, text) {}",
            r"@content block must have exactly one name parameter",
        );
    }

    #[test]
    fn should_parse_a_valid_content_block_with_variables() {
        assert_eq!(
            expect_from_html(
                "
        @content(icon; let a, b) {
          <span>Icon content</span>
        }
      "
            ),
            json!([
                ["ContentBlock", "icon"],
                ["Variable", "a", ""],
                ["Variable", "b", ""],
                ["Element", "span"],
                ["Text", "Icon content"],
            ])
        );
    }

    #[test]
    fn should_error_if_a_variable_is_assigned_a_value() {
        expect_parse_error(
            "@content(icon; let a = 123) {}",
            r"@content block variables cannot be assigned a value",
        );
        expect_parse_error(
            "@content(icon; let a, b = something) {}",
            r"@content block variables cannot be assigned a value",
        );
    }

    #[test]
    fn should_error_on_invalid_variable_name() {
        expect_parse_error(
            "@content(icon; let inv-alid) {}",
            r#"Variable name "inv-alid" must be a valid JavaScript identifier"#,
        );
        expect_parse_error(
            "@content(icon; let a, inv-alid) {}",
            r#"Variable name "inv-alid" must be a valid JavaScript identifier"#,
        );
    }
}
