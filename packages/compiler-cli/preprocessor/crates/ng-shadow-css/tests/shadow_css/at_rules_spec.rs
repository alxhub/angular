//! Translated from `packages/compiler/test/shadow_css/at_rules_spec.ts`.

use crate::utils::*;
#[allow(unused_imports)]
use ng_shadow_css::*;

// describe('ShadowCss, at-rules') > describe('@media') > it('should handle media rules with simple rules')
#[test]
fn should_handle_media_rules_with_simple_rules() {
    let css = "@media screen and (max-width: 800px) {div {font-size: 50px;}} div {}";
    let expected =
        "@media screen and (max-width:800px) {div[contenta] {font-size:50px;}} div[contenta] {}";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss, at-rules') > describe('@media') > it('should handle media rules with both width and height')
#[test]
fn should_handle_media_rules_with_both_width_and_height() {
    let css = "@media screen and (max-width:800px, max-height:100%) {div {font-size:50px;}}";
    let expected =
        "@media screen and (max-width:800px, max-height:100%) {div[contenta] {font-size:50px;}}";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// @page rules use a special set of at-rules and selectors and they can't be scoped.
// See: https://www.w3.org/TR/css-page-3
// describe('ShadowCss, at-rules') > describe('@page') > it('should preserve @page rules')
#[test]
fn should_preserve_page_rules() {
    let content_attr = "contenta";
    let css = r#"
        @page {
          margin-right: 4in;

          @top-left {
            content: "Hamlet";
          }

          @top-right {
            content: "Page " counter(page);
          }
        }

        @page main {
          margin-left: 4in;
        }

        @page :left {
          margin-left: 3cm;
          margin-right: 4cm;
        }

        @page :right {
          margin-left: 4cm;
          margin-right: 3cm;
        }
      "#;
    let result = shim(css, content_attr, "");
    assert_equal_css(&result, css);
    assert_not_contains(&result, content_attr);
}

// describe('ShadowCss, at-rules') > describe('@page') > it('should strip ::ng-deep and :host from within @page rules')
#[test]
fn should_strip_ng_deep_and_host_from_within_page_rules() {
    assert_equal_css(
        &shim("@page { margin-right: 4in; }", "contenta", "h"),
        "@page { margin-right:4in;}",
    );
    assert_equal_css(
        &shim(
            r#"@page { ::ng-deep @top-left { content: "Hamlet";}}"#,
            "contenta",
            "h",
        ),
        r#"@page { @top-left { content:"Hamlet";}}"#,
    );
    assert_equal_css(
        &shim(
            r#"@page { :host ::ng-deep @top-left { content:"Hamlet";}}"#,
            "contenta",
            "h",
        ),
        r#"@page { @top-left { content:"Hamlet";}}"#,
    );
}

// describe('ShadowCss, at-rules') > describe('@supports') > it('should handle support rules')
#[test]
fn should_handle_support_rules() {
    let css = "@supports (display: flex) {section {display: flex;}}";
    let expected = "@supports (display:flex) {section[contenta] {display:flex;}}";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss, at-rules') > describe('@supports') > it('should strip ::ng-deep and :host from within @supports')
#[test]
fn should_strip_ng_deep_and_host_from_within_supports() {
    assert_equal_css(
        &shim(
            "@supports (display: flex) { @font-face { :host ::ng-deep font-family{} } }",
            "contenta",
            "h",
        ),
        "@supports (display:flex) { @font-face { font-family{}}}",
    );
}

// describe('ShadowCss, at-rules') > describe('@font-face') > it('should strip ::ng-deep and :host from within @font-face')
#[test]
fn should_strip_ng_deep_and_host_from_within_font_face() {
    assert_equal_css(
        &shim("@font-face { font-family {} }", "contenta", "h"),
        "@font-face { font-family {}}",
    );
    assert_equal_css(
        &shim("@font-face { ::ng-deep font-family{} }", "contenta", "h"),
        "@font-face { font-family{}}",
    );
    assert_equal_css(
        &shim(
            "@font-face { :host ::ng-deep font-family{} }",
            "contenta",
            "h",
        ),
        "@font-face { font-family{}}",
    );
}

// describe('ShadowCss, at-rules') > describe('@import') > it('should pass through @import directives')
#[test]
fn should_pass_through_import_directives() {
    let style_str = r#"@import url("https://fonts.googleapis.com/css?family=Roboto");"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(&css, style_str);
}

// describe('ShadowCss, at-rules') > describe('@import') > it('should shim rules after @import')
#[test]
fn should_shim_rules_after_import() {
    let style_str = r#"@import url("a"); div {}"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(&css, r#"@import url("a"); div[contenta] {}"#);
}

// describe('ShadowCss, at-rules') > describe('@import') > it('should shim rules with quoted content after @import')
#[test]
fn should_shim_rules_with_quoted_content_after_import() {
    let style_str = r#"@import url("a"); div {background-image: url("a.jpg"); color: red;}"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(
        &css,
        r#"@import url("a"); div[contenta] {background-image:url("a.jpg"); color:red;}"#,
    );
}

// describe('ShadowCss, at-rules') > describe('@import') > it('should pass through @import directives whose URL contains colons and semicolons')
#[test]
fn should_pass_through_import_directives_whose_url_contains_colons_and_semicolons() {
    let style_str = r#"@import url("https://fonts.googleapis.com/css2?family=Roboto:wght@400;500&display=swap");"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(&css, style_str);
}

// describe('ShadowCss, at-rules') > describe('@import') > it('should pass through @import that contains an unquoted URL with colons and semicolons')
#[test]
fn should_pass_through_import_that_contains_an_unquoted_url_with_colons_and_semicolons() {
    let style_str =
        "@import url(https://fonts.googleapis.com/css2?family=Google+Sans:wght@400;500;700&display=swap);";
    let css = shim(style_str, "contenta", "");
    assert_equal_css(&css, style_str);
}

// describe('ShadowCss, at-rules') > describe('@import') > it('should shim rules after @import with colons and semicolons')
#[test]
fn should_shim_rules_after_import_with_colons_and_semicolons() {
    let style_str = r#"@import url("https://fonts.googleapis.com/css2?family=Roboto:wght@400;500&display=swap"); div {}"#;
    let css = shim(style_str, "contenta", "");
    assert_equal_css(
        &css,
        r#"@import url("https://fonts.googleapis.com/css2?family=Roboto:wght@400;500&display=swap"); div[contenta] {}"#,
    );
}

// describe('ShadowCss, at-rules') > describe('@container') > it('should scope normal selectors inside an unnamed container rules')
#[test]
fn should_scope_normal_selectors_inside_an_unnamed_container_rules() {
    let css = r#"@container max(max-width: 500px) {
               .item {
                 color: red;
               }
             }"#;
    let result = shim(css, "host-a", "");
    assert_equal_css(
        &result,
        r#"
        @container max(max-width: 500px) {
           .item[host-a] {
             color: red;
           }
         }"#,
    );
}

// describe('ShadowCss, at-rules') > describe('@container') > it('should scope normal selectors inside a named container rules')
#[test]
fn should_scope_normal_selectors_inside_a_named_container_rules() {
    let css = r#"
          @container container max(max-width: 500px) {
               .item {
                 color: red;
               }
          }"#;
    let result = shim(css, "host-a", "");
    // Note that for the time being we are not scoping the container name itself,
    // this is something that may or may not be done in the future depending
    // on how the css specs evolve. Currently as of Chrome 107 it looks like shadowDom
    // boundaries don't effect container queries (thus the scoping wouldn't be needed)
    // and this aspect of container queries seems to be still under active discussion:
    // https://github.com/w3c/csswg-drafts/issues/5984
    assert_equal_css(
        &result,
        r#"
        @container container max(max-width: 500px) {
          .item[host-a] {
            color: red;
          }
        }"#,
    );
}

// describe('ShadowCss, at-rules') > describe('@scope') > it('should scope normal selectors inside a scope rule with scoping limits')
#[test]
fn should_scope_normal_selectors_inside_a_scope_rule_with_scoping_limits() {
    let css = r#"
          @scope (.media-object) to (.content > *) {
              img { border-radius: 50%; }
              .content { padding: 1em; }
          }"#;
    let result = shim(css, "host-a", "");
    assert_equal_css(
        &result,
        r#"
        @scope (.media-object) to (.content > *) {
          img[host-a] { border-radius: 50%; }
          .content[host-a] { padding: 1em; }
        }"#,
    );
}

// describe('ShadowCss, at-rules') > describe('@scope') > it('should scope normal selectors inside a scope rule')
#[test]
fn should_scope_normal_selectors_inside_a_scope_rule() {
    let css = r#"
          @scope (.light-scheme) {
              a { color: darkmagenta; }
          }"#;
    let result = shim(css, "host-a", "");
    assert_equal_css(
        &result,
        r#"
        @scope (.light-scheme) {
          a[host-a] { color: darkmagenta; }
        }"#,
    );
}

// describe('ShadowCss, at-rules') > describe('@document') > it('should handle document rules')
#[test]
fn should_handle_document_rules() {
    let css = "@document url(http://www.w3.org/) {div {font-size:50px;}}";
    let expected = "@document url(http://www.w3.org/) {div[contenta] {font-size:50px;}}";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss, at-rules') > describe('@layer') > it('should handle layer rules')
#[test]
fn should_handle_layer_rules() {
    let css = "@layer utilities {section {display: flex;}}";
    let expected = "@layer utilities {section[contenta] {display:flex;}}";
    assert_equal_css(&shim(css, "contenta", ""), expected);
}

// describe('ShadowCss, at-rules') > describe('@starting-style') > it('should scope normal selectors inside a starting-style rule')
#[test]
fn should_scope_normal_selectors_inside_a_starting_style_rule() {
    let css = r#"
          @starting-style {
              img { border-radius: 50%; }
              .content { padding: 1em; }
          }"#;
    let result = shim(css, "host-a", "");
    assert_equal_css(
        &result,
        r#"
        @starting-style {
          img[host-a] { border-radius: 50%; }
          .content[host-a] { padding: 1em; }
        }"#,
    );
}
