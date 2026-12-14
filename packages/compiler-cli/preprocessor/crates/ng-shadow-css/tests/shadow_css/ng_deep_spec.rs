//! Translated from `packages/compiler/test/shadow_css/ng_deep_spec.ts`.

use crate::utils::*;
#[allow(unused_imports)]
use ng_shadow_css::*;

// describe('ShadowCss, ng-deep') > it('should handle /deep/')
#[test]
fn should_handle_deep() {
    let css = shim("x /deep/ y {}", "contenta", "");
    assert_equal_css(&css, "x[contenta] y {}");
}

// describe('ShadowCss, ng-deep') > it('should handle >>>')
#[test]
fn should_handle_triple_greater_than() {
    let css = shim("x >>> y {}", "contenta", "");
    assert_equal_css(&css, "x[contenta] y {}");
}

// describe('ShadowCss, ng-deep') > it('should handle ::ng-deep')
#[test]
fn should_handle_ng_deep() {
    let mut css = "::ng-deep y {}";
    assert_equal_css(&shim(css, "contenta", ""), "y {}");
    css = "x ::ng-deep y {}";
    assert_equal_css(&shim(css, "contenta", ""), "x[contenta] y {}");
    css = ":host > ::ng-deep .x {}";
    assert_equal_css(&shim(css, "contenta", "h"), "[h] > .x {}");
    css = ":host ::ng-deep > .x {}";
    assert_equal_css(&shim(css, "contenta", "h"), "[h] > .x {}");
    css = ":host > ::ng-deep > .x {}";
    assert_equal_css(&shim(css, "contenta", "h"), "[h] > > .x {}");
}
