//! `describe('config')` of `type_check_block_spec.ts`.
//!
//! `BASE_CONFIG` equals [`tcb_base_config`], so `{...BASE_CONFIG, x: v}` is written as
//! `tcb_with_config(.., |c| c.x = v)`.

use crate::testing::*;

fn directives() -> Vec<TestDeclaration> {
    vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        export_as: Some(vec!["dir"]),
        inputs: inputs(&[("dirInput", "dirInput")]),
        outputs: vec![("outputField", "dirOutput")],
        has_ng_template_context_guard: true,
        ..Default::default()
    }
    .into()]
}

mod config_apply_template_context_guards {
    use super::*;

    const TEMPLATE: &str = "<div *dir>{{ value }}</div>";
    const GUARD_APPLIED: &str = "if (i0.Dir.ngTemplateContextGuard(";

    #[test]
    fn should_apply_template_context_guards_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, GUARD_APPLIED);
    }

    #[test]
    fn should_not_apply_template_context_guards_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.apply_template_context_guards = false
        });
        assert_not_contains(&block, GUARD_APPLIED);
    }
}

mod config_check_template_bodies {
    use super::*;

    const TEMPLATE: &str = "<ng-template #ref>{{a}}</ng-template>{{ref}}";

    #[test]
    fn should_descend_into_template_bodies_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, "((this).a)");
    }

    #[test]
    fn should_not_descend_into_template_bodies_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| c.check_template_bodies = false);
        assert_not_contains(&block, "((this).a)");
    }

    #[test]
    fn generates_a_references_var_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, "var _t1 = (_t2 as any as i1.TemplateRef<any>);");
    }

    #[test]
    fn generates_a_reference_var_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| c.check_template_bodies = false);
        assert_contains(&block, "var _t1 = (_t2 as any as i1.TemplateRef<any>);");
    }
}

mod config_strict_null_input_bindings {
    use super::*;

    const TEMPLATE: &str = r#"<div dir [dirInput]="a" [nonDirInput]="b"></div>"#;

    #[test]
    fn should_include_null_and_undefined_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, "_t1.dirInput = (((this).a));");
        assert_contains(&block, "((this).b);");
    }

    #[test]
    fn should_use_the_non_null_assertion_operator_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.strict_null_input_bindings = false
        });
        assert_contains(&block, "_t1.dirInput = ((((this).a))!);");
        assert_contains(&block, "(((this).b))!;");
    }
}

mod config_check_type_of_bindings {
    use super::*;

    #[test]
    fn should_check_types_of_bindings_when_enabled() {
        let template = r#"<div dir [dirInput]="a" [nonDirInput]="b"></div>"#;
        let block = tcb(template, &directives());
        assert_contains(&block, "_t1.dirInput = (((this).a));");
        assert_contains(&block, "((this).b);");
    }

    #[test]
    fn should_not_check_types_of_bindings_when_disabled() {
        let template = r#"<div dir [dirInput]="a" [nonDirInput]="b"></div>"#;
        let block = tcb_with_config(template, &directives(), |c| {
            c.check_type_of_input_bindings = false
        });
        assert_contains(&block, "_t1.dirInput = (((((this).a)) as any));");
        assert_contains(&block, "((((this).b)) as any);");
    }

    #[test]
    fn should_wrap_the_cast_to_any_in_parentheses_when_required() {
        let template = r#"<div dir [dirInput]="a === b"></div>"#;
        let block = tcb_with_config(template, &directives(), |c| {
            c.check_type_of_input_bindings = false
        });
        assert_contains(
            &block,
            "_t1.dirInput = ((((((this).a)) === (((this).b))) as any));",
        );
    }
}

mod config_check_type_of_output_events {
    use super::*;

    const TEMPLATE: &str =
        r#"<div dir (dirOutput)="foo($event)" (nonDirOutput)="foo($event)"></div>"#;

    #[test]
    fn should_check_types_of_directive_outputs_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(
            &block,
            r#"_t1["outputField"].subscribe(($event): any => { (this).foo($event); });"#,
        );
        assert_contains(
            &block,
            r#"_t2.addEventListener("nonDirOutput", ($event): any => { (this).foo($event); });"#,
        );
    }

    #[test]
    fn should_not_check_types_of_directive_outputs_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.check_type_of_output_events = false
        });
        assert_contains(&block, "($event: any): any => { (this).foo($event); }");
        // Note that DOM events are still checked, that is controlled by `checkTypeOfDomEvents`
        assert_contains(
            &block,
            r#"addEventListener("nonDirOutput", ($event): any => { (this).foo($event); });"#,
        );
    }
}

mod config_check_type_of_animation_events {
    use super::*;

    const TEMPLATE: &str = r#"<div (@animation.done)="foo($event)"></div>"#;

    #[test]
    fn should_check_types_of_animation_events_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(
            &block,
            "($event: i1.AnimationEvent): any => { (this).foo($event); }",
        );
    }

    #[test]
    fn should_not_check_types_of_animation_events_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.check_type_of_animation_events = false
        });
        assert_contains(&block, "($event: any): any => { (this).foo($event); }");
    }
}

mod config_check_type_of_dom_events {
    use super::*;

    const TEMPLATE: &str =
        r#"<div dir (dirOutput)="foo($event)" (nonDirOutput)="foo($event)"></div>"#;

    #[test]
    fn should_check_types_of_dom_events_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(
            &block,
            r#"_t1["outputField"].subscribe(($event): any => { (this).foo($event); });"#,
        );
        assert_contains(
            &block,
            r#"_t2.addEventListener("nonDirOutput", ($event): any => { (this).foo($event); });"#,
        );
    }

    #[test]
    fn should_not_check_types_of_dom_events_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.check_type_of_dom_events = false
        });
        // Note that directive outputs are still checked, that is controlled by
        // `checkTypeOfOutputEvents`
        assert_contains(
            &block,
            r#"_t1["outputField"].subscribe(($event): any => { (this).foo($event); });"#,
        );
        assert_contains(&block, "($event: any): any => { (this).foo($event); }");
    }
}

mod config_check_type_of_dom_references {
    use super::*;

    const TEMPLATE: &str = "<input #ref>{{ref.value}}";

    #[test]
    fn should_trace_references_when_enabled() {
        let block = tcb(TEMPLATE, &[]);
        assert_contains(&block, "(_t1).value");
    }

    #[test]
    fn should_use_any_for_reference_types_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &[], |c| c.check_type_of_dom_references = false);
        assert_contains(
            &block,
            concat!("var _t1 = _t2 as any; ", r#""" + (((_t1).value));"#),
        );
    }
}

mod config_check_type_of_non_dom_references {
    use super::*;

    fn directives() -> Vec<TestDeclaration> {
        vec![TestDirective {
            name: "Dir",
            selector: Some("[dir]"),
            export_as: Some(vec!["dir"]),
            inputs: inputs(&[("dirInput", "dirInput")]),
            outputs: vec![("outputField", "dirOutput")],
            has_ng_template_context_guard: true,
            ..Default::default()
        }
        .into()]
    }

    const TEMPLATE: &str = r#"<div dir #ref="dir">{{ref.value}}</div><ng-template #ref2></ng-template>{{ref2.value2}}"#;

    #[test]
    fn should_trace_references_to_a_directive_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, "(_t1).value");
    }

    #[test]
    fn should_trace_references_to_an_ng_template_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(
            &block,
            concat!(
                "var _t3 = (_t4 as any as i1.TemplateRef<any>); ",
                r#""" + (((_t3).value2));"#
            ),
        );
    }

    #[test]
    fn should_use_any_for_reference_types_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.check_type_of_non_dom_references = false
        });
        assert_contains(
            &block,
            concat!("var _t1 = _t2 as any; ", r#""" + (((_t1).value));"#),
        );
    }
}

mod config_check_type_of_attributes {
    use super::*;

    const TEMPLATE: &str = r#"<textarea dir disabled cols="3" [rows]="2">{{ref.value}}</textarea>"#;

    fn directives() -> Vec<TestDeclaration> {
        vec![TestDirective {
            name: "Dir",
            selector: Some("[dir]"),
            inputs: inputs(&[("disabled", "disabled"), ("cols", "cols"), ("rows", "rows")]),
            ..Default::default()
        }
        .into()]
    }

    #[test]
    fn should_assign_string_value_to_the_input_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, r#"_t1.disabled = ("");"#);
        assert_contains(&block, r#"_t1.cols = ("3");"#);
        assert_contains(&block, "_t1.rows = (2);");
    }

    #[test]
    fn should_use_any_for_attributes_but_still_check_bound_attributes_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.check_type_of_attributes = false
        });
        assert_not_contains(&block, r#""disabled""#);
        assert_not_contains(&block, r#""cols""#);
        assert_contains(&block, "_t1.rows = (2);");
    }
}

mod config_check_type_of_pipes {
    use super::*;

    const TEMPLATE: &str = "{{a | test:b:c}}";

    fn pipes() -> Vec<TestDeclaration> {
        vec![TestPipe {
            name: "TestPipe",
            pipe_name: "test",
            ..Default::default()
        }
        .into()]
    }

    #[test]
    fn should_check_types_of_pipes_when_enabled() {
        let block = tcb(TEMPLATE, &pipes());
        assert_contains(&block, "var _pipe1 = null! as i0.TestPipe;");
        assert_contains(
            &block,
            "(_pipe1.transform(((this).a), ((this).b), ((this).c)));",
        );
    }

    #[test]
    fn should_not_check_types_of_pipes_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &pipes(), |c| c.check_type_of_pipes = false);
        assert_contains(&block, "var _pipe1 = null! as i0.TestPipe;");
        assert_contains(
            &block,
            "((_pipe1.transform as any)(((this).a), ((this).b), ((this).c))",
        );
    }

    #[test]
    fn should_preserve_type_inference_without_explicitly_filling_generic_arguments() {
        let generic_pipes: Vec<TestDeclaration> = vec![TestPipe {
            name: "GenericPipe",
            pipe_name: "generic",
            is_generic: true,
            ..Default::default()
        }
        .into()];
        // Test that generic pipes are instantiated like `var _pipe1 = null! as i0.GenericPipe;`
        // instead of getting artificial padded `any` type arguments `i0.GenericPipe<any>`.
        let block = tcb("{{a | generic}}", &generic_pipes);
        assert_contains(&block, "var _pipe1 = null! as i0.GenericPipe;");
        assert_not_contains(&block, "var _pipe1 = null! as i0.GenericPipe<any>;");
    }
}

mod config_strict_safe_navigation_types {
    use super::*;

    const TEMPLATE: &str = "{{a?.b}} {{a?.method()}} {{a?.[0]}} {{a.optionalMethod?.()}}";

    #[test]
    fn should_use_undefined_for_safe_navigation_operations_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, "(((this).a))?.method?.())");
        assert_contains(&block, "((((this).a))?.b)");
        assert_contains(&block, "((((this).a))?.[0])");
        assert_contains(&block, "(((((this).a)).optionalMethod))?.())");
    }

    #[test]
    fn should_use_undefined_for_safe_navigation_operations_when_using_the_safenavigationmigration_magic_function(
    ) {
        // This behavior is _wrong_ but this is where we are today.
        // See https://github.com/angular/angular/issues/37622
        let template = "{{$safeNavigationMigration(a?.b)}} {{$safeNavigationMigration(a?.method())}} {{$safeNavigationMigration(a?.[0])}} {{$safeNavigationMigration(a.optionalMethod?.())}}";
        let block = tcb(template, &directives());
        assert_contains(&block, "((((this).a))?.method?.())");
        assert_contains(&block, "((((this).a))?.b)");
        assert_contains(&block, "((((this).a))?.[0])");
        assert_contains(&block, "((((((this).a)).optionalMethod))?.())");
    }

    #[test]
    fn should_use_an_any_type_for_safe_navigation_operations_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.strict_safe_navigation_types = false
        });
        assert_contains(&block, "((((((this).a))!.method as any) as any)())");
        assert_contains(&block, "((((this).a))!.b as any)");
        assert_contains(&block, "(((((this).a))![0] as any)");
        assert_contains(&block, "((((((this).a)).optionalMethod))!() as any)");
    }

    #[test]
    fn should_produce_correct_ts_expression_without_extra_parentheses_for_safe_navigation_chains() {
        assert_contains(&tcb("{{ a?.b.c }}", &directives()), "((((this).a))?.b.c)");
        assert_contains(
            &tcb("{{ a?.b.c.d }}", &directives()),
            "((((this).a))?.b.c.d)",
        );
        // Safe property read receiver wraps
        assert_contains(
            &tcb("{{ a?.b?.c }}", &directives()),
            "(((((this).a))?.b)?.c)",
        );
        assert_contains(
            &tcb("{{ a?.b['c'].d }}", &directives()),
            r#"((((this).a))?.b["c"].d)"#,
        );
        // convertToSafeCall no longer wraps
        assert_contains(
            &tcb("{{ a?.b().c }}", &directives()),
            "((((this).a))?.b?.().c)",
        );
        // SafeCall receiver wraps
        assert_contains(
            &tcb("{{ a?.b?.().c }}", &directives()),
            "(((((this).a))?.b)?.().c)",
        );
    }
}

mod config_strict_safe_navigation_types_view_engine_bug_emulation {
    use super::*;

    const TEMPLATE: &str =
        "{{a.method()?.b}} {{a()?.method()}} {{a.method()?.[0]}} {{a.method()?.otherMethod?.()}}";

    #[test]
    fn should_check_the_presence_of_a_property_method_on_the_receiver_when_enabled() {
        let block = tcb(TEMPLATE, &directives());
        assert_contains(&block, "(((((this).a)).method())?.b)");
        assert_contains(&block, "(((this).a())?.method?.())");
        assert_contains(&block, "(((((this).a)).method())?.[0])");
        assert_contains(&block, "((((((this).a)).method())?.otherMethod)?.())");
    }

    #[test]
    fn should_not_check_the_presence_of_a_property_method_on_the_receiver_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &directives(), |c| {
            c.strict_safe_navigation_types = false
        });
        assert_contains(&block, "(((((this).a)).method()) as any).b");
        assert_contains(&block, "(((((this).a()) as any).method as any)())");
        assert_contains(&block, "(((((this).a)).method()) as any)[0]");
        assert_contains(
            &block,
            "(((((((this).a)).method()) as any).otherMethod)!() as any)",
        );
    }
}

mod config_strict_context_generics {
    use super::*;

    const TEMPLATE: &str = "Test";

    #[test]
    fn should_use_the_generic_type_of_the_context_when_enabled() {
        let block = tcb(TEMPLATE, &[]);
        assert_contains(&block, "function _tcb1<T extends string>(this: i0.Test<T>)");
    }

    #[test]
    fn should_use_any_for_the_context_generic_type_when_disabled() {
        let block = tcb_with_config(TEMPLATE, &[], |c| c.use_context_generic_type = false);
        assert_contains(&block, "function _tcb1(this: i0.Test<any>)");
    }
}

mod config_check_access_modifiers_for_input_bindings {
    use super::*;

    const TEMPLATE: &str = r#"<div dir [inputA]="foo"></div>"#;

    #[test]
    fn should_assign_restricted_properties_via_element_access_for_field_names_that_are_not_js_identifiers(
    ) {
        let directives: Vec<TestDeclaration> = vec![TestDirective {
            name: "Dir",
            selector: Some("[dir]"),
            inputs: inputs(&[("some-input.xs", "inputA")]),
            restricted_input_fields: vec!["some-input.xs"],
            string_literal_input_fields: vec!["some-input.xs"],
            ..Default::default()
        }
        .into()];
        let block = tcb_with_config(TEMPLATE, &directives, |c| {
            c.honor_access_modifiers_for_input_bindings = true
        });
        assert_contains(
            &block,
            concat!(
                "var _t1 = null! as i0.Dir; ",
                r#"_t1["some-input.xs"] = (((this).foo)); "#
            ),
        );
    }

    #[test]
    fn should_assign_restricted_properties_via_property_access() {
        let directives: Vec<TestDeclaration> = vec![TestDirective {
            name: "Dir",
            selector: Some("[dir]"),
            inputs: inputs(&[("fieldA", "inputA")]),
            restricted_input_fields: vec!["fieldA"],
            ..Default::default()
        }
        .into()];
        let block = tcb_with_config(TEMPLATE, &directives, |c| {
            c.honor_access_modifiers_for_input_bindings = true
        });
        assert_contains(
            &block,
            concat!(
                "var _t1 = null! as i0.Dir; ",
                "_t1.fieldA = (((this).foo)); "
            ),
        );
    }
}

#[test]
fn should_not_assert_the_type_for_dom_events_bound_on_void_elements_when_disabled() {
    let result = tcb_with_config(
        r#"<input (input)="handleInput($event.target.value)">"#,
        &[],
        |c| c.allow_dom_event_assertion = false,
    );
    assert_not_contains(&result, "ɵassertType");
}

mod config_allow_signals_in_two_way_bindings {
    use super::*;

    #[test]
    fn should_not_unwrap_signals_in_two_way_binding_expressions() {
        let template = r#"<div twoWay [(input)]="value"></div>"#;
        let directives: Vec<TestDeclaration> = vec![TestDirective {
            name: "TwoWay",
            selector: Some("[twoWay]"),
            inputs: inputs(&[("input", "input")]),
            outputs: vec![("inputChange", "inputChange")],
            ..Default::default()
        }
        .into()];
        let block = tcb_with_config(template, &directives, |c| {
            c.allow_signals_in_two_way_bindings = false
        });
        assert_not_contains(&block, "ɵunwrapWritableSignal");
    }

    #[test]
    fn should_not_unwrap_signals_in_two_way_bindings_to_generic_directives() {
        let template = r#"<div twoWay [(input)]="value"></div>"#;
        let directives: Vec<TestDeclaration> = vec![TestDirective {
            name: "TwoWay",
            selector: Some("[twoWay]"),
            inputs: inputs(&[("input", "input")]),
            outputs: vec![("inputChange", "inputChange")],
            is_generic: true,
            ..Default::default()
        }
        .into()];
        let block = tcb_with_config(template, &directives, |c| {
            c.allow_signals_in_two_way_bindings = false
        });
        assert_not_contains(&block, "ɵunwrapWritableSignal");
    }
}
