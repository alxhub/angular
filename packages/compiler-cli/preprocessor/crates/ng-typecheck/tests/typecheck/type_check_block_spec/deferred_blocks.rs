//! `describe('deferred blocks')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_generate_bindings_inside_deferred_blocks() {
    let template = r#"
        @defer {
          {{main()}}
        } @placeholder {
          {{placeholder()}}
        } @loading {
          {{loading()}}
        } @error {
          {{error()}}
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        r#""" + ((this).main()); "" + ((this).placeholder()); "" + ((this).loading()); "" + ((this).error());"#,
    );
}

/// `should generate `when` trigger`
#[test]
fn should_generate_when_trigger() {
    let template = r#"
        @defer (when shouldShow() && isVisible) {
          {{main()}}
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        "if (((this).shouldShow()) && (((this).isVisible))) {}",
    );
}

/// `should generate `prefetch when` trigger`
#[test]
fn should_generate_prefetch_when_trigger() {
    let template = r#"
        @defer (prefetch when shouldShow() && isVisible) {
          {{main()}}
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        "if (((this).shouldShow()) && (((this).isVisible))) {}",
    );
}

/// `should generate `hydrate when` trigger`
#[test]
fn should_generate_hydrate_when_trigger() {
    let template = r#"
        @defer (hydrate when shouldShow() && isVisible) {
          {{main()}}
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        "if (((this).shouldShow()) && (((this).isVisible))) {}",
    );
}

/// `should generate options for `viewport` trigger`
#[test]
fn should_generate_options_for_viewport_trigger() {
    let template = r#"
        @defer (on viewport({rootMargin: '123px', scrollMargin: '456px'})) {
          {{main()}}
        } @placeholder {
          <div>{{placeholder()}}</div>
        }
      "#;

    assert_contains(
        &tcb(template, &[]),
        r#"new IntersectionObserver(null!, ({ "rootMargin": "123px", "scrollMargin": "456px" })); "" + ((this).main()); "" + ((this).placeholder());"#,
    );
}
