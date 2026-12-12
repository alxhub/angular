//! Port of upstream `test/schema/trusted_types_sinks_spec.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/test/schema/trusted_types_sinks_spec.ts

use ng_template_parser::schema::trusted_types_sinks::is_trusted_types_sink;

#[test]
fn should_classify_trusted_types_sinks() {
    assert!(is_trusted_types_sink("iframe", "srcdoc"));
    assert!(is_trusted_types_sink("p", "innerHTML"));
    assert!(is_trusted_types_sink("embed", "src"));
    assert!(is_trusted_types_sink("iframe", "src"));
    assert!(!is_trusted_types_sink("a", "href"));
    assert!(!is_trusted_types_sink("base", "href"));
    assert!(!is_trusted_types_sink("div", "style"));
}

#[test]
fn should_classify_trusted_types_sinks_case_insensitive() {
    assert!(is_trusted_types_sink("p", "iNnErHtMl"));
    assert!(!is_trusted_types_sink("p", "formaction"));
    assert!(!is_trusted_types_sink("p", "formAction"));
}

#[test]
fn should_classify_attributes_as_trusted_types_sinks() {
    assert!(is_trusted_types_sink("p", "innerHtml"));
    assert!(!is_trusted_types_sink("p", "formaction"));
}
