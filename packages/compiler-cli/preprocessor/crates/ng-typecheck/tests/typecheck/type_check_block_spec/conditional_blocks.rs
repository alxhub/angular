//! `describe('conditional blocks')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_generate_an_if_block() {
    let template = r#"
        @if (expr === 0) {
          {{main()}}
        } @else if (expr1 === 1) {
          {{one()}}
        } @else if (expr2 === 2) {
          {{two()}}
        } @else {
          {{other()}}
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            r#"if ((((this).expr)) === (0)) { "" + ((this).main()); } "#,
            r#"else if ((((this).expr1)) === (1)) { "" + ((this).one()); } "#,
            r#"else if ((((this).expr2)) === (2)) { "" + ((this).two()); } "#,
            r#"else { "" + ((this).other()); }"#,
        ),
    );
}

#[test]
fn should_generate_a_guard_expression_for_listener_inside_conditional() {
    let template = r#"
        @if (expr === 0) {
          <button (click)="zero()"></button>
        } @else if (expr === 1) {
          <button (click)="one()"></button>
        } @else if (expr === 2) {
          <button (click)="two()"></button>
        } @else {
          <button (click)="otherwise()"></button>
        }
      "#;

    let result = tcb(template, &[]);

    assert_contains(&result, "if ((((this).expr)) === (0)) { (this).zero(); }");
    assert_contains(
        &result,
        "if ((!((((this).expr)) === (0))) && ((((this).expr)) === (1))) { (this).one(); }",
    );
    assert_contains(
        &result,
        "if (((!((((this).expr)) === (0))) && (!((((this).expr)) === (1)))) && ((((this).expr)) === (2))) { (this).two(); }",
    );
    assert_contains(
        &result,
        "if (((!((((this).expr)) === (0))) && (!((((this).expr)) === (1)))) && (!((((this).expr)) === (2)))) { (this).otherwise(); }",
    );
}

/// `should generate an if block with an `as` expression`
#[test]
fn should_generate_an_if_block_with_an_as_expression() {
    let template = r#"@if (expr === 1; as alias) {
        {{alias}}
      }"#;

    assert_contains(
        &tcb(template, &[]),
        r#"var _t1 = ((((this).expr)) === (1)); if (((((this).expr)) === (1)) && _t1) { "" + (_t1); }; } }"#,
    );
}

/// `should generate an else if block with an `as` expression`
#[test]
fn should_generate_an_else_if_block_with_an_as_expression() {
    let template = r#"@if (expr === 1) {
        {{expr}}
      } @else if (expr === 2; as alias) {
        {{alias}}
      }"#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            r#"var _t1 = ((((this).expr)) === (2)); if ((((this).expr)) === (1)) { "" + (((this).expr)); } "#,
            r#"else if (((((this).expr)) === (2)) && _t1) { "" + (_t1); }"#,
        ),
    );
}

/// `should generate block where `@if` and `@else if` have the same alias name`
#[test]
fn should_generate_block_where_if_and_else_if_have_the_same_alias_name() {
    let template = r#"@if (expr === 1; as alias) {
        {{alias}}
      } @else if (expr === 2; as alias) {
        {{alias}}
      }"#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "var _t1 = ((((this).expr)) === (1)); var _t2 = ((((this).expr)) === (2)); ",
            r#"if (((((this).expr)) === (1)) && _t1) { "" + (_t1); } "#,
            r#"else if (((((this).expr)) === (2)) && _t2) { "" + (_t2); }"#,
        ),
    );
}

/// `should not generate the body of if blocks when `checkControlFlowBodies` is disabled`
#[test]
fn should_not_generate_the_body_of_if_blocks_when_checkcontrolflowbodies_is_disabled() {
    let template = r#"
          @if (expr === 0) {
            {{main()}}
          } @else if (expr1 === 1) {
            {{one()}}
          } @else if (expr2 === 2) {
            {{two()}}
          } @else {
            {{other()}}
          }
        "#;

    assert_contains(
        &tcb_with_config(template, &[], |c| c.check_control_flow_bodies = false),
        concat!(
            "if ((((this).expr)) === (0)) { } ",
            "else if ((((this).expr1)) === (1)) { } ",
            "else if ((((this).expr2)) === (2)) { } ",
            "else { }",
        ),
    );
}

#[test]
fn should_generate_a_switch_block() {
    let template = r#"
        @switch (expr) {
          @case (1) {
            {{one()}}
          }
          @case (2) {
            {{two()}}
          }
          @default {
            {{default()}}
          }
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "switch (((this).expr)) { ",
            r#"case 1: "" + ((this).one()); break; "#,
            r#"case 2: "" + ((this).two()); break; "#,
            r#"default: "" + ((this).default()); break; }"#,
        ),
    );
}

#[test]
fn should_generate_a_switch_block_with_a_falltrough_for_consecutive_cases() {
    let template = r#"
        @switch (expr) {
          @case ('one')
          @case ('two') {
            {{oneOrTwo()}}
          }
          @case ('three') {
            {{three()}}
          }
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "switch (((this).expr)) { ",
            r#"case "one": "#,
            r#"case "two": "" + ((this).oneOrTwo()); break; "#,
            r#"case "three": "" + ((this).three()); break; }"#,
        ),
    );
}

#[test]
fn should_generate_a_switch_block_with_a_fallthrough_to_default_case() {
    let template = r#"
        @switch (expr) {
          @case (1)
          @case (2) {
            {{oneOrTwo()}}
          }
          @case (3)
          @default {
            {{default()}}
          }
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "switch (((this).expr)) { ",
            "case 1: ",
            r#"case 2: "" + ((this).oneOrTwo()); break; "#,
            "case 3: ",
            r#"default: "" + ((this).default()); break; }"#,
        ),
    );
}

#[test]
fn should_generate_a_switch_block_that_only_has_a_default_case() {
    let template = r#"
        @switch (expr) {
          @default {
            {{default()}}
          }
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        r#"switch (((this).expr)) { default: "" + ((this).default()); break; }"#,
    );
}

#[test]
fn should_generate_a_guard_expression_for_a_listener_inside_a_switch_case() {
    let template = r#"
        @switch (expr) {
          @case (1) {
            <button (click)="one()"></button>
          }
          @case (2) {
            <button (click)="two()"></button>
          }
          @default {
            <button (click)="default()"></button>
          }
        }
      "#;

    let result = tcb(template, &[]);

    assert_contains(&result, "if (((this).expr) === 1) { (this).one(); }");
    assert_contains(&result, "if (((this).expr) === 2) { (this).two(); }");
    assert_contains(
        &result,
        "if ((((this).expr) !== 1) && (((this).expr) !== 2)) { (this).default(); }",
    );
}

#[test]
fn should_generate_a_switch_block_inside_a_template() {
    let template = r#"
        <ng-template let-expr="exp">
          @switch (expr()) {
            @case ('one') {
              {{one()}}
            }
            @case ('two') {
              {{two()}}
            }
            @default {
              {{default()}}
            }
          }
        </ng-template>
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "var _t1 = null! as any; { var _t2 = (_t1.exp); switch (_t2()) { ",
            r#"case "one": "" + ((this).one()); break; "#,
            r#"case "two": "" + ((this).two()); break; "#,
            r#"default: "" + ((this).default()); break; }; }"#,
        ),
    );
}

#[test]
fn should_handle_an_empty_switch_block() {
    assert_contains(
        &tcb("@switch (expr) {}", &[]),
        "if (true) { switch (((this).expr)) { }; }",
    );
}

#[test]
fn should_not_generate_the_body_of_a_switch_block_if_checkcontrolflowbodies_is_disabled() {
    let template = r#"
          @switch (expr) {
            @case (1) {
              {{one()}}
            }
            @case (2) {
              {{two()}}
            }
            @default {
              {{default()}}
            }
          }
        "#;

    assert_contains(
        &tcb_with_config(template, &[], |c| c.check_control_flow_bodies = false),
        concat!(
            "switch (((this).expr)) { ",
            "case 1: break; ",
            "case 2: break; ",
            "default: break; }",
        ),
    );
}

#[test]
fn should_generate_a_switch_block_with_exhaustiveness_checking() {
    let template = r#"
        @switch (expr) {
          @case (1) {
            {{one()}}
          }
          @case (2) {
            {{two()}}
          }
          @default never;
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "switch (((this).expr)) { ",
            r#"case 1: "" + ((this).one()); break; "#,
            r#"case 2: "" + ((this).two()); break; "#,
            "default: const tcbExhaustive_t1: never = ((this).expr);",
        ),
    );
}

#[test]
fn should_generate_a_switch_block_with_exhaustiveness_checking_with_param() {
    let template = r#"
        @switch (expr) {
          @case (1) {
            {{one()}}
          }
          @case (2) {
            {{two()}}
          }
          @default never(expr.prop);
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "switch (((this).expr)) { ",
            r#"case 1: "" + ((this).one()); break; "#,
            r#"case 2: "" + ((this).two()); break; "#,
            "default: const tcbExhaustive_t1: never = ((((this).expr)).prop);",
        ),
    );
}

#[test]
#[ignore = "uses diagnose() with a TestComponent source and noUnusedLocals, which needs a ts.Program and TypeScript diagnostics"]
fn should_not_report_unused_locals_for_exhaustiveness_check_variable() {
    // Upstream type-checks `@switch (expr) { @case (1) {} @default never; }` against
    // `expr!: 1|2` with `noUnusedLocals: true` and expects only
    // `TestComponent.html(2, 18): Type '2' is not assignable to type 'never'.` (no unused-local
    // diagnostic for `tcbExhaustive_t1`).
}

#[test]
fn should_not_generate_exhaustiveness_checking_when_there_is_a_consecutive_default_case() {
    let template = r#"
        @switch (expr) {
          @case (1) {
            {{one()}}
          }
          @case (2)
          @default {
            {{default()}}
          }
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        concat!(
            "switch (((this).expr)) { ",
            r#"case 1: "" + ((this).one()); break; "#,
            "case 2: ",
            r#"default: "" + ((this).default()); break; }"#,
        ),
    );
}

#[test]
fn should_generate_the_right_tcb_if_default_is_not_the_last_case() {
    let template = r#"
        @switch (expr) {
          @case (1) {
            {{one()}}
          }
          @default
          @case (3) {
            {{default()}}
          }
          @case (2) {
            {{two()}}
          }
        }
      "#;
    assert_contains(
        &tcb(template, &[]),
        concat!(
            "switch (((this).expr)) { ",
            r#"case 1: "" + ((this).one()); break; "#,
            "default: ",
            r#"case 3: "" + ((this).default()); break; "#,
            r#"case 2: "" + ((this).two()); break; }"#,
        ),
    );
}
