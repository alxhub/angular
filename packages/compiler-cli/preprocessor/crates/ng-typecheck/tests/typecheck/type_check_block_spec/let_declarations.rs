//! `describe('let declarations')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_generate_let_declarations_as_constants() {
    let result = tcb(
        r#"
        @let one = 1;
        @let two = 2;
        @let sum = one + two;
        {{sum}}
      "#,
        &[],
    );

    assert_contains(&result, "const _t1 = (1);");
    assert_contains(&result, "const _t2 = (2);");
    assert_contains(&result, "const _t3 = ((_t1) + (_t2));");
    assert_contains(&result, r#""" + (_t3);"#);
}

#[test]
fn should_rewrite_references_to_let_declarations_inside_event_listeners() {
    let result = tcb(
        r#"
        @let value = 1;
        <button (click)="doStuff(value)"></button>
      "#,
        &[],
    );

    assert_contains(&result, "const _t1 = (1);");
    assert_contains(&result, r#"var _t2 = document.createElement("button");"#);
    assert_contains(
        &result,
        r#"_t2.addEventListener("click", ($event): any => { (this).doStuff(_t1); });"#,
    );
}

#[test]
fn should_rewrite_writes_to_let_declarations_with_update_operators() {
    let result = tcb(
        r#"
        @let value = 1;
        <button (click)="value++"></button>
      "#,
        &[],
    );

    assert_contains(&result, "const _t1 = (1);");
    assert_contains(&result, "(_t1++)");
}
