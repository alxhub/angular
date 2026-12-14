//! Translated from `packages/compiler/test/shadow_css/shadow_css_spec.ts`.

use crate::utils::*;
#[allow(unused_imports)]
use ng_shadow_css::*;

// describe('ShadowCss') > it('should handle empty string')
#[test]
fn should_handle_empty_string() {
    assert_equal_css(&shim("", "contenta", ""), "");
}

// describe('ShadowCss') > it('should add an attribute to every rule')
#[test]
fn should_add_an_attribute_to_every_rule() {
    let css = "one {color: red;}two {color: red;}";
    let expected = "one[contenta] {color:red;}two[contenta] {color:red;}";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss') > it('should handle invalid css')
#[test]
fn should_handle_invalid_css() {
    let css = "one {color: red;}garbage";
    let expected = "one[contenta] {color:red;}garbage";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss') > it('should add an attribute to every selector')
#[test]
fn should_add_an_attribute_to_every_selector() {
    let css = "one, two {color: red;}";
    let expected = "one[contenta], two[contenta] {color:red;}";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss') > it('should support newlines in the selector and content ')
#[test]
fn should_support_newlines_in_the_selector_and_content() {
    let css = r#"
      one,
      two {
        color: red;
      }
    "#;
    let expected = r#"
      one[contenta],
      two[contenta] {
        color: red;
      }
    "#;
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss') > it('should support newlines in the same selector and content ')
#[test]
fn should_support_newlines_in_the_same_selector_and_content() {
    let selector = r#".foo:not(
      .bar) {
        background-color:
          green;
    }"#;
    assert_equal_css(
        &shim(selector, "contenta", "a-host"),
        ".foo[contenta]:not( .bar) { background-color:green;}",
    );
}

// describe('ShadowCss') > it('should handle complicated selectors')
#[test]
fn should_handle_complicated_selectors() {
    assert_equal_css(
        &shim("one::before {}", "contenta", ""),
        "one[contenta]::before {}",
    );
    assert_equal_css(
        &shim("one two {}", "contenta", ""),
        "one[contenta] two[contenta] {}",
    );
    assert_equal_css(
        &shim("one > two {}", "contenta", ""),
        "one[contenta] > two[contenta] {}",
    );
    assert_equal_css(
        &shim("one + two {}", "contenta", ""),
        "one[contenta] + two[contenta] {}",
    );
    assert_equal_css(
        &shim("one ~ two {}", "contenta", ""),
        "one[contenta] ~ two[contenta] {}",
    );
    assert_equal_css(
        &shim(".one.two > three {}", "contenta", ""),
        ".one.two[contenta] > three[contenta] {}",
    );
    assert_equal_css(
        &shim(r#"one[attr="value"] {}"#, "contenta", ""),
        r#"one[attr="value"][contenta] {}"#,
    );
    assert_equal_css(
        &shim("one[attr=value] {}", "contenta", ""),
        "one[attr=value][contenta] {}",
    );
    assert_equal_css(
        &shim(r#"one[attr^="value"] {}"#, "contenta", ""),
        r#"one[attr^="value"][contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#"one[attr$="value"] {}"#, "contenta", ""),
        r#"one[attr$="value"][contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#"one[attr*="value"] {}"#, "contenta", ""),
        r#"one[attr*="value"][contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#"one[attr|="value"] {}"#, "contenta", ""),
        r#"one[attr|="value"][contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#"one[attr~="value"] {}"#, "contenta", ""),
        r#"one[attr~="value"][contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#"one[attr="va lue"] {}"#, "contenta", ""),
        r#"one[attr="va lue"][contenta] {}"#,
    );
    assert_equal_css(
        &shim("one[attr] {}", "contenta", ""),
        "one[attr][contenta] {}",
    );
    assert_equal_css(
        &shim(r#"[is="one"] {}"#, "contenta", ""),
        r#"[is="one"][contenta] {}"#,
    );
    assert_equal_css(&shim("[attr] {}", "contenta", ""), "[attr][contenta] {}");
}

// describe('ShadowCss') > it('should transform :host with attributes')
#[test]
fn should_transform_host_with_attributes() {
    assert_equal_css(
        &shim(":host [attr] {}", "contenta", "hosta"),
        "[hosta] [attr][contenta] {}",
    );
    assert_equal_css(
        &shim(":host(create-first-project) {}", "contenta", "hosta"),
        "create-first-project[hosta] {}",
    );
    assert_equal_css(
        &shim(":host[attr] {}", "contenta", "hosta"),
        "[attr][hosta] {}",
    );
    assert_equal_css(
        &shim(
            ":host[attr]:where(:not(.cm-button)) {}",
            "contenta",
            "hosta",
        ),
        "[attr][hosta]:where(:not(.cm-button)) {}",
    );
}

// describe('ShadowCss') > it('should handle escaped sequences in selectors')
#[test]
fn should_handle_escaped_sequences_in_selectors() {
    assert_equal_css(
        &shim(r#"one\/two {}"#, "contenta", ""),
        r#"one\/two[contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#"one\:two {}"#, "contenta", ""),
        r#"one\:two[contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#"one\\:two {}"#, "contenta", ""),
        r#"one\\[contenta]:two {}"#,
    );
    assert_equal_css(
        &shim(r#".one\:two {}"#, "contenta", ""),
        r#".one\:two[contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#".one\:\fc ber {}"#, "contenta", ""),
        r#".one\:\fc ber[contenta] {}"#,
    );
    assert_equal_css(
        &shim(r#".one\:two .three\:four {}"#, "contenta", ""),
        r#".one\:two[contenta] .three\:four[contenta] {}"#,
    );
    assert_equal_css(
        &shim("div:where(.one) {}", "contenta", "hosta"),
        "div[contenta]:where(.one) {}",
    );
    assert_equal_css(
        &shim("div:where() {}", "contenta", "hosta"),
        "div[contenta]:where() {}",
    );
    assert_equal_css(
        &shim(":where(a):where(b) {}", "contenta", "hosta"),
        ":where(a[contenta]):where(b[contenta]) {}",
    );
    assert_equal_css(
        &shim("*:where(.one) {}", "contenta", "hosta"),
        "*[contenta]:where(.one) {}",
    );
    assert_equal_css(
        &shim("*:where(.one) ::ng-deep .foo {}", "contenta", "hosta"),
        "*[contenta]:where(.one) .foo {}",
    );
}

// describe('ShadowCss') > it('should handle pseudo functions correctly')
#[test]
fn should_handle_pseudo_functions_correctly() {
    // :where()
    assert_equal_css(
        &shim(":where(.one) {}", "contenta", "hosta"),
        ":where(.one[contenta]) {}",
    );
    assert_equal_css(
        &shim(":where(div.one span.two) {}", "contenta", "hosta"),
        ":where(div.one[contenta] span.two[contenta]) {}",
    );
    assert_equal_css(
        &shim(":where(.one) .two {}", "contenta", "hosta"),
        ":where(.one[contenta]) .two[contenta] {}",
    );
    assert_equal_css(
        &shim(":where(:host) {}", "contenta", "hosta"),
        ":where([hosta]) {}",
    );
    assert_equal_css(
        &shim(":where(:host) .one {}", "contenta", "hosta"),
        ":where([hosta]) .one[contenta] {}",
    );
    assert_equal_css(
        &shim(":where(.one) :where(:host) {}", "contenta", "hosta"),
        ":where(.one) :where([hosta]) {}",
    );
    assert_equal_css(
        &shim(":where(.one :host) {}", "contenta", "hosta"),
        ":where(.one [hosta]) {}",
    );
    assert_equal_css(
        &shim("div :where(.one) {}", "contenta", "hosta"),
        "div[contenta] :where(.one[contenta]) {}",
    );
    assert_equal_css(
        &shim(":host :where(.one .two) {}", "contenta", "hosta"),
        "[hosta] :where(.one[contenta] .two[contenta]) {}",
    );
    assert_equal_css(
        &shim(":where(.one, .two) {}", "contenta", "hosta"),
        ":where(.one[contenta], .two[contenta]) {}",
    );
    assert_equal_css(
        &shim(":where(.one > .two) {}", "contenta", "hosta"),
        ":where(.one[contenta] > .two[contenta]) {}",
    );
    assert_equal_css(
        &shim(":where(> .one) {}", "contenta", "hosta"),
        ":where( > .one[contenta]) {}",
    );
    assert_equal_css(
        &shim(":where(:not(.one) ~ .two) {}", "contenta", "hosta"),
        ":where([contenta]:not(.one) ~ .two[contenta]) {}",
    );
    assert_equal_css(
        &shim(":where([foo]) {}", "contenta", "hosta"),
        ":where([foo][contenta]) {}",
    );

    // :is()
    assert_equal_css(
        &shim("div:is(.foo) {}", "contenta", "a-host"),
        "div[contenta]:is(.foo) {}",
    );
    assert_equal_css(
        &shim(":is(.dark :host) {}", "contenta", "a-host"),
        ":is(.dark [a-host]) {}",
    );
    assert_equal_css(
        &shim(":is(.dark) :is(:host) {}", "contenta", "a-host"),
        ":is(.dark) :is([a-host]) {}",
    );
    assert_equal_css(
        &shim(":host:is(.foo) {}", "contenta", "a-host"),
        "[a-host]:is(.foo) {}",
    );
    assert_equal_css(
        &shim(":is(.foo) {}", "contenta", "a-host"),
        ":is(.foo[contenta]) {}",
    );
    assert_equal_css(
        &shim(":is(.foo, .bar, .baz) {}", "contenta", "a-host"),
        ":is(.foo[contenta], .bar[contenta], .baz[contenta]) {}",
    );
    assert_equal_css(
        &shim(":is(.foo, .bar) :host {}", "contenta", "a-host"),
        ":is(.foo, .bar) [a-host] {}",
    );

    // :is() and :where()
    assert_equal_css(&shim(":is(.foo, .bar) :is(.baz) :where(.one, .two) :host :where(.three:first-child) {}", "contenta", "a-host"), ":is(.foo, .bar) :is(.baz) :where(.one, .two) [a-host] :where(.three[contenta]:first-child) {}");
    assert_equal_css(
        &shim(":where(:is(a)) {}", "contenta", "hosta"),
        ":where(:is(a[contenta])) {}",
    );
    assert_equal_css(
        &shim(":where(:is(a, b)) {}", "contenta", "hosta"),
        ":where(:is(a[contenta], b[contenta])) {}",
    );
    assert_equal_css(
        &shim(":where(:host:is(.one, .two)) {}", "contenta", "hosta"),
        ":where([hosta]:is(.one, .two)) {}",
    );
    assert_equal_css(
        &shim(":where(:host :is(.one, .two)) {}", "contenta", "hosta"),
        ":where([hosta] :is(.one[contenta], .two[contenta])) {}",
    );
    assert_equal_css(
        &shim(":where(:is(a, b) :is(.one, .two)) {}", "contenta", "hosta"),
        ":where(:is(a[contenta], b[contenta]) :is(.one[contenta], .two[contenta])) {}",
    );
    assert_equal_css(&shim(":where(:where(a:has(.foo), b) :is(.one, .two:where(.foo > .bar))) {}", "contenta", "hosta"), ":where(:where(a[contenta]:has(.foo), b[contenta]) :is(.one[contenta], .two[contenta]:where(.foo > .bar))) {}");
    assert_equal_css(
        &shim(":where(.two):first-child {}", "contenta", "hosta"),
        "[contenta]:where(.two):first-child {}",
    );
    assert_equal_css(
        &shim(":first-child:where(.two) {}", "contenta", "hosta"),
        "[contenta]:first-child:where(.two) {}",
    );
    assert_equal_css(
        &shim(":where(.two):nth-child(3) {}", "contenta", "hosta"),
        "[contenta]:where(.two):nth-child(3) {}",
    );
    assert_equal_css(
        &shim(
            "table :where(td, th):hover { color: lime; }",
            "contenta",
            "hosta",
        ),
        "table[contenta] [contenta]:where(td, th):hover { color:lime;}",
    );

    // :nth
    assert_equal_css(
        &shim(
            ":nth-child(3n of :not(p, a), :is(.foo)) {}",
            "contenta",
            "hosta",
        ),
        "[contenta]:nth-child(3n of :not(p, a), :is(.foo)) {}",
    );
    assert_equal_css(
        &shim("li:nth-last-child(-n + 3) {}", "contenta", "a-host"),
        "li[contenta]:nth-last-child(-n + 3) {}",
    );
    assert_equal_css(
        &shim("dd:nth-last-of-type(3n) {}", "contenta", "a-host"),
        "dd[contenta]:nth-last-of-type(3n) {}",
    );
    assert_equal_css(
        &shim("dd:nth-of-type(even) {}", "contenta", "a-host"),
        "dd[contenta]:nth-of-type(even) {}",
    );

    // complex selectors
    assert_equal_css(
        &shim(
            ":host:is([foo],[foo-2])>div.example-2 {}",
            "contenta",
            "a-host",
        ),
        "[a-host]:is([foo],[foo-2]) > div.example-2[contenta] {}",
    );
    assert_equal_css(
        &shim(
            ":host:is([foo], [foo-2]) > div.example-2 {}",
            "contenta",
            "a-host",
        ),
        "[a-host]:is([foo], [foo-2]) > div.example-2[contenta] {}",
    );
    assert_equal_css(
        &shim(
            ":host:has([foo],[foo-2])>div.example-2 {}",
            "contenta",
            "a-host",
        ),
        "[a-host]:has([foo],[foo-2]) > div.example-2[contenta] {}",
    );

    // :has()
    assert_equal_css(
        &shim("div:has(a) {}", "contenta", "hosta"),
        "div[contenta]:has(a) {}",
    );
    assert_equal_css(
        &shim("div:has(a) :host {}", "contenta", "hosta"),
        "div:has(a) [hosta] {}",
    );
    assert_equal_css(
        &shim(":has(a) :host :has(b) {}", "contenta", "hosta"),
        ":has(a) [hosta] [contenta]:has(b) {}",
    );
    assert_equal_css(
        &shim("div:has(~ .one) {}", "contenta", "hosta"),
        "div[contenta]:has(~ .one) {}",
    );
    // Unlike `:is()` or `:where()` the attribute selector isn't placed inside
    // of `:has()`. That is deliberate, `[contenta]:has(a)` would select all
    // `[contenta]` with `a` inside, while `:has(a[contenta])` would select
    // everything that contains `a[contenta]`, targeting elements outside of
    // encapsulated scope.
    assert_equal_css(
        &shim(":has(a) :has(b) {}", "contenta", "hosta"),
        "[contenta]:has(a) [contenta]:has(b) {}",
    );
    assert_equal_css(
        &shim(":has(a, b) {}", "contenta", "hosta"),
        "[contenta]:has(a, b) {}",
    );
    assert_equal_css(
        &shim(":has(a, b:where(.foo), :is(.bar)) {}", "contenta", "hosta"),
        "[contenta]:has(a, b:where(.foo), :is(.bar)) {}",
    );
    assert_equal_css(
        &shim(
            ":has(a, b:where(.foo), :is(.bar):first-child):first-letter {}",
            "contenta",
            "hosta",
        ),
        "[contenta]:has(a, b:where(.foo), :is(.bar):first-child):first-letter {}",
    );
    assert_equal_css(
        &shim(
            ":where(a, b:where(.foo), :has(.bar):first-child) {}",
            "contenta",
            "hosta",
        ),
        ":where(a[contenta], b[contenta]:where(.foo), [contenta]:has(.bar):first-child) {}",
    );
    assert_equal_css(
        &shim(":has(.one :host, .two) {}", "contenta", "hosta"),
        "[contenta]:has(.one [hosta], .two) {}",
    );
    assert_equal_css(
        &shim(":has(.one, :host) {}", "contenta", "hosta"),
        "[contenta]:has(.one, [hosta]) {}",
    );
}

// describe('ShadowCss') > it('should handle :host inclusions inside pseudo-selectors selectors')
#[test]
fn should_handle_host_inclusions_inside_pseudo_selectors_selectors() {
    assert_equal_css(
        &shim(".header:not(.admin) {}", "contenta", "hosta"),
        ".header[contenta]:not(.admin) {}",
    );
    assert_equal_css(
        &shim(
            ".header:is(:host > .toolbar, :host ~ .panel) {}",
            "contenta",
            "hosta",
        ),
        ".header[contenta]:is([hosta] > .toolbar, [hosta] ~ .panel) {}",
    );
    assert_equal_css(
        &shim(
            ".header:where(:host > .toolbar, :host ~ .panel) {}",
            "contenta",
            "hosta",
        ),
        ".header[contenta]:where([hosta] > .toolbar, [hosta] ~ .panel) {}",
    );
    assert_equal_css(
        &shim(
            ".header:not(.admin, :host.super .header) {}",
            "contenta",
            "hosta",
        ),
        ".header[contenta]:not(.admin, .super[hosta] .header) {}",
    );
    assert_equal_css(
        &shim(
            ".header:not(.admin, :host.super .header, :host.mega .header) {}",
            "contenta",
            "hosta",
        ),
        ".header[contenta]:not(.admin, .super[hosta] .header, .mega[hosta] .header) {}",
    );

    assert_equal_css(
        &shim(".one :where(.two, :host) {}", "contenta", "hosta"),
        ".one :where(.two[contenta], [hosta]) {}",
    );
    assert_equal_css(
        &shim(".one :where(:host, .two) {}", "contenta", "hosta"),
        ".one :where([hosta], .two[contenta]) {}",
    );
    assert_equal_css(
        &shim(":is(.foo):is(:host):is(.two) {}", "contenta", "hosta"),
        ":is(.foo):is([hosta]):is(.two[contenta]) {}",
    );
    assert_equal_css(
        &shim(
            ":where(.one, :host .two):first-letter {}",
            "contenta",
            "hosta",
        ),
        "[contenta]:where(.one, [hosta] .two):first-letter {}",
    );
    assert_equal_css(
        &shim(
            ":first-child:where(.one, :host .two) {}",
            "contenta",
            "hosta",
        ),
        "[contenta]:first-child:where(.one, [hosta] .two) {}",
    );
    assert_equal_css(
        &shim(
            ":where(.one, :host .two):nth-child(3):is(.foo, a:where(.bar)) {}",
            "contenta",
            "hosta",
        ),
        "[contenta]:where(.one, [hosta] .two):nth-child(3):is(.foo, a:where(.bar)) {}",
    );
}

// describe('ShadowCss') > it('should handle escaped selector with space (if followed by a hex char)')
#[test]
fn should_handle_escaped_selector_with_space_if_followed_by_a_hex_char() {
    // When esbuild runs with optimization.minify
    // selectors are escaped: .über becomes .\fc ber.
    // The space here isn't a separator between 2 selectors
    assert_eq!(
        shim(r#".\fc ber {}"#, "contenta", ""),
        r#".\fc ber[contenta] {}"#
    );
    assert_eq!(
        shim(r#".\fc ker {}"#, "contenta", ""),
        r#".\fc[contenta]   ker[contenta] {}"#
    );
    assert_eq!(
        shim(r#".pr\fc fung {}"#, "contenta", ""),
        r#".pr\fc fung[contenta] {}"#
    );
}

// describe('ShadowCss') > it('should leave calc() unchanged')
#[test]
fn should_leave_calc_unchanged() {
    let style_str = "div {height:calc(100% - 55px);}";
    let css = shim(style_str, "contenta", "");
    assert_equal_css(&css, "div[contenta] {height:calc(100% - 55px);}");
}

// describe('ShadowCss') > it('should shim rules with quoted content')
#[test]
fn should_shim_rules_with_quoted_content() {
    let style_str = r#"div {background-image: url("a.jpg"); color: red;}"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(
        &css,
        r#"div[contenta] {background-image:url("a.jpg"); color:red;}"#,
    );
}

// describe('ShadowCss') > it('should handle when quoted content contains a closing parenthesis')
#[test]
fn should_handle_when_quoted_content_contains_a_closing_parenthesis() {
    // Regression test for https://github.com/angular/angular/issues/65137
    assert_equal_css(
        &shim(
            r#"p { background-image: url(")") } p { color: red }"#,
            "contenta",
            "",
        ),
        r#"p[contenta] { background-image: url(")") } p[contenta] { color: red }"#,
    );
}

// describe('ShadowCss') > it('should shim rules with an escaped quote inside quoted content')
#[test]
fn should_shim_rules_with_an_escaped_quote_inside_quoted_content() {
    let style_str = r#"div::after { content: "\"" }"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(&css, r#"div[contenta]::after { content:"\""}"#);
}

// describe('ShadowCss') > it('should shim rules with curly braces inside quoted content')
#[test]
fn should_shim_rules_with_curly_braces_inside_quoted_content() {
    let style_str = r#"div::after { content: "{}" }"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(&css, r#"div[contenta]::after { content:"{}"}"#);
}

// describe('ShadowCss') > it('should keep retain multiline selectors')
#[test]
fn should_keep_retain_multiline_selectors() {
    // This is needed as shifting in line number will cause sourcemaps to break.
    let style_str = ".foo,\n.bar { color: red;}";
    let css = shim(style_str, "contenta", "");
    assert_eq!(css, ".foo[contenta], \n.bar[contenta] { color: red;}");
}

// Comments should be kept in the same position as otherwise inline sourcemaps break due to
// shift in lines.
// describe('ShadowCss') > describe('comments') > it('should remove inline comments without adding extra lines')
#[test]
fn should_remove_inline_comments_without_adding_extra_lines() {
    assert_eq!(shim("/* b {} */ b {}", "contenta", ""), " b[contenta] {}");
}

// describe('ShadowCss') > describe('comments') > it('should preserve internal newlines from multiline comments')
#[test]
fn should_preserve_internal_newlines_from_multiline_comments() {
    assert_eq!(
        shim("/* b {}\n */ b {}", "contenta", ""),
        "\n b[contenta] {}"
    );
}

// describe('ShadowCss') > describe('comments') > it('should remove multiple inline comments without adding extra lines')
#[test]
fn should_remove_multiple_inline_comments_without_adding_extra_lines() {
    assert_eq!(
        shim("/* b {} */ b {} /* a {} */ a {}", "contenta", ""),
        " b[contenta] {}  a[contenta] {}"
    );
}

// describe('ShadowCss') > describe('comments') > it('should keep sourceMappingURL comments')
#[test]
fn should_keep_sourcemappingurl_comments() {
    assert_eq!(
        shim("b {} /*# sourceMappingURL=data:x */", "contenta", ""),
        "b[contenta] {} /*# sourceMappingURL=data:x */"
    );
    assert_eq!(
        shim("b {}/* #sourceMappingURL=data:x */", "contenta", ""),
        "b[contenta] {}/* #sourceMappingURL=data:x */"
    );
}

// describe('ShadowCss') > describe('comments') > it('should handle adjacent comments')
#[test]
fn should_handle_adjacent_comments() {
    assert_eq!(
        shim("/* comment 1 */ /* comment 2 */ b {}", "contenta", ""),
        "  b[contenta] {}"
    );
}

// describe('ShadowCss') > describe('comments') > it('should not scope comments that are placed between a selector and its block')
#[test]
fn should_not_scope_comments_that_are_placed_between_a_selector_and_its_block() {
    assert_eq!(
        shim(".a /* comment */ {}", "contenta", ""),
        ".a[contenta]    {}"
    );
}

// describe('ShadowCss') > describe('comments') > it('should not scope comments that are placed between selectors of a list')
#[test]
fn should_not_scope_comments_that_are_placed_between_selectors_of_a_list() {
    assert_eq!(
        shim(".a, /* comment */ .b {}", "contenta", ""),
        ".a[contenta],    .b[contenta] {}"
    );
    assert_eq!(
        shim(".a /* comment */, .b {}", "contenta", ""),
        ".a[contenta]   , .b[contenta] {}"
    );
}

// describe('ShadowCss') > describe('comments') > it('should not scope comments that are placed between compound selectors')
#[test]
fn should_not_scope_comments_that_are_placed_between_compound_selectors() {
    assert_eq!(
        shim(".a /* comment */ .b {}", "contenta", ""),
        ".a[contenta]      .b[contenta] {}"
    );
    assert_eq!(
        shim(".a > /* comment */ .b {}", "contenta", ""),
        ".a[contenta]    >    .b[contenta] {}"
    );
    assert_eq!(
        shim(".a /* c1 */ /* c2 */ .b {}", "contenta", ""),
        ".a[contenta]         .b[contenta] {}"
    );
}

// describe('ShadowCss') > describe('comments') > it('should not scope comments inside of :host and pseudo selector functions')
#[test]
fn should_not_scope_comments_inside_of_host_and_pseudo_selector_functions() {
    assert_eq!(
        shim(":host /* comment */ .b {}", "contenta", "a-host"),
        "[a-host]      .b[contenta] {}"
    );
    assert_eq!(
        shim(":is(.a, /* comment */ .b) {}", "contenta", ""),
        ":is(.a[contenta],    .b[contenta]) {}"
    );
}

// describe('ShadowCss') > describe('comments') > it('should scope compound selectors that contain a comment')
#[test]
fn should_scope_compound_selectors_that_contain_a_comment() {
    assert_eq!(
        shim(".a/* comment */.b {}", "contenta", ""),
        ".a.b[contenta] {}"
    );
    assert_eq!(
        shim(".a/* comment */:hover {}", "contenta", ""),
        ".a[contenta]:hover {}"
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should inject `%NS%` placeholder into CSS variable declarations and usages')
#[test]
fn should_inject_ns_placeholder_into_css_variable_declarations_and_usages() {
    let input = r#"
.foo {
  --my-color: red;
  color: var(--my-color, blue);
}
      "#
    .trim();

    let expected = r#"
.foo {
  --%NS%my-color: red;
  color: var(--%NS%my-color, blue);
}
      "#
    .trim();

    assert_equal_css(&namespace_css_variables(input), expected);
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not inject `%NS%` when `--global--` prefix is present')
#[test]
fn should_not_inject_ns_when_global_prefix_is_present() {
    let input = r#"
.foo {
  --global--my-color: green;
  background: var(--global--my-color);
}
      "#
    .trim();

    let expected = r#"
.foo {
  --my-color: green;
  background: var(--my-color);
}
      "#
    .trim();

    assert_equal_css(&namespace_css_variables(input), expected);
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should handle multiple variables with mixed namespacing')
#[test]
fn should_handle_multiple_variables_with_mixed_namespacing() {
    let input = r#"
.foo {
  border: var(--global--border-size) solid var(--border-color);
  box-shadow:
    var(--shadow-1),
    var(--global--shadow-2),
    var(--shadow-3);
}
      "#
    .trim();

    let expected = r#"
.foo {
  border: var(--border-size) solid var(--%NS%border-color);
  box-shadow:
    var(--%NS%shadow-1),
    var(--shadow-2),
    var(--%NS%shadow-3);
}
      "#
    .trim();

    assert_equal_css(&namespace_css_variables(input), expected);
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify -- in comments')
#[test]
fn should_not_namespace_or_modify_in_comments() {
    assert_eq!(namespace_css_variables("/* --bar */"), "/* --bar */");
    assert_eq!(
        namespace_css_variables("/* --global--bar */"),
        "/* --global--bar */"
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify -- in strings')
#[test]
fn should_not_namespace_or_modify_in_strings() {
    assert_eq!(
        namespace_css_variables(r#"div { content: "--bar"; }"#),
        r#"div { content: "--bar"; }"#
    );
    assert_eq!(
        namespace_css_variables(r#"div { content: "--global--bar"; }"#),
        r#"div { content: "--global--bar"; }"#
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify -- in the middle of identifiers')
#[test]
fn should_not_namespace_or_modify_in_the_middle_of_identifiers() {
    assert_eq!(
        namespace_css_variables(".foo--bar { color: red; }"),
        ".foo--bar { color: red; }"
    );
    assert_eq!(
        namespace_css_variables(".foo--global--bar { color: red; }"),
        ".foo--global--bar { color: red; }"
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify -- in attribute names')
#[test]
fn should_not_namespace_or_modify_in_attribute_names() {
    assert_eq!(
        namespace_css_variables("[data---bar] { color: red; }"),
        "[data---bar] { color: red; }"
    );
    assert_eq!(
        namespace_css_variables("[data---global--bar] { color: red; }"),
        "[data---global--bar] { color: red; }"
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify -- in unquoted attribute values')
#[test]
fn should_not_namespace_or_modify_in_unquoted_attribute_values() {
    assert_eq!(
        namespace_css_variables("[data-status=foo--bar] { color: red; }"),
        "[data-status=foo--bar] { color: red; }"
    );
    assert_eq!(
        namespace_css_variables("[data-status=foo--global--bar] { color: red; }"),
        "[data-status=foo--global--bar] { color: red; }"
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify CDO and CDC tokens')
#[test]
fn should_not_namespace_or_modify_cdo_and_cdc_tokens() {
    assert_eq!(namespace_css_variables("<!--foo"), "<!--foo");
    assert_eq!(namespace_css_variables("--global-->"), "--global-->");
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify -- in URLs')
#[test]
fn should_not_namespace_or_modify_in_urls() {
    assert_eq!(
        namespace_css_variables("div { background: url(--bar); }"),
        "div { background: url(--bar); }"
    );
    assert_eq!(
        namespace_css_variables("div { background: url(--global--bar); }"),
        "div { background: url(--global--bar); }"
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace or modify -- in custom media queries')
#[test]
fn should_not_namespace_or_modify_in_custom_media_queries() {
    assert_eq!(
        namespace_css_variables("@custom-media --bar (max-width: 30em);"),
        "@custom-media --bar (max-width: 30em);"
    );
    assert_eq!(
        namespace_css_variables("@custom-media --global--bar (max-width: 30em);"),
        "@custom-media --global--bar (max-width: 30em);"
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should handle whitespace in variable declarations and usages')
#[test]
fn should_handle_whitespace_in_variable_declarations_and_usages() {
    assert_eq!(
        namespace_css_variables(
            r#"
p {
  color: var(
    --bgc
  );
  --bgc
  : red;
}
      "#
        ),
        r#"
p {
  color: var(
    --%NS%bgc
  );
  --%NS%bgc
  : red;
}
      "#
    );

    assert_eq!(
        namespace_css_variables(
            r#"
p {
  color: var(
    --global--bgc
  );
  --global--bgc
  : red;
}
      "#
        ),
        r#"
p {
  color: var(
    --bgc
  );
  --bgc
  : red;
}
      "#
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should handle non-ascii characters')
#[test]
fn should_handle_non_ascii_characters() {
    assert_equal_css(
        &namespace_css_variables(
            r#"
p {
  --🅰️ngular: red;
  color: var(--🅰️ngular);
}
        "#,
        ),
        r#"
p {
  --%NS%🅰️ngular: red;
  color: var(--%NS%🅰️ngular);
}
      "#,
    );

    assert_equal_css(
        &namespace_css_variables(
            r#"
p {
  --global--🅰️ngular: red;
  color: var(--global--🅰️ngular);
}
        "#,
        ),
        r#"
p {
  --🅰️ngular: red;
  color: var(--🅰️ngular);
}
      "#,
    );
}

// TODO: Enforce this in v23.
// describe('ShadowCss') > describe('CSS variable namespacing') > it('should throw an error when a CSS variable has a single hyphen after --global')
#[test]
#[ignore = "xit upstream: TODO enforce this in v23"]
fn should_throw_an_error_when_a_css_variable_has_a_single_hyphen_after_global() {
    // `namespaceCssVariables` throws upstream; the Rust API returns `String`, so a
    // thrown error is modeled as a panic whose message must match exactly.
    assert_panics_with(
        || namespace_css_variables("p { --global-foo: red; }"),
        r#"CSS variable "--global-foo" has a single hyphen after "--global". Use two hyphens ("--global--foo") to opt-out of namespacing."#,
    );
    assert_panics_with(
        || namespace_css_variables("p { color: var(--global-my-color); }"),
        r#"CSS variable "--global-my-color" has a single hyphen after "--global". Use two hyphens ("--global--my-color") to opt-out of namespacing."#,
    );
    assert_panics_with(
        || namespace_css_variables("p { --global-: red; }"),
        r#"CSS variable "--global-" has a single hyphen after "--global". Use two hyphens ("--global--") to opt-out of namespacing."#,
    );
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should namespace @property declarations')
#[test]
fn should_namespace_property_declarations() {
    let input = r#"
  @property --myColor {
    syntax: "<color>";
    inherits: true;
    initial-value: rebeccapurple;
  }

  @property --myWidth {
    syntax: "<length> | <percentage>";
    inherits: true;
    initial-value: 200px;
  }

  p {
    background-color: var(--myColor);
    width: var(--myWidth);
    color: white;
  }
"#
    .trim();

    let expected = r#"
  @property --%NS%myColor {
    syntax: "<color>";
    inherits: true;
    initial-value: rebeccapurple;
  }

  @property --%NS%myWidth {
    syntax: "<length> | <percentage>";
    inherits: true;
    initial-value: 200px;
  }

  p {
    background-color: var(--%NS%myColor);
    width: var(--%NS%myWidth);
    color: white;
  }
"#
    .trim();

    assert_eq!(namespace_css_variables(input), expected);
}

// describe('ShadowCss') > describe('CSS variable namespacing') > it('should not namespace @property if --global-- is present')
#[test]
fn should_not_namespace_property_if_global_is_present() {
    let input = r#"
  @property --global--my-color {
    syntax: "<color>";
    inherits: true;
    initial-value: rebeccapurple;
  }

  @property --global--my-width {
    syntax: "<length> | <percentage>";
    inherits: true;
    initial-value: 200px;
  }

  p {
    background-color: var(--global--my-color);
    width: var(--global--my-width);
    color: white;
  }
"#
    .trim();

    let expected = r#"
  @property --my-color {
    syntax: "<color>";
    inherits: true;
    initial-value: rebeccapurple;
  }

  @property --my-width {
    syntax: "<length> | <percentage>";
    inherits: true;
    initial-value: 200px;
  }

  p {
    background-color: var(--my-color);
    width: var(--my-width);
    color: white;
  }
"#
    .trim();

    assert_eq!(namespace_css_variables(input), expected);
}
