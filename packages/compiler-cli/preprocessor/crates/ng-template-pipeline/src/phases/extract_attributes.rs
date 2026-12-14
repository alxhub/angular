//! Phase: Extract Attributes (upstream `attribute_extraction.ts`).
//!
//! Find all extractable attribute and binding ops, and create `ExtractedAttributeOp`s for them.
//! In cases where no instruction needs to be generated for the attribute or binding, it is
//! removed.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/attribute_extraction.ts

use std::collections::HashMap;

use crate::compilation::{CompilationJobKind, ComponentCompilationJob};
use crate::dom_security_schema::SecurityContext;
use crate::ir::{BindingKind, CreateOp, ExtractedAttribute, OpId, UpdateOp, XrefId};
use crate::output::OutputExpr;
use crate::util::elements::create_op_xref_map;

pub fn phase_extract_attributes(job: &mut ComponentCompilationJob) {
    let job_kind = job.kind;
    for unit in job.units_mut() {
        let elements = create_op_xref_map(unit);

        // `unit.ops()`: the create ops, then the update ops.
        for id in unit.create.ids() {
            let Some(op) = unit.create.get(id) else {
                continue;
            };
            let extracted = match op {
                CreateOp::Listener {
                    target,
                    name,
                    is_legacy_animation_listener: false,
                    ..
                } => {
                    if job_kind == CompilationJobKind::Host {
                        // TemplateDefinitionBuilder does not extract listener bindings to the
                        // const array (which is honestly pretty inconsistent).
                        continue;
                    }
                    (*target, name.clone())
                }
                // Two-way listeners aren't supported in host bindings.
                CreateOp::TwoWayListener { target, name, .. }
                    if job_kind != CompilationJobKind::Host =>
                {
                    (*target, name.clone())
                }
                _ => continue,
            };
            let (target, name) = extracted;
            let extracted_attribute_op = ExtractedAttribute::create(
                target,
                BindingKind::Property,
                None,
                name,
                None,
                None,
                None,
                vec![SecurityContext::None],
            );
            unit.create
                .insert_before(lookup_element(&elements, target), extracted_attribute_op);
        }

        for id in unit.update.ids() {
            let Some(op) = unit.update.get(id) else {
                continue;
            };
            match op {
                UpdateOp::Attribute { .. } => {
                    extract_attribute_op(unit, id, job_kind, &elements);
                }
                UpdateOp::Property {
                    target,
                    name,
                    binding_kind,
                    security_context,
                    is_structural_template_attribute,
                    template_kind,
                    i18n_message,
                    ..
                } => {
                    if matches!(
                        binding_kind,
                        BindingKind::LegacyAnimation | BindingKind::Animation
                    ) {
                        continue;
                    }
                    let binding_kind = if i18n_message.is_some() && template_kind.is_none() {
                        // If the binding has an i18n context, it is an i18n attribute, and should
                        // have that kind in the consts array.
                        BindingKind::I18n
                    } else if *is_structural_template_attribute {
                        BindingKind::Template
                    } else {
                        BindingKind::Property
                    };

                    let target = *target;
                    // Deliberately null i18nMessage value
                    let extracted_attribute_op = ExtractedAttribute::create(
                        target,
                        binding_kind,
                        None,
                        name.clone(),
                        None,
                        None,
                        None,
                        security_context.clone(),
                    );
                    unit.create
                        .insert_before(lookup_element(&elements, target), extracted_attribute_op);
                }
                UpdateOp::TwoWayProperty {
                    target,
                    name,
                    security_context,
                    ..
                } => {
                    let target = *target;
                    let extracted_attribute_op = ExtractedAttribute::create(
                        target,
                        BindingKind::TwoWayProperty,
                        None,
                        name.clone(),
                        None,
                        None,
                        None,
                        security_context.clone(),
                    );
                    unit.create
                        .insert_before(lookup_element(&elements, target), extracted_attribute_op);
                }
                UpdateOp::StyleProp {
                    target,
                    prop: name,
                    expression,
                    ..
                }
                | UpdateOp::ClassProp {
                    target,
                    class_name: name,
                    expression,
                    ..
                } => {
                    // TODO: Can style or class bindings be i18n attributes?

                    // The old compiler treated empty style bindings as regular bindings for the
                    // purpose of directive matching. That behavior is incorrect, but we emulate it
                    // in compatibility mode.
                    if !matches!(expression, OutputExpr::Empty) {
                        continue;
                    }
                    let target = *target;
                    let extracted_attribute_op = ExtractedAttribute::create(
                        target,
                        BindingKind::Property,
                        None,
                        name.clone(),
                        None,
                        None,
                        None,
                        vec![SecurityContext::Style],
                    );
                    unit.create
                        .insert_before(lookup_element(&elements, target), extracted_attribute_op);
                }
                _ => {}
            }
        }
    }
}

/// Looks up an element in the given map by xref ID (upstream `lookupElement`).
fn lookup_element(elements: &HashMap<XrefId, OpId>, xref: XrefId) -> OpId {
    match elements.get(&xref) {
        Some(element) => *element,
        None => panic!("All attributes should have an element-like target."),
    }
}

/// Extracts an attribute binding (upstream `extractAttributeOp`).
fn extract_attribute_op(
    unit: &mut crate::compilation::ViewCompilationUnit,
    id: OpId,
    job_kind: CompilationJobKind,
    elements: &HashMap<XrefId, OpId>,
) {
    let Some(UpdateOp::Attribute {
        target,
        name,
        expression,
        security_context,
        namespace,
        is_text_attribute,
        is_structural_template_attribute,
        i18n_context,
        i18n_message,
        ..
    }) = unit.update.get(id).cloned()
    else {
        return;
    };
    if matches!(expression, OutputExpr::Interpolation { .. }) {
        return;
    }

    // TemplateDefinitionBuilder only extracts text attributes. It does not extract attriibute
    // bindings, even if they are constants.
    if is_text_attribute {
        let extracted_attribute_op = ExtractedAttribute::create(
            target,
            if is_structural_template_attribute {
                BindingKind::Template
            } else {
                BindingKind::Attribute
            },
            namespace,
            name,
            Some(expression),
            i18n_context,
            i18n_message,
            security_context,
        );
        if job_kind == CompilationJobKind::Host {
            // This attribute will apply to the enclosing host binding compilation unit, so order
            // doesn't matter.
            unit.create.push_back(extracted_attribute_op);
        } else {
            let owner_op = lookup_element(elements, target);
            unit.create.insert_before(owner_op, extracted_attribute_op);
        }
        unit.update.remove(id);
    }
}
