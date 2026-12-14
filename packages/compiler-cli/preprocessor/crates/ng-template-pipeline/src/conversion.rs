//! Helpers shared by ingest and the phases for converting template constructs into IR (port of
//! upstream `template/pipeline/src/conversion.ts`).
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/conversion.ts

use crate::ir::Namespace;
use crate::output::OutputExpr;

/// Upstream `namespaceForKey`: the namespace of an element given the namespace prefix
/// `splitNsName` split off its name.
pub fn namespace_for_key(namespace_prefix_key: Option<&str>) -> Namespace {
    match namespace_prefix_key {
        Some("svg") => Namespace::Svg,
        Some("math") => Namespace::MathML,
        _ => Namespace::Html,
    }
}

/// Upstream `keyForNamespace`.
fn key_for_namespace(namespace: Namespace) -> Option<&'static str> {
    match namespace {
        Namespace::Svg => Some("svg"),
        Namespace::MathML => Some("math"),
        Namespace::Html => None,
    }
}

/// Upstream `prefixWithNamespace`: `:svg:<tag>` / `:math:<tag>` for a tag in a foreign namespace.
pub fn prefix_with_namespace(stripped_tag: &str, namespace: Namespace) -> String {
    match key_for_namespace(namespace) {
        None => stripped_tag.to_string(),
        Some(key) => format!(":{key}:{stripped_tag}"),
    }
}

/// A value upstream `literalOrArrayLiteral` converts: a literal, or an array of such values.
#[derive(Debug, Clone, PartialEq)]
pub enum LiteralType {
    String(String),
    Number(f64),
    Array(Vec<LiteralType>),
}

/// Upstream `literalOrArrayLiteral`.
pub fn literal_or_array_literal(value: &LiteralType) -> OutputExpr {
    match value {
        LiteralType::Array(values) => {
            OutputExpr::array(values.iter().map(literal_or_array_literal).collect())
        }
        LiteralType::String(value) => OutputExpr::single_quote_string(value.clone()),
        LiteralType::Number(value) => OutputExpr::number(*value),
    }
}
