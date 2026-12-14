//! `describe('for loop blocks')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_generate_a_for_block() {
    let template = r#"
        @for (item of items; track item) {
          {{main(item)}}
        } @empty {
          {{empty()}}
        }
      "#;

    let result = tcb(template, &[]);
    assert_contains(&result, "for (const _t1 of (((this).items))!) {");
    assert_contains(&result, r#""" + ((this).main(_t1))"#);
    assert_contains(&result, r#""" + ((this).empty())"#);
}

#[test]
fn should_generate_a_for_block_with_implicit_variables() {
    let template = r#"
        @for (item of items; track item) {
          {{$index}} {{$first}} {{$last}} {{$even}} {{$odd}} {{$count}}
        }
      "#;

    let result = tcb(template, &[]);
    assert_contains(&result, "for (const _t1 of (((this).items))!) {");
    assert_contains(&result, "var _t2 = null! as number;");
    assert_contains(&result, "var _t3 = null! as boolean;");
    assert_contains(&result, "var _t4 = null! as boolean;");
    assert_contains(&result, "var _t5 = null! as boolean;");
    assert_contains(&result, "var _t6 = null! as boolean;");
    assert_contains(&result, "var _t7 = null! as number;");
    assert_contains(
        &result,
        r#""" + (_t2) + (_t3) + (_t4) + (_t5) + (_t6) + (_t7)"#,
    );
}

#[test]
fn should_generate_a_for_block_with_aliased_variables() {
    let template = r#"
        @for (item of items; track item; let i = $index, f = $first, l = $last, e = $even, o = $odd, c = $count) {
          {{i}} {{f}} {{l}} {{e}} {{o}} {{c}}
        }
      "#;

    let result = tcb(template, &[]);
    assert_contains(&result, "for (const _t1 of (((this).items))!) {");
    assert_contains(&result, "var _t2 = null! as number;");
    assert_contains(&result, "var _t3 = null! as boolean;");
    assert_contains(&result, "var _t4 = null! as boolean;");
    assert_contains(&result, "var _t5 = null! as boolean;");
    assert_contains(&result, "var _t6 = null! as boolean;");
    assert_contains(&result, "var _t7 = null! as number;");
    assert_contains(
        &result,
        r#""" + (_t2) + (_t3) + (_t4) + (_t5) + (_t6) + (_t7)"#,
    );
}

#[test]
fn should_read_both_implicit_variables_and_their_alias_at_the_same_time() {
    let template = r#"
        @for (item of items; track item; let i = $index) { {{$index}} {{i}} }
      "#;

    let result = tcb(template, &[]);
    assert_contains(&result, "for (const _t1 of (((this).items))!) {");
    assert_contains(&result, "var _t2 = null! as number;");
    assert_contains(&result, "var _t3 = null! as number;");
    assert_contains(&result, r#""" + (_t2) + (_t3)"#);
}

#[test]
fn should_read_variable_from_a_parent_for_loop() {
    let template = r#"
        @for (item of items; track item; let indexAlias = $index) {
          {{item}} {{indexAlias}}

          @for (inner of item.items; track inner) {
            {{item}} {{indexAlias}} {{inner}} {{$index}}
          }
        }
      "#;

    let result = tcb(template, &[]);
    assert_contains(
        &result,
        "for (const _t1 of (((this).items))!) { var _t2 = null! as number;",
    );
    assert_contains(&result, r#""" + (_t1) + (_t2)"#);
    assert_contains(
        &result,
        "for (const _t3 of (((_t1).items))!) { var _t4 = null! as number;",
    );
    assert_contains(&result, r#""" + (_t1) + ((_t2)) + (_t3) + (_t4)"#);
}

#[test]
fn should_generate_the_tracking_expression_of_a_for_loop() {
    let result = tcb(
        "@for (item of items; track trackingFn($index, item, prop)) {}",
        &[],
    );
    assert_contains(
        &result,
        "for (const _t1 of (((this).items))!) { var _t2 = null! as number;",
    );
    assert_contains(&result, "(this).trackingFn(_t2, _t1, ((this).prop));");
}

#[test]
fn should_not_generate_the_body_of_a_for_block_when_checkcontrolflowbodies_is_disabled() {
    let template = r#"
            @for (item of items; track item) {
              {{main(item)}}
            } @empty {
              {{empty()}}
            }
          "#;

    let result = tcb_with_config(template, &[], |c| c.check_control_flow_bodies = false);
    assert_contains(&result, "for (const _t1 of (((this).items))!) {");
    assert_not_contains(&result, ".main");
    assert_not_contains(&result, ".empty");
}

#[test]
fn should_wrap_compound_expressions_in_parentheses_before_appending_non_null_assertion() {
    let template = r#"
        @for (item of items && items.slice(0, 10); track item) {
          {{item}}
        }
      "#;

    let result = tcb(template, &[]);
    assert_contains(
        &result,
        "for (const _t1 of ((((this).items)) && ((((this).items)).slice(0, 10)))!) {",
    );
}
