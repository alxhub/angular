//! Port of upstream `test/schema/dom_element_schema_registry_spec.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/test/schema/dom_element_schema_registry_spec.ts

use ng_template_parser::core::{SecurityContext, CUSTOM_ELEMENTS_SCHEMA, NO_ERRORS_SCHEMA};
use ng_template_parser::ml_parser::{HtmlParser, Node};
use ng_template_parser::schema::dom_element_schema_registry::{
    DomElementSchemaRegistry, ATTR_TO_PROP, SCHEMA,
};
use ng_template_parser::schema::element_schema_registry::{ElementSchemaRegistry, StyleValue};

fn registry() -> DomElementSchemaRegistry {
    DomElementSchemaRegistry::new()
}

#[test]
fn should_detect_elements() {
    let registry = registry();
    assert!(registry.has_element("div", &[]));
    assert!(registry.has_element("b", &[]));
    assert!(registry.has_element("ng-container", &[]));
    assert!(registry.has_element("ng-content", &[]));
    assert!(registry.has_element("ng-template", &[]));

    assert!(!registry.has_element("my-cmp", &[]));
    assert!(!registry.has_element("abc", &[]));
}

// https://github.com/angular/angular/issues/11219
#[test]
fn should_detect_elements_missing_from_chrome() {
    let registry = registry();
    assert!(registry.has_element("data", &[]));
    assert!(registry.has_element("menuitem", &[]));
    assert!(registry.has_element("summary", &[]));
    assert!(registry.has_element("time", &[]));
}

#[test]
fn should_detect_properties_on_regular_elements() {
    let registry = registry();
    assert!(registry.has_property("div", "id", &[]));
    assert!(registry.has_property("div", "title", &[]));
    assert!(registry.has_property("div", "inert", &[]));
    assert!(registry.has_property("div", "popover", &[]));
    assert!(registry.has_property("button", "popoverTargetAction", &[]));
    assert!(registry.has_property("button", "popoverTargetElement", &[]));
    assert!(registry.has_property("input", "popoverTargetAction", &[]));
    assert!(registry.has_property("input", "popoverTargetElement", &[]));
    assert!(registry.has_property("h1", "align", &[]));
    assert!(registry.has_property("h2", "align", &[]));
    assert!(registry.has_property("h3", "align", &[]));
    assert!(registry.has_property("h4", "align", &[]));
    assert!(registry.has_property("h5", "align", &[]));
    assert!(registry.has_property("h6", "align", &[]));
    assert!(!registry.has_property("h7", "align", &[]));
    assert!(registry.has_property("textarea", "disabled", &[]));
    assert!(registry.has_property("input", "disabled", &[]));
    assert!(!registry.has_property("div", "unknown", &[]));
}

// https://github.com/angular/angular/issues/11219
#[test]
fn should_detect_properties_on_elements_missing_from_chrome() {
    let registry = registry();
    assert!(registry.has_property("data", "value", &[]));

    assert!(registry.has_property("menuitem", "type", &[]));
    assert!(registry.has_property("menuitem", "default", &[]));

    assert!(registry.has_property("time", "dateTime", &[]));
}

#[test]
fn should_detect_different_kinds_of_types() {
    let registry = registry();
    // inheritance: video => media => [HTMLElement] => [Element]
    assert!(registry.has_property("video", "className", &[])); // from [Element]
    assert!(registry.has_property("video", "id", &[])); // string
    assert!(registry.has_property("video", "scrollLeft", &[])); // number
    assert!(registry.has_property("video", "height", &[])); // number
    assert!(registry.has_property("video", "autoplay", &[])); // boolean
    assert!(registry.has_property("video", "classList", &[])); // object
                                                               // from *; but events are not properties
    assert!(!registry.has_property("video", "click", &[]));
}

#[test]
fn should_treat_custom_elements_as_an_unknown_element_by_default() {
    let registry = registry();
    assert!(!registry.has_property("custom-like", "unknown", &[]));
    assert!(registry.has_property("custom-like", "className", &[]));
    assert!(registry.has_property("custom-like", "style", &[]));
    assert!(registry.has_property("custom-like", "id", &[]));
}

#[test]
fn should_return_true_for_custom_like_elements_if_the_custom_elements_schema_was_used() {
    let registry = registry();
    assert!(registry.has_property("custom-like", "unknown", &[CUSTOM_ELEMENTS_SCHEMA]));

    assert!(registry.has_element("custom-like", &[CUSTOM_ELEMENTS_SCHEMA]));
}

#[test]
fn should_return_true_for_all_elements_if_the_no_errors_schema_was_used() {
    let registry = registry();
    assert!(registry.has_property("custom-like", "unknown", &[NO_ERRORS_SCHEMA]));
    assert!(registry.has_property("a", "unknown", &[NO_ERRORS_SCHEMA]));

    assert!(registry.has_element("custom-like", &[NO_ERRORS_SCHEMA]));
    assert!(registry.has_element("unknown", &[NO_ERRORS_SCHEMA]));
}

#[test]
fn should_re_map_property_names_that_are_specified_in_dom_facade() {
    assert_eq!(registry().get_mapped_prop_name("readonly"), "readOnly");
}

#[test]
fn should_not_re_map_property_names_that_are_not_specified_in_dom_facade() {
    let registry = registry();
    assert_eq!(registry.get_mapped_prop_name("title"), "title");
    assert_eq!(
        registry.get_mapped_prop_name("exotic-unknown"),
        "exotic-unknown"
    );
}

#[test]
fn should_return_an_error_message_when_asserting_event_properties() {
    let registry = registry();
    let report = registry.validate_property("onClick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some(
            "Binding to event property 'onClick' is disallowed for security reasons, please use (Click)=...
If 'onClick' is a directive input, make sure the directive is imported by the current module."
        )
    );

    let report = registry.validate_property("onAnything");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some(
            "Binding to event property 'onAnything' is disallowed for security reasons, please use (Anything)=...
If 'onAnything' is a directive input, make sure the directive is imported by the current module."
        )
    );

    let report = registry.validate_property(":onClick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some("Invalid property name ':onClick'. Property names cannot start with a colon.")
    );

    let report = registry.validate_property("svg:onclick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some(
            "Binding to event property 'svg:onclick' is disallowed for security reasons, please use (click)=...
If 'svg:onclick' is a directive input, make sure the directive is imported by the current module."
        )
    );
}

#[test]
fn should_return_an_error_message_when_asserting_event_attributes() {
    let registry = registry();
    let report = registry.validate_attribute("onClick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some(
            "Binding to event attribute 'onClick' is disallowed for security reasons, please use (Click)=..."
        )
    );

    let report = registry.validate_attribute("onAnything");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some(
            "Binding to event attribute 'onAnything' is disallowed for security reasons, please use (Anything)=..."
        )
    );

    let report = registry.validate_attribute(":onclick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some("Invalid attribute name ':onclick'. Attribute names cannot start with a colon.")
    );

    let report = registry.validate_attribute(":onClick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some("Invalid attribute name ':onClick'. Attribute names cannot start with a colon.")
    );

    let report = registry.validate_attribute("svg:onclick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some(
            "Binding to event attribute 'svg:onclick' is disallowed for security reasons, please use (click)=..."
        )
    );

    let report = registry.validate_attribute(":svg:onclick");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some("Invalid attribute name ':svg:onclick'. Attribute names cannot start with a colon.")
    );
}

#[test]
fn should_return_an_error_message_when_property_or_attribute_names_start_with_a_colon() {
    let registry = registry();
    let report = registry.validate_property(":title");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some("Invalid property name ':title'. Property names cannot start with a colon.")
    );

    let report = registry.validate_attribute(":title");
    assert!(report.error);
    assert_eq!(
        report.msg.as_deref(),
        Some("Invalid attribute name ':title'. Attribute names cannot start with a colon.")
    );
}

#[test]
fn should_not_return_an_error_message_when_asserting_non_event_properties_or_attributes() {
    let registry = registry();
    let report = registry.validate_property("title");
    assert!(!report.error);
    assert_eq!(report.msg, None);

    let report = registry.validate_property("exotic-unknown");
    assert!(!report.error);
    assert_eq!(report.msg, None);
}

#[test]
fn should_return_security_contexts_for_elements() {
    let registry = registry();
    assert_eq!(
        registry.security_context("iframe", "srcdoc", false),
        SecurityContext::Html
    );
    assert_eq!(
        registry.security_context("p", "innerHTML", false),
        SecurityContext::Html
    );
    assert_eq!(
        registry.security_context("a", "href", false),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context("a", "style", false),
        SecurityContext::Style
    );
    assert_eq!(
        registry.security_context("base", "href", false),
        SecurityContext::ResourceUrl
    );
    assert_eq!(
        registry.security_context("iframe", "credentialless", false),
        SecurityContext::AttributeNoBinding
    );

    // SVG animate and set attributes
    assert_eq!(
        registry.security_context(":svg:animate", "to", false),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context(":svg:animate", "from", false),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context(":svg:animate", "values", false),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context(":svg:set", "to", false),
        SecurityContext::AttributeNoBinding
    );

    // SVG animation elements are sensitive when their namespace is omitted at compile time.
    assert_eq!(
        registry.security_context("set", "to", true),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context("set", "attributeName", true),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context("animate", "to", true),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context("animate", "from", true),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context("animate", "values", true),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context("animate", "attributeName", true),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context("animateMotion", "attributeName", true),
        SecurityContext::AttributeNoBinding
    );
    assert_eq!(
        registry.security_context("animateTransform", "attributeName", true),
        SecurityContext::AttributeNoBinding
    );

    // The defensive SVG lookup must not apply to elements in an explicit foreign namespace.
    assert_eq!(
        registry.security_context(":math:set", "to", true),
        SecurityContext::None
    );

    // SVG link attributes
    assert_eq!(
        registry.security_context(":svg:a", "href", false),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":svg:a", "xlink:href", false),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":svg:a", "href", true),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":svg:a", "xlink:href", true),
        SecurityContext::Url
    );

    // MathML link attributes
    assert_eq!(
        registry.security_context(":math:math", "href", false),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":math:math", "xlink:href", false),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":math:math", "href", true),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":math:math", "xlink:href", true),
        SecurityContext::Url
    );
    // Making sure we're have a wild card match for MathML elements with the correct security
    // context
    assert_eq!(
        registry.security_context(":math:foobar", "href", true),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":math:foobar", "xlink:href", true),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":math:foobar", "href", false),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context(":math:foobar", "xlink:href", false),
        SecurityContext::Url
    );
    // Ensure MathML wildcard does not apply outside of the MathML namespace.
    assert_eq!(
        registry.security_context(":svg:foobar", "href", false),
        SecurityContext::None
    );
    assert_eq!(
        registry.security_context(":svg:foobar", "xlink:href", false),
        SecurityContext::None
    );

    assert_eq!(
        registry.security_context("p", "href", false),
        SecurityContext::None
    );
}

#[test]
fn should_detect_properties_on_namespaced_elements() {
    let registry = registry();
    let html_ast = HtmlParser::new().parse("<svg:style>", "TestComp", None);
    let Some(Node::Element(element)) = html_ast.root_nodes.first() else {
        panic!("expected an element, got {:?}", html_ast.root_nodes);
    };
    let node_name = &element.name;
    assert!(registry.has_property(node_name, "type", &[]));
}

#[test]
fn should_check_security_contexts_case_insensitive() {
    let registry = registry();
    assert_eq!(
        registry.security_context("p", "iNnErHtMl", false),
        SecurityContext::Html
    );
    assert_eq!(
        registry.security_context("p", "formaction", false),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context("p", "formAction", false),
        SecurityContext::Url
    );
}

#[test]
fn should_check_security_contexts_for_attributes() {
    let registry = registry();
    assert_eq!(
        registry.security_context("p", "innerHtml", true),
        SecurityContext::Html
    );
    assert_eq!(
        registry.security_context("p", "formaction", true),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context("a", ":href", true),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context("a", "::href", true),
        SecurityContext::Url
    );
    assert_eq!(
        registry.security_context("iframe", "::srcdoc", true),
        SecurityContext::Html
    );
    assert_eq!(
        registry.security_context(":svg:a", ":xlink:href", true),
        SecurityContext::Url
    );
}

mod angular_custom_elements {
    use super::*;

    #[test]
    fn should_support_ng_container() {
        assert!(!registry().has_property("ng-container", "id", &[]));
    }

    #[test]
    fn should_support_ng_content() {
        let registry = registry();
        assert!(!registry.has_property("ng-content", "id", &[]));
        assert!(!registry.has_property("ng-content", "select", &[]));
    }

    #[test]
    fn should_support_ng_template() {
        let registry = registry();
        assert!(!registry.has_property("ng-template", "id", &[]));
        assert!(!registry.has_property("ng-template", "id", &[CUSTOM_ELEMENTS_SCHEMA]));
        assert!(!registry.has_property(":svg:ng-template", "id", &[]));
        assert!(!registry.has_property(":svg:ng-template", "id", &[CUSTOM_ELEMENTS_SCHEMA]));
    }
}

mod custom_xml_xhtml_namespaces {
    use super::*;

    #[test]
    fn should_support_elements_with_custom_namespaces() {
        let registry = registry();
        assert!(registry.has_element(":xhtml:a", &[]));
        assert!(registry.has_element(":foo:div", &[]));
    }

    #[test]
    fn should_support_properties_on_custom_namespaced_elements() {
        let registry = registry();
        assert!(registry.has_property(":xhtml:a", "href", &[]));
        assert!(registry.has_property(":foo:div", "id", &[]));
    }

    #[test]
    fn should_return_correct_security_contexts_for_custom_namespaced_elements() {
        let registry = registry();
        assert_eq!(
            registry.security_context(":xhtml:a", "href", false),
            SecurityContext::Url
        );
        assert_eq!(
            registry.security_context(":foo:div", "innerHTML", false),
            SecurityContext::Html
        );
    }
}

// The commented-out upstream 'generate a new schema' case runs `extractSchema()` in a browser
// (it needs a live DOM) and is not ported.

mod normalize_animation_style_property {
    use super::*;

    #[test]
    fn should_normalize_the_given_css_property_to_camel_case() {
        let registry = registry();
        assert_eq!(
            registry.normalize_animation_style_property("border-radius"),
            "borderRadius"
        );
        assert_eq!(
            registry.normalize_animation_style_property("zIndex"),
            "zIndex"
        );
        assert_eq!(
            registry.normalize_animation_style_property("-webkit-animation"),
            "WebkitAnimation"
        );
    }
}

mod normalize_animation_style_value {
    use super::*;

    #[test]
    fn should_normalize_the_given_dimensional_css_style_value_to_contain_a_px_value_when_numeric() {
        assert_eq!(
            registry()
                .normalize_animation_style_value(
                    "borderRadius",
                    "border-radius",
                    StyleValue::Number(10.0)
                )
                .value,
            "10px"
        );
    }

    #[test]
    fn should_not_normalize_any_values_that_are_of_zero() {
        let registry = registry();
        assert_eq!(
            registry
                .normalize_animation_style_value("opacity", "opacity", StyleValue::Number(0.0))
                .value,
            "0"
        );
        assert_eq!(
            registry
                .normalize_animation_style_value("width", "width", StyleValue::Number(0.0))
                .value,
            "0"
        );
    }

    #[test]
    fn should_retain_the_given_dimensional_css_style_values_unit_if_it_already_exists() {
        assert_eq!(
            registry()
                .normalize_animation_style_value(
                    "borderRadius",
                    "border-radius",
                    StyleValue::String("10em")
                )
                .value,
            "10em"
        );
    }

    #[test]
    fn should_trim_the_provided_css_style_value() {
        assert_eq!(
            registry()
                .normalize_animation_style_value("color", "color", StyleValue::String("   red "))
                .value,
            "red"
        );
    }

    #[test]
    fn should_stringify_all_non_dimensional_numeric_style_values() {
        let registry = registry();
        assert_eq!(
            registry
                .normalize_animation_style_value("zIndex", "zIndex", StyleValue::Number(10.0))
                .value,
            "10"
        );
        assert_eq!(
            registry
                .normalize_animation_style_value("opacity", "opacity", StyleValue::Number(0.5))
                .value,
            "0.5"
        );
    }
}

#[test]
fn should_support_aria_property_if_attribute_is_also_supported() {
    let elementschema = SCHEMA[0];

    ATTR_TO_PROP
        .iter()
        .map(|(_, prop)| *prop)
        .filter(|prop| prop.starts_with("aria"))
        .for_each(|prop| {
            assert!(
                elementschema.contains(prop),
                "{elementschema:?} should contain {prop:?}"
            );
        });
}
