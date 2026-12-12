//! Port of upstream `schema/element_schema_registry.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/schema/element_schema_registry.ts

use crate::core::{SchemaMetadata, SecurityContext};

/// The result of `validateProperty` / `validateAttribute` (`{error: boolean; msg?: string}`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ValidationResult {
    pub error: bool,
    pub msg: Option<String>,
}

/// A style value given to `normalizeAnimationStyleValue` (`string | number`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StyleValue<'a> {
    String(&'a str),
    Number(f64),
}

/// The result of `normalizeAnimationStyleValue` (`{error: string; value: string}`). Upstream's
/// `error` is `null` when the value is valid; that is `None` here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedStyleValue {
    pub error: Option<String>,
    pub value: String,
}

/// Upstream's abstract class `ElementSchemaRegistry`: what the template parser and type-checker
/// know about DOM elements, their properties and their security contexts.
pub trait ElementSchemaRegistry {
    fn has_property(
        &self,
        tag_name: &str,
        prop_name: &str,
        schema_metas: &[SchemaMetadata],
    ) -> bool;
    fn has_element(&self, tag_name: &str, schema_metas: &[SchemaMetadata]) -> bool;
    fn security_context(
        &self,
        element_name: &str,
        prop_name: &str,
        is_attribute: bool,
    ) -> SecurityContext;
    fn all_known_element_names(&self) -> Vec<&str>;
    fn get_mapped_prop_name<'a>(&self, prop_name: &'a str) -> &'a str;
    fn get_default_component_element_name(&self) -> &str;
    fn validate_property(&self, name: &str) -> ValidationResult;
    fn validate_attribute(&self, name: &str) -> ValidationResult;
    fn normalize_animation_style_property(&self, prop_name: &str) -> String;
    fn normalize_animation_style_value(
        &self,
        camel_case_prop: &str,
        user_provided_prop: &str,
        val: StyleValue<'_>,
    ) -> NormalizedStyleValue;
}
