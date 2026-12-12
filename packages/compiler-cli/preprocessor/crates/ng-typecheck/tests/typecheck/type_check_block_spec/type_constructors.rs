//! `describe('type constructors')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_handle_missing_property_bindings() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA"), ("fieldB", "inputB")]),
        is_generic: true,
        ..Default::default()
    }
    .into()];
    let actual = tcb(template, &directives);
    assert_contains(
        &actual,
        r#"const _ctor1: <T extends string = any>(init: Pick<i0.Dir<T>, "fieldA" | "fieldB">) => i0.Dir<T> = null!;"#,
    );
    assert_contains(
        &actual,
        r#"var _t1 = _ctor1({ "fieldA": (((this).foo)), "fieldB": 0 as any });"#,
    );
}

#[test]
fn should_handle_multiple_bindings_to_the_same_property() {
    let template = r#"<div dir [inputA]="1" [inputA]="2"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA")]),
        is_generic: true,
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, r#""fieldA": (1)"#);
    assert_not_contains(&block, r#""fieldA": (2)"#);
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
        is_generic: true,
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_not_contains(&block, "Dir.ngTypeCtor");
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
        is_generic: true,
        ..Default::default()
    }
    .into()];

    let actual = tcb(template, &directives);
    assert_contains(
        &actual,
        r#"const _ctor1: <T extends string = any>(init: Pick<i0.Dir<T>, "input">) => i0.Dir<T> = null!;"#,
    );
    assert_contains(
        &actual,
        r#"var _t2 = _ctor1({ "input": (null!) }); var _t1 = _t2; _t2.input = (_t1);"#,
    );
}

#[test]
fn should_generate_circular_references_between_two_generic_directives_correctly() {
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
            is_generic: true,
            ..Default::default()
        }
        .into(),
        TestDirective {
            name: "DirB",
            selector: Some("[dir-b]"),
            export_as: Some(vec!["dirB"]),
            inputs: inputs(&[("inputB", "inputB")]),
            is_generic: true,
            ..Default::default()
        }
        .into(),
    ];
    let actual = tcb(template, &directives);
    assert_contains(
        &actual,
        r#"const _ctor1: <T extends string = any>(init: Pick<i0.DirA<T>, "inputA">) => i0.DirA<T> = null!; const _ctor2: <T extends string = any>(init: Pick<i0.DirB<T>, "inputB">) => i0.DirB<T> = null!;"#,
    );
    assert_contains(
        &actual,
        concat!(
            r#"var _t4 = _ctor1({ "inputA": (null!) }); "#,
            "var _t3 = _t4; ",
            r#"var _t2 = _ctor2({ "inputB": (_t3) }); "#,
            "var _t1 = _t2; ",
            "_t4.inputA = (_t1); ",
            "_t2.inputB = ((_t3));",
        ),
    );
}

#[test]
fn should_handle_empty_bindings() {
    let template = r#"<div dir-a [inputA]=""></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        inputs: inputs(&[("inputA", "inputA")]),
        is_generic: true,
        ..Default::default()
    }
    .into()];
    assert_contains(&tcb(template, &directives), r#""inputA": (undefined)"#);
}

#[test]
fn should_handle_bindings_without_value() {
    let template = r#"<div dir-a [inputA]></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        inputs: inputs(&[("inputA", "inputA")]),
        is_generic: true,
        ..Default::default()
    }
    .into()];
    assert_contains(&tcb(template, &directives), r#""inputA": (undefined)"#);
}

#[test]
fn should_use_coercion_types_if_declared() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA")]),
        is_generic: true,
        coerced_input_fields: vec!["fieldA"],
        ..Default::default()
    }
    .into()];
    assert_contains(
        &tcb(template, &directives),
        "var _t1 = null! as typeof i0.Dir.ngAcceptInputType_fieldA; _t1 = (((this).foo));",
    );
}

#[test]
fn should_handle_coercion_type_that_needs_to_be_quoted_on_a_generic_directive() {
    let template = r#"<div dir [inputA]="foo"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: inputs(&[("fieldA", "inputA"), ("aria-label", "aria-label")]),
        coerced_input_fields: vec!["aria-label"],
        is_generic: true,
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);

    assert_contains(
        &block,
        concat!(
            r#"const _ctor1: <T extends string = any>(init: Pick<i0.Dir<T>, "fieldA"> & "#,
            r#"{ "aria-label": typeof i0.Dir["ngAcceptInputType_aria-label"]; }) => i0.Dir<T> = null!;"#,
        ),
    );
    assert_contains(
        &block,
        r#"var _t1 = _ctor1({ "fieldA": (((this).foo)), "aria-label": 0 as any });"#,
    );
}
