//! `describe('arrow functions')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_generate_an_arrow_function_that_uses_only_local_parameters() {
    let template = r#"<button (click)="withCallback((a, b) => a + b)"></button>"#;
    assert_contains(
        &tcb(template, &[]),
        "(this).withCallback((a, b) => (a) + (b));",
    );
}

#[test]
fn should_generate_an_arrow_function_that_references_class_members() {
    let template =
        r#"<button (click)="withCallback((a) => componentFn(a + componentProp))"></button>"#;
    assert_contains(
        &tcb(template, &[]),
        "(this).withCallback(a => (this).componentFn((a) + (((this).componentProp))));",
    );
}

#[test]
fn should_generate_an_arrow_function_that_accesses_higher_level_parameters() {
    assert_contains(
        &tcb("{{() => () => (a) => () => () => a + 1}}", &[]),
        "(() => () => a => () => () => (a) + (1)",
    );
}

/// `should generate an arrow function that accesses a class member with the same name as a
/// parameter through `this``
#[test]
fn should_generate_an_arrow_function_that_accesses_a_class_member_with_the_same_name_as_a_parameter_through_this(
) {
    let template = r#"<button (click)="withCallback((a) => a + this.a)"></button>"#;
    assert_contains(
        &tcb(template, &[]),
        "(this).withCallback(a => (a) + (((this).a)));",
    );
}

/// `should generate an arrow function that accesses a class member with the same name as a
/// higher-level parameter through `this``
#[test]
fn should_generate_an_arrow_function_that_accesses_a_class_member_with_the_same_name_as_a_higher_level_parameter_through_this(
) {
    let template = r#"<button (click)="withCallback(a => b => () => a + b + this.a + this.b + someOtherProp)"></button>"#;
    assert_contains(
        &tcb(template, &[]),
        "(this).withCallback(a => b => () => ((((a) + (b)) + (((this).a))) + (((this).b))) + (((this).someOtherProp)));",
    );
}

#[test]
fn should_generate_an_arrow_function_that_references_local_symbols() {
    let template = r#"
        @let one = 1;
        <input #someInput/>
        <button (click)="withCallback(() => one + someInput.value)"></button>
      "#;

    let result = tcb(template, &[]);
    assert_contains(&result, "const _t1 = (1);");
    // _t2 is the button which we don't care about in this test.
    assert_contains(&result, "var _t3 = _t4;");
    assert_contains(&result, r#"var _t4 = document.createElement("input");"#);
    assert_contains(
        &tcb(template, &[]),
        "(this).withCallback(() => (_t1) + (((_t3).value)));",
    );
}

#[test]
fn should_add_span_info_to_arrow_function_parameters() {
    let result = tcb_with_spans("{{(a, b) => a + b}}", &[]);
    assert_contains(&result, "((a /*3,4*/, b /*6,7*/) =>");
}

#[test]
fn should_support_any_inside_an_arrow_function() {
    let template = r#"<button (click)="sig.update(prev => acceptsString($any(prev)))"></button>"#;
    let result = tcb(template, &[]);
    assert_contains(
        &result,
        "(((this).sig)).update(prev => (this).acceptsString((prev as any)));",
    );
}

#[test]
fn should_resolve_calls_and_writes_to_shadowed_arrow_function_parameters() {
    let template = r#"
        @for (item of items; track $index) {
          <button (click)="run((item) => acceptsNumber(item()))"></button>
          <button (click)="run((item) => item = 1)"></button>
          <button (click)="run((str) => str += 1)"></button>
          <button (click)="inc((x) => x!++)"></button>
        }
      "#;
    let result = tcb(template, &[]);
    assert_contains(&result, "(this).run(item => (this).acceptsNumber(item()));");
    assert_contains(&result, "(this).run(item => (item) = (1));");
    assert_contains(&result, "(this).run(str => (str) += (1));");
    assert_contains(&result, "(this).inc(x => ((x)!++));");
}

#[test]
fn should_allow_arrow_function_parameters_in_for_track_expression() {
    let template = r#"
        @for (item of items; track item.tags.find((tag) => tag.primary)) {
          {{item.name}}
        }
      "#;
    let result = tcb(template, &[]);
    assert_contains(&result, "(((_t1).tags)).find(tag => ((tag).primary));");
}
