//! The DOM security schema, as the template pipeline consumes it.
//!
//! The schema itself is the faithful port in [`ng_template_parser::schema`]
//! (`dom_security_schema.ts`, `dom_element_schema_registry.ts`); ingest asks it for the security
//! contexts of static attributes (upstream `domSchema.securityContext(...)`), while bound
//! attributes carry the context the binding parser computed.

use std::sync::OnceLock;

use ng_template_parser::schema::dom_element_schema_registry::DomElementSchemaRegistry;

pub use ng_template_parser::core::SecurityContext;

/// The DOM schema registry of the pipeline (upstream `ingest.ts`'s
/// `const domSchema = new DomElementSchemaRegistry()`).
pub fn dom_schema() -> &'static DomElementSchemaRegistry {
    static DOM_SCHEMA: OnceLock<DomElementSchemaRegistry> = OnceLock::new();
    DOM_SCHEMA.get_or_init(DomElementSchemaRegistry::new)
}
