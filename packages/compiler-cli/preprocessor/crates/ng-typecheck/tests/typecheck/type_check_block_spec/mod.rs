//! Port of `packages/compiler-cli/src/ngtsc/typecheck/test/type_check_block_spec.ts`.

use crate::testing::*;

mod arrow_functions;
mod conditional_blocks;
mod deferred_blocks;
mod for_loop_blocks;
mod host_directives;
mod import_generation;
mod let_declarations;
mod selectorless;
mod signal_forms;

mod config;
mod experimental_dom_checking_via_lib_dom_d_ts;
mod outputs;
mod template_guards;

mod type_constructors;

#[test]
fn should_generate_a_basic_block_for_a_binding() {
    assert_contains(
        &tcb("{{hello}} {{world}}", &[]),
        r#""" + (((this).hello)) + (((this).world));"#,
    );
}

#[test]
fn should_generate_an_animation_leave_function_call() {
    let template = r#"<p (animate.leave)="animateFn($event)"></p>"#;
    let results = tcb(template, &[]);
    assert_contains(
        &results,
        "($event: i1.AnimationCallbackEvent): any => { (this).animateFn($event); };",
    );
}

#[test]
fn should_generate_literal_map_expressions() {
    let template = "{{ method({foo: a, bar: b}) }}";
    assert_contains(
        &tcb(template, &[]),
        r#"(this).method(({ "foo": ((this).a), "bar": ((this).b) }))"#,
    );
}

#[test]
fn should_generate_literal_array_expressions() {
    let template = "{{ method([a, b]) }}";
    assert_contains(
        &tcb(template, &[]),
        "(this).method([((this).a), ((this).b)])",
    );
}

#[test]
fn should_parenthesize_literal_maps_bound_to_dom_properties() {
    let template = r#"<div [class]="{foo: true, bar: false}"></div>"#;
    assert_contains(
        &tcb(template, &[]),
        r#"if (true) { ({ "foo": true, "bar": false }); }"#,
    );
}

#[test]
fn should_handle_non_null_assertions() {
    let template = "{{a!}}";
    assert_contains(&tcb(template, &[]), "((((this).a))!)");
}

#[test]
fn should_handle_unary_operator() {
    let template = "{{-1}}";
    assert_contains(&tcb(template, &[]), "(-1)");
}

#[test]
fn should_assert_the_type_for_dom_events_bound_on_void_elements() {
    let result = tcb(r#"<input (input)="handleInput($event.target.value)">"#, &[]);
    assert_contains(&result, "i1.ɵassertType<typeof _t1>($event.target);");
    assert_contains(&result, "(this).handleInput((((($event).target)).value));");
}

#[test]
fn should_handle_keyed_property_access() {
    let template = "{{a[b]}}";
    assert_contains(&tcb(template, &[]), "(((this).a))[((this).b)]");
}

#[test]
fn should_handle_nested_ternary_expressions() {
    let template = "{{a ? b : c ? d : e}}";
    assert_contains(
        &tcb(template, &[]),
        "(((this).a) ? ((this).b) : ((((this).c) ? ((this).d) : (((this).e)))))",
    );
}

#[test]
fn should_handle_nullish_coalescing_operator() {
    assert_contains(&tcb("{{ a ?? b }}", &[]), "((((this).a)) ?? (((this).b)))");
    assert_contains(
        &tcb("{{ a ?? b ?? c }}", &[]),
        "((((((this).a)) ?? (((this).b)))) ?? (((this).c)))",
    );
    assert_contains(
        &tcb("{{ (a ?? b) + (c ?? e) }}", &[]),
        "(((((((this).a)) ?? (((this).b))))) + ((((((this).c)) ?? (((this).e))))))",
    );
}

#[test]
fn should_handle_typeof_expressions() {
    assert_contains(&tcb("{{typeof a}}", &[]), "typeof (((this).a))");
    assert_contains(&tcb("{{!(typeof a)}}", &[]), "!((typeof (((this).a))))");
    assert_contains(
        &tcb(r#"{{!(typeof a === "object")}}"#, &[]),
        r#"!(((typeof (((this).a))) === ("object")))"#,
    );
}

#[test]
fn should_handle_void_expressions() {
    assert_contains(&tcb("{{void a}}", &[]), "void (((this).a))");
    assert_contains(&tcb("{{!(void a)}}", &[]), "!((void (((this).a))))");
    assert_contains(
        &tcb(r#"{{!(void a === "object")}}"#, &[]),
        r#"!(((void (((this).a))) === ("object")))"#,
    );
}

#[test]
fn should_handle_assignment_expressions() {
    assert_contains(
        &tcb(r#"<b (click)="a = b"></b>"#, &[]),
        "(((this).a)) = (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a += b"></b>"#, &[]),
        "(((this).a)) += (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a -= b"></b>"#, &[]),
        "(((this).a)) -= (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a *= b"></b>"#, &[]),
        "(((this).a)) *= (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a /= b"></b>"#, &[]),
        "(((this).a)) /= (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a %= b"></b>"#, &[]),
        "(((this).a)) %= (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a **= b"></b>"#, &[]),
        "(((this).a)) **= (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a &&= b"></b>"#, &[]),
        "(((this).a)) &&= (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a ||= b"></b>"#, &[]),
        "(((this).a)) ||= (((this).b));",
    );
    assert_contains(
        &tcb(r#"<b (click)="a ??= b"></b>"#, &[]),
        "(((this).a)) ??= (((this).b));",
    );
    assert_contains(&tcb(r#"<b (click)="a++"></b>"#, &[]), "(((this).a)++)");
    assert_contains(&tcb(r#"<b (click)="a--"></b>"#, &[]), "(((this).a)--)");
    assert_contains(&tcb(r#"<b (click)="++a"></b>"#, &[]), "(++((this).a))");
    assert_contains(&tcb(r#"<b (click)="--a"></b>"#, &[]), "(--((this).a))");
}

#[test]
fn should_handle_exponentiation_expressions() {
    assert_contains(
        &tcb("{{a * b ** c + d}}", &[]),
        "(((((this).a)) * (((((this).b)) ** (((this).c))))) + (((this).d)))",
    );
    assert_contains(
        &tcb("{{a ** b ** c}}", &[]),
        "((((this).a)) ** (((((this).b)) ** (((this).c)))))",
    );
}

#[test]
fn should_handle_update_expressions_as_operands_of_an_exponentiation_expression() {
    assert_contains(
        &tcb(r#"<b (click)="a++ ** 2"></b>"#, &[]),
        "(((((this).a)++)) ** (2));",
    );
    assert_contains(
        &tcb(r#"<b (click)="++a ** 2"></b>"#, &[]),
        "(((++((this).a))) ** (2));",
    );
    assert_contains(
        &tcb(r#"<b (click)="2 ** a--"></b>"#, &[]),
        "((2) ** ((((this).a)--)));",
    );
}

#[test]
fn should_handle_in_expressions() {
    assert_contains(
        &tcb("{{'bar' in {bar: 'bar'} }}", &[]),
        r#"(("bar") in (({ "bar": "bar" })))"#,
    );
    assert_contains(
        &tcb("{{!('bar' in {bar: 'bar'}) }}", &[]),
        r#"!((("bar") in (({ "bar": "bar" }))))"#,
    );
}

#[test]
fn should_handle_instanceof_expressions() {
    assert_contains(
        &tcb("{{obj instanceof MyClass}}", &[]),
        "((((this).obj)) instanceof (((this).MyClass)))",
    );
    assert_contains(
        &tcb("{{!(obj instanceof MyClass)}}", &[]),
        "!(((((this).obj)) instanceof (((this).MyClass)))))",
    );
}

#[test]
fn should_handle_attribute_values_for_directive_inputs() {
    let template = r#"<div dir inputA="value"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir]"),
        inputs: inputs(&[("inputA", "inputA")]),
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        r#"_t1 = null! as i0.DirA; _t1.inputA = ("value");"#,
    );
}

#[test]
fn should_handle_multiple_bindings_to_the_same_property() {
    let template = r#"<div dir-a [inputA]="1" [inputA]="2"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        inputs: inputs(&[("inputA", "inputA")]),
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "_t1.inputA = (1);");
    assert_contains(&block, "_t1.inputA = (2);");
}

#[test]
fn should_handle_empty_bindings() {
    let template = r#"<div dir-a [inputA]=""></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        inputs: inputs(&[("inputA", "inputA")]),
        ..Default::default()
    }
    .into()];
    assert_contains(&tcb(template, &directives), "_t1.inputA = (undefined);");
}

#[test]
fn should_handle_bindings_without_value() {
    let template = r#"<div dir-a [inputA]></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        inputs: inputs(&[("inputA", "inputA")]),
        ..Default::default()
    }
    .into()];
    assert_contains(&tcb(template, &directives), "_t1.inputA = (undefined);");
}

#[test]
fn should_handle_implicit_vars_on_ng_template() {
    let template = "<ng-template let-a></ng-template>";
    assert_contains(&tcb(template, &[]), "var _t2 = _t1.$implicit;");
}

#[test]
fn should_handle_method_calls_of_template_variables() {
    let template = "<ng-template let-a>{{a(1)}}</ng-template>";
    assert_contains(&tcb(template, &[]), "var _t2 = _t1.$implicit;");
    assert_contains(&tcb(template, &[]), "_t2(1)");
}

#[test]
fn should_handle_implicit_vars_when_using_microsyntax() {
    let template = r#"<div *ngFor="let user of users"></div>"#;
    assert_contains(&tcb(template, &[]), "var _t2 = _t1.$implicit;");
}

#[test]
fn should_handle_direct_calls_of_an_implicit_template_variable() {
    let template = r#"<div *ngFor="let a of letters">{{a(1)}}</div>"#;
    assert_contains(&tcb(template, &[]), "var _t2 = _t1.$implicit;");
    assert_contains(&tcb(template, &[]), "_t2(1)");
}

#[test]
fn should_handle_template_literals() {
    assert_contains(&tcb("{{ `hello world` }}", &[]), r#""" + (`hello world`);"#);
    assert_contains(
        &tcb("{{ `hello ${name}!!!` }}", &[]),
        r#""" + (`hello ${((this).name)}!!!`);"#,
    );
    assert_contains(
        &tcb("{{ `${a} - ${b} - ${c}` }}", &[]),
        r#""" + (`${((this).a)} - ${((this).b)} - ${((this).c)}`);"#,
    );
    assert_contains(
        &tcb("{{ `a${`hello ${name}`}b` }}", &[]),
        "(`a${`hello ${((this).name)}`}b`)",
    );
}

#[test]
fn should_handle_tagged_template_literals() {
    assert_contains(
        &tcb("{{ tag`hello world` }}", &[]),
        r#""" + (((this).tag)`hello world`);"#,
    );
    assert_contains(
        &tcb("{{ tag`hello ${name}!!!` }}", &[]),
        r#""" + (((this).tag)`hello ${((this).name)}!!!`);"#,
    );
    assert_contains(
        &tcb("{{ tag`${a} - ${b} - ${c}` }}", &[]),
        r#""" + (((this).tag)`${((this).a)} - ${((this).b)} - ${((this).c)}`);"#,
    );
}

#[test]
fn should_escape_characters_in_template_literals() {
    assert_contains(&tcb(r"{{ `a\`b` }}", &[]), r"(`a\`b`)");
    assert_contains(&tcb(r"{{ `a\${b}` }}", &[]), r"(`a$\{b}`)");
    assert_contains(&tcb(r"{{ `a\\b` }}", &[]), r"(`a\\b`)");
    assert_contains(
        &tcb(r"{{ `a\`${middle}\`b` }}", &[]),
        r"(`a\`${((this).middle)}\`b`)",
    );
}

#[test]
fn should_generate_regular_expressions() {
    let template = r#"{{ /\d+/g.test("123") }}"#;
    assert_contains(&tcb(template, &[]), r#"(((/\d+/g)).test("123"))"#);
}

#[test]
fn should_only_generate_code_for_dom_elements_that_are_actually_referenced() {
    let template = r#"
      <div></div>
      <button #me (click)="handle(me)"></button>
    "#;
    let block = tcb(template, &[]);
    assert_not_contains(&block, r#""div""#);
    assert_contains(
        &block,
        r#"var _t1 = document.createElement("button"); var _t2 = _t1; _t1.addEventListener"#,
    );
}

#[test]
fn should_generate_code_for_event_targeting_window() {
    let block = tcb(r#"<button (window:scroll)="handle()"></button>"#, &[]);
    assert_contains(
        &block,
        r#"window.addEventListener("scroll", ($event): any => { (this).handle(); });"#,
    );
}

#[test]
fn should_generate_code_for_event_targeting_document() {
    let block = tcb(r#"<button (document:click)="handle()"></button>"#, &[]);
    assert_contains(
        &block,
        r#"document.addEventListener("click", ($event): any => { (this).handle(); });"#,
    );
}

#[test]
fn should_only_generate_directive_declarations_that_have_bindings_or_are_referenced() {
    let template = r#"
      <div
        hasInput [input]="value"
        hasOutput (output)="handle()"
        hasReference #ref="ref"
        noReference
        noBindings>{{ref.a}}</div>
    "#;
    let directives: Vec<TestDeclaration> = vec![
        TestDirective {
            name: "HasInput",
            selector: Some("[hasInput]"),
            inputs: inputs(&[("input", "input")]),
            ..Default::default()
        }
        .into(),
        TestDirective {
            name: "HasOutput",
            selector: Some("[hasOutput]"),
            outputs: vec![("output", "output")],
            ..Default::default()
        }
        .into(),
        TestDirective {
            name: "HasReference",
            selector: Some("[hasReference]"),
            export_as: Some(vec!["ref"]),
            ..Default::default()
        }
        .into(),
        TestDirective {
            name: "NoReference",
            selector: Some("[noReference]"),
            export_as: Some(vec!["no-ref"]),
            ..Default::default()
        }
        .into(),
        TestDirective {
            name: "NoBindings",
            selector: Some("[noBindings]"),
            inputs: inputs(&[("unset", "unset")]),
            ..Default::default()
        }
        .into(),
    ];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.HasInput");
    assert_contains(&block, "_t1.input = (((this).value));");
    assert_contains(&block, "var _t2 = null! as i0.HasOutput");
    assert_contains(&block, r#"_t2["output"]"#);
    assert_contains(&block, "var _t4 = null! as i0.HasReference");
    assert_contains(&block, "var _t3 = _t4;");
    assert_contains(&block, "(_t3).a");
    assert_not_contains(&block, "NoBindings");
    assert_not_contains(&block, "NoReference");
}

#[test]
fn should_not_bind_inputs_outside_of_microsyntax_to_a_structural_directive() {
    let template = r#"
      <my-dir *ngFor="let foo of foos" [ngForTrackBy]="foo"></my-dir>
    "#;
    let directives: Vec<TestDeclaration> = vec![
        TestDirective {
            name: "NgFor",
            selector: Some("[ngFor][ngForOf]"),
            inputs: inputs(&[("ngForOf", "ngForOf"), ("ngForTrackBy", "ngForTrackBy")]),
            ..Default::default()
        }
        .into(),
        TestDirective {
            name: "MyDir",
            selector: Some("my-dir"),
            inputs: inputs(&[("ngForTrackBy", "ngForTrackBy")]),
            ..Default::default()
        }
        .into(),
    ];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.NgFor");
    assert_contains(&block, "_t1.ngForOf = (((this).foos))");
    assert_not_contains(&block, "_t1.ngForTrackBy");
    assert_contains(&block, "var _t4 = null! as i0.MyDir");
    assert_contains(&block, "_t4.ngForTrackBy =");
}

#[test]
fn should_bind_inputs_to_a_structural_directive_when_used_on_ng_template() {
    let template = r#"
      <ng-template ngFor [ngForOf]="foos" let-foo [ngForTrackBy]="foo"></ng-template>
    "#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "NgFor",
        selector: Some("[ngFor][ngForOf]"),
        inputs: inputs(&[("ngForOf", "ngForOf"), ("ngForTrackBy", "ngForTrackBy")]),
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.NgFor");
    assert_contains(&block, "_t1.ngForOf = (((this).foos))");
    assert_contains(&block, "_t1.ngForTrackBy = (((this).foo))");
}

#[test]
fn should_generate_a_forward_element_reference_correctly() {
    let template = r#"
      {{ i.value }}
      <input #i>
    "#;
    assert_contains(
        &tcb(template, &[]),
        r#"var _t2 = document.createElement("input"); var _t1 = _t2; "" + (((_t1).value));"#,
    );
}

#[test]
fn should_generate_a_forward_directive_reference_correctly() {
    let template = r#"
      {{d.value}}
      <div dir #d="dir"></div>
    "#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        export_as: Some(vec!["dir"]),
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        r#"var _t2 = null! as i0.Dir; var _t1 = _t2; "" + (((_t1).value));"#,
    );
}

#[test]
fn should_handle_style_and_class_bindings_specially() {
    let template = r#"
      <div [style]="a" [class]="b"></div>
    "#;
    let block = tcb(template, &[]);
    assert_contains(&block, "((this).a); ((this).b);");

    // There should be no assignments to the class or style properties.
    assert_not_contains(&block, ".class = ");
    assert_not_contains(&block, ".style = ");
}

#[test]
fn should_only_apply_property_bindings_to_directives() {
    let template = r#"
      <div dir [style.color]="'blue'" [class.strong]="false" [attr.enabled]="true"></div>
    "#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[
            ("color", "color"),
            ("strong", "strong"),
            ("enabled", "enabled"),
        ]),
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_not_contains(&block, "var _t1 = null! as Dir;");
    assert_not_contains(&block, r#""color""#);
    assert_not_contains(&block, r#""strong""#);
    assert_not_contains(&block, r#""enabled""#);
    assert_contains(&block, r#""blue"; false; true;"#);
}

#[test]
fn should_generate_a_circular_directive_reference_correctly() {
    let template = r#"
      <div dir #d="dir" [input]="d"></div>
    "#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        export_as: Some(vec!["dir"]),
        inputs: inputs(&[("input", "input")]),
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        "var _t2 = null! as i0.Dir; var _t1 = _t2; _t2.input = (_t1);",
    );
}

#[test]
fn should_generate_circular_references_between_two_directives_correctly() {
    let template = r#"
    <div #a="dirA" dir-a [inputA]="b">A</div>
    <div #b="dirB" dir-b [inputB]="a">B</div>
"#;
    let directives: Vec<TestDeclaration> = vec![
        TestDirective {
            name: "DirA",
            selector: Some("[dir-a]"),
            export_as: Some(vec!["dirA"]),
            inputs: inputs(&[("inputA", "inputA")]),
            ..Default::default()
        }
        .into(),
        TestDirective {
            name: "DirB",
            selector: Some("[dir-b]"),
            export_as: Some(vec!["dirB"]),
            inputs: inputs(&[("inputA", "inputB")]),
            ..Default::default()
        }
        .into(),
    ];
    assert_contains(
        &tcb(template, &directives),
        concat!(
            "var _t2 = null! as i0.DirB; ",
            "var _t1 = _t2; ",
            "var _t3 = null! as i0.DirA; ",
            "_t3.inputA = (_t1); ",
            "var _t4 = _t3; ",
            "_t2.inputA = (_t4);",
        ),
    );
}

#[test]
fn should_handle_undeclared_properties() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA")]),
        undeclared_input_fields: vec!["fieldA"],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_not_contains(&block, "var _t1 = null! as Dir;");
    assert_contains(&block, "(((this).foo)); ");
}

#[test]
fn should_assign_restricted_properties_to_temp_variables_by_default() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA")]),
        restricted_input_fields: vec!["fieldA"],
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        concat!(
            "var _t1 = null! as i0.Dir; ",
            r#"var _t2 = null! as (typeof _t1)["fieldA"]; "#,
            "null! as typeof _t1.fieldA; ",
            "_t2 = (((this).foo)); ",
        ),
    );
}

#[test]
fn should_assign_properties_via_element_access_for_field_names_that_are_not_js_identifiers() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("some-input.xs", "inputA")]),
        string_literal_input_fields: vec!["some-input.xs"],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(
        &block,
        r#"var _t1 = null! as i0.Dir; _t1["some-input.xs"] = (((this).foo)); "#,
    );
}

#[test]
fn should_handle_a_single_property_bound_to_multiple_fields() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("field1", "inputA"), ("field2", "inputA")]),
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        "var _t1 = null! as i0.Dir; _t1.field2 = _t1.field1 = (((this).foo));",
    );
}

#[test]
fn should_handle_a_single_property_bound_to_multiple_fields_where_one_of_them_is_coerced() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("field1", "inputA"), ("field2", "inputA")]),
        coerced_input_fields: vec!["field1"],
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        concat!(
            "var _t1 = null! as typeof i0.Dir.ngAcceptInputType_field1; ",
            "var _t2 = null! as i0.Dir; ",
            "_t2.field2 = _t1 = (((this).foo));",
        ),
    );
}

#[test]
fn should_handle_a_single_property_bound_to_multiple_fields_where_one_of_them_is_undeclared() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("field1", "inputA"), ("field2", "inputA")]),
        undeclared_input_fields: vec!["field1"],
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        "var _t1 = null! as i0.Dir; _t1.field2 = (((this).foo));",
    );
}

#[test]
fn should_use_coercion_types_if_declared() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA")]),
        coerced_input_fields: vec!["fieldA"],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_not_contains(&block, "var _t1 = null! as Dir;");
    assert_contains(
        &block,
        "var _t1 = null! as typeof i0.Dir.ngAcceptInputType_fieldA; _t1 = (((this).foo));",
    );
}

#[test]
fn should_use_coercion_types_if_declared_even_when_backing_field_is_not_declared() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA")]),
        coerced_input_fields: vec!["fieldA"],
        undeclared_input_fields: vec!["fieldA"],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_not_contains(&block, "var _t1 = null! as Dir;");
    assert_contains(
        &block,
        "var _t1 = null! as typeof i0.Dir.ngAcceptInputType_fieldA; _t1 = (((this).foo));",
    );
}

#[test]
fn should_use_transform_type_if_an_input_has_one() {
    let template = r#"<div dir [fieldA]="expr"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: vec![(
            "fieldA",
            TestInput::Mapping {
                binding_property_name: "fieldA",
                class_property_name: "fieldA",
                required: false,
                is_signal: false,
                // `ts.factory.createUnionTypeNode([BooleanKeyword, StringKeyword])`.
                transform_type: Some("boolean | string"),
            },
        )],
        coerced_input_fields: vec!["fieldA"],
        ..Default::default()
    }
    .into()];

    let block = tcb(template, &directives);

    assert_contains(
        &block,
        "var _t1 = null! as boolean | string; _t1 = (((this).expr));",
    );
}

#[test]
fn should_handle_any_casts() {
    let template = "{{$any(a)}}";
    let block = tcb(template, &[]);
    assert_contains(&block, "(((this).a) as any)");
}

#[test]
fn should_handle_any_accessed_through_this() {
    let template = "{{this.$any(a)}}";
    let block = tcb(template, &[]);
    assert_contains(&block, "((this).$any(((this).a)))");
}

#[test]
fn should_handle_any_accessed_through_a_property_read() {
    let template = "{{foo.$any(a)}}";
    let block = tcb(template, &[]);
    assert_contains(&block, "((((this).foo)).$any(((this).a)))");
}

#[test]
fn should_handle_a_two_way_binding_to_an_input_output_pair() {
    let template = r#"<div twoWay [(input)]="value"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "TwoWay",
        selector: Some("[twoWay]"),
        inputs: inputs(&[("input", "input")]),
        outputs: vec![("inputChange", "inputChange")],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.TwoWay;");
    assert_contains(
        &block,
        "_t1.input = i1.ɵunwrapWritableSignal((((this).value)));",
    );
}

#[test]
fn should_handle_a_two_way_binding_to_an_input_output_pair_of_a_generic_directive() {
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
    let block = tcb(template, &directives);
    assert_contains(
        &block,
        r#"const _ctor1: <T extends string = any>(init: Pick<i0.TwoWay<T>, "input">) => i0.TwoWay<T> = null!"#,
    );
    assert_contains(
        &block,
        r#"var _t1 = _ctor1({ "input": (i1.ɵunwrapWritableSignal(((this).value))) });"#,
    );
    assert_contains(
        &block,
        "_t1.input = i1.ɵunwrapWritableSignal((((this).value)));",
    );
}

#[test]
fn should_handle_a_two_way_binding_to_a_model() {
    let template = r#"<div twoWay [(input)]="value"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "TwoWay",
        selector: Some("[twoWay]"),
        inputs: vec![("input", signal_input("input", false))],
        outputs: vec![("inputChange", "inputChange")],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.TwoWay;");
    assert_contains(
        &block,
        "_t1.input[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = i1.ɵunwrapWritableSignal((((this).value)));",
    );
}

#[test]
fn should_handle_a_two_way_binding_to_an_input_with_a_transform() {
    let template = r#"<div twoWay [(input)]="value"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "TwoWay",
        selector: Some("[twoWay]"),
        inputs: vec![(
            "input",
            TestInput::Mapping {
                class_property_name: "input",
                binding_property_name: "input",
                required: false,
                is_signal: false,
                // `ts.factory.createUnionTypeNode([BooleanKeyword, StringKeyword])`.
                transform_type: Some("boolean | string"),
            },
        )],
        outputs: vec![("inputChange", "inputChange")],
        coerced_input_fields: vec!["input"],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as boolean | string;");
    assert_contains(&block, "_t1 = i1.ɵunwrapWritableSignal((((this).value)));");
}

#[test]
fn should_handle_an_input_binding_to_a_coerced_field_that_needs_to_be_quoted() {
    let template = r#"<div dir [aria-label]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("aria-label", "aria-label")]),
        coerced_input_fields: vec!["aria-label"],
        ..Default::default()
    }
    .into()];

    let block = tcb(template, &directives);
    assert_contains(
        &block,
        r#"var _t1 = null! as typeof i0.Dir["ngAcceptInputType_aria-label"];"#,
    );
    assert_contains(&block, "_t1 = (((this).foo));");
}

#[test]
fn should_use_any_type_for_type_constructors_with_bound_generic_params_when_use_inline_type_constructors_is_false(
) {
    let template = r#"
    <div dir
      [inputA]='foo'
      [inputB]='bar'
      ></div>
    "#;
    let declarations: Vec<TestDeclaration> = vec![TestDirective {
        // code: `
        //    interface PrivateInterface{};
        //    export class Dir<T extends PrivateInterface, U extends string> {};
        // `
        type_params: Some(vec![
            TestTypeParam {
                name: "T",
                constraint: Some("PrivateInterface"),
                default: None,
                // `PrivateInterface` is not exported, so the bound can't be emitted.
                emittable: false,
            },
            TestTypeParam {
                name: "U",
                constraint: Some("string"),
                default: None,
                emittable: true,
            },
        ]),
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("inputA", "inputA"), ("inputB", "inputB")]),
        is_generic: true,
        ..Default::default()
    }
    .into()];

    let rendered_tcb = tcb_with_config(template, &declarations, |c| {
        c.use_inline_type_constructors = false;
    });

    assert_contains(&rendered_tcb, "var _t1 = null! as i0.Dir<any, any>;");
    assert_contains(&rendered_tcb, "_t1.inputA = (((this).foo));");
    assert_contains(&rendered_tcb, "_t1.inputB = (((this).bar));");
}
