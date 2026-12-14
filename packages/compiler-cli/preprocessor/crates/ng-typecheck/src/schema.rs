//! The interface of the DOM schema checker the type check block generator reports to (upstream
//! `typecheck/schema.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/schema.ts

use ng_template_parser::core::SchemaMetadata;
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::HostElement;

/// Checks every non-Angular element/property processed in a template and potentially produces
/// diagnostics related to improper usage (upstream `DomSchemaChecker`).
///
/// A `DomSchemaChecker`'s job is to check DOM nodes and their attributes written used in templates
/// and produce diagnostics if the nodes don't conform to the DOM specification. It acts as a
/// collector for these diagnostics, which implementations expose; the methods take `&self`, so
/// implementations collect behind interior mutability.
pub trait DomSchemaChecker {
    /// Check a non-Angular element and record any diagnostics about it.
    ///
    /// * `id` - Template ID, suitable for resolution with a `TcbSourceResolver`.
    /// * `tag_name` - Tag name of the element in question.
    /// * `source_span_for_diagnostics` - Span that should be used when reporting diagnostics.
    /// * `schemas` - Any active schemas for the template, which might affect the validity of the
    ///   element.
    /// * `host_is_standalone` - Indicates whether the element's host is a standalone component.
    fn check_element(
        &self,
        id: &str,
        tag_name: &str,
        source_span_for_diagnostics: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
        host_is_standalone: bool,
    );

    /// Check a property binding on an element and record any diagnostics about it.
    ///
    /// * `span` - The source span of the binding. This is redundant with `element.attributes`
    ///   but is passed separately to avoid having to look up the particular property name.
    fn check_template_element_property(
        &self,
        id: &str,
        tag_name: &str,
        name: &str,
        span: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
        host_is_standalone: bool,
    );

    /// Check an event binding on an element that wasn't claimed by any directive's output and
    /// record any diagnostics about it.
    ///
    /// * `span` - The source span of the event binding's key.
    /// * `has_component` - Whether an Angular component matched on the element. Elements with a
    ///   matched component are checked even in the presence of `CUSTOM_ELEMENTS_SCHEMA`, since
    ///   they aren't custom elements.
    fn check_template_element_event(
        &self,
        id: &str,
        tag_name: &str,
        event_name: &str,
        span: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
        has_component: bool,
    );

    /// Check a property binding on a host element and record any diagnostics about it.
    fn check_host_element_property(
        &self,
        id: &str,
        element: &HostElement,
        name: &str,
        span: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
    );
}
