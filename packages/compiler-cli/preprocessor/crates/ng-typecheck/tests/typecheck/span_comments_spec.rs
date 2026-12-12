//! Port of `packages/compiler-cli/src/ngtsc/typecheck/test/span_comments_spec.ts`
//! (`describe('type check blocks diagnostics')`).

mod parse_spans {
    use crate::testing::*;

    #[test]
    fn should_annotate_unary_ops() {
        assert_contains(
            &tcb_with_spans("{{ -a }}", &[]),
            "(-((this).a /*4,5*/) /*4,5*/) /*3,5*/",
        );
    }

    #[test]
    fn should_annotate_binary_ops() {
        assert_contains(
            &tcb_with_spans("{{ a + b }}", &[]),
            "(((this).a /*3,4*/) /*3,4*/) + (((this).b /*7,8*/) /*7,8*/) /*3,8*/",
        );
    }

    #[test]
    fn should_annotate_conditions() {
        assert_contains(
            &tcb_with_spans("{{ a ? b : c }}", &[]),
            "(((this).a /*3,4*/) /*3,4*/ ? ((this).b /*7,8*/) /*7,8*/ : (((this).c /*11,12*/) /*11,12*/)) /*3,12*/",
        );
    }

    #[test]
    fn should_annotate_interpolations() {
        assert_contains(
            &tcb_with_spans("{{ hello }} {{ world }}", &[]),
            r#""" + (((this).hello /*3,8*/) /*3,8*/) + (((this).world /*15,20*/) /*15,20*/)"#,
        );
    }

    #[test]
    fn should_annotate_literal_map_expressions() {
        // The additional method call is present to avoid that the object literal is emitted as
        // statement, which would wrap it into parenthesis that clutter the expected output.
        let template = "{{ m({foo: a, bar: b}) }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            r#"((this).m /*3,4*/(({ "foo" /*6,9*/: ((this).a /*11,12*/) /*11,12*/, "bar" /*14,17*/: ((this).b /*19,20*/) /*19,20*/ } /*5,21*/)) /*3,22*/)"#,
        );
    }

    #[test]
    fn should_annotate_literal_map_expressions_with_shorthand_declarations() {
        // The additional method call is present to avoid that the object literal is emitted as
        // statement, which would wrap it into parenthesis that clutter the expected output.
        let template = "{{ m({a, b}) }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            r#"((this).m /*3,4*/(({ "a" /*6,7*/: ((this).a /*6,7*/) /*6,7*/, "b" /*9,10*/: ((this).b /*9,10*/) /*9,10*/ } /*5,11*/)) /*3,12*/)"#,
        );
    }

    #[test]
    fn should_annotate_literal_array_expressions() {
        let template = "{{ [a, b] }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "[((this).a /*4,5*/) /*4,5*/, ((this).b /*7,8*/) /*7,8*/] /*3,9*/",
        );
    }

    #[test]
    fn should_annotate_literals() {
        let template = "{{ 123 }}";
        assert_contains(&tcb_with_spans(template, &[]), "123 /*3,6*/");
    }

    #[test]
    fn should_annotate_non_null_assertions() {
        let template = "{{ a! }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(((this).a /*3,4*/) /*3,4*/)! /*3,5*/",
        );
    }

    #[test]
    fn should_annotate_prefix_not() {
        let template = "{{ !a }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "!(((this).a /*4,5*/) /*4,5*/) /*3,5*/",
        );
    }

    #[test]
    fn should_annotate_method_calls() {
        let template = "{{ method(a, b) }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(this).method /*3,9*/(((this).a /*10,11*/) /*10,11*/, ((this).b /*13,14*/) /*13,14*/) /*3,15*/",
        );
    }

    #[test]
    fn should_annotate_safe_calls() {
        let template = "{{ method?.(a, b) }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "((((this).method /*3,9*/) /*3,9*/)?.(((this).a /*12,13*/) /*12,13*/, ((this).b /*15,16*/) /*15,16*/) /*3,17*/)",
        );
    }

    #[test]
    fn should_annotate_method_calls_of_variables() {
        let template = "<ng-template let-method>{{ method(a, b) }}</ng-template>";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "_t2 /*27,33*/(((this).a /*34,35*/) /*34,35*/, ((this).b /*37,38*/) /*37,38*/) /*27,39*/",
        );
    }

    #[test]
    fn should_annotate_function_calls() {
        let template = "{{ method(a)(b, c) }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(this).method /*3,9*/(((this).a /*10,11*/) /*10,11*/) /*3,12*/(((this).b /*13,14*/) /*13,14*/, ((this).c /*16,17*/) /*16,17*/) /*3,18*/",
        );
    }

    #[test]
    fn should_annotate_property_access() {
        let template = "{{ a.b.c }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "((((((this).a /*3,4*/) /*3,4*/).b /*5,6*/) /*3,6*/).c /*7,8*/) /*3,8*/",
        );
    }

    #[test]
    fn should_annotate_property_writes() {
        let template = "<div (click)='a.b.c = d'></div>";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(((((((this).a /*14,15*/) /*14,15*/).b /*16,17*/) /*14,17*/).c /*18,19*/) /*14,19*/) = (((this).d /*22,23*/) /*22,23*/) /*14,23*/;",
        );
    }

    #[test]
    fn should_annotate_event_property_writes() {
        let template = "<div (click)='a = $event'></div>";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(((this).a /*14,15*/) /*14,15*/) = ($event /*18,24*/) /*14,24*/; }) /*5,25*/;",
        );
    }

    #[test]
    fn should_annotate_keyed_property_access() {
        let template = "{{ a[b] }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(((this).a /*3,4*/) /*3,4*/)[((this).b /*5,6*/) /*5,6*/] /*3,7*/",
        );
    }

    #[test]
    fn should_annotate_keyed_property_writes() {
        let template = r#"<div (click)="a[b] = c"></div>"#;
        assert_contains(
            &tcb_with_spans(template, &[]),
            "((((this).a /*14,15*/) /*14,15*/)[((this).b /*16,17*/) /*16,17*/] /*14,18*/) = (((this).c /*21,22*/) /*21,22*/) /*14,22*/;",
        );
    }

    #[test]
    fn should_annotate_safe_property_access() {
        let template = "{{ a?.b }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "((((this).a /*3,4*/) /*3,4*/)?.b /*6,7*/ /*3,7*/",
        );
    }

    #[test]
    fn should_annotate_safe_method_calls() {
        let template = "{{ a?.method(b) }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "((((this).a /*3,4*/) /*3,4*/)?.method /*6,12*/ /*3,12*/?.(((this).b /*13,14*/) /*13,14*/) /*3,15*/)",
        );
    }

    #[test]
    fn should_annotate_safe_keyed_reads() {
        let template = "{{ a?.[0] }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "((((this).a /*3,4*/) /*3,4*/)?.[0 /*7,8*/] /*3,9*/)",
        );
    }

    #[test]
    fn should_annotate_any_casts() {
        let template = "{{ $any(a) }}";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(((this).a /*8,9*/) /*8,9*/ as any) /*3,10*/",
        );
    }

    #[test]
    fn should_annotate_chained_expressions() {
        let template = "<div (click)='a; b; c'></div>";
        assert_contains(
            &tcb_with_spans(template, &[]),
            "(((this).a /*14,15*/) /*14,15*/, ((this).b /*17,18*/) /*17,18*/, ((this).c /*20,21*/) /*20,21*/) /*14,21*/",
        );
    }

    #[test]
    fn should_annotate_pipe_usages() {
        let template = "{{ a | test:b }}";
        let pipes: Vec<TestDeclaration> = vec![TestPipe {
            name: "TestPipe",
            pipe_name: "test",
            ..Default::default()
        }
        .into()];
        let block = tcb_with_spans(template, &pipes);
        assert_contains(&block, "var _pipe1 = null! as i0.TestPipe");
        assert_contains(
            &block,
            "(_pipe1.transform /*7,11*/(((this).a /*3,4*/) /*3,4*/, ((this).b /*12,13*/) /*12,13*/) /*3,13*/);",
        );
    }

    mod attaching_multiple_comments_for_multiple_references {
        use crate::testing::*;

        #[test]
        fn should_be_correct_for_element_refs() {
            let template = "<span #a></span>{{ a || a }}";
            assert_contains(
                &tcb_with_spans(template, &[]),
                "((_t1 /*19,20*/) || (_t1 /*24,25*/) /*19,25*/);",
            );
        }

        #[test]
        fn should_be_correct_for_template_vars() {
            let template = "<ng-template let-a='b'>{{ a || a }}</ng-template>";
            assert_contains(
                &tcb_with_spans(template, &[]),
                "((_t2 /*26,27*/) || (_t2 /*31,32*/) /*26,32*/);",
            );
        }

        #[test]
        fn should_be_correct_for_directive_refs() {
            let directives: Vec<TestDeclaration> = vec![TestDirective {
                name: "MyComponent",
                selector: Some("my-cmp"),
                is_component: true,
                ..Default::default()
            }
            .into()];
            let template = "<my-cmp #a></my-cmp>{{ a || a }}";
            assert_contains(
                &tcb_with_spans(template, &directives),
                "((_t1 /*23,24*/) || (_t1 /*28,29*/) /*23,29*/);",
            );
        }
    }

    mod attaching_comments_for_generic_directive_inputs {
        use crate::testing::*;

        #[test]
        fn should_be_correct_for_directive_refs() {
            let directives: Vec<TestDeclaration> = vec![TestDirective {
                name: "MyComponent",
                selector: Some("my-cmp"),
                is_component: true,
                is_generic: true,
                inputs: inputs(&[("inputA", "inputA")]),
                ..Default::default()
            }
            .into()];
            let template = r#"<my-cmp [inputA]="''"></my-cmp>"#;
            assert_contains(
                &tcb_with_spans(template, &directives),
                r#"_t1.inputA /*9,15*/ = ("" /*18,20*/) /*8,21*/;"#,
            );
        }
    }

    mod attaching_comments_for_restricted_directive_inputs {
        use crate::testing::*;

        #[test]
        fn should_annotate_the_type_of_the_temporary_variable_with_the_key_span() {
            let directives: Vec<TestDeclaration> = vec![TestDirective {
                name: "Dir",
                selector: Some("[dir]"),
                inputs: inputs(&[("fieldA", "inputA")]),
                restricted_input_fields: vec!["fieldA"],
                ..Default::default()
            }
            .into()];
            let template = r#"<div dir [inputA]="foo"></div>"#;
            assert_contains(
                &tcb_with_spans(template, &directives),
                "null! as typeof _t1.fieldA /*D:ignore*/ /*10,16*/;",
            );
        }
    }

    mod control_flow {
        use crate::testing::*;

        /// `@for`
        #[test]
        fn for_block() {
            let template = "@for (user of users; track user; let i = $index) { {{i}} }";
            // user variable
            assert_contains(&tcb_with_spans(template, &[]), "const _t1 /*6,10*/");
            assert_contains(&tcb_with_spans(template, &[]), "(this).users /*14,19*/");
            // index variable
            assert_contains(
                &tcb_with_spans(template, &[]),
                "var _t2 /*37,38*/ = null! as number /*T:VAE*/ /*37,47*/",
            );
            // track expression
            assert_contains(&tcb_with_spans(template, &[]), "_t1 /*27,31*/;");
        }

        /// `@for with comma separated variables`
        #[test]
        fn for_with_comma_separated_variables() {
            let template = "@for (x of y; track x; let i = $index, odd   =    $odd,e_v_e_n=$even) { {{i + odd + e_v_e_n}} }";
            assert_contains(
                &tcb_with_spans(template, &[]),
                "var _t2 /*27,28*/ = null! as number /*T:VAE*/ /*27,37*/",
            );
            assert_contains(
                &tcb_with_spans(template, &[]),
                "var _t3 /*39,42*/ = null! as boolean /*T:VAE*/ /*39,54*/",
            );
            assert_contains(
                &tcb_with_spans(template, &[]),
                "var _t4 /*55,62*/ = null! as boolean /*T:VAE*/ /*55,68*/",
            );
        }

        /// `@if`
        #[test]
        fn if_block() {
            let template = "@if (x; as alias) { {{alias}} }";
            assert_contains(&tcb_with_spans(template, &[]), "var _t1 /*11,16*/");
            assert_contains(&tcb_with_spans(template, &[]), "(this).x /*5,6*/");
        }
    }
}
