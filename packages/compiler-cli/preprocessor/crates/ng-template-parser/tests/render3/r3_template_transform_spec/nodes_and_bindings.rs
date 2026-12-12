//! `describe('R3 template transform')` of `r3_template_transform_spec.ts`, from
//! `ParseSpan on nodes toString` up to (excluding) `deferred blocks`.

use ng_template_parser::expression_parser::{BindingType, ParsedEventType};
use ng_template_parser::r3_ast as t;
use serde_json::json;

use super::{
    bt, et, expect_from_html, expect_from_html_with, expect_from_r3_nodes, expect_no_parse_error,
    expect_parse_error, expect_span_from_html,
};
use crate::view_util::{parse_r3, parse_r3_opts, ParseR3Options};

fn template(node: &t::Node) -> &t::Template {
    match node {
        t::Node::Template(template) => template,
        other => panic!("expected a Template, got {other:?}"),
    }
}

fn element(node: &t::Node) -> &t::Element {
    match node {
        t::Node::Element(element) => element,
        other => panic!("expected an Element, got {other:?}"),
    }
}

mod parse_span_on_nodes_to_string {
    use super::*;

    #[test]
    fn should_create_valid_text_span_on_element_with_adjacent_start_and_end_tags() {
        assert_eq!(expect_span_from_html("<div></div>"), "<div></div>");
    }
}

mod boundary_blocks {
    use super::*;

    #[test]
    fn should_parse_boundary_blocks_with_multiple_error_blocks() {
        assert_eq!(
            expect_from_html(
                r#"
        @boundary {
          <div>Content</div>
        } @error (when err instanceof SpecificError) {
          <div>Specific Error</div>
        } @error (let err) {
          <div>General Error {{ err }}</div>
        }
      "#
            ),
            json!([
                ["BoundaryBlock"],
                ["Element", "div"],
                ["Text", "Content"],
                ["BoundaryErrorBlock", "err instanceof SpecificError"],
                ["Variable", "$error", "$error"],
                ["Variable", "$reset", "$reset"],
                ["Element", "div"],
                ["Text", "Specific Error"],
                ["BoundaryErrorBlock", null],
                ["Variable", "$error", "$error"],
                ["Variable", "$reset", "$reset"],
                ["Variable", "err", "$error"],
                ["Element", "div"],
                ["BoundText", "General Error {{ err }}"],
            ])
        );
    }
}

mod nodes_without_binding {
    use super::*;

    #[test]
    fn should_parse_incomplete_tags_terminated_by_eof() {
        assert_eq!(
            expect_from_html_with("<a", true /* ignoreError */, false),
            json!([["Element", "a"]])
        );
    }

    #[test]
    fn should_parse_incomplete_tags_terminated_by_another_tag() {
        assert_eq!(
            expect_from_html_with("<a <span></span>", true /* ignoreError */, false),
            json!([["Element", "a"], ["Element", "span"]])
        );
    }

    #[test]
    fn should_parse_text_nodes() {
        assert_eq!(expect_from_html("a"), json!([["Text", "a"]]));
    }

    #[test]
    fn should_parse_elements_with_attributes() {
        assert_eq!(
            expect_from_html("<div a=b></div>"),
            json!([["Element", "div"], ["TextAttribute", "a", "b"]])
        );
    }

    #[test]
    fn should_parse_ng_content() {
        let res = parse_r3("<ng-content select=\"a\"></ng-content>");
        assert_eq!(
            expect_from_r3_nodes(&res.nodes),
            json!([["Content", "a"], ["TextAttribute", "select", "a"]])
        );
    }

    #[test]
    fn should_parse_ng_content_when_it_contains_ws_only() {
        assert_eq!(
            expect_from_html("<ng-content select=\"a\">    \n   </ng-content>"),
            json!([["Content", "a"], ["TextAttribute", "select", "a"]])
        );
    }

    #[test]
    fn should_parse_ng_content_regardless_the_namespace() {
        assert_eq!(
            expect_from_html("<svg><ng-content select=\"a\"></ng-content></svg>"),
            json!([
                ["Element", ":svg:svg"],
                ["Content", "a"],
                ["TextAttribute", "select", "a"],
            ])
        );
    }

    #[test]
    fn should_indicate_whether_an_element_is_void() {
        let nodes = parse_r3("<input><div></div>").nodes;
        assert_eq!(element(&nodes[0]).name, "input");
        assert!(element(&nodes[0]).is_void);
        assert_eq!(element(&nodes[1]).name, "div");
        assert!(!element(&nodes[1]).is_void);
    }
}

mod bound_text_nodes {
    use super::*;

    #[test]
    fn should_parse_bound_text_nodes() {
        assert_eq!(expect_from_html("{{a}}"), json!([["BoundText", "{{ a }}"]]));
    }
}

mod bound_attributes {
    use super::*;

    #[test]
    fn should_parse_mixed_case_bound_properties() {
        assert_eq!(
            expect_from_html("<div [someProp]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::Property), "someProp", "v"],
            ])
        );
    }

    #[test]
    fn should_parse_bound_properties_via_bind() {
        assert_eq!(
            expect_from_html("<div bind-prop=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::Property), "prop", "v"],
            ])
        );
    }

    #[test]
    fn should_report_missing_property_names_in_bind_syntax() {
        expect_parse_error("<div bind-></div>", r"Property name is missing in binding");
    }

    #[test]
    fn should_parse_bound_properties_via_interpolation() {
        assert_eq!(
            expect_from_html("<div prop=\"{{v}}\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundAttribute",
                    bt(BindingType::Property),
                    "prop",
                    "{{ v }}"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_dash_case_bound_properties() {
        assert_eq!(
            expect_from_html("<div [some-prop]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundAttribute",
                    bt(BindingType::Property),
                    "some-prop",
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_dotted_name_bound_properties() {
        assert_eq!(
            expect_from_html("<div [d.ot]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::Property), "d.ot", "v"],
            ])
        );
    }

    #[test]
    fn should_not_normalize_property_names_via_the_element_schema() {
        assert_eq!(
            expect_from_html("<div [mappedAttr]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundAttribute",
                    bt(BindingType::Property),
                    "mappedAttr",
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_mixed_case_bound_attributes() {
        assert_eq!(
            expect_from_html("<div [attr.someAttr]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundAttribute",
                    bt(BindingType::Attribute),
                    "someAttr",
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_and_dash_case_bound_classes() {
        assert_eq!(
            expect_from_html("<div [class.some-class]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::Class), "some-class", "v"],
            ])
        );
    }

    #[test]
    fn should_parse_mixed_case_bound_classes() {
        assert_eq!(
            expect_from_html("<div [class.someClass]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::Class), "someClass", "v"],
            ])
        );
    }

    #[test]
    fn should_parse_bound_classes_with_dots_in_the_name() {
        assert_eq!(
            expect_from_html("<div [class.px-3.5]=\"v\" [class.a.b.c]=\"w\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::Class), "px-3.5", "v"],
                ["BoundAttribute", bt(BindingType::Class), "a.b.c", "w"],
            ])
        );
    }

    #[test]
    fn should_parse_mixed_case_bound_styles() {
        assert_eq!(
            expect_from_html("<div [style.someStyle]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::Style), "someStyle", "v"],
            ])
        );
    }

    #[test]
    fn should_parse_class_bindings_with_various_characters() {
        assert_eq!(
            expect_from_html(concat!(
                "<foo [class.text-primary/80]=\"expr\" ",
                "[class.data-active:text-green-300/80]=\"expr2\" ",
                "[class.data-[size='large']:p-8] = \"expr3\" some-attr/>",
            )),
            json!([
                ["Element", "foo", "#selfClosing"],
                ["TextAttribute", "some-attr", ""],
                [
                    "BoundAttribute",
                    bt(BindingType::Class),
                    "text-primary/80",
                    "expr"
                ],
                [
                    "BoundAttribute",
                    bt(BindingType::Class),
                    "data-active:text-green-300/80",
                    "expr2"
                ],
                [
                    "BoundAttribute",
                    bt(BindingType::Class),
                    "data-[size='large']:p-8",
                    "expr3"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_interpolated_namespaced_attributes_without_error() {
        assert_eq!(
            expect_from_html("<svg><a xlink:href=\"{{v}}\"></a></svg>"),
            json!([
                ["Element", ":svg:svg"],
                ["Element", ":svg:a"],
                [
                    "BoundAttribute",
                    bt(BindingType::Attribute),
                    ":xlink:href",
                    "{{ v }}"
                ],
            ])
        );
    }

    #[test]
    fn should_reject_interpolated_namespaced_event_attributes() {
        expect_parse_error(
            "<svg><a svg:onclick=\"{{v}}\"></a></svg>",
            r"Binding to event attribute 'svg:onclick' is disallowed for security reasons, please use \(click\)=\.\.\.",
        );
    }

    #[test]
    fn should_ignore_raw_attributes_starting_with_a_colon() {
        assert_eq!(
            expect_from_html_with(
                "<div :xlink:href=\"val\" :onclick=\"handler\"></div>",
                true, /* ignore_error */
                false,
            ),
            json!([["Element", "div"]])
        );
    }

    #[test]
    fn should_not_attach_i18n_metadata_for_bound_properties_named_after_object_prototype_members() {
        let nodes =
            parse_r3("<div [valueOf]=\"v\" [constructor]=\"c\" *toString=\"s\"></div>").nodes;
        let template = template(&nodes[0]);
        let template_attr_i18n = match &template.template_attrs[0] {
            t::TemplateAttr::Bound(a) => &a.i18n,
            t::TemplateAttr::Text(a) => &a.i18n,
        };
        assert!(template_attr_i18n.is_none());
        let element = element(&template.children[0]);
        assert!(element.inputs[0].i18n.is_none());
        assert!(element.inputs[1].i18n.is_none());
    }
}

mod animation_bindings {
    use super::*;

    #[test]
    fn should_support_animate_enter() {
        assert_eq!(
            expect_from_html("<div animate.enter=\"foo\"></div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "animate.enter", "foo"]
            ])
        );

        assert_eq!(
            expect_from_html("<div [animate.enter]=\"['foo', 'bar']\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", 6, "animate.enter", "[\"foo\", \"bar\"]"],
            ])
        );

        assert_eq!(
            expect_from_html("<div (animate.enter)=\"animateFn($event)\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundEvent", 3, "animate.enter", null, "animateFn($event)"],
            ])
        );
    }

    #[test]
    fn should_support_animate_leave() {
        assert_eq!(
            expect_from_html("<div animate.leave=\"foo\"></div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "animate.leave", "foo"]
            ])
        );

        assert_eq!(
            expect_from_html("<div [animate.leave]=\"['foo', 'bar']\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", 6, "animate.leave", "[\"foo\", \"bar\"]"],
            ])
        );

        assert_eq!(
            expect_from_html("<div (animate.leave)=\"animateFn($event)\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundEvent", 3, "animate.leave", null, "animateFn($event)"],
            ])
        );

        assert_eq!(
            expect_from_html("<div (animateXYZ)=\"animateFn()\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundEvent", 0, "animateXYZ", null, "animateFn()"],
            ])
        );
    }
}

mod templates {
    use super::*;

    #[test]
    fn should_support_star_directives() {
        assert_eq!(
            expect_from_html("<div *ngIf></div>"),
            json!([
                ["Template"],
                ["TextAttribute", "ngIf", ""],
                ["Element", "div"]
            ])
        );
    }

    #[test]
    fn should_support_ng_template() {
        assert_eq!(
            expect_from_html("<ng-template></ng-template>"),
            json!([["Template"]])
        );
    }

    #[test]
    fn should_support_ng_template_regardless_the_namespace() {
        assert_eq!(
            expect_from_html("<svg><ng-template></ng-template></svg>"),
            json!([["Element", ":svg:svg"], ["Template"]])
        );
    }

    #[test]
    fn should_support_ng_template_with_structural_directive() {
        assert_eq!(
            expect_from_html("<ng-template *ngIf=\"true\"></ng-template>"),
            json!([
                ["Template"],
                ["BoundAttribute", 0, "ngIf", "true"],
                ["Template"],
            ])
        );
        let res = parse_r3_opts(
            "<ng-template *ngIf=\"true\"></ng-template>",
            ParseR3Options {
                ignore_error: false,
                ..Default::default()
            },
        );
        assert_eq!(template(&res.nodes[0]).tag_name, None);
        assert_eq!(
            template(&template(&res.nodes[0]).children[0])
                .tag_name
                .as_deref(),
            Some("ng-template")
        );
    }

    #[test]
    fn should_support_reference_via_hash() {
        assert_eq!(
            expect_from_html("<ng-template #a></ng-template>"),
            json!([["Template"], ["Reference", "a", ""]])
        );
    }

    #[test]
    fn should_support_reference_via_ref() {
        assert_eq!(
            expect_from_html("<ng-template ref-a></ng-template>"),
            json!([["Template"], ["Reference", "a", ""]])
        );
    }

    #[test]
    fn should_report_an_error_if_a_reference_is_used_multiple_times_on_the_same_template() {
        expect_parse_error(
            "<ng-template #a #a></ng-template>",
            r##"Reference "#a" is defined more than once"##,
        );
    }

    #[test]
    fn should_parse_variables_via_let() {
        assert_eq!(
            expect_from_html("<ng-template let-a=\"b\"></ng-template>"),
            json!([["Template"], ["Variable", "a", "b"]])
        );
    }

    #[test]
    fn should_parse_attributes() {
        assert_eq!(
            expect_from_html("<ng-template k1=\"v1\" k2=\"v2\"></ng-template>"),
            json!([
                ["Template"],
                ["TextAttribute", "k1", "v1"],
                ["TextAttribute", "k2", "v2"],
            ])
        );
    }

    #[test]
    fn should_parse_bound_attributes() {
        assert_eq!(
            expect_from_html("<ng-template [k1]=\"v1\" [k2]=\"v2\"></ng-template>"),
            json!([
                ["Template"],
                ["BoundAttribute", bt(BindingType::Property), "k1", "v1"],
                ["BoundAttribute", bt(BindingType::Property), "k2", "v2"],
            ])
        );
    }
}

mod inline_templates {
    use super::*;

    #[test]
    fn should_support_attribute_and_bound_attributes() {
        // Desugared form is
        // <ng-template ngFor [ngForOf]="items" let-item>
        //   <div></div>
        // </ng-template>
        assert_eq!(
            expect_from_html("<div *ngFor=\"let item of items\"></div>"),
            json!([
                ["Template"],
                ["TextAttribute", "ngFor", ""],
                [
                    "BoundAttribute",
                    bt(BindingType::Property),
                    "ngForOf",
                    "items"
                ],
                ["Variable", "item", "$implicit"],
                ["Element", "div"],
            ])
        );

        // Note that this test exercises an *incorrect* usage of the ngFor
        // directive. There is a missing 'let' in the beginning of the expression
        // which causes the template to be desugared into
        // <ng-template [ngFor]="item" [ngForOf]="items">
        //   <div></div>
        // </ng-template>
        assert_eq!(
            expect_from_html("<div *ngFor=\"item of items\"></div>"),
            json!([
                ["Template"],
                ["BoundAttribute", bt(BindingType::Property), "ngFor", "item"],
                [
                    "BoundAttribute",
                    bt(BindingType::Property),
                    "ngForOf",
                    "items"
                ],
                ["Element", "div"],
            ])
        );
    }

    #[test]
    fn should_parse_variables_via_let() {
        assert_eq!(
            expect_from_html("<div *ngIf=\"let a=b\"></div>"),
            json!([
                ["Template"],
                ["TextAttribute", "ngIf", ""],
                ["Variable", "a", "b"],
                ["Element", "div"],
            ])
        );
    }

    #[test]
    fn should_parse_variables_via_as() {
        assert_eq!(
            expect_from_html("<div *ngIf=\"expr as local\"></div>"),
            json!([
                ["Template"],
                ["BoundAttribute", bt(BindingType::Property), "ngIf", "expr"],
                ["Variable", "local", "ngIf"],
                ["Element", "div"],
            ])
        );
    }
}

mod events {
    use super::*;

    #[test]
    fn should_parse_bound_events_with_a_target() {
        assert_eq!(
            expect_from_html("<div (window:event)=\"v\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundEvent",
                    et(ParsedEventType::Regular),
                    "event",
                    "window",
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_event_names_case_sensitive() {
        assert_eq!(
            expect_from_html("<div (some-event)=\"v\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundEvent",
                    et(ParsedEventType::Regular),
                    "some-event",
                    null,
                    "v"
                ],
            ])
        );
        assert_eq!(
            expect_from_html("<div (someEvent)=\"v\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundEvent",
                    et(ParsedEventType::Regular),
                    "someEvent",
                    null,
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_bound_events_via_on() {
        assert_eq!(
            expect_from_html("<div on-event=\"v\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundEvent",
                    et(ParsedEventType::Regular),
                    "event",
                    null,
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_report_missing_event_names_in_on_syntax() {
        expect_parse_error("<div on-></div>", r"Event name is missing in binding");
    }

    #[test]
    fn should_parse_bound_events_and_properties_via_banana_in_a_box() {
        assert_eq!(
            expect_from_html("<div [(prop)]=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::TwoWay), "prop", "v"],
                [
                    "BoundEvent",
                    et(ParsedEventType::TwoWay),
                    "propChange",
                    null,
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_any_in_a_two_way_binding() {
        assert_eq!(
            expect_from_html("<div [(prop)]=\"$any(v)\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::TwoWay), "prop", "$any(v)"],
                [
                    "BoundEvent",
                    et(ParsedEventType::TwoWay),
                    "propChange",
                    null,
                    "$any(v)"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_bound_events_and_properties_via_bindon() {
        assert_eq!(
            expect_from_html("<div bindon-prop=\"v\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::TwoWay), "prop", "v"],
                [
                    "BoundEvent",
                    et(ParsedEventType::TwoWay),
                    "propChange",
                    null,
                    "v"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_bound_events_and_properties_via_banana_in_a_box_with_non_null_operator() {
        assert_eq!(
            expect_from_html("<div [(prop)]=\"v!\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::TwoWay), "prop", "v!"],
                [
                    "BoundEvent",
                    et(ParsedEventType::TwoWay),
                    "propChange",
                    null,
                    "v!"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_property_reads_bound_via_banana_in_a_box() {
        assert_eq!(
            expect_from_html("<div [(prop)]=\"a.b.c\"></div>"),
            json!([
                ["Element", "div"],
                ["BoundAttribute", bt(BindingType::TwoWay), "prop", "a.b.c"],
                [
                    "BoundEvent",
                    et(ParsedEventType::TwoWay),
                    "propChange",
                    null,
                    "a.b.c"
                ],
            ])
        );
    }

    #[test]
    fn should_parse_keyed_reads_bound_via_banana_in_a_box() {
        assert_eq!(
            expect_from_html("<div [(prop)]=\"a['b']['c']\"></div>"),
            json!([
                ["Element", "div"],
                [
                    "BoundAttribute",
                    bt(BindingType::TwoWay),
                    "prop",
                    "a[\"b\"][\"c\"]"
                ],
                [
                    "BoundEvent",
                    et(ParsedEventType::TwoWay),
                    "propChange",
                    null,
                    "a[\"b\"][\"c\"]"
                ],
            ])
        );
    }

    #[test]
    fn should_report_assignments_in_two_way_bindings() {
        expect_parse_error(
            "<div [(prop)]=\"v = 1\"></div>",
            r"Bindings cannot contain assignments",
        );
    }

    #[test]
    fn should_report_pipes_in_two_way_bindings() {
        expect_parse_error(
            "<div [(prop)]=\"v | pipe\"></div>",
            r"Cannot have a pipe in an action expression",
        );
    }

    #[test]
    fn should_report_unsupported_expressions_in_two_way_bindings() {
        let unsupported_expressions = [
            "v + 1",
            "foo.bar?.baz",
            "foo.bar?.['baz']",
            "foo?.bar.baz[0]",
            "foo?.bar.baz[0].boo[0]",
            "foo?.bar.baz()",
            // not null-safe and would crash at runtime, but may not report an error without
            // `strictNullChecks`
            "(foo?.bar).baz",
            "true",
            "123",
            "a.b()",
            "v()",
            "[1, 2, 3]",
            "{a: 1, b: 2, c: 3}",
            "v === 1",
            "a || b",
            "a && b",
            "a ?? b",
            "!a",
            "!!a",
            "a ? b : c",
            "$any(a || b)",
            "this.$any(a)",
            "$any(a, b)",
        ];

        for expression in unsupported_expressions {
            expect_parse_error(
                &format!("<div [(prop)]=\"{expression}\"></div>"),
                r"Unsupported expression in a two-way binding",
            );
        }

        let supported_expressions = ["(foo?.bar ?? bar).baz"];
        for expression in supported_expressions {
            expect_no_parse_error(&format!("<div [(prop)]=\"{expression}\"></div>"));
        }
    }

    #[test]
    fn should_report_an_error_for_assignments_into_non_null_asserted_expressions() {
        // TODO(joost): this syntax is allowed in TypeScript. Consider changing the grammar to
        //  allow this syntax, or improve the error message.
        // See https://github.com/angular/angular/pull/37809
        expect_parse_error(
            "<div (prop)=\"v! = $event\"></div>",
            r"Unexpected token '=' at column 4",
        );
    }

    #[test]
    fn should_report_missing_property_names_in_bindon_syntax() {
        expect_parse_error(
            "<div bindon-></div>",
            r"Property name is missing in binding",
        );
    }

    #[test]
    fn should_report_an_error_on_empty_expression() {
        expect_parse_error("<div (event)=\"\">", r"Empty expressions are not allowed");
        expect_parse_error(
            "<div (event)=\"   \">",
            r"Empty expressions are not allowed",
        );
    }

    #[test]
    fn should_parse_bound_animation_events_when_event_name_is_empty() {
        assert_eq!(
            expect_from_html_with("<div (@)=\"onAnimationEvent($event)\"></div>", true, false),
            json!([
                ["Element", "div"],
                [
                    "BoundEvent",
                    et(ParsedEventType::LegacyAnimation),
                    "",
                    null,
                    "onAnimationEvent($event)"
                ],
            ])
        );
        expect_parse_error(
            "<div (@)></div>",
            r"Animation event name is missing in binding",
        );
    }

    #[test]
    fn should_report_invalid_phase_value_of_animation_event() {
        expect_parse_error(
            "<div (@event.invalidPhase)></div>",
            r#"The provided animation output phase value "invalidphase" for "@event" is not supported \(use start or done\)"#,
        );
        expect_parse_error(
            "<div (@event.)></div>",
            r"The animation trigger output event \(@event\) is missing its phase value name \(start or done are currently supported\)",
        );
        expect_parse_error(
            "<div (@event)></div>",
            r"The animation trigger output event \(@event\) is missing its phase value name \(start or done are currently supported\)",
        );
    }
}

mod variables {
    use super::*;

    #[test]
    fn should_report_variables_not_on_template_elements() {
        expect_parse_error(
            "<div let-a-name=\"b\"></div>",
            r#""let-" is only supported on ng-template elements."#,
        );
    }

    #[test]
    fn should_report_missing_variable_names() {
        expect_parse_error(
            "<ng-template let-><ng-template>",
            r"Variable does not have a name",
        );
    }
}

mod references {
    use super::*;

    #[test]
    fn should_parse_references_via_hash() {
        assert_eq!(
            expect_from_html("<div #a></div>"),
            json!([["Element", "div"], ["Reference", "a", ""]])
        );
    }

    #[test]
    fn should_parse_references_via_ref() {
        assert_eq!(
            expect_from_html("<div ref-a></div>"),
            json!([["Element", "div"], ["Reference", "a", ""]])
        );
    }

    #[test]
    fn should_parse_camel_case_references() {
        assert_eq!(
            expect_from_html("<div #someA></div>"),
            json!([["Element", "div"], ["Reference", "someA", ""]])
        );
    }

    #[test]
    fn should_report_invalid_reference_names() {
        expect_parse_error(
            "<div #a-b></div>",
            r#""-" is not allowed in reference names"#,
        );
    }

    #[test]
    fn should_report_missing_reference_names() {
        expect_parse_error("<div #></div>", r"Reference does not have a name");
    }

    #[test]
    fn should_report_an_error_if_a_reference_is_used_multiple_times_on_the_same_element() {
        expect_parse_error(
            "<div #a #a></div>",
            r##"Reference "#a" is defined more than once"##,
        );
    }
}

mod literal_attribute {
    use super::*;

    #[test]
    fn should_report_missing_animation_trigger_in_at_syntax() {
        expect_parse_error("<div @></div>", r"Animation trigger is missing");
    }
}

mod ng_content {
    use super::*;

    #[test]
    fn should_parse_ng_content_without_selector() {
        let res = parse_r3("<ng-content></ng-content>");
        assert_eq!(expect_from_r3_nodes(&res.nodes), json!([["Content", "*"]]));
    }

    #[test]
    fn should_parse_ng_content_with_a_specific_selector() {
        let res = parse_r3("<ng-content select=\"tag[attribute]\"></ng-content>");
        let selectors = ["", "tag[attribute]"];
        assert_eq!(
            expect_from_r3_nodes(&res.nodes),
            json!([
                ["Content", selectors[1]],
                ["TextAttribute", "select", selectors[1]],
            ])
        );
    }

    #[test]
    fn should_parse_ng_content_with_a_selector() {
        let res = parse_r3(
            "<ng-content select=\"a\"></ng-content><ng-content></ng-content><ng-content select=\"b\"></ng-content>",
        );
        let selectors = ["*", "a", "b"];
        assert_eq!(
            expect_from_r3_nodes(&res.nodes),
            json!([
                ["Content", selectors[1]],
                ["TextAttribute", "select", selectors[1]],
                ["Content", selectors[0]],
                ["Content", selectors[2]],
                ["TextAttribute", "select", selectors[2]],
            ])
        );
    }

    #[test]
    fn should_parse_ng_project_as_as_an_attribute() {
        let res = parse_r3("<ng-content ngProjectAs=\"a\"></ng-content>");
        assert_eq!(
            expect_from_r3_nodes(&res.nodes),
            json!([["Content", "*"], ["TextAttribute", "ngProjectAs", "a"]])
        );
    }

    #[test]
    fn should_parse_ng_content_with_children() {
        let res = parse_r3(
            "<ng-content><section>Root <div>Parent <span>Child</span></div></section></ng-content>",
        );
        assert_eq!(
            expect_from_r3_nodes(&res.nodes),
            json!([
                ["Content", "*"],
                ["Element", "section"],
                ["Text", "Root "],
                ["Element", "div"],
                ["Text", "Parent "],
                ["Element", "span"],
                ["Text", "Child"],
            ])
        );
    }
}

mod parser_errors {
    use super::*;

    #[test]
    fn should_only_report_errors_on_the_node_on_which_the_error_occurred() {
        let errors = parse_r3_opts(
            r#"
        <input (input)="foo(12#3)">
        <button (click)="bar()"></button>
        <span (mousedown)="baz()"></span>
      "#,
            ParseR3Options {
                ignore_error: true,
                ..Default::default()
            },
        )
        .errors;

        assert_eq!(errors.len(), 3);
        assert!(errors[0].msg.contains("Parser Error: Missing expected )"));
        assert!(errors[1].msg.contains("Invalid character [#]"));
        assert!(errors[2].msg.contains("Unexpected token ')'"));
    }

    #[test]
    fn should_report_parsing_errors_on_the_specific_interpolated_expressions() {
        let errors = parse_r3_opts(
            r#"
          bunch of text bunch of text bunch of text bunch of text bunch of text bunch of text
          bunch of text bunch of text bunch of text bunch of text

          {{foo[0}} bunch of text bunch of text bunch of text bunch of text {{.bar}}

          bunch of text
          bunch of text
          bunch of text
          bunch of text
          bunch of text {{one + #two + baz}}
        "#,
            ParseR3Options {
                ignore_error: true,
                ..Default::default()
            },
        )
        .errors;

        assert_eq!(
            errors
                .iter()
                .map(|e| e.span.to_string())
                .collect::<Vec<_>>(),
            vec!["{{foo[0}}", "{{.bar}}", "{{one + #two + baz}}"]
        );

        let expected = [
            "Missing expected ] at the end of the expression [foo[0]",
            "Unexpected token . at column 1 in [.bar]",
            concat!(
                "Private identifiers are not supported. Unexpected private identifier: ",
                "#two at column 7 in [one + #two + baz]"
            ),
        ];
        assert_eq!(errors.len(), expected.len());
        for (error, expected) in errors.iter().zip(expected) {
            assert!(
                error.msg.contains(expected),
                "expected {:?} to contain {expected:?}",
                error.msg
            );
        }
    }
}

mod script_and_style_elements {
    use super::*;

    #[test]
    fn should_ignore_script_elements() {
        assert_eq!(
            expect_from_html("<script></script>a"),
            json!([["Text", "a"]])
        );
    }

    #[test]
    fn should_ignore_script_elements_inherited_into_custom_namespaces() {
        assert_eq!(
            expect_from_html(
                "<xhtml:div xmlns:xhtml=\"http://www.w3.org/1999/xhtml\"><script [textContent]=\"evil\"></script><span>safe</span></xhtml:div>",
            ),
            json!([
                ["Element", ":xhtml:div"],
                ["TextAttribute", ":xmlns:xhtml", "http://www.w3.org/1999/xhtml"],
                ["Element", ":xhtml:span"],
                ["Text", "safe"],
            ])
        );
    }

    #[test]
    fn should_ignore_style_elements() {
        assert_eq!(expect_from_html("<style></style>a"), json!([["Text", "a"]]));
    }

    #[test]
    fn should_not_ignore_namespaced_svg_style_elements() {
        assert_eq!(
            expect_from_html("<svg><style>.a { fill: none; }</style></svg>"),
            json!([
                ["Element", ":svg:svg"],
                ["Element", ":svg:style"],
                ["Text", ".a { fill: none; }"],
            ])
        );
    }
}

mod link_rel_stylesheet {
    use super::*;

    #[test]
    fn should_keep_link_rel_stylesheet_elements_if_they_have_an_absolute_url() {
        assert_eq!(
            expect_from_html("<link rel=\"stylesheet\" href=\"http://someurl\">"),
            json!([
                ["Element", "link"],
                ["TextAttribute", "rel", "stylesheet"],
                ["TextAttribute", "href", "http://someurl"],
            ])
        );
        assert_eq!(
            expect_from_html("<link REL=\"stylesheet\" href=\"http://someurl\">"),
            json!([
                ["Element", "link"],
                ["TextAttribute", "REL", "stylesheet"],
                ["TextAttribute", "href", "http://someurl"],
            ])
        );
    }

    #[test]
    fn should_keep_link_rel_stylesheet_elements_if_they_have_no_uri() {
        assert_eq!(
            expect_from_html("<link rel=\"stylesheet\">"),
            json!([["Element", "link"], ["TextAttribute", "rel", "stylesheet"]])
        );
        assert_eq!(
            expect_from_html("<link REL=\"stylesheet\">"),
            json!([["Element", "link"], ["TextAttribute", "REL", "stylesheet"]])
        );
    }

    #[test]
    fn should_ignore_link_rel_stylesheet_elements_if_they_have_a_relative_uri() {
        assert_eq!(
            expect_from_html("<link rel=\"stylesheet\" href=\"./other.css\">"),
            json!([])
        );
        assert_eq!(
            expect_from_html("<link REL=\"stylesheet\" HREF=\"./other.css\">"),
            json!([])
        );
    }
}

mod ng_non_bindable {
    use super::*;

    #[test]
    fn should_ignore_bindings_on_children_of_elements_with_ng_non_bindable() {
        assert_eq!(
            expect_from_html("<div ngNonBindable>{{b}}</div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Text", "{{b}}"],
            ])
        );
    }

    #[test]
    fn should_keep_nested_children_of_elements_with_ng_non_bindable() {
        assert_eq!(
            expect_from_html("<div ngNonBindable><span>{{b}}</span></div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Element", "span"],
                ["Text", "{{b}}"],
            ])
        );
    }

    #[test]
    fn should_ignore_script_elements_inside_of_elements_with_ng_non_bindable() {
        assert_eq!(
            expect_from_html("<div ngNonBindable><script></script>a</div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Text", "a"],
            ])
        );
    }

    #[test]
    fn should_ignore_custom_namespaced_script_elements_inside_of_elements_with_ng_non_bindable() {
        assert_eq!(
            expect_from_html(
                "<foo:div ngNonBindable><script>evil</script><span>safe</span></foo:div>",
            ),
            json!([
                ["Element", ":foo:div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Element", ":foo:span"],
                ["Text", "safe"],
            ])
        );
    }

    #[test]
    fn should_ignore_style_elements_inside_of_elements_with_ng_non_bindable() {
        assert_eq!(
            expect_from_html("<div ngNonBindable><style></style>a</div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Text", "a"],
            ])
        );
    }

    #[test]
    fn should_convert_ngsp_to_a_space_inside_elements_with_ng_non_bindable() {
        let res = parse_r3_opts(
            "<pre ngNonBindable>a&ngsp;b</pre>",
            ParseR3Options {
                preserve_whitespaces: true,
                ..Default::default()
            },
        );
        assert_eq!(
            expect_from_r3_nodes(&res.nodes),
            json!([
                ["Element", "pre"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Text", "a b"],
            ])
        );
    }

    #[test]
    fn should_ignore_link_rel_stylesheet_elements_inside_of_elements_with_ng_non_bindable() {
        assert_eq!(
            expect_from_html("<div ngNonBindable><link rel=\"stylesheet\">a</div>"),
            json!([
                ["Element", "div"],
                ["TextAttribute", "ngNonBindable", ""],
                ["Text", "a"],
            ])
        );
    }
}
