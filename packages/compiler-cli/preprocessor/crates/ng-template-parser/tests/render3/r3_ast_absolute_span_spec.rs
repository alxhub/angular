//! Port of `packages/compiler/test/render3/r3_ast_absolute_span_spec.ts`
//! (describe 'expression AST absolute source spans').

use crate::util_expression::{assert_contains, humanize_expression_source};
use crate::view_util::{parse_r3, parse_r3_opts, ParseR3Options};

/// it("should handle comment in interpolation")
#[test]
fn should_handle_comment_in_interpolation() {
    assert_contains(
        &humanize_expression_source(
            &parse_r3_opts(
                "{{foo // comment}}",
                ParseR3Options {
                    preserve_whitespaces: true,
                    ..Default::default()
                },
            )
            .nodes,
        ),
        "foo",
        (2, 5),
    );
}

/// it("should handle whitespace in interpolation")
#[test]
fn should_handle_whitespace_in_interpolation() {
    assert_contains(
        &humanize_expression_source(
            &parse_r3_opts(
                "{{  foo  }}",
                ParseR3Options {
                    preserve_whitespaces: true,
                    ..Default::default()
                },
            )
            .nodes,
        ),
        "foo",
        (4, 7),
    );
}

/// it("should handle whitespace and comment in interpolation")
#[test]
fn should_handle_whitespace_and_comment_in_interpolation() {
    assert_contains(
        &humanize_expression_source(
            &parse_r3_opts(
                "{{  foo // comment  }}",
                ParseR3Options {
                    preserve_whitespaces: true,
                    ..Default::default()
                },
            )
            .nodes,
        ),
        "foo",
        (4, 7),
    );
}

/// it("should handle comment in an action binding")
#[test]
fn should_handle_comment_in_an_action_binding() {
    assert_contains(
        &humanize_expression_source(
            &parse_r3_opts(
                "<button (click)=\"foo = true // comment\">Save</button>",
                ParseR3Options {
                    preserve_whitespaces: true,
                    ..Default::default()
                },
            )
            .nodes,
        ),
        "foo = true",
        (17, 27),
    );
}

/// it("should provide absolute offsets with arbitrary whitespace")
#[test]
fn should_provide_absolute_offsets_with_arbitrary_whitespace() {
    assert_contains(
        &humanize_expression_source(
            &parse_r3_opts(
                "<div>\n  \n{{foo}}</div>",
                ParseR3Options {
                    preserve_whitespaces: true,
                    ..Default::default()
                },
            )
            .nodes,
        ),
        "\n  \n{{ foo }}",
        (5, 16),
    );
}

/// it("should provide absolute offsets of an expression in a bound text")
#[test]
fn should_provide_absolute_offsets_of_an_expression_in_a_bound_text() {
    assert_contains(
        &humanize_expression_source(&parse_r3("<div>{{foo}}</div>").nodes),
        "{{ foo }}",
        (5, 12),
    );
}

/// it("should provide absolute offsets of an expression in a bound event")
#[test]
fn should_provide_absolute_offsets_of_an_expression_in_a_bound_event() {
    assert_contains(
        &humanize_expression_source(&parse_r3("<div (click)=\"foo();bar();\"></div>").nodes),
        "foo(); bar();",
        (14, 26),
    );
    assert_contains(
        &humanize_expression_source(&parse_r3("<div on-click=\"foo();bar();\"></div>").nodes),
        "foo(); bar();",
        (15, 27),
    );
}

/// it("should provide absolute offsets of an expression in a bound attribute")
#[test]
fn should_provide_absolute_offsets_of_an_expression_in_a_bound_attribute() {
    assert_contains(
        &humanize_expression_source(
            &parse_r3("<input [disabled]=\"condition ? true : false\" />").nodes,
        ),
        "condition ? true : false",
        (19, 43),
    );
    assert_contains(
        &humanize_expression_source(
            &parse_r3("<input bind-disabled=\"condition ? true : false\" />").nodes,
        ),
        "condition ? true : false",
        (22, 46),
    );
}

/// it("should provide absolute offsets of an expression in a template attribute")
#[test]
fn should_provide_absolute_offsets_of_an_expression_in_a_template_attribute() {
    assert_contains(
        &humanize_expression_source(&parse_r3("<div *ngIf=\"value | async\"></div>").nodes),
        "(value | async)",
        (12, 25),
    );
}

mod binary_expression {
    use super::*;
    /// it("should provide absolute offsets of a binary expression")
    #[test]
    fn should_provide_absolute_offsets_of_a_binary_expression() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{1 + 2}}<div>").nodes),
            "1 + 2",
            (7, 12),
        );
    }

    /// it("should provide absolute offsets of expressions in a binary expression")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_binary_expression() {
        {
            let spans = humanize_expression_source(&parse_r3("<div>{{1 + 2}}<div>").nodes);
            assert_contains(&spans, "1", (7, 8));
            assert_contains(&spans, "2", (11, 12));
        }
    }
}

mod conditional {
    use super::*;
    /// it("should provide absolute offsets of a conditional")
    #[test]
    fn should_provide_absolute_offsets_of_a_conditional() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{bool ? 1 : 0}}<div>").nodes),
            "bool ? 1 : 0",
            (7, 19),
        );
    }

    /// it("should provide absolute offsets of expressions in a conditional")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_conditional() {
        {
            let spans = humanize_expression_source(&parse_r3("<div>{{bool ? 1 : 0}}<div>").nodes);
            assert_contains(&spans, "bool", (7, 11));
            assert_contains(&spans, "1", (14, 15));
            assert_contains(&spans, "0", (18, 19));
        }
    }
}

mod chain {
    use super::*;
    /// it("should provide absolute offsets of a chain")
    #[test]
    fn should_provide_absolute_offsets_of_a_chain() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div (click)=\"a(); b();\"><div>").nodes),
            "a(); b();",
            (14, 23),
        );
    }

    /// it("should provide absolute offsets of expressions in a chain")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_chain() {
        {
            let spans =
                humanize_expression_source(&parse_r3("<div (click)=\"a(); b();\"><div>").nodes);
            assert_contains(&spans, "a()", (14, 17));
            assert_contains(&spans, "b()", (19, 22));
        }
    }
}

mod function_call {
    use super::*;
    /// it("should provide absolute offsets of a function call")
    #[test]
    fn should_provide_absolute_offsets_of_a_function_call() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{fn()()}}<div>").nodes),
            "fn()()",
            (7, 13),
        );
    }

    /// it("should provide absolute offsets of expressions in a function call")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_function_call() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{fn()(param)}}<div>").nodes),
            "param",
            (12, 17),
        );
    }
}

/// it("should provide absolute offsets of an implicit receiver")
#[test]
fn should_provide_absolute_offsets_of_an_implicit_receiver() {
    assert_contains(
        &humanize_expression_source(&parse_r3("<div>{{a.b}}<div>").nodes),
        "",
        (7, 7),
    );
}

mod interpolation {
    use super::*;
    /// it("should provide absolute offsets of an interpolation")
    #[test]
    fn should_provide_absolute_offsets_of_an_interpolation() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{1 + foo.length}}<div>").nodes),
            "{{ 1 + foo.length }}",
            (5, 23),
        );
    }

    /// it("should provide absolute offsets of expressions in an interpolation")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_an_interpolation() {
        {
            let spans = humanize_expression_source(&parse_r3("<div>{{1 + 2}}<div>").nodes);
            assert_contains(&spans, "1", (7, 8));
            assert_contains(&spans, "2", (11, 12));
        }
    }

    /// it("should handle HTML entity before interpolation")
    #[test]
    fn should_handle_html_entity_before_interpolation() {
        {
            let spans = humanize_expression_source(&parse_r3("&nbsp;{{abc}}").nodes);
            assert_contains(&spans, "abc", (8, 11));
        }
    }

    /// it("should handle many HTML entities and many interpolations")
    #[test]
    fn should_handle_many_html_entities_and_many_interpolations() {
        {
            let spans = humanize_expression_source(
                &parse_r3("&quot;{{abc}}&quot;{{def}}&nbsp;{{ghi}}").nodes,
            );
            assert_contains(&spans, "abc", (8, 11));
            assert_contains(&spans, "def", (21, 24));
            assert_contains(&spans, "ghi", (34, 37));
        }
    }

    /// it("should handle interpolation in attribute")
    #[test]
    fn should_handle_interpolation_in_attribute() {
        {
            let spans = humanize_expression_source(&parse_r3("<div class=\"{{abc}}\"><div>").nodes);
            assert_contains(&spans, "abc", (14, 17));
        }
    }

    /// it("should handle interpolation preceded by HTML entity in attribute")
    #[test]
    fn should_handle_interpolation_preceded_by_html_entity_in_attribute() {
        {
            let spans =
                humanize_expression_source(&parse_r3("<div class=\"&nbsp;{{abc}}\"><div>").nodes);
            assert_contains(&spans, "abc", (20, 23));
        }
    }

    /// it("should handle many interpolation with HTML entities in attribute")
    #[test]
    fn should_handle_many_interpolation_with_html_entities_in_attribute() {
        {
            let spans = humanize_expression_source(
                &parse_r3("<div class=\"&quot;{{abc}}&quot;&nbsp;{{def}}\"><div>").nodes,
            );
            assert_contains(&spans, "abc", (20, 23));
            assert_contains(&spans, "def", (39, 42));
        }
    }
}

mod keyed_read {
    use super::*;
    /// it("should provide absolute offsets of a keyed read")
    #[test]
    fn should_provide_absolute_offsets_of_a_keyed_read() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{obj[key]}}<div>").nodes),
            "obj[key]",
            (7, 15),
        );
    }

    /// it("should provide absolute offsets of expressions in a keyed read")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_keyed_read() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{obj[key]}}<div>").nodes),
            "key",
            (11, 14),
        );
    }
}

mod keyed_write {
    use super::*;
    /// it("should provide absolute offsets of a keyed write")
    #[test]
    fn should_provide_absolute_offsets_of_a_keyed_write() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{obj[key] = 0}}<div>").nodes),
            "obj[key] = 0",
            (7, 19),
        );
    }

    /// it("should provide absolute offsets of expressions in a keyed write")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_keyed_write() {
        {
            let spans = humanize_expression_source(&parse_r3("<div>{{obj[key] = 0}}<div>").nodes);
            assert_contains(&spans, "key", (11, 14));
            assert_contains(&spans, "0", (18, 19));
        }
    }
}

/// it("should provide absolute offsets of a literal primitive")
#[test]
fn should_provide_absolute_offsets_of_a_literal_primitive() {
    assert_contains(
        &humanize_expression_source(&parse_r3("<div>{{100}}<div>").nodes),
        "100",
        (7, 10),
    );
}

mod literal_array {
    use super::*;
    /// it("should provide absolute offsets of a literal array")
    #[test]
    fn should_provide_absolute_offsets_of_a_literal_array() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{[0, 1, 2]}}<div>").nodes),
            "[0, 1, 2]",
            (7, 16),
        );
    }

    /// it("should provide absolute offsets of expressions in a literal array")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_literal_array() {
        {
            let spans = humanize_expression_source(&parse_r3("<div>{{[0, 1, 2]}}<div>").nodes);
            assert_contains(&spans, "0", (8, 9));
            assert_contains(&spans, "1", (11, 12));
            assert_contains(&spans, "2", (14, 15));
        }
    }
}

mod literal_map {
    use super::*;
    /// it("should provide absolute offsets of a literal map")
    #[test]
    fn should_provide_absolute_offsets_of_a_literal_map() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{ {a: 0} }}<div>").nodes),
            "{a: 0}",
            (8, 14),
        );
    }

    /// it("should provide absolute offsets of expressions in a literal map")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_literal_map() {
        {
            let spans = humanize_expression_source(&parse_r3("<div>{{ {a: 0} }}<div>").nodes);
            assert_contains(&spans, "0", (12, 13));
        }
    }
}

mod method_call {
    use super::*;
    /// it("should provide absolute offsets of a method call")
    #[test]
    fn should_provide_absolute_offsets_of_a_method_call() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{method()}}</div>").nodes),
            "method()",
            (7, 15),
        );
    }

    /// it("should provide absolute offsets of expressions in a method call")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_method_call() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{method(param)}}<div>").nodes),
            "param",
            (14, 19),
        );
    }
}

mod non_null_assert {
    use super::*;
    /// it("should provide absolute offsets of a non-null assert")
    #[test]
    fn should_provide_absolute_offsets_of_a_non_null_assert() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop!}}</div>").nodes),
            "prop!",
            (7, 12),
        );
    }

    /// it("should provide absolute offsets of expressions in a non-null assert")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_non_null_assert() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop!}}<div>").nodes),
            "prop",
            (7, 11),
        );
    }
}

mod pipe {
    use super::*;
    /// it("should provide absolute offsets of a pipe")
    #[test]
    fn should_provide_absolute_offsets_of_a_pipe() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop | pipe}}<div>").nodes),
            "(prop | pipe)",
            (7, 18),
        );
    }

    /// it("should provide absolute offsets expressions in a pipe")
    #[test]
    fn should_provide_absolute_offsets_expressions_in_a_pipe() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop | pipe}}<div>").nodes),
            "prop",
            (7, 11),
        );
    }
}

mod property_read {
    use super::*;
    /// it("should provide absolute offsets of a property read")
    #[test]
    fn should_provide_absolute_offsets_of_a_property_read() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop.obj}}<div>").nodes),
            "prop.obj",
            (7, 15),
        );
    }

    /// it("should provide absolute offsets of expressions in a property read")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_property_read() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop.obj}}<div>").nodes),
            "prop",
            (7, 11),
        );
    }
}

mod property_write {
    use super::*;
    /// it("should provide absolute offsets of a property write")
    #[test]
    fn should_provide_absolute_offsets_of_a_property_write() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div (click)=\"prop = 0\"></div>").nodes),
            "prop = 0",
            (14, 22),
        );
    }

    /// it("should provide absolute offsets of an accessed property write")
    #[test]
    fn should_provide_absolute_offsets_of_an_accessed_property_write() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div (click)=\"prop.inner = 0\"></div>").nodes),
            "prop.inner = 0",
            (14, 28),
        );
    }

    /// it("should provide absolute offsets of expressions in a property write")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_property_write() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div (click)=\"prop = 0\"></div>").nodes),
            "0",
            (21, 22),
        );
    }
}

mod not_prefix {
    use super::*;
    /// it("should provide absolute offsets of a \"not\" prefix")
    #[test]
    fn should_provide_absolute_offsets_of_a_not_prefix() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{!prop}}</div>").nodes),
            "!prop",
            (7, 12),
        );
    }

    /// it("should provide absolute offsets of expressions in a \"not\" prefix")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_a_not_prefix() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{!prop}}<div>").nodes),
            "prop",
            (8, 12),
        );
    }
}

mod safe_method_call {
    use super::*;
    /// it("should provide absolute offsets of a safe method call")
    #[test]
    fn should_provide_absolute_offsets_of_a_safe_method_call() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop?.safe()}}<div>").nodes),
            "prop?.safe()",
            (7, 19),
        );
    }

    /// it("should provide absolute offsets of expressions in safe method call")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_safe_method_call() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop?.safe()}}<div>").nodes),
            "prop",
            (7, 11),
        );
    }
}

mod safe_property_read {
    use super::*;
    /// it("should provide absolute offsets of a safe property read")
    #[test]
    fn should_provide_absolute_offsets_of_a_safe_property_read() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop?.safe}}<div>").nodes),
            "prop?.safe",
            (7, 17),
        );
    }

    /// it("should provide absolute offsets of expressions in safe property read")
    #[test]
    fn should_provide_absolute_offsets_of_expressions_in_safe_property_read() {
        assert_contains(
            &humanize_expression_source(&parse_r3("<div>{{prop?.safe}}<div>").nodes),
            "prop",
            (7, 11),
        );
    }
}

mod absolute_offsets_for_template_expressions {
    use super::*;
    /// it("should work for simple cases")
    #[test]
    fn should_work_for_simple_cases() {
        assert_contains(
            &humanize_expression_source(
                &parse_r3("<div *ngFor=\"let item of items\">{{item}}</div>").nodes,
            ),
            "items",
            (25, 30),
        );
    }

    /// it("should work with multiple bindings")
    #[test]
    fn should_work_with_multiple_bindings() {
        {
            let spans = humanize_expression_source(
                &parse_r3("<div *ngFor=\"let a of As; let b of Bs\"></div>").nodes,
            );
            assert_contains(&spans, "As", (22, 24));
            assert_contains(&spans, "Bs", (35, 37));
        }
    }
}

mod icu_expressions {
    use super::*;
    /// it("is correct for variables and placeholders")
    #[test]
    fn is_correct_for_variables_and_placeholders() {
        let spans = humanize_expression_source(
            &parse_r3(
                "<span i18n>{item.var, plural, other { {{item.placeholder}} items } }</span>",
            )
            .nodes,
        );
        assert_contains(&spans, "item.var", (12, 20));
        assert_contains(&spans, "item.placeholder", (40, 56));
    }

    /// it("is correct for variables and placeholders in nested ICUs")
    #[test]
    fn is_correct_for_variables_and_placeholders_in_nested_icus() {
        let spans = humanize_expression_source(&parse_r3("<span i18n>{item.var, plural, other { {{item.placeholder}} {nestedVar, plural, other { {{nestedPlaceholder}} }}} }</span>").nodes);
        assert_contains(&spans, "item.var", (12, 20));
        assert_contains(&spans, "item.placeholder", (40, 56));
        assert_contains(&spans, "nestedVar", (60, 69));
        assert_contains(&spans, "nestedPlaceholder", (89, 106));
    }
}

mod object_literal {
    use super::*;
    /// it("is correct for object literals with shorthand property declarations")
    #[test]
    fn is_correct_for_object_literals_with_shorthand_property_declarations() {
        let spans = humanize_expression_source(
            &parse_r3("<div (click)=\"test({a: 1, b, c: 3, foo})\"></div>").nodes,
        );
        assert_contains(&spans, "{a: 1, b: b, c: 3, foo: foo}", (19, 39));
        assert_contains(&spans, "b", (26, 27));
        assert_contains(&spans, "foo", (35, 38));
    }
}
