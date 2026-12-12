//! Phase: Specialize Bindings (upstream `binding_specialization.ts`).
//!
//! Turns each `BindingOp` into the op for its kind of binding: attribute, property, DOM property,
//! two-way property or animation binding; an `ngNonBindable` attribute marks its element as
//! non-bindable instead.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/binding_specialization.ts

use std::collections::HashSet;

use crate::compilation::{CompilationJobKind, ComponentCompilationJob};
use crate::ingest::split_ns_name_lenient;
use crate::ir::{AnimationBindingKind, BindingKind, CreateOp, UpdateOp, XrefId};
use crate::output::OutputExpr;
use crate::util::attributes::is_aria_attribute;

pub fn phase_specialize_bindings(job: &mut ComponentCompilationJob) {
    let mut elements: HashSet<XrefId> = HashSet::new();
    for unit in job.units() {
        for op in unit.create.iter() {
            if !op.is_element_or_container_op() {
                continue;
            }
            if let Some(xref) = op.xref() {
                elements.insert(xref);
            }
        }
    }

    // A `Host` job is always `TemplateCompilationMode.DomOnly`.
    let dom_only = !job.has_directive_dependencies;
    let is_host = job.kind == CompilationJobKind::Host;
    let mut non_bindable_elements: HashSet<XrefId> = HashSet::new();

    for unit in job.units_mut() {
        for id in unit.update.ids() {
            let Some(UpdateOp::Binding(op)) = unit.update.get(id) else {
                continue;
            };
            let op = (**op).clone();
            match op.binding_kind {
                BindingKind::Attribute => {
                    if op.name == "ngNonBindable" {
                        unit.update.remove(id);
                        if !elements.contains(&op.target) {
                            panic!("All attributes should have an element-like target.");
                        }
                        non_bindable_elements.insert(op.target);
                    } else if op.name.starts_with("animate.") {
                        unit.update.replace(
                            id,
                            UpdateOp::AnimationBinding {
                                target: op.target,
                                name: op.name,
                                expression: op.expression,
                                animation_binding_kind: AnimationBindingKind::String,
                                source_span: op.source_span,
                            },
                        );
                    } else {
                        let (namespace, name) = split_ns_name_lenient(&op.name);
                        unit.update.replace(
                            id,
                            UpdateOp::Attribute {
                                target: op.target,
                                name: name.to_string(),
                                expression: op.expression,
                                security_context: op.security_context,
                                sanitizer: None,
                                namespace: namespace.map(str::to_string),
                                is_text_attribute: op.is_text_attribute,
                                is_structural_template_attribute: op
                                    .is_structural_template_attribute,
                                template_kind: op.template_kind,
                                i18n_context: None,
                                i18n_message: op.i18n_message,
                                source_span: op.source_span,
                            },
                        );
                    }
                }
                BindingKind::Animation => {
                    unit.update.replace(
                        id,
                        UpdateOp::AnimationBinding {
                            target: op.target,
                            name: op.name,
                            expression: op.expression,
                            animation_binding_kind: AnimationBindingKind::Value,
                            source_span: op.source_span,
                        },
                    );
                }
                BindingKind::Property | BindingKind::LegacyAnimation => {
                    // Convert a property binding targeting an ARIA attribute (e.g. [aria-label])
                    // into an attribute binding when we know it can't also target an input. Note
                    // that a `Host` job is always `DomOnly`, so this condition must be checked
                    // first.
                    let replacement = if dom_only && is_aria_attribute(&op.name) {
                        UpdateOp::Attribute {
                            target: op.target,
                            name: op.name,
                            expression: op.expression,
                            security_context: op.security_context,
                            sanitizer: None,
                            namespace: None,
                            is_text_attribute: false,
                            is_structural_template_attribute: op.is_structural_template_attribute,
                            template_kind: op.template_kind,
                            i18n_context: None,
                            i18n_message: op.i18n_message,
                            source_span: op.source_span,
                        }
                    } else if is_host {
                        UpdateOp::DomProperty {
                            target: op.target,
                            name: op.name,
                            expression: op.expression,
                            binding_kind: op.binding_kind,
                            i18n_context: op.i18n_context,
                            security_context: op.security_context,
                            sanitizer: None,
                            source_span: op.source_span,
                        }
                    } else {
                        UpdateOp::Property {
                            target: op.target,
                            name: op.name,
                            expression: op.expression,
                            binding_kind: op.binding_kind,
                            security_context: op.security_context,
                            sanitizer: None,
                            is_structural_template_attribute: op.is_structural_template_attribute,
                            template_kind: op.template_kind,
                            i18n_context: op.i18n_context,
                            i18n_message: op.i18n_message,
                            source_span: op.source_span,
                        }
                    };
                    unit.update.replace(id, replacement);
                }
                BindingKind::TwoWayProperty => {
                    if matches!(op.expression, OutputExpr::Interpolation { .. }) {
                        // We shouldn't be able to hit this code path since interpolations in
                        // two-way bindings result in a parser error. We assert here so that
                        // downstream we can assume that the value is always an expression.
                        panic!(
                            "Expected value of two-way property binding \"{}\" to be an expression",
                            op.name
                        );
                    }
                    unit.update.replace(
                        id,
                        UpdateOp::TwoWayProperty {
                            target: op.target,
                            name: op.name,
                            expression: op.expression,
                            security_context: op.security_context,
                            sanitizer: None,
                            is_structural_template_attribute: op.is_structural_template_attribute,
                            template_kind: op.template_kind,
                            i18n_context: op.i18n_context,
                            i18n_message: op.i18n_message,
                            source_span: op.source_span,
                        },
                    );
                }
                BindingKind::I18n | BindingKind::ClassName | BindingKind::StyleProperty => {
                    panic!("Unhandled binding of kind {:?}", op.binding_kind);
                }
                BindingKind::Template => {}
            }
        }
    }

    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| {
            if let CreateOp::ElementStart {
                xref, non_bindable, ..
            }
            | CreateOp::Element {
                xref, non_bindable, ..
            } = op
            {
                if non_bindable_elements.contains(xref) {
                    *non_bindable = true;
                }
            }
        });
    }
}
