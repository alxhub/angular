//! Port of upstream `schema/trusted_types_sinks.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/schema/trusted_types_sinks.ts

/// Set of tagName|propertyName corresponding to Trusted Types sinks. Properties applying to all
/// tags use '*'.
///
/// Extracted from, and should be kept in sync with
/// https://www.w3.org/TR/trusted-types/#integrations
const TRUSTED_TYPES_SINKS: &[&str] = &[
    // NOTE: All strings in this set *must* be lowercase!

    // TrustedHTML
    "iframe|srcdoc",
    "*|innerhtml",
    "*|outerhtml",
    // NB: no TrustedScript here, as the corresponding tags are stripped by the compiler.

    // TrustedScriptURL
    "embed|src",
    "iframe|src",
    "object|codebase",
    "object|data",
];

/// Returns true if the given property on the given DOM tag is a Trusted Types sink
/// (`isTrustedTypesSink`). In that case, use `ElementSchemaRegistry::security_context` to
/// determine which particular Trusted Type is required for values passed to the sink:
/// - `SecurityContext::Html` corresponds to TrustedHTML
/// - `SecurityContext::ResourceUrl` corresponds to TrustedScriptURL
pub fn is_trusted_types_sink(tag_name: &str, prop_name: &str) -> bool {
    // Make sure comparisons are case insensitive, so that case differences between attribute and
    // property names do not have a security impact.
    let tag_name = tag_name.to_lowercase();
    let prop_name = prop_name.to_lowercase();

    let has = |key: String| TRUSTED_TYPES_SINKS.contains(&key.as_str());
    has(format!("{tag_name}|{prop_name}")) || has(format!("*|{prop_name}"))
}
