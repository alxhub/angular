//! Translated from `packages/compiler/test/shadow_css/utils.ts`, plus small
//! equivalents of the jasmine matchers used by the specs.

use ng_shadow_css::ShadowCss;
use regex::Regex;

/// Upstream: `shim(css, contentAttr, hostAttr = '')`. Callers that omit
/// `hostAttr` upstream pass `""`.
pub fn shim(css: &str, content_attr: &str, host_attr: &str) -> String {
    let mut shadow_css = ShadowCss::new();
    shadow_css.shim_css_text(css, content_attr, host_attr)
}

/// Upstream: `extractCssContent`.
fn extract_css_content(css: &str) -> String {
    let leading = Regex::new(r"^\n\s+").unwrap();
    let trailing = Regex::new(r"\n\s+$").unwrap();
    let spaces = Regex::new(r"\s+").unwrap();
    let colon = Regex::new(r":\s").unwrap();
    // JS `.replace(regex, ..)` without the `g` flag replaces the first match only.
    let css = leading.replace(css, "");
    let css = trailing.replace(&css, "");
    let css = spaces.replace_all(&css, " ");
    let css = colon.replace_all(&css, ":");
    css.replace(" }", "}")
}

/// Upstream: the `toEqualCss` custom matcher. Extra spacing and newlines are
/// ignored so that only the core css content is compared.
#[track_caller]
pub fn assert_equal_css(actual: &str, expected: &str) {
    let actual_css = extract_css_content(actual);
    let expected_css = extract_css_content(expected);
    assert!(
        actual_css == expected_css,
        "Expected '{actual_css}' to equal '{expected_css}'"
    );
}

/// jasmine `expect(actual).toContain(expected)` on strings.
#[track_caller]
pub fn assert_contains(actual: &str, expected: &str) {
    assert!(
        actual.contains(expected),
        "Expected {actual:?} to contain {expected:?}"
    );
}

/// jasmine `expect(actual).not.toContain(expected)` on strings.
#[track_caller]
pub fn assert_not_contains(actual: &str, expected: &str) {
    assert!(
        !actual.contains(expected),
        "Expected {actual:?} not to contain {expected:?}"
    );
}

/// jasmine `expect(() => f()).toThrowError(message)`: the Rust API has no error
/// channel, so a thrown error is modeled as a panic with exactly this message.
#[track_caller]
#[allow(dead_code)]
pub fn assert_panics_with<R>(f: impl FnOnce() -> R + std::panic::UnwindSafe, message: &str) {
    let err = match std::panic::catch_unwind(f) {
        Ok(_) => panic!("Expected function to throw {message:?}, but it returned normally"),
        Err(err) => err,
    };
    let actual = err
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| err.downcast_ref::<&str>().copied())
        .unwrap_or("<non-string panic payload>");
    assert_eq!(actual, message);
}
