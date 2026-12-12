//! Translated from `packages/compiler/test/shadow_css/process_rules_spec.ts`.

use ng_shadow_css::{process_rules, CssRule};

// describe('ShadowCss, processRules') > describe('parse rules')
fn capture_rules(input: &str) -> Vec<CssRule> {
    let mut result: Vec<CssRule> = Vec::new();
    process_rules(input, |css_rule| {
        result.push(css_rule.clone());
        css_rule
    });
    result
}

// describe('ShadowCss, processRules') > describe('parse rules') > it('should work with empty css')
#[test]
fn should_work_with_empty_css() {
    assert_eq!(capture_rules(""), Vec::<CssRule>::new());
}

// describe('ShadowCss, processRules') > describe('parse rules') > it('should capture a rule without body')
#[test]
fn should_capture_a_rule_without_body() {
    assert_eq!(capture_rules("a;"), vec![CssRule::new("a", "", false)]);
}

// describe('ShadowCss, processRules') > describe('parse rules') > it('should capture css rules with body')
#[test]
fn should_capture_css_rules_with_body() {
    assert_eq!(capture_rules("a {b}"), vec![CssRule::new("a", "b", true)]);
}

// describe('ShadowCss, processRules') > describe('parse rules') > it('should capture css rules with nested rules')
#[test]
fn should_capture_css_rules_with_nested_rules() {
    assert_eq!(
        capture_rules("a {b {c}} d {e}"),
        vec![
            CssRule::new("a", "b {c}", true),
            CssRule::new("d", "e", true)
        ]
    );
}

// describe('ShadowCss, processRules') > describe('parse rules') > it('should capture multiple rules where some have no body')
#[test]
fn should_capture_multiple_rules_where_some_have_no_body() {
    assert_eq!(
        capture_rules("@import a ; b {c}"),
        vec![
            CssRule::new("@import a", "", false),
            CssRule::new("b", "c", true),
        ]
    );
}

// describe('ShadowCss, processRules') > describe('modify rules') > it('should allow to change the selector while preserving whitespaces')
#[test]
fn should_allow_to_change_the_selector_while_preserving_whitespaces() {
    assert_eq!(
        process_rules("@import a; b {c {d}} e {f}", |css_rule: CssRule| {
            CssRule::new(css_rule.selector + "2", css_rule.content, false)
        }),
        "@import a2; b2 {c {d}} e2 {f}"
    );
}

// describe('ShadowCss, processRules') > describe('modify rules') > it('should allow to change the content')
#[test]
fn should_allow_to_change_the_content() {
    assert_eq!(
        process_rules("a {b}", |css_rule: CssRule| {
            CssRule::new(css_rule.selector, css_rule.content + "2", false)
        }),
        "a {b2}"
    );
}
