//! DOM security schema.
//!
//! Port of upstream `schema/dom_security_schema.ts`: maps a property or attribute on a given
//! element (and namespace) to the [`SecurityContext`] that decides which runtime sanitizer, if
//! any, a binding to it must go through.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/schema/dom_security_schema.ts

use std::collections::HashMap;
use std::sync::OnceLock;

/// A SecurityContext marks a location that has dangerous security implications, e.g. a DOM
/// property like `innerHTML` that could cause Cross Site Scripting (XSS) security bugs when
/// improperly handled.
///
/// The discriminants are upstream's numeric values (shared with `@angular/core`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum SecurityContext {
    None = 0,
    Html = 1,
    Style = 2,
    Script = 3,
    Url = 4,
    ResourceUrl = 5,
    AttributeNoBinding = 6,
}

// =================================================================================================
// =================================================================================================
// =========== S T O P   -  S T O P   -  S T O P   -  S T O P   -  S T O P   -  S T O P  ===========
// =================================================================================================
// =================================================================================================
//
//        DO NOT EDIT THIS LIST OF SECURITY SENSITIVE PROPERTIES WITHOUT A SECURITY REVIEW!
//
// =================================================================================================

/// A security schema mapping property or attribute names to namespaces, tag names, and finally
/// their corresponding `SecurityContext`.
///
/// - The first level keys are lowercase property or attribute names (e.g., `'href'`, `'srcdoc'`).
/// - The second level keys are lowercase namespaces (e.g., `''` for HTML/default, `'svg'`,
///   `'math'`).
/// - The third level keys are lowercase tag names (e.g., `'a'`, `'iframe'`, or `'*'` for all
///   elements) mapping to the appropriate `SecurityContext` value.
pub type SecuritySchema = HashMap<String, HashMap<String, HashMap<String, SecurityContext>>>;

pub const SVG_NAMESPACE: &str = "svg";
pub const MATH_ML_NAMESPACE: &str = "math";
const NO_NAMESPACE: &str = "";
const MATCH_ALL_ELEMENTS: &str = "*";

static SECURITY_SCHEMA_CELL: OnceLock<SecuritySchema> = OnceLock::new();

/// The security schema, built on first use (`SECURITY_SCHEMA()`).
#[allow(non_snake_case)]
pub fn SECURITY_SCHEMA() -> &'static SecuritySchema {
    SECURITY_SCHEMA_CELL.get_or_init(build_security_schema)
}

fn build_security_schema() -> SecuritySchema {
    let mut schema = SecuritySchema::new();

    // Case is insignificant below, all element and attribute names are lower-cased for lookup.

    register_context(
        &mut schema,
        SecurityContext::Html,
        None,
        &[("iframe", &["srcdoc"]), ("*", &["innerHTML", "outerHTML"])],
    );
    register_context(
        &mut schema,
        SecurityContext::Style,
        None,
        &[("*", &["style"])],
    );
    // NB: no SCRIPT contexts here, they are never allowed due to the parser stripping them.
    register_context(
        &mut schema,
        SecurityContext::Url,
        None,
        &[
            ("*", &["formAction"]),
            ("area", &["href"]),
            ("a", &["href", "xlink:href"]),
            ("form", &["action"]),
        ],
    );

    register_context(
        &mut schema,
        SecurityContext::Url,
        Some(MATH_ML_NAMESPACE),
        &[
            // MathML namespace
            // https://crsrc.org/c/third_party/blink/renderer/core/sanitizer/sanitizer.cc;l=753-768;drc=b3eb16372dcd3317d65e9e0265015e322494edcd;bpv=1;bpt=1
            ("*", &["href", "xlink:href"]),
        ],
    );

    register_context(
        &mut schema,
        SecurityContext::ResourceUrl,
        None,
        &[
            ("base", &["href"]),
            ("embed", &["src"]),
            ("frame", &["src"]),
            ("iframe", &["src"]),
            ("link", &["href"]),
            ("object", &["codebase", "data"]),
        ],
    );

    register_context(
        &mut schema,
        SecurityContext::Url,
        Some(SVG_NAMESPACE),
        &[("a", &["href", "xlink:href"])],
    );

    // Keep this in sync with SECURITY_SENSITIVE_ELEMENTS in packages/core/src/sanitization/sanitization.ts
    // The `unknown` elements refer to cases when we need to validate the input/binding in a
    // directive (host bindings) and the directive can be applied to multiple different elements
    // (with different tag names). In this case we generate a special instruction that an attribute
    // might potentially be security-sensitive and defer the actual security check to runtime,
    // when we apply that directive to a concrete elements, thus we can check the combination of
    // tag+attribute against the set that requires sanitization.
    // These are unsafe as `attributeName` can be `href` or `xlink:href`
    // See: http://b/463880509#comment7
    register_context(
        &mut schema,
        SecurityContext::AttributeNoBinding,
        Some(SVG_NAMESPACE),
        &[
            ("animate", &["attributeName", "values", "to", "from"]),
            ("set", &["to", "attributeName"]),
            ("animateMotion", &["attributeName"]),
            ("animateTransform", &["attributeName"]),
        ],
    );

    register_context(
        &mut schema,
        SecurityContext::AttributeNoBinding,
        None,
        &[
            (
                "unknown",
                &[
                    "attributeName",
                    "values",
                    "to",
                    "from",
                    "sandbox",
                    "allow",
                    "allowFullscreen",
                    "referrerPolicy",
                    "csp",
                    "fetchPriority",
                    "credentialless",
                ],
            ),
            (
                "iframe",
                &[
                    "sandbox",
                    "allow",
                    "allowFullscreen",
                    "referrerPolicy",
                    "csp",
                    "fetchPriority",
                    "credentialless",
                ],
            ),
        ],
    );

    schema
}

/// `registerContext`: registers `ctx` for every `(tag, attribute)` of `specs` in `namespace`
/// (the default namespace when `None`). A later registration overrides an earlier one.
fn register_context(
    schema: &mut SecuritySchema,
    ctx: SecurityContext,
    namespace: Option<&str>,
    specs: &[(&str, &[&str])],
) {
    let ns_key = namespace.unwrap_or(NO_NAMESPACE);
    for (element, attribute_names) in specs {
        let tag_name = element.to_lowercase();

        for attr in *attribute_names {
            let attr_lower = attr.to_lowercase();
            let attr_schema = schema.entry(attr_lower).or_default();
            let ns_schema = attr_schema.entry(ns_key.to_string()).or_default();
            ns_schema.insert(tag_name.clone(), ctx);
        }
    }
}

/// Checks the SecurityContext for a given tag and property (`checkSecurityContext`).
///
/// - `tag_name`: the tag name (e.g. `div`, or `a`)
/// - `prop_name`: the property or attribute name
/// - `namespace`: the namespace of the element, if any (e.g. `svg` or `math`)
pub fn check_security_context(
    tag_name: &str,
    prop_name: &str,
    namespace: Option<&str>,
) -> SecurityContext {
    let security_schema = SECURITY_SCHEMA();
    let normalized_prop_name = prop_name.trim_start_matches(':').to_lowercase();
    let Some(attr_schema) = security_schema.get(&normalized_prop_name) else {
        return SecurityContext::None;
    };

    let tag_lower = tag_name.to_lowercase();
    let mut context: Option<SecurityContext> = None;

    // `if (namespace)`: an empty namespace is falsy.
    let namespace = namespace.filter(|ns| !ns.is_empty());
    if let Some(ns_schema) = namespace.and_then(|ns| attr_schema.get(ns)) {
        context = ns_schema
            .get(&tag_lower)
            .or_else(|| ns_schema.get(MATCH_ALL_ELEMENTS))
            .copied();
    }

    if context.is_none() {
        if let Some(default_schema) = attr_schema.get(NO_NAMESPACE) {
            context = default_schema
                .get(&tag_lower)
                .or_else(|| default_schema.get(MATCH_ALL_ELEMENTS))
                .copied();
        }
    }

    // An SVG animation element declared outside of an `<svg>` has no explicit namespace at compile
    // time, but can still animate once it is projected into an SVG subtree.
    if context.is_none() && namespace.is_none() {
        if let Some(svg_schema) = attr_schema.get(SVG_NAMESPACE) {
            context = svg_schema.get(&tag_lower).copied();
        }
    }

    context.unwrap_or(SecurityContext::None)
}
