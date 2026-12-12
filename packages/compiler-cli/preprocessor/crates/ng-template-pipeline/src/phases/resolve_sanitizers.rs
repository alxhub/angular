//! Phase: Resolve Sanitizers
//!
//! Attaches the runtime sanitizer (`ɵɵsanitizeHtml`, `ɵɵsanitizeStyle`, `ɵɵsanitizeUrl`,
//! `ɵɵsanitizeResourceUrl`, `ɵɵsanitizeScript`, `ɵɵvalidateAttribute`,
//! `ɵɵsanitizeUrlOrResourceUrl`) of each property and attribute binding, from the security
//! contexts the binding parser gave the binding.
//!
//! Port of upstream `resolve_sanitizers.ts`, which also picks the trusted value functions of
//! security-sensitive constant attributes.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/resolve_sanitizers.ts

use crate::compilation::{CompilationJobKind, ComponentCompilationJob};
use crate::dom_security_schema::SecurityContext;
use crate::ir::{CreateOp, UpdateOp};
use crate::output::OutputExpr;

/// Upstream `resolveSanitizers`.
pub fn phase_resolve_sanitizers(job: &mut ComponentCompilationJob) {
    let job_kind = job.kind;
    for unit in job.units_mut() {
        // For normal element bindings we create trusted values for security sensitive constant
        // attributes. However, for host bindings we skip this step (this matches what
        // TemplateDefinitionBuilder does).
        // TODO: Is the TDB behavior correct here?
        if job_kind != CompilationJobKind::Host {
            unit.create.for_each_mut(|_id, op| {
                if let CreateOp::ExtractedAttribute(op) = op {
                    op.trusted_value_fn =
                        trusted_value_fn(get_only_security_context(&op.security_context))
                            .map(|name| OutputExpr::external("i0", name));
                }
            });
        }

        unit.update.for_each_mut(|_id, op| {
            let (UpdateOp::Property {
                security_context,
                sanitizer,
                ..
            }
            | UpdateOp::Attribute {
                security_context,
                sanitizer,
                ..
            }
            | UpdateOp::DomProperty {
                security_context,
                sanitizer,
                ..
            }
            | UpdateOp::TwoWayProperty {
                security_context,
                sanitizer,
                ..
            }) = op
            else {
                return;
            };
            *sanitizer = resolve_sanitizer(security_context);
        });
    }
}

/// The sanitizer `resolveSanitizers` picks for a binding with the given security contexts.
pub(crate) fn resolve_sanitizer(security_context: &[SecurityContext]) -> Option<OutputExpr> {
    let sanitizer_fn = if has_composite_url_security_context(security_context) {
        // When the host element isn't known, attributes such as `href`, `src`, `data`,
        // `action`, and `codebase` may be part of multiple security contexts. In this case we
        // use a special sanitization function and select the actual behavior at runtime based
        // on the concrete host element.
        Some("ɵɵsanitizeUrlOrResourceUrl")
    } else {
        sanitizer_fn(get_only_security_context(security_context))
    };
    sanitizer_fn.map(|name| OutputExpr::external("i0", name))
}

/// Upstream `sanitizerFns`.
fn sanitizer_fn(context: SecurityContext) -> Option<&'static str> {
    match context {
        SecurityContext::Html => Some("ɵɵsanitizeHtml"),
        SecurityContext::ResourceUrl => Some("ɵɵsanitizeResourceUrl"),
        SecurityContext::Script => Some("ɵɵsanitizeScript"),
        SecurityContext::Style => Some("ɵɵsanitizeStyle"),
        SecurityContext::Url => Some("ɵɵsanitizeUrl"),
        SecurityContext::AttributeNoBinding => Some("ɵɵvalidateAttribute"),
        SecurityContext::None => None,
    }
}

/// Upstream `trustedValueFns`.
fn trusted_value_fn(context: SecurityContext) -> Option<&'static str> {
    match context {
        SecurityContext::Html => Some("ɵɵtrustConstantHtml"),
        SecurityContext::ResourceUrl => Some("ɵɵtrustConstantResourceUrl"),
        _ => None,
    }
}

/// Upstream `hasCompositeUrlSecurityContext`.
fn has_composite_url_security_context(security_context: &[SecurityContext]) -> bool {
    let mut has_url_context = false;
    let mut has_resource_url_context = false;
    let mut has_none_context = false;
    for context in security_context {
        match context {
            SecurityContext::Url => has_url_context = true,
            SecurityContext::ResourceUrl => has_resource_url_context = true,
            SecurityContext::None => has_none_context = true,
            _ => return false,
        }
    }
    ((has_url_context || has_resource_url_context) && has_none_context)
        || (has_url_context && has_resource_url_context)
}

/// Upstream `getOnlySecurityContext`.
fn get_only_security_context(security_context: &[SecurityContext]) -> SecurityContext {
    if security_context.len() < 2 {
        return security_context
            .first()
            .copied()
            .unwrap_or(SecurityContext::None);
    }
    let non_none_security_contexts: Vec<SecurityContext> = security_context
        .iter()
        .copied()
        .filter(|context| *context != SecurityContext::None)
        .collect();
    if non_none_security_contexts.len() > 1 {
        // TODO: What should we do here? TDB just took the first one, but this feels like
        // something we would want to know about and create a special case for like we did for
        // Url/ResourceUrl. My guess is that, outside of the Url/ResourceUrl case, this never
        // actually happens. If there do turn out to be other cases, throwing an error until we
        // can address it feels safer.
        panic!("AssertionError: Ambiguous security context");
    }
    non_none_security_contexts
        .first()
        .copied()
        .unwrap_or(SecurityContext::None)
}
