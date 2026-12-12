//! `describe('selectorless')` of `type_check_block_spec.ts`.

use crate::testing::*;
use ng_template_parser::render3::view::template::ParseTemplateOptions;
use ng_typecheck::api::TemplateGuardType;

fn selectorless_tcb(template: &str, declarations: &[TestDeclaration]) -> String {
    tcb_full(
        template,
        declarations,
        |_| {},
        TcbOptions::default(),
        ParseTemplateOptions {
            enable_selectorless: true,
            ..Default::default()
        },
    )
}

#[test]
fn should_generate_component_input_bindings() {
    let template = r#"<Comp [dynamic]="value" static="staticValue"/>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Comp",
        is_component: true,
        selector: None,
        is_standalone: true,
        inputs: inputs(&[("dynamic", "dynamic"), ("static", "static")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Comp;");
    assert_contains(&block, "_t1.dynamic = (((this).value));");
    assert_contains(&block, r#"_t1.static = ("staticValue");"#);
}

#[test]
fn should_generate_directive_input_bindings() {
    let template = r#"<div @Dir([dynamic]="value" static="staticValue")></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_standalone: true,
        inputs: inputs(&[("dynamic", "dynamic"), ("static", "static")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Dir;");
    assert_contains(&block, "_t1.dynamic = (((this).value));");
    assert_contains(&block, r#"_t1.static = ("staticValue");"#);
}

#[test]
fn should_generate_directive_input_bindings_on_an_ng_template() {
    let template = r#"<ng-template @Dir([dynamic]="value" static="staticValue")></ng-template>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_standalone: true,
        inputs: inputs(&[("dynamic", "dynamic"), ("static", "static")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Dir;");
    assert_contains(&block, "_t1.dynamic = (((this).value));");
    assert_contains(&block, r#"_t1.static = ("staticValue");"#);
}

#[test]
fn should_generate_type_guards_on_a_template_with_directives() {
    let template = r#"<ng-template @Dir([someInput]="value")>{{value}}</ng-template>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_standalone: true,
        inputs: inputs(&[("someInput", "someInput")]),
        ng_template_guards: vec![guard("someInput", TemplateGuardType::Binding)],
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Dir;");
    assert_contains(&block, "_t1.someInput = (((this).value));");
    assert_contains(
        &block,
        r#"if (((this).value)) { "" + (((this).value)); }; }"#,
    );
}

#[test]
fn should_generate_bindings_for_unclaimed_component_inputs() {
    let template = r#"<Comp [claimed]="value" [uncalimed]="unclaimedValue"/>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Comp",
        is_component: true,
        selector: None,
        is_standalone: true,
        inputs: inputs(&[("claimed", "claimed")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Comp;");
    assert_contains(&block, "_t1.claimed = (((this).value));");
    assert_contains(&block, "((this).unclaimedValue);");
}

// This raises a diagnostic that will be tested separately.
#[test]
fn should_not_generate_bindings_for_unclaimed_directive_inputs() {
    let template = r#"<div @Dir([claimed]="value" [uncalimed]="unclaimedValue")></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_standalone: true,
        inputs: inputs(&[("claimed", "claimed")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Dir;");
    assert_contains(&block, "_t1.claimed = (((this).value));");
    assert_not_contains(&block, "unclaimedValue");
}

#[test]
fn should_generate_component_output_bindings() {
    let template = r#"<Comp (someEvent)="handleEvent($event)"/>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Comp",
        is_component: true,
        selector: None,
        is_standalone: true,
        outputs: vec![("someEvent", "someEvent")],
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Comp;");
    assert_contains(
        &block,
        r#"_t1["someEvent"].subscribe(($event): any => { (this).handleEvent($event); });"#,
    );
}

#[test]
fn should_generate_directive_output_bindings() {
    let template = r#"<div @Dir((someEvent)="handleEvent($event)")></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_standalone: true,
        outputs: vec![("someEvent", "someEvent")],
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.Dir;");
    assert_contains(
        &block,
        r#"_t1["someEvent"].subscribe(($event): any => { (this).handleEvent($event); });"#,
    );
}

#[test]
fn should_generate_unclaimed_component_output_bindings_for_a_node_without_a_tag_name() {
    let template = r#"<Comp (click)="handleEvent($event)"/>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Comp",
        is_component: true,
        selector: None,
        is_standalone: true,
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(
        &block,
        r#"var _t1 = document.createElement("ng-component");"#,
    );
    assert_contains(
        &block,
        r#"_t1.addEventListener("click", ($event): any => { (this).handleEvent($event); });"#,
    );
}

#[test]
fn should_generate_unclaimed_component_output_bindings_for_a_node_with_a_tag_name() {
    let template = r#"<Comp:button (click)="handleEvent($event)"/>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Comp",
        is_component: true,
        selector: None,
        is_standalone: true,
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, r#"var _t1 = document.createElement("button");"#);
    assert_contains(
        &block,
        r#"_t1.addEventListener("click", ($event): any => { (this).handleEvent($event); });"#,
    );
}

// This raises a diagnostic that will be tested separately.
#[test]
fn should_not_generate_unclaimed_directive_output_bindings() {
    let template = r#"<div @Dir((click)="handleEvent($event)")></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_standalone: true,
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_not_contains(&block, "Dir");
    assert_not_contains(&block, "addEventListener");
}

#[test]
fn should_not_match_directives_by_selector_when_selectorless_is_enabled() {
    let template = r#"<div my-dir [dirInput]="value"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[my-dir]"),
        is_standalone: true,
        inputs: inputs(&[("dirInput", "dirInput")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_not_contains(&block, "Dir");
    assert_not_contains(&block, "dirInput");
    assert_contains(&block, "((this).value);");
}

#[test]
fn should_generate_local_references_to_components() {
    let template = "<Comp #foo>{{foo.bar}}</Comp>";
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Comp",
        is_component: true,
        selector: None,
        is_standalone: true,
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t2 = null! as i0.Comp;");
    assert_contains(&block, "var _t1 = _t2;");
    assert_contains(&block, r#""" + (((_t1).bar));"#);
}

#[test]
fn should_generate_local_references_to_directives() {
    let template = "<div @Dir(#foo)>{{foo.bar}}</div>";
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_standalone: true,
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(&block, "var _t2 = null! as i0.Dir;");
    assert_contains(&block, "var _t1 = _t2;");
    assert_contains(&block, r#""" + (((_t1).bar));"#);
}

#[test]
fn should_generate_input_binding_for_generic_component() {
    let template = r#"<Comp [input]="value"/>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Comp",
        is_component: true,
        selector: None,
        is_generic: true,
        is_standalone: true,
        inputs: inputs(&[("input", "input")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(
        &block,
        r#"const _ctor1: <T extends string = any>(init: Pick<i0.Comp<T>, "input">) => i0.Comp<T> = null!;"#,
    );
    assert_contains(
        &block,
        r#"var _t1 = _ctor1({ "input": (((this).value)) });"#,
    );
    assert_contains(&block, "_t1.input = (((this).value));");
}

#[test]
fn should_generate_input_binding_for_generic_directive() {
    let template = r#"<div @Dir([input]="value")></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: None,
        is_generic: true,
        is_standalone: true,
        inputs: inputs(&[("input", "input")]),
        ..Default::default()
    }
    .into()];
    let block = selectorless_tcb(template, &directives);
    assert_contains(
        &block,
        r#"const _ctor1: <T extends string = any>(init: Pick<i0.Dir<T>, "input">) => i0.Dir<T> = null!;"#,
    );
    assert_contains(
        &block,
        r#"var _t1 = _ctor1({ "input": (((this).value)) });"#,
    );
    assert_contains(&block, "_t1.input = (((this).value));");
}
