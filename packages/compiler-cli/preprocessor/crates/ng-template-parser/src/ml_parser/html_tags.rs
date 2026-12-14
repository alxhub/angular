//! HTML tag definitions.
//!
//! Port of `@angular/compiler/src/ml_parser/html_tags.ts`.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::tags::{get_ns_prefix, TagContentType, TagDefinition};
use crate::schema::dom_element_schema_registry::DomElementSchemaRegistry;
use crate::schema::element_schema_registry::ElementSchemaRegistry;

/// Upstream `HtmlTagDefinition`'s `contentType`: a single content type, or a default with
/// per-namespace overrides.
#[derive(Debug, Clone)]
pub enum HtmlTagContentType {
    Single(TagContentType),
    ByNamespace {
        default: TagContentType,
        overrides: Vec<(&'static str, TagContentType)>,
    },
}

/// Upstream `HtmlTagDefinition`.
#[derive(Debug, Clone)]
pub struct HtmlTagDefinition {
    closed_by_children: HashSet<&'static str>,
    content_type: HtmlTagContentType,

    pub closed_by_parent: bool,
    pub implicit_namespace_prefix: Option<&'static str>,
    pub is_void: bool,
    pub ignore_first_lf: bool,
    pub can_self_close: bool,
    pub prevent_namespace_inheritance: bool,
}

/// The constructor options of upstream `HtmlTagDefinition`.
#[derive(Debug, Clone)]
pub struct HtmlTagDefinitionOptions {
    pub closed_by_children: &'static [&'static str],
    pub closed_by_parent: bool,
    pub implicit_namespace_prefix: Option<&'static str>,
    pub content_type: HtmlTagContentType,
    pub is_void: bool,
    pub ignore_first_lf: bool,
    pub prevent_namespace_inheritance: bool,
    pub can_self_close: bool,
}

impl Default for HtmlTagDefinitionOptions {
    fn default() -> Self {
        Self {
            closed_by_children: &[],
            closed_by_parent: false,
            implicit_namespace_prefix: None,
            content_type: HtmlTagContentType::Single(TagContentType::ParsableData),
            is_void: false,
            ignore_first_lf: false,
            prevent_namespace_inheritance: false,
            can_self_close: false,
        }
    }
}

impl HtmlTagDefinition {
    pub fn new(options: HtmlTagDefinitionOptions) -> Self {
        Self {
            closed_by_children: options.closed_by_children.iter().copied().collect(),
            is_void: options.is_void,
            closed_by_parent: options.closed_by_parent || options.is_void,
            implicit_namespace_prefix: options.implicit_namespace_prefix,
            content_type: options.content_type,
            ignore_first_lf: options.ignore_first_lf,
            prevent_namespace_inheritance: options.prevent_namespace_inheritance,
            // Upstream: `canSelfClose ?? isVoid`, where `canSelfClose` defaults to `false` and so
            // is never nullish.
            can_self_close: options.can_self_close,
        }
    }
}

impl TagDefinition for HtmlTagDefinition {
    fn closed_by_parent(&self) -> bool {
        self.closed_by_parent
    }

    fn implicit_namespace_prefix(&self) -> Option<&str> {
        self.implicit_namespace_prefix
    }

    fn is_void(&self) -> bool {
        self.is_void
    }

    fn ignore_first_lf(&self) -> bool {
        self.ignore_first_lf
    }

    fn can_self_close(&self) -> bool {
        self.can_self_close
    }

    fn prevent_namespace_inheritance(&self) -> bool {
        self.prevent_namespace_inheritance
    }

    fn is_closed_by_child(&self, name: &str) -> bool {
        self.is_void
            || self
                .closed_by_children
                .contains(name.to_lowercase().as_str())
    }

    fn get_content_type(&self, prefix: Option<&str>) -> TagContentType {
        match &self.content_type {
            HtmlTagContentType::Single(content_type) => *content_type,
            HtmlTagContentType::ByNamespace { default, overrides } => prefix
                .and_then(|prefix| {
                    overrides
                        .iter()
                        .find(|(namespace, _)| *namespace == prefix)
                        .map(|(_, content_type)| *content_type)
                })
                .unwrap_or(*default),
        }
    }
}

struct TagDefinitions {
    default: HtmlTagDefinition,
    definitions: HashMap<String, HtmlTagDefinition>,
}

fn tag_definitions() -> &'static TagDefinitions {
    static TAG_DEFINITIONS: OnceLock<TagDefinitions> = OnceLock::new();
    TAG_DEFINITIONS.get_or_init(|| {
        use HtmlTagDefinitionOptions as Options;
        let def = HtmlTagDefinition::new;
        let void = || {
            def(Options {
                is_void: true,
                ..Default::default()
            })
        };
        let closed_by = |closed_by_children: &'static [&'static str], closed_by_parent: bool| {
            def(Options {
                closed_by_children,
                closed_by_parent,
                ..Default::default()
            })
        };
        const RUBY: &[&str] = &["rb", "rt", "rtc", "rp"];
        // see https://www.w3.org/TR/html51/syntax.html#optional-tags
        // This implementation does not fully conform to the HTML5 spec.
        let mut definitions: HashMap<String, HtmlTagDefinition> = [
            ("base", void()),
            ("meta", void()),
            ("area", void()),
            ("embed", void()),
            ("link", void()),
            ("img", void()),
            ("input", void()),
            ("param", void()),
            ("hr", void()),
            ("br", void()),
            ("source", void()),
            ("track", void()),
            ("wbr", void()),
            (
                "p",
                closed_by(
                    &[
                        "address",
                        "article",
                        "aside",
                        "blockquote",
                        "div",
                        "dl",
                        "fieldset",
                        "footer",
                        "form",
                        "h1",
                        "h2",
                        "h3",
                        "h4",
                        "h5",
                        "h6",
                        "header",
                        "hgroup",
                        "hr",
                        "main",
                        "nav",
                        "ol",
                        "p",
                        "pre",
                        "section",
                        "table",
                        "ul",
                    ],
                    true,
                ),
            ),
            ("thead", closed_by(&["tbody", "tfoot"], false)),
            ("tbody", closed_by(&["tbody", "tfoot"], true)),
            ("tfoot", closed_by(&["tbody"], true)),
            ("tr", closed_by(&["tr"], true)),
            ("td", closed_by(&["td", "th"], true)),
            ("th", closed_by(&["td", "th"], true)),
            ("col", void()),
            (
                "svg",
                def(Options {
                    implicit_namespace_prefix: Some("svg"),
                    ..Default::default()
                }),
            ),
            (
                "foreignObject",
                def(Options {
                    // Usually the implicit namespace here would be redundant since it will be
                    // inherited from the parent `svg`, but we have to do it for `foreignObject`,
                    // because the way the parser works is that the parent node of an end tag is
                    // its own start tag which means that the `preventNamespaceInheritance` on
                    // `foreignObject` would have it default to the implicit namespace which is
                    // `html`, unless specified otherwise.
                    implicit_namespace_prefix: Some("svg"),
                    // We want to prevent children of foreignObject from inheriting its
                    // namespace, because the point of the element is to allow nodes from other
                    // namespaces to be inserted.
                    prevent_namespace_inheritance: true,
                    ..Default::default()
                }),
            ),
            (
                "math",
                def(Options {
                    implicit_namespace_prefix: Some("math"),
                    ..Default::default()
                }),
            ),
            ("li", closed_by(&["li"], true)),
            ("dt", closed_by(&["dt", "dd"], false)),
            ("dd", closed_by(&["dt", "dd"], true)),
            ("rb", closed_by(RUBY, true)),
            ("rt", closed_by(RUBY, true)),
            ("rtc", closed_by(&["rb", "rtc", "rp"], true)),
            ("rp", closed_by(RUBY, true)),
            ("optgroup", closed_by(&["optgroup"], true)),
            ("option", closed_by(&["option", "optgroup"], true)),
            (
                "pre",
                def(Options {
                    ignore_first_lf: true,
                    ..Default::default()
                }),
            ),
            (
                "listing",
                def(Options {
                    ignore_first_lf: true,
                    ..Default::default()
                }),
            ),
            (
                "style",
                def(Options {
                    content_type: HtmlTagContentType::Single(TagContentType::RawText),
                    ..Default::default()
                }),
            ),
            (
                "script",
                def(Options {
                    content_type: HtmlTagContentType::Single(TagContentType::RawText),
                    ..Default::default()
                }),
            ),
            (
                "title",
                def(Options {
                    // The browser supports two separate `title` tags which have to use
                    // a different content type: `HTMLTitleElement` and `SVGTitleElement`
                    content_type: HtmlTagContentType::ByNamespace {
                        default: TagContentType::EscapableRawText,
                        overrides: vec![("svg", TagContentType::ParsableData)],
                    },
                    ..Default::default()
                }),
            ),
            (
                "textarea",
                def(Options {
                    content_type: HtmlTagContentType::Single(TagContentType::EscapableRawText),
                    ignore_first_lf: true,
                    ..Default::default()
                }),
            ),
        ]
        .into_iter()
        .map(|(name, definition)| (name.to_string(), definition))
        .collect();

        for known_tag_name in DomElementSchemaRegistry::new().all_known_element_names() {
            if !definitions.contains_key(known_tag_name)
                && get_ns_prefix(Some(known_tag_name)).is_ok_and(|prefix| prefix.is_none())
            {
                definitions.insert(
                    known_tag_name.to_string(),
                    def(Options {
                        can_self_close: false,
                        ..Default::default()
                    }),
                );
            }
        }

        TagDefinitions {
            default: def(Options {
                can_self_close: true,
                ..Default::default()
            }),
            definitions,
        }
    })
}

/// Upstream `getHtmlTagDefinition`.
pub fn get_html_tag_definition(tag_name: &str) -> &'static HtmlTagDefinition {
    let tag_definitions = tag_definitions();
    // We have to make both a case-sensitive and a case-insensitive lookup, because
    // HTML tag names are case insensitive, whereas some SVG tags are case sensitive.
    tag_definitions
        .definitions
        .get(tag_name)
        .or_else(|| {
            tag_definitions
                .definitions
                .get(tag_name.to_lowercase().as_str())
        })
        .unwrap_or(&tag_definitions.default)
}

/// [`get_html_tag_definition`] as a [`super::tags::GetTagDefinition`].
pub fn get_html_tag_definition_dyn(tag_name: &str) -> &'static dyn TagDefinition {
    get_html_tag_definition(tag_name)
}
