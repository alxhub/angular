//! Translated from `packages/compiler/test/shadow_css/nesting_spec.ts`.

use crate::utils::*;
#[allow(unused_imports)]
use ng_shadow_css::*;

// describe('ShadowCss nesting') > it('should shim simple nested selector')
#[test]
fn should_shim_simple_nested_selector() {
    let css = r#"
      .parent {
        color: blue;
        background: red;

        .child {
          color: red;
          background: blue;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;
        background: red;

        .child[contenta] {
          color: red;
          background: blue;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim nested selector with ampersand')
#[test]
fn should_shim_nested_selector_with_ampersand() {
    let css = r#"
      .parent {
        color: blue;
        background: red;

        & .child {
          color: red;
          background: blue;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;
        background: red;

        & .child[contenta] {
          color: red;
          background: blue;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim selector with modifier applying to ampersand')
#[test]
fn should_shim_selector_with_modifier_applying_to_ampersand() {
    let css = r#"
      .parent {
        color: blue;

        &.modifier {
          color: red;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;

        &.modifier[contenta] {
          color: red;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim selector with multiple ampersands')
#[test]
fn should_shim_selector_with_multiple_ampersands() {
    let css = r#"
      .parent {
        color: blue;

        & ~ & {
          color: red;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;

        & ~ & {
          color: red;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim nested selector with multiple child selectors')
#[test]
fn should_shim_nested_selector_with_multiple_child_selectors() {
    let css = r#"
      .parent {
        color: blue;
        background: red;

        .child {
          color: red;
          background: blue;
        }

        .other-child {
          color: green;
          background: yellow;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;
        background: red;

        .child[contenta] {
          color: red;
          background: blue;
        }

        .other-child[contenta] {
          color: green;
          background: yellow;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim nested selector followed by declarations')
#[test]
fn should_shim_nested_selector_followed_by_declarations() {
    let css = r#"
      .parent {
        color: blue;

        .child {
          color: red;
          background: blue;
        }

        background: red;

        .other-child {
          color: green;
          background: yellow;
        }

        font-family: sans-serif;
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;

        .child[contenta] {
          color: red;
          background: blue;
        }

        background: red;

        .other-child[contenta] {
          color: green;
          background: yellow;
        }

        font-family: sans-serif;
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim nested selector with comma-separated child selectors')
#[test]
fn should_shim_nested_selector_with_comma_separated_child_selectors() {
    let css = r#"
      .parent {
        color: blue;
        background: red;

        .child, .other-child {
          color: red;
          background: blue;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;
        background: red;

        .child[contenta], .other-child[contenta] {
          color: red;
          background: blue;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim nested selector targeting a direct descendant')
#[test]
fn should_shim_nested_selector_targeting_a_direct_descendant() {
    let css = r#"
      .parent {
        color: blue;
        background: red;

        > .child {
          color: red;
          background: blue;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;
        background: red;

        > .child[contenta] {
          color: red;
          background: blue;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim multiple levels of nested selectors')
#[test]
fn should_shim_multiple_levels_of_nested_selectors() {
    let css = r#"
      .parent {
        color: blue;
        background: red;

        > .child {
          color: red;
          background: blue;

          > .grand-child {
            color: green;
            background: orange;

            .great-grand-child {
              color: orange;
              background: green;
            }
          }
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: blue;
        background: red;

        > .child[contenta] {
          color: red;
          background: blue;

          > .grand-child[contenta] {
            color: green;
            background: orange;

            .great-grand-child[contenta] {
              color: orange;
              background: green;
            }
          }
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim selectors nested in :host')
#[test]
fn should_shim_selectors_nested_in_host() {
    let css = r#"
      :host(.foo) {
        color: blue;
        background: red;

        .child {
          color: red;
          background: blue;
        }
      }
    "#;

    let expected = r#"
      .foo[a-host] {
        color: blue;
        background: red;

        .child[contenta] {
          color: red;
          background: blue;
        }
      }
    "#;

    let result = shim(css, "contenta", "a-host");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim selectors nested in :host-context')
#[test]
fn should_shim_selectors_nested_in_host_context() {
    let css = r#"
      :host-context(.foo) {
        color: blue;
        background: red;

        .child {
          color: red;
          background: blue;
        }
      }
    "#;

    let expected = r#"
      .foo[a-host], .foo [a-host] {
        color: blue;
        background: red;

        .child[contenta] {
          color: red;
          background: blue;
        }
      }
    "#;

    let result = shim(css, "contenta", "a-host");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim a selector with a nested media query')
#[test]
fn should_shim_a_selector_with_a_nested_media_query() {
    let css = r#"
      .parent {
        color: red;

        @media (width >= 1024px) {
          color: blue;
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: red;

        @media (width >= 1024px) {
          color: blue;
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should shim a selector with a nested media query and an ampersand')
#[test]
fn should_shim_a_selector_with_a_nested_media_query_and_an_ampersand() {
    let css = r#"
      .parent {
        color: red;

        @media (width >= 1024px) {
          &.modifier {
            color: blue;
          }
        }
      }
    "#;

    let expected = r#"
      .parent[contenta] {
        color: red;

        @media (width >= 1024px) {
          &.modifier[contenta] {
            color: blue;
          }
        }
      }
    "#;

    let result = shim(css, "contenta", "");
    assert_equal_css(&result, expected);
}

// describe('ShadowCss nesting') > it('should disable encapsulation of nested selectors if the parent selector ends with ::ng-deep')
#[test]
fn should_disable_encapsulation_of_nested_selectors_if_the_parent_selector_ends_with_ng_deep() {
    assert_equal_css(
        &shim(".foo ::ng-deep { .bar { color: red; } }", "contenta", ""),
        ".foo[contenta] { .bar { color: red; } }",
    );

    assert_equal_css(
        &shim(
            ".foo ::ng-deep { .bar { .baz { color: red; } } }",
            "contenta",
            "",
        ),
        ".foo[contenta] { .bar { .baz { color: red; } } }",
    );

    // TODO: decide how we want to support this.
    // More context: https://github.com/angular/angular/pull/69885/changes#r3708540973
    // expect(shim('.foo ::ng-deep, .baz { .bar { color: red; } }', 'contenta')).toEqualCss(
    //   '.foo[contenta] , .baz[contenta] { .bar { color: red; } }',
    // );

    assert_equal_css(
        &shim(
            ".foo { .bar ::ng-deep { .baz { color: red; } } }",
            "contenta",
            "",
        ),
        ".foo[contenta] { .bar[contenta] { .baz { color: red; } } }",
    );
}

// describe('ShadowCss nesting') > it('should disable encapsulation of nested selectors if the parent selector starts with ::ng-deep')
#[test]
fn should_disable_encapsulation_of_nested_selectors_if_the_parent_selector_starts_with_ng_deep() {
    assert_equal_css(
        &shim("::ng-deep .foo { .bar { color: red; } }", "contenta", ""),
        ".foo { .bar { color: red; } }",
    );

    assert_equal_css(
        &shim(
            "::ng-deep .foo { .bar { .baz { color: red; } } }",
            "contenta",
            "",
        ),
        ".foo { .bar { .baz { color: red; } } }",
    );

    // TODO: decide how we want to support this.
    // More context: https://github.com/angular/angular/pull/69885/changes#r3708540973
    // expect(shim('::ng-deep .foo, .baz { .bar { color: red; } }', 'contenta')).toEqualCss(
    //   '.foo, .baz[contenta] { .bar { color: red; } }',
    // );

    assert_equal_css(
        &shim(
            ".foo { ::ng-deep .bar { .baz { color: red; } } }",
            "contenta",
            "",
        ),
        ".foo[contenta] { .bar { .baz { color: red; } } }",
    );
}

// describe('ShadowCss nesting') > it('should disable encapsulation of nested selectors if the parent selector contains ::ng-deep in the middle of the selector')
#[test]
fn should_disable_encapsulation_of_nested_selectors_if_the_parent_selector_contains_ng_deep_in_the_middle_of_the_selector(
) {
    assert_equal_css(
        &shim(
            ".foo ::ng-deep .bar { .baz { color: red; } }",
            "contenta",
            "",
        ),
        ".foo[contenta] .bar { .baz { color: red; } }",
    );
}

// describe('ShadowCss nesting') > it('should not let a previous ::ng-deep rule affect the next one')
#[test]
fn should_not_let_a_previous_ng_deep_rule_affect_the_next_one() {
    // An empty rule body leaves nothing to reset the global regex's `lastIndex`.
    assert_equal_css(
        &shim(
            ".foo ::ng-deep .bar {}\n::ng-deep .baz { .qux { color: red; } }",
            "contenta",
            "",
        ),
        ".foo[contenta] .bar {} .baz { .qux { color: red; } }",
    );
}
