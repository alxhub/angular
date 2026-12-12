//! The directive matching helpers of upstream `render3/view/util.ts`
//! (`createCssSelectorFromNode` and `getAttrsForDirectiveMatching`), which the t2 binder uses
//! to match directives against elements and templates.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/util.ts

use indexmap::IndexMap;

use crate::directive_matching::CssSelector;
use crate::expression_parser::ast::BindingType;
use crate::i18n::meta::is_i18n_attribute;
use crate::ml_parser::tags::{is_ng_template, split_ns_name};
use crate::r3_ast::{BoundAttribute, BoundEvent, Element, Reference, Template, TextAttribute};

/// An element or a template, the nodes directives are matched against by selector
/// (`t.Element | t.Template`).
#[derive(Debug, Clone, Copy)]
pub enum ElementOrTemplate<'a> {
    Element(&'a Element),
    Template(&'a Template),
}

impl<'a> ElementOrTemplate<'a> {
    pub fn attributes(&self) -> &'a [TextAttribute] {
        match self {
            ElementOrTemplate::Element(el) => &el.attributes,
            ElementOrTemplate::Template(tmpl) => &tmpl.attributes,
        }
    }

    pub fn inputs(&self) -> &'a [BoundAttribute] {
        match self {
            ElementOrTemplate::Element(el) => &el.inputs,
            ElementOrTemplate::Template(tmpl) => &tmpl.inputs,
        }
    }

    pub fn outputs(&self) -> &'a [BoundEvent] {
        match self {
            ElementOrTemplate::Element(el) => &el.outputs,
            ElementOrTemplate::Template(tmpl) => &tmpl.outputs,
        }
    }

    pub fn references(&self) -> &'a [Reference] {
        match self {
            ElementOrTemplate::Element(el) => &el.references,
            ElementOrTemplate::Template(tmpl) => &tmpl.references,
        }
    }
}

/// `splitNsName(name)[1]` (non-fatal): the name without its `:ns:` prefix.
fn name_without_ns(name: &str) -> &str {
    match split_ns_name(name, false) {
        Ok((_, local_name)) => local_name,
        Err(_) => name,
    }
}

/// Creates a `CssSelector` from an AST node (upstream `createCssSelectorFromNode`).
pub fn create_css_selector_from_node(node: ElementOrTemplate<'_>) -> CssSelector {
    let element_name = match node {
        ElementOrTemplate::Element(el) => el.name.as_str(),
        ElementOrTemplate::Template(_) => "ng-template",
    };
    let attributes = get_attrs_for_directive_matching(node);
    let mut css_selector = CssSelector::new();
    let element_name_no_ns = name_without_ns(element_name);

    css_selector.set_element(Some(element_name_no_ns.to_string()));

    for (name, value) in &attributes {
        let name_no_ns = name_without_ns(name);

        css_selector.add_attribute(name_no_ns, value);
        if name.to_lowercase() == "class" {
            // `value.trim().split(/\s+/)`, which yields one empty name for a blank value.
            let classes = value.trim();
            if classes.is_empty() {
                css_selector.add_class_name("");
            } else {
                for class_name in classes.split_whitespace() {
                    css_selector.add_class_name(class_name);
                }
            }
        }
    }

    css_selector
}

/// Extract a map of properties to values for a given element or template node, which can be used
/// by the directive matching machinery (upstream `getAttrsForDirectiveMatching`).
///
/// Returns the entries of the object upstream builds: for attributes on the element/template, a
/// property name maps to its (static) value; for any bindings, the property name simply maps to
/// an empty string. A later entry of the same name overwrites the value of the earlier one in
/// place, as assigning an existing property of a JS object does.
// NOTE: upstream enumerates the object with `Object.getOwnPropertyNames`, which lists
// integer-like keys first; attribute names are never integer-like in practice, so insertion
// order is kept for all of them.
fn get_attrs_for_directive_matching(el_or_tpl: ElementOrTemplate<'_>) -> IndexMap<String, String> {
    let mut attributes_map: IndexMap<String, String> = IndexMap::new();

    match el_or_tpl {
        ElementOrTemplate::Template(tmpl)
            if !tmpl.tag_name.as_deref().is_some_and(is_ng_template) =>
        {
            for attr in &tmpl.template_attrs {
                let name = match attr {
                    crate::r3_ast::TemplateAttr::Bound(a) => &a.name,
                    crate::r3_ast::TemplateAttr::Text(a) => &a.name,
                };
                attributes_map.insert(name.clone(), String::new());
            }
        }
        _ => {
            for a in el_or_tpl.attributes() {
                if !is_i18n_attribute(&a.name) {
                    attributes_map.insert(a.name.clone(), a.value.clone());
                }
            }

            for i in el_or_tpl.inputs() {
                if matches!(i.type_, BindingType::Property | BindingType::TwoWay) {
                    attributes_map.insert(i.name.clone(), String::new());
                }
            }
            for o in el_or_tpl.outputs() {
                attributes_map.insert(o.name.clone(), String::new());
            }
        }
    }

    attributes_map
}
