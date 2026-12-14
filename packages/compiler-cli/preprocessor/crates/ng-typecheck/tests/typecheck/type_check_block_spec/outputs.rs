//! `describe('outputs')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_emit_subscribe_calls_for_directive_outputs() {
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        outputs: vec![("outputField", "dirOutput")],
        ..Default::default()
    }
    .into()];
    let template = r#"<div dir (dirOutput)="foo($event)"></div>"#;
    let block = tcb(template, &directives);
    assert_contains(
        &block,
        r#"_t1["outputField"].subscribe(($event): any => { (this).foo($event); });"#,
    );
}

#[test]
fn should_emit_a_listener_function_with_animationevent_for_animation_events() {
    let template = r#"<div (@animation.done)="foo($event)"></div>"#;
    let block = tcb(template, &[]);
    assert_contains(
        &block,
        "($event: i1.AnimationEvent): any => { (this).foo($event); }",
    );
}

#[test]
fn should_emit_addeventlistener_calls_for_unclaimed_outputs() {
    let template = r#"<div (event)="foo($event)"></div>"#;
    let block = tcb(template, &[]);
    assert_contains(
        &block,
        r#"_t1.addEventListener("event", ($event): any => { (this).foo($event); });"#,
    );
}

#[test]
fn should_allow_to_cast_event_using_any() {
    let template = r#"<div (event)="foo($any($event))"></div>"#;
    let block = tcb(template, &[]);
    assert_contains(
        &block,
        r#"_t1.addEventListener("event", ($event): any => { (this).foo(($event as any)); });"#,
    );
}

#[test]
fn should_handle_any_cast_in_a_two_way_binding() {
    let template = r#"<div twoWay [(input)]="$any(value)"></div>"#;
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
        "_t1.input = i1.ɵunwrapWritableSignal(((((this).value) as any)));",
    );
}

#[test]
fn should_detect_writes_to_template_variables() {
    let template = r#"<ng-template let-v><div (event)="v = 3"></div></ng-template>"#;
    let block = tcb(template, &[]);
    assert_contains(
        &block,
        r#"_t3.addEventListener("event", ($event): any => { (_t2 = 3); });"#,
    );
}

#[test]
fn should_ignore_accesses_to_event_through_this() {
    let template = r#"<div (event)="foo(this.$event)"></div>"#;
    let block = tcb(template, &[]);
    assert_contains(
        &block,
        r#"_t1.addEventListener("event", ($event): any => { (this).foo(((this).$event)); });"#,
    );
}
