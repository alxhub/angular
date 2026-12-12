//! The op feeding the DOM schema checker (upstream `typecheck/ops/schema.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/schema.ts

use std::collections::HashSet;

use ng_template_parser::expression_parser::ast::BindingType;
use ng_template_parser::ml_parser::tags::split_ns_name;
use ng_template_parser::r3_ast::{BoundAttribute, Component, Element, HostElement, Template};
use ng_template_parser::schema::element_schema_registry::ElementSchemaRegistry;

use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::inputs::registry;
use crate::ops::scope::Scope;
use crate::ops::selectorless::get_component_tag_name;

/// The element a `TcbDomSchemaCheckerOp` checks (`Element | Template | Component | HostElement`).
#[derive(Clone, Copy)]
pub enum SchemaCheckedElement<'a> {
    Element(&'a Element),
    /// An explicit `<ng-template>`.
    Template(&'a Template),
    Component(&'a Component),
    HostElement(&'a HostElement),
}

/// A `TcbOp` which feeds elements and unclaimed properties to the `DomSchemaChecker` (upstream
/// `TcbDomSchemaCheckerOp`).
///
/// The DOM schema is not checked via TCB code generation. Instead, the `DomSchemaChecker`
/// ingests elements and property bindings and accumulates synthetic diagnostics out-of-band.
/// These are later merged with the diagnostics generated from the TCB.
///
/// For convenience, the TCB iteration of the template is used to drive the `DomSchemaChecker`
/// via the `TcbDomSchemaCheckerOp`.
pub struct TcbDomSchemaCheckerOp<'a> {
    element: SchemaCheckedElement<'a>,
    check_element: bool,
    claimed_inputs: Option<HashSet<String>>,
}

impl<'a> TcbDomSchemaCheckerOp<'a> {
    pub fn new(
        element: SchemaCheckedElement<'a>,
        check_element: bool,
        claimed_inputs: Option<HashSet<String>>,
    ) -> Self {
        Self {
            element,
            check_element,
            claimed_inputs,
        }
    }
}

impl<'a> TcbOp<'a> for TcbDomSchemaCheckerOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, _scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        // `getTagName` and the start source span of a template element (`Element | Component`).
        let template_element = match self.element {
            SchemaCheckedElement::Element(e) => Some((e.name.as_str(), &e.start_source_span)),
            SchemaCheckedElement::Template(t) => Some((template_tag_name(t), &t.start_source_span)),
            SchemaCheckedElement::Component(c) => {
                Some((get_component_tag_name(c), &c.start_source_span))
            }
            SchemaCheckedElement::HostElement(_) => None,
        };
        let bindings: &[BoundAttribute] = match self.element {
            SchemaCheckedElement::Element(e) => &e.inputs,
            SchemaCheckedElement::Template(t) => &t.inputs,
            SchemaCheckedElement::Component(c) => &c.inputs,
            SchemaCheckedElement::HostElement(h) => &h.bindings,
        };

        if self.check_element {
            if let Some((tag_name, start_source_span)) = template_element {
                tcb.dom_schema_checker.check_element(
                    &tcb.id,
                    tag_name,
                    start_source_span,
                    &tcb.schemas,
                    tcb.host_is_standalone,
                );
            }
        }

        // TODO(alxhub): this could be more efficient.
        for binding in bindings {
            let is_property_binding =
                binding.type_ == BindingType::Property || binding.type_ == BindingType::TwoWay;

            if is_property_binding
                && self
                    .claimed_inputs
                    .as_ref()
                    .is_some_and(|claimed| claimed.contains(&binding.name))
            {
                // Skip this binding as it was claimed by a directive.
                continue;
            }

            if is_property_binding && binding.name != "style" && binding.name != "class" {
                // A direct binding to a property.
                let property_name = registry().get_mapped_prop_name(&binding.name);

                match (template_element, self.element) {
                    (Some((tag_name, _)), _) => {
                        tcb.dom_schema_checker.check_template_element_property(
                            &tcb.id,
                            tag_name,
                            property_name,
                            &binding.source_span,
                            &tcb.schemas,
                            tcb.host_is_standalone,
                        );
                    }
                    (None, SchemaCheckedElement::HostElement(host)) => {
                        tcb.dom_schema_checker.check_host_element_property(
                            &tcb.id,
                            host,
                            property_name,
                            &binding.key_span,
                            &tcb.schemas,
                        );
                    }
                    (None, _) => unreachable!("template elements have a tag name"),
                }
            }
        }
        Ok(None)
    }
}

/// `getTagName` of a `Template`: the local name of its tag (`splitNsName(node.tagName!)[1]`).
fn template_tag_name(template: &Template) -> &str {
    let tag_name = template
        .tag_name
        .as_deref()
        .expect("explicit ng-template nodes have a tag name");
    split_ns_name(tag_name, false).map_or(tag_name, |(_, name)| name)
}
