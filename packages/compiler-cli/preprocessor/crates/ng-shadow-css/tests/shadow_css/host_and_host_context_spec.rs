//! Translated from `packages/compiler/test/shadow_css/host_and_host_context_spec.ts`.

use crate::utils::*;
#[allow(unused_imports)]
use ng_shadow_css::*;

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle no context')
#[test]
fn should_handle_no_context() {
    assert_equal_css(&shim(":host {}", "contenta", "a-host"), "[a-host] {}");
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle tag selector')
#[test]
fn host_should_handle_tag_selector() {
    assert_equal_css(&shim(":host(ul) {}", "contenta", "a-host"), "ul[a-host] {}");
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle class selector')
#[test]
fn host_should_handle_class_selector() {
    assert_equal_css(&shim(":host(.x) {}", "contenta", "a-host"), ".x[a-host] {}");
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle attribute selector')
#[test]
fn host_should_handle_attribute_selector() {
    assert_equal_css(
        &shim(r#":host([a="b"]) {}"#, "contenta", "a-host"),
        r#"[a="b"][a-host] {}"#,
    );
    assert_equal_css(
        &shim(":host([a=b]) {}", "contenta", "a-host"),
        "[a=b][a-host] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle attribute and next operator without spaces')
#[test]
fn should_handle_attribute_and_next_operator_without_spaces() {
    assert_equal_css(
        &shim(":host[foo]>div {}", "contenta", "a-host"),
        "[foo][a-host] > div[contenta] {}",
    );
}

// we know that the following test doesn't pass
// the host attribute is added before the space
// We advise to a more simple class name that doesn't require escaping
// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle host with escaped class selector')
#[test]
#[ignore = "xit upstream: known failure, the host attribute is added before the space of an escaped class selector"]
fn should_handle_host_with_escaped_class_selector() {
    // here we're looking to shim :host.prüfung (an escaped ü is replaced by "\\fc ")
    assert_eq!(
        shim(r#":host.pr\fc fung {}"#, "contenta", "a-host"),
        r#".pr\fc fung[a-host] {}"#
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle compound class selectors')
#[test]
fn should_handle_compound_class_selectors() {
    assert_equal_css(
        &shim(":host(.a.b) {}", "contenta", "a-host"),
        ".a.b[a-host] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should ignore :host with a selector list containing top-level commas')
#[test]
fn should_ignore_host_with_a_selector_list_containing_top_level_commas() {
    assert_equal_css(
        &shim(":host(.a, .b) {}", "contenta", "a-host"),
        "[contenta]:host(.a, .b) {}",
    );
    assert_equal_css(
        &shim(".outer :host(.a, .b) .inner {}", "contenta", "a-host"),
        ".outer[contenta] [contenta]:host(.a, .b) .inner[contenta] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle pseudo selectors')
#[test]
fn should_handle_pseudo_selectors() {
    assert_equal_css(
        &shim(":host(:before) {}", "contenta", "a-host"),
        "[a-host]:before {}",
    );
    assert_equal_css(
        &shim(":host:before {}", "contenta", "a-host"),
        "[a-host]:before {}",
    );
    assert_equal_css(
        &shim(":host:nth-child(8n+1) {}", "contenta", "a-host"),
        "[a-host]:nth-child(8n+1) {}",
    );
    assert_equal_css(
        &shim(
            ":host(:nth-child(3n of :not(p, a))) {}",
            "contenta",
            "a-host",
        ),
        "[a-host]:nth-child(3n of :not(p, a)) {}",
    );
    assert_equal_css(
        &shim(":host:nth-of-type(8n+1) {}", "contenta", "a-host"),
        "[a-host]:nth-of-type(8n+1) {}",
    );
    assert_equal_css(
        &shim(":host(.class):before {}", "contenta", "a-host"),
        ".class[a-host]:before {}",
    );
    assert_equal_css(
        &shim(":host.class:before {}", "contenta", "a-host"),
        ".class[a-host]:before {}",
    );
    assert_equal_css(
        &shim(":host(:not(p)):before {}", "contenta", "a-host"),
        "[a-host]:not(p):before {}",
    );
    assert_equal_css(
        &shim(":host(:not(:has(p))) {}", "contenta", "a-host"),
        "[a-host]:not(:has(p)) {}",
    );
    assert_equal_css(
        &shim(":host:not(:host.foo) {}", "contenta", "a-host"),
        "[a-host]:not([a-host].foo) {}",
    );
    assert_equal_css(
        &shim(":host:not(.foo:host) {}", "contenta", "a-host"),
        "[a-host]:not(.foo[a-host]) {}",
    );
    assert_equal_css(
        &shim(":host:not(:host.foo, :host.bar) {}", "contenta", "a-host"),
        "[a-host]:not([a-host].foo, .bar[a-host]) {}",
    );
    assert_equal_css(
        &shim(":host:not(:host.foo, .bar :host) {}", "contenta", "a-host"),
        "[a-host]:not([a-host].foo, .bar [a-host]) {}",
    );
    assert_equal_css(
        &shim(":host:not(.foo, .bar) {}", "contenta", "a-host"),
        "[a-host]:not(.foo, .bar) {}",
    );
    assert_equal_css(
        &shim(":host:not(:has(p, a)) {}", "contenta", "a-host"),
        "[a-host]:not(:has(p, a)) {}",
    );
    assert_equal_css(
        &shim(":host(:not(.foo, .bar)) {}", "contenta", "a-host"),
        "[a-host]:not(.foo, .bar) {}",
    );
    assert_equal_css(
        &shim(
            ":host:has(> child-element:not(.foo)) {}",
            "contenta",
            "a-host",
        ),
        "[a-host]:has(> child-element:not(.foo)) {}",
    );
}

// see b/63672152
// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should handle unexpected selectors in the most reasonable way')
#[test]
fn should_handle_unexpected_selectors_in_the_most_reasonable_way() {
    assert_equal_css(&shim("cmp:host {}", "contenta", "a-host"), "cmp[a-host] {}");
    assert_equal_css(
        &shim("cmp:host >>> {}", "contenta", "a-host"),
        "cmp[a-host] {}",
    );
    assert_equal_css(
        &shim("cmp:host child {}", "contenta", "a-host"),
        "cmp[a-host] child[contenta] {}",
    );
    assert_equal_css(
        &shim("cmp:host >>> child {}", "contenta", "a-host"),
        "cmp[a-host] child {}",
    );
    assert_equal_css(
        &shim("cmp :host {}", "contenta", "a-host"),
        "cmp [a-host] {}",
    );
    assert_equal_css(
        &shim("cmp :host >>> {}", "contenta", "a-host"),
        "cmp [a-host] {}",
    );
    assert_equal_css(
        &shim("cmp :host child {}", "contenta", "a-host"),
        "cmp [a-host] child[contenta] {}",
    );
    assert_equal_css(
        &shim("cmp :host >>> child {}", "contenta", "a-host"),
        "cmp [a-host] child {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host') > it('should support newlines in the same selector and content ')
#[test]
fn should_support_newlines_in_the_same_selector_and_content() {
    let selector = r#".foo:not(
        :host) {
          background-color:
            green;
      }"#;
    assert_equal_css(
        &shim(selector, "contenta", "a-host"),
        ".foo[contenta]:not( [a-host]) { background-color:green;}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should transform :host-context with pseudo selectors')
#[test]
fn should_transform_host_context_with_pseudo_selectors() {
    assert_equal_css(&shim(":host-context(backdrop:not(.borderless)) .backdrop {}", "contenta", "hosta"), "backdrop:not(.borderless)[hosta] .backdrop[contenta], backdrop:not(.borderless) [hosta] .backdrop[contenta] {}");
    assert_equal_css(
        &shim(":where(:host-context(backdrop)) {}", "contenta", "hosta"),
        ":where(backdrop[hosta]), :where(backdrop [hosta]) {}",
    );
    assert_equal_css(
        &shim(
            ":where(:host-context(outer1)) :host(bar) {}",
            "contenta",
            "hosta",
        ),
        ":where(outer1) bar[hosta] {}",
    );
    assert_equal_css(
        &shim(
            ":where(:host-context(.one)) :where(:host-context(.two)) {}",
            "contenta",
            "a-host",
        ),
        concat!(
            ":where(.one.two[a-host]), ",   // `one` and `two` both on the host
            ":where(.one.two [a-host]), ",  // `one` and `two` are both on the same ancestor
            ":where(.one .two[a-host]), ",  // `one` is an ancestor and `two` is on the host
            ":where(.one .two [a-host]), ", // `one` and `two` are both ancestors (in that order)
            ":where(.two .one[a-host]), ",  // `two` is an ancestor and `one` is on the host
            ":where(.two .one [a-host])",   // `two` and `one` are both ancestors (in that order)
            " {}"
        ),
    );
    assert_equal_css(&shim(":where(:host-context(backdrop)) .foo ~ .bar {}", "contenta", "hosta"), ":where(backdrop[hosta]) .foo[contenta] ~ .bar[contenta], :where(backdrop [hosta]) .foo[contenta] ~ .bar[contenta] {}");
    assert_equal_css(
        &shim(
            ":where(:host-context(backdrop)) :host {}",
            "contenta",
            "hosta",
        ),
        ":where(backdrop) [hosta] {}",
    );
    assert_equal_css(
        &shim(
            "div:where(:host-context(backdrop)) :host {}",
            "contenta",
            "hosta",
        ),
        "div:where(backdrop) [hosta] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should transform :host-context with nested pseudo selectors')
#[test]
fn should_transform_host_context_with_nested_pseudo_selectors() {
    assert_equal_css(
        &shim(
            ":host-context(:where(.foo:not(.bar))) {}",
            "contenta",
            "hosta",
        ),
        ":where(.foo:not(.bar))[hosta], :where(.foo:not(.bar)) [hosta] {}",
    );
    assert_equal_css(
        &shim(":host-context(:is(.foo:not(.bar))) {}", "contenta", "hosta"),
        ":is(.foo:not(.bar))[hosta], :is(.foo:not(.bar)) [hosta] {}",
    );
    assert_equal_css(&shim(":host-context(:where(.foo:not(.bar, .baz))) .inner {}", "contenta", "hosta"), ":where(.foo:not(.bar, .baz))[hosta] .inner[contenta], :where(.foo:not(.bar, .baz)) [hosta] .inner[contenta] {}");
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should handle tag selector')
#[test]
fn host_context_should_handle_tag_selector() {
    assert_equal_css(
        &shim(":host-context(div) {}", "contenta", "a-host"),
        "div[a-host], div [a-host] {}",
    );
    assert_equal_css(
        &shim(":host-context(ul) > .y {}", "contenta", "a-host"),
        "ul[a-host] > .y[contenta], ul [a-host] > .y[contenta] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should handle class selector')
#[test]
fn host_context_should_handle_class_selector() {
    assert_equal_css(
        &shim(":host-context(.x) {}", "contenta", "a-host"),
        ".x[a-host], .x [a-host] {}",
    );

    assert_equal_css(
        &shim(":host-context(.x) > .y {}", "contenta", "a-host"),
        ".x[a-host] > .y[contenta], .x [a-host] > .y[contenta] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should handle attribute selector')
#[test]
fn host_context_should_handle_attribute_selector() {
    assert_equal_css(
        &shim(r#":host-context([a="b"]) {}"#, "contenta", "a-host"),
        r#"[a="b"][a-host], [a="b"] [a-host] {}"#,
    );
    assert_equal_css(
        &shim(":host-context([a=b]) {}", "contenta", "a-host"),
        "[a=b][a-host], [a=b] [a-host] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should handle multiple :host-context() selectors')
#[test]
fn should_handle_multiple_host_context_selectors() {
    assert_equal_css(
        &shim(
            ":host-context(.one):host-context(.two) {}",
            "contenta",
            "a-host",
        ),
        concat!(
            ".one.two[a-host], ",   // `one` and `two` both on the host
            ".one.two [a-host], ",  // `one` and `two` are both on the same ancestor
            ".one .two[a-host], ",  // `one` is an ancestor and `two` is on the host
            ".one .two [a-host], ", // `one` and `two` are both ancestors (in that order)
            ".two .one[a-host], ",  // `two` is an ancestor and `one` is on the host
            ".two .one [a-host]",   // `two` and `one` are both ancestors (in that order)
            " {}"
        ),
    );

    assert_equal_css(
        &shim(
            ":host-context(.X):host-context(.Y):host-context(.Z) {}",
            "contenta",
            "a-host",
        ),
        concat!(
            ".X.Y.Z[a-host], ",
            ".X.Y.Z [a-host], ",
            ".X.Y .Z[a-host], ",
            ".X.Y .Z [a-host], ",
            ".X.Z .Y[a-host], ",
            ".X.Z .Y [a-host], ",
            ".X .Y.Z[a-host], ",
            ".X .Y.Z [a-host], ",
            ".X .Y .Z[a-host], ",
            ".X .Y .Z [a-host], ",
            ".X .Z .Y[a-host], ",
            ".X .Z .Y [a-host], ",
            ".Y.Z .X[a-host], ",
            ".Y.Z .X [a-host], ",
            ".Y .Z .X[a-host], ",
            ".Y .Z .X [a-host], ",
            ".Z .Y .X[a-host], ",
            ".Z .Y .X [a-host] ",
            "{}"
        ),
    );
}

// This test is checking that the result is backward compatible with previous behavior.
// Arguably it should actually be an error that should be reported.
// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should handle :host-context with no ancestor selectors')
#[test]
fn should_handle_host_context_with_no_ancestor_selectors() {
    assert_equal_css(
        &shim(":host-context .inner {}", "contenta", "a-host"),
        "[contenta]:host-context .inner[contenta] {}",
    );
    assert_equal_css(
        &shim(":host-context() .inner {}", "contenta", "a-host"),
        "[contenta]:host-context() .inner[contenta] {}",
    );
    assert_equal_css(
        &shim(":host-context :host-context(.a) {}", "contenta", "host-a"),
        ":host-context .a[host-a], .a [host-a] {}",
    );
}

// More than one selector such as this is not valid as part of the :host-context spec.
// This test is checking that the result is backward compatible with previous behavior.
// Arguably it should actually be an error that should be reported.
// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should handle selectors')
#[test]
fn should_handle_selectors() {
    assert_equal_css(
        &shim(":host-context(.one,.two) .inner {}", "contenta", "a-host"),
        concat!(
            ".one[a-host] .inner[contenta], ",
            ".one [a-host] .inner[contenta], ",
            ".two[a-host] .inner[contenta], ",
            ".two [a-host] .inner[contenta] ",
            "{}"
        ),
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context') > it('should handle :host-context with comma-separated child selector')
#[test]
fn should_handle_host_context_with_comma_separated_child_selector() {
    assert_equal_css(
        &shim(":host-context(.foo) a:not(.a, .b) {}", "contenta", "a-host"),
        ".foo[a-host] a[contenta]:not(.a, .b), .foo [a-host] a[contenta]:not(.a, .b) {}",
    );
    assert_equal_css(
        &shim(
            ":host-context(.foo) a:not([a], .b), .bar, :host-context(.baz) a:not([c], .d) {}",
            "contenta",
            "a-host",
        ),
        concat!(
            ".foo[a-host] a[contenta]:not([a], .b), .foo [a-host] a[contenta]:not([a], .b), ",
            ".bar[contenta], .baz[a-host] a[contenta]:not([c], .d), ",
            ".baz [a-host] a[contenta]:not([c], .d) {}"
        ),
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context and :host combination selector') > it('should handle selectors on the same element')
#[test]
fn should_handle_selectors_on_the_same_element() {
    assert_equal_css(
        &shim(":host-context(div):host(.x) > .y {}", "contenta", "a-host"),
        "div.x[a-host] > .y[contenta] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context and :host combination selector') > it('should handle no selector :host')
#[test]
fn should_handle_no_selector_host() {
    // The second selector below should have a `[a-host]` attribute selector
    // attached to `.one`, current `:host-context` unwrapping logic doesn't
    // work correctly on prefixed selectors, see #58345.
    assert_equal_css(
        &shim(":host:host-context(.one) {}", "contenta", "a-host"),
        ".one[a-host][a-host], .one [a-host] {}",
    );
    assert_equal_css(
        &shim(":host-context(.one) :host {}", "contenta", "a-host"),
        ".one [a-host] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context and :host combination selector') > it('should handle selectors on different elements')
#[test]
fn should_handle_selectors_on_different_elements() {
    assert_equal_css(
        &shim(":host-context(div) :host(.x) > .y {}", "contenta", "a-host"),
        "div .x[a-host] > .y[contenta] {}",
    );

    assert_equal_css(
        &shim(
            ":host-context(div) > :host(.x) > .y {}",
            "contenta",
            "a-host",
        ),
        "div > .x[a-host] > .y[contenta] {}",
    );
}

// describe('ShadowCss, :host and :host-context') > describe(':host-context and :host combination selector') > it('should parse multiple rules containing :host-context and :host')
#[test]
fn should_parse_multiple_rules_containing_host_context_and_host() {
    let input = r#"
            :host-context(outer1) :host(bar) {}
            :host-context(outer2) :host(foo) {}
        "#;
    assert_equal_css(
        &shim(input, "contenta", "a-host"),
        concat!("outer1 bar[a-host] {} ", "outer2 foo[a-host] {}"),
    );
}
