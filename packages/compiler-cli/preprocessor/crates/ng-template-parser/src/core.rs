//! The pieces of upstream `core.ts` the template parser and pipeline need: the schema metadata
//! that relaxes DOM schema checks, `SecurityContext` (which upstream re-exports from
//! `schema/dom_security_schema.ts`), and the conversion of CSS selectors into the runtime's
//! `R3CssSelector` form.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/core.ts

use std::borrow::Cow;

use crate::directive_matching::CssSelector;
pub use crate::schema::dom_security_schema::SecurityContext;

/// A schema that relaxes the DOM schema checks of a component's template (`SchemaMetadata`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaMetadata {
    pub name: Cow<'static, str>,
}

/// Allows custom elements (names with a `-`) and any property on them.
pub const CUSTOM_ELEMENTS_SCHEMA: SchemaMetadata = SchemaMetadata {
    name: Cow::Borrowed("custom-elements"),
};

/// Allows any element and any property.
pub const NO_ERRORS_SCHEMA: SchemaMetadata = SchemaMetadata {
    name: Cow::Borrowed("no-errors-schema"),
};

/// Flags used to generate R3-style CSS Selectors (upstream `SelectorFlags`). They are pasted from
/// core/src/render3/projection.ts because they cannot be referenced directly.
pub mod selector_flags {
    /// Indicates this is the beginning of a new negative selector.
    pub const NOT: u32 = 0b0001;
    /// Mode for matching attributes.
    pub const ATTRIBUTE: u32 = 0b0010;
    /// Mode for matching tag names.
    pub const ELEMENT: u32 = 0b0100;
    /// Mode for matching class names.
    pub const CLASS: u32 = 0b1000;
}

/// An entry of an [`R3CssSelector`]: a string or a combination of [`selector_flags`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum R3CssSelectorPart {
    String(String),
    Flags(u32),
}

/// Upstream `R3CssSelector`, a copy of the CSS types from core/src/render3/interfaces/projection.ts.
pub type R3CssSelector = Vec<R3CssSelectorPart>;
/// Upstream `R3CssSelectorList`.
pub type R3CssSelectorList = Vec<R3CssSelector>;

fn strings(values: &[String]) -> impl Iterator<Item = R3CssSelectorPart> + '_ {
    values.iter().cloned().map(R3CssSelectorPart::String)
}

/// The class names of a selector, after the `CLASS` flag, or nothing if it has none.
fn classes(selector: &CssSelector) -> Vec<R3CssSelectorPart> {
    if selector.class_names.is_empty() {
        return Vec::new();
    }
    std::iter::once(R3CssSelectorPart::Flags(selector_flags::CLASS))
        .chain(strings(&selector.class_names))
        .collect()
}

/// Upstream `parserSelectorToSimpleSelector`.
fn parser_selector_to_simple_selector(selector: &CssSelector) -> R3CssSelector {
    let element_name = match selector.element.as_deref() {
        Some(element) if !element.is_empty() && element != "*" => element,
        _ => "",
    };
    std::iter::once(R3CssSelectorPart::String(element_name.to_string()))
        .chain(strings(&selector.attrs))
        .chain(classes(selector))
        .collect()
}

/// Upstream `parserSelectorToNegativeSelector`.
fn parser_selector_to_negative_selector(selector: &CssSelector) -> R3CssSelector {
    if let Some(element) = selector.element.as_deref().filter(|e| !e.is_empty()) {
        std::iter::once(R3CssSelectorPart::Flags(
            selector_flags::NOT | selector_flags::ELEMENT,
        ))
        .chain(std::iter::once(R3CssSelectorPart::String(
            element.to_string(),
        )))
        .chain(strings(&selector.attrs))
        .chain(classes(selector))
        .collect()
    } else if !selector.attrs.is_empty() {
        std::iter::once(R3CssSelectorPart::Flags(
            selector_flags::NOT | selector_flags::ATTRIBUTE,
        ))
        .chain(strings(&selector.attrs))
        .chain(classes(selector))
        .collect()
    } else if !selector.class_names.is_empty() {
        std::iter::once(R3CssSelectorPart::Flags(
            selector_flags::NOT | selector_flags::CLASS,
        ))
        .chain(strings(&selector.class_names))
        .collect()
    } else {
        Vec::new()
    }
}

/// Upstream `parserSelectorToR3Selector`.
fn parser_selector_to_r3_selector(selector: &CssSelector) -> R3CssSelector {
    let mut positive = parser_selector_to_simple_selector(selector);
    for not_selector in &selector.not_selectors {
        positive.extend(parser_selector_to_negative_selector(not_selector));
    }
    positive
}

/// Upstream `parseSelectorToR3Selector`. Upstream throws where [`CssSelector::parse`] fails; the
/// error is returned instead.
pub fn parse_selector_to_r3_selector(selector: Option<&str>) -> Result<R3CssSelectorList, String> {
    match selector {
        Some(selector) if !selector.is_empty() => Ok(CssSelector::parse(selector)?
            .iter()
            .map(parser_selector_to_r3_selector)
            .collect()),
        _ => Ok(Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> R3CssSelectorPart {
        R3CssSelectorPart::String(value.to_string())
    }

    fn f(flags: u32) -> R3CssSelectorPart {
        R3CssSelectorPart::Flags(flags)
    }

    #[test]
    fn converts_simple_selectors() {
        assert_eq!(
            parse_selector_to_r3_selector(Some("[title]")).unwrap(),
            vec![vec![s(""), s("title"), s("")]]
        );
        assert_eq!(
            parse_selector_to_r3_selector(Some("div.a.b[x=y]")).unwrap(),
            vec![vec![
                s("div"),
                s("x"),
                s("y"),
                f(selector_flags::CLASS),
                s("a"),
                s("b")
            ]]
        );
        assert_eq!(
            parse_selector_to_r3_selector(Some("*")).unwrap(),
            vec![vec![s("")]]
        );
    }

    #[test]
    fn converts_selector_lists_and_not_selectors() {
        assert_eq!(
            parse_selector_to_r3_selector(Some("a, .b")).unwrap(),
            vec![vec![s("a")], vec![s(""), f(selector_flags::CLASS), s("b")]]
        );
        assert_eq!(
            parse_selector_to_r3_selector(Some("div:not(.x):not([y])")).unwrap(),
            vec![vec![
                s("div"),
                f(selector_flags::NOT | selector_flags::CLASS),
                s("x"),
                f(selector_flags::NOT | selector_flags::ATTRIBUTE),
                s("y"),
                s("")
            ]]
        );
        assert_eq!(
            parse_selector_to_r3_selector(Some(":not(span)")).unwrap(),
            vec![vec![
                s(""),
                f(selector_flags::NOT | selector_flags::ELEMENT),
                s("span")
            ]]
        );
    }

    #[test]
    fn empty_selectors_have_no_r3_selectors() {
        assert_eq!(
            parse_selector_to_r3_selector(None).unwrap(),
            Vec::<R3CssSelector>::new()
        );
        assert_eq!(
            parse_selector_to_r3_selector(Some("")).unwrap(),
            Vec::<R3CssSelector>::new()
        );
        assert!(parse_selector_to_r3_selector(Some(":not(:not(a))")).is_err());
    }
}
