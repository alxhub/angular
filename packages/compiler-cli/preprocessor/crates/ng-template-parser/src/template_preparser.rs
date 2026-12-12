//! Pre-parsing of special elements (port of upstream `template_parser/template_preparser.ts`).

use crate::ml_parser::ast::Element;

const NG_CONTENT_SELECT_ATTR: &str = "select";
const LINK_ELEMENT: &str = "link";
const LINK_STYLE_REL_ATTR: &str = "rel";
const LINK_STYLE_HREF_ATTR: &str = "href";
const LINK_STYLE_REL_VALUE: &str = "stylesheet";
const STYLE_ELEMENT: &str = "style";
const SCRIPT_ELEMENT: &str = "script";
const NG_NON_BINDABLE_ATTR: &str = "ngNonBindable";
const NG_PROJECT_AS: &str = "ngProjectAs";

/// The kind of a pre-parsed element (`PreparsedElementType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparsedElementType {
    NgContent,
    Style,
    Stylesheet,
    Script,
    Other,
}

/// The special attributes and kind of an element (`PreparsedElement`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparsedElement {
    pub element_type: PreparsedElementType,
    pub select_attr: String,
    pub href_attr: Option<String>,
    pub non_bindable: bool,
    pub project_as: String,
}

/// Classifies an element and extracts its special attributes (`preparseElement`).
pub fn preparse_element(ast: &Element) -> PreparsedElement {
    let mut select_attr: Option<String> = None;
    let mut href_attr = None;
    let mut rel_attr = None;
    let mut non_bindable = false;
    let mut project_as = String::new();

    for attr in &ast.attrs {
        let lc_attr_name = attr.name.to_lowercase();
        if lc_attr_name == NG_CONTENT_SELECT_ATTR {
            select_attr = Some(attr.value.clone());
        } else if lc_attr_name == LINK_STYLE_HREF_ATTR {
            href_attr = Some(attr.value.clone());
        } else if lc_attr_name == LINK_STYLE_REL_ATTR {
            rel_attr = Some(attr.value.clone());
        } else if attr.name == NG_NON_BINDABLE_ATTR {
            non_bindable = true;
        } else if attr.name == NG_PROJECT_AS && !attr.value.is_empty() {
            project_as = attr.value.clone();
        }
    }

    // Normalize the selector to '*' if empty.
    let select_attr = select_attr
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "*".to_string());

    let node_name = ast.name.to_lowercase();
    // Custom namespaces fall back to HTML, where script elements are executable.
    let node_name_without_namespace = split_ns_name(&node_name).1;
    let element_type = if is_ng_content(&node_name) {
        PreparsedElementType::NgContent
    } else if node_name == STYLE_ELEMENT {
        PreparsedElementType::Style
    } else if node_name_without_namespace == SCRIPT_ELEMENT {
        PreparsedElementType::Script
    } else if node_name == LINK_ELEMENT && rel_attr.as_deref() == Some(LINK_STYLE_REL_VALUE) {
        PreparsedElementType::Stylesheet
    } else {
        PreparsedElementType::Other
    };

    PreparsedElement {
        element_type,
        select_attr,
        href_attr,
        non_bindable,
        project_as,
    }
}

/// Splits a `:ns:name` element name into its namespace and local name (`splitNsName`).
fn split_ns_name(element_name: &str) -> (Option<&str>, &str) {
    let Some(rest) = element_name.strip_prefix(':') else {
        return (None, element_name);
    };
    match rest.split_once(':') {
        Some((ns, name)) => (Some(ns), name),
        None => (None, element_name),
    }
}

/// Whether a (lowercased) element name is `ng-content`, with or without a namespace
/// (`isNgContent`).
fn is_ng_content(tag_name: &str) -> bool {
    split_ns_name(tag_name).1 == "ng-content"
}

/// Whether a style URL found in a template can be resolved as a resource
/// (`isStyleUrlResolvable` in upstream `style_url_resolver.ts`): relative URLs and the `package:`
/// and `asset:` schemes are, absolute paths and other schemes are not.
pub fn is_style_url_resolvable(url: Option<&str>) -> bool {
    let Some(url) = url.filter(|url| !url.is_empty() && !url.starts_with('/')) else {
        return false;
    };
    // `URL_WITH_SCHEMA_REGEXP`: `/^([^:/?#]+):/`.
    let scheme_end = url.find([':', '/', '?', '#']);
    match scheme_end {
        Some(end) if end > 0 && url[end..].starts_with(':') => {
            matches!(&url[..end], "package" | "asset")
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_and_package_style_urls() {
        assert!(is_style_url_resolvable(Some("styles.css")));
        assert!(is_style_url_resolvable(Some("./a/b.css")));
        assert!(is_style_url_resolvable(Some("package:a/b.css")));
        assert!(is_style_url_resolvable(Some("asset:a/b.css")));
        assert!(!is_style_url_resolvable(Some("/abs.css")));
        assert!(!is_style_url_resolvable(Some("http://x/y.css")));
        assert!(!is_style_url_resolvable(Some("")));
        assert!(!is_style_url_resolvable(None));
    }

    #[test]
    fn splits_namespaced_names() {
        assert_eq!(split_ns_name(":svg:script"), (Some("svg"), "script"));
        assert_eq!(split_ns_name("script"), (None, "script"));
    }
}
