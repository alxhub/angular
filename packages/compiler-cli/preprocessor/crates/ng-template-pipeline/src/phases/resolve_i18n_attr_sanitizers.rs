//! Phase: Resolve i18n attribute sanitizers (upstream `resolve_i18n_attr_sanitizers.ts`).
//!
//! Wraps static i18n extracted attributes in their corresponding sanitizers/validators.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/resolve_i18n_attr_sanitizers.ts

#![forbid(unsafe_code)]

use std::collections::HashMap;

use ng_template_parser::schema::dom_security_schema::{MATH_ML_NAMESPACE, SVG_NAMESPACE};

use crate::compilation::ComponentCompilationJob;
use crate::dom_security_schema::SecurityContext;
use crate::ir::{CreateOp, Namespace, XrefId};
use crate::output::OutputExpr;

pub fn phase_resolve_i18n_attr_sanitizers(job: &mut ComponentCompilationJob) {
    let mut tag_names_by_element: HashMap<XrefId, String> = HashMap::new();

    for unit in job.units() {
        // `unit.ops()`: element and template ops are create ops.
        for op in unit.create.iter() {
            let (xref, tag, namespace) = match op {
                CreateOp::ElementStart {
                    xref,
                    tag,
                    namespace,
                    ..
                } => (*xref, tag.as_str(), *namespace),
                CreateOp::DomTemplate {
                    xref,
                    tag,
                    namespace,
                    ..
                } => (*xref, tag.as_deref().unwrap_or(""), *namespace),
                _ => continue,
            };
            let tag = match namespace {
                Namespace::Svg => format!(":{SVG_NAMESPACE}:{tag}"),
                Namespace::MathML => format!(":{MATH_ML_NAMESPACE}:{tag}"),
                Namespace::Html => tag.to_string(),
            };
            tag_names_by_element.insert(xref, tag);
        }
    }

    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| {
            let CreateOp::ExtractedAttribute(op) = op else {
                return;
            };
            if op.i18n_context.is_none() {
                return;
            }
            let Some(expression) = op.expression.take() else {
                return;
            };
            let tag_name = tag_names_by_element
                .get(&op.target)
                .map(String::as_str)
                .unwrap_or("");
            // `switch (op.securityContext)`: an array of contexts matches no case.
            let security_context = match op.security_context.as_slice() {
                [security_context] => Some(*security_context),
                _ => None,
            };
            // `o.importExpr(sanitizer).callFn([expr])`.
            let sanitize =
                |name: &str, expr| OutputExpr::call(OutputExpr::external("i0", name), vec![expr]);
            let expr = match security_context {
                Some(SecurityContext::Html) => sanitize("ɵɵsanitizeHtml", expression),
                Some(SecurityContext::Style) => sanitize("ɵɵsanitizeStyle", expression),
                Some(SecurityContext::Script) => sanitize("ɵɵsanitizeScript", expression),
                Some(SecurityContext::Url) => sanitize("ɵɵsanitizeUrl", expression),
                Some(SecurityContext::ResourceUrl) => sanitize("ɵɵsanitizeResourceUrl", expression),
                Some(SecurityContext::AttributeNoBinding) => OutputExpr::call(
                    OutputExpr::external("i0", "ɵɵvalidateAttribute"),
                    vec![
                        expression,
                        OutputExpr::single_quote_string(tag_name),
                        OutputExpr::single_quote_string(op.name.clone()),
                    ],
                ),
                Some(SecurityContext::None) | None => expression,
            };
            op.expression = Some(expr);
        });
    }
}
