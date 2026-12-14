//! Type checking of signal forms `FormField` bindings (upstream
//! `typecheck/ops/signal_forms.ts`).
//!
//! https://github.com/angular/angular/blob/9f81786/packages/compiler/src/typecheck/ops/signal_forms.ts

use std::collections::HashSet;
use std::sync::OnceLock;

use ng_template_parser::expression_parser::ast::BindingType;
use ng_template_parser::r3_ast::{BoundAttribute, Element, TextAttribute};
use ng_template_parser::render3::view::t2_api::DirectiveOwner;

use crate::api::TcbDirectiveMetadata;
use crate::oob::FormFieldBinding;
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::bindings::{
    SyntheticFieldAccess, SyntheticFieldValue, TcbBoundAttribute, TcbBoundAttributeInput,
    TcbBoundAttributeValue,
};
use crate::ops::codegen::{declare_variable, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::tcb_expression;
use crate::ops::scope::Scope;

/// Possible types of custom form control directives (upstream `CustomFormControlType`:
/// `'value' | 'checkbox'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomFormControlType {
    Value,
    Checkbox,
}

/// Names of the input fields on custom controls.
const FORM_CONTROL_INPUT_FIELDS: &[&str] = &[
    // Should be kept in sync with the `FormUiControl` bindings,
    // defined in `packages/forms/signals/src/api/control.ts`.
    "errors",
    "dirty",
    "disabled",
    "disabledReasons",
    "hidden",
    "invalid",
    "name",
    "pending",
    "readonly",
    "touched",
    "max",
    "maxLength",
    "min",
    "minLength",
    "pattern",
    "required",
];

/// Names of input fields to which users aren't allowed to bind when using a `field` directive
/// (upstream `customFormControlBannedInputFields`).
pub fn custom_form_control_banned_input_fields() -> &'static HashSet<&'static str> {
    static FIELDS: OnceLock<HashSet<&'static str>> = OnceLock::new();
    FIELDS.get_or_init(|| {
        FORM_CONTROL_INPUT_FIELDS
            .iter()
            .copied()
            .chain(["value", "checked"])
            .collect()
    })
}

/// Names of the fields that are optional on a control.
const FORM_CONTROL_OPTIONAL_FIELDS: &[&str] = &[
    // Should be kept in sync with the `FormUiControl` bindings,
    // defined in `packages/forms/signals/src/api/control.ts`.
    "max",
    "maxLength",
    "min",
    "minLength",
];

/// A `TcbOp` which constructs an instance of the signal forms `FormField` directive on a native
/// element (upstream `TcbNativeFieldOp`).
pub struct TcbNativeFieldOp<'a> {
    node: &'a Element,
    input_type: Option<String>,
    /// Bindings that aren't supported on signal form fields.
    unsupported_binding_fields: HashSet<&'static str>,
    /// Whether the host element has a dynamic `type` binding, meaning we cannot
    /// statically determine the input type.
    has_dynamic_type: bool,
}

impl<'a> TcbNativeFieldOp<'a> {
    pub fn new(node: &'a Element, input_type: Option<String>) -> Self {
        let mut unsupported_binding_fields: HashSet<&'static str> = FORM_CONTROL_INPUT_FIELDS
            .iter()
            .copied()
            .chain(["value", "checked", "maxlength", "minlength"])
            .collect();

        let has_dynamic_type = input_type.is_none()
            && node.inputs.iter().any(|input| {
                (input.type_ == BindingType::Property || input.type_ == BindingType::Attribute)
                    && input.name == "type"
            });

        let is_possibly_date_or_time = has_dynamic_type
            || matches!(
                input_type.as_deref(),
                Some("date" | "time" | "month" | "week" | "datetime-local")
            );

        if is_possibly_date_or_time {
            unsupported_binding_fields.remove("min");
            unsupported_binding_fields.remove("max");
        }

        Self {
            node,
            input_type,
            unsupported_binding_fields,
            has_dynamic_type,
        }
    }

    fn execute_field(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<()> {
        let inputs = &self.node.inputs;
        let field_binding = inputs
            .iter()
            .find(|input| input.type_ == BindingType::Property && input.name == "formField");

        // This should only happen if there's something like `<input formField="static"/>`
        // which will be caught by the input type checking of the `FormField` directive.
        let Some(field_binding) = field_binding else {
            return Ok(());
        };

        check_unsupported_field_bindings(
            DirectiveOwner::Element(self.node),
            &self.unsupported_binding_fields,
            tcb,
        );

        let expected = self.get_expected_type_from_dom_node(self.node);
        let expected_type = TcbExpr::new(expected.r#type);
        let expr = if expected.check_signal {
            extract_field_value_signal(field_binding, tcb, scope)?
        } else {
            extract_field_value(field_binding, tcb, scope)?
        };

        // Create a variable with the expected type and check that the field value (or value signal)
        // is assignable, e.g. `var t1 = null! as string | number; t1 = f().value()`.
        let id = TcbExpr::new(tcb.allocate_id());
        let assignment_span = field_binding
            .value_span
            .as_ref()
            .unwrap_or(&field_binding.source_span);
        let assignment = TcbExpr::new(format!("{} = {}", id.print(), expr.print()))
            .with_parse_span_info(scope.spans().info(assignment_span));

        scope.add_statement(declare_variable(&id, expected_type));
        scope.add_statement(assignment);

        Ok(())
    }

    /// Returns the expected TypeScript type for a native control's `[formField]` binding.
    ///
    /// When `check_signal` is `false`, `r#type` is checked against the unwrapped field value
    /// (`f().value()`). When `check_signal` is `true`, `r#type` is checked against the value signal
    /// itself (`f().value`), which allows either:
    /// - non-distributive covariant checks (e.g. `(() => string) | (() => number | null)` for
    ///   `<select>`, which accepts subtypes of either branch while rejecting mixed unions), or
    /// - invariant checks (e.g. `{ (): string; set: (v: string) => void } | ...` for
    ///   `<input type="text">`).
    fn get_expected_type_from_dom_node(&self, node: &Element) -> ExpectedFieldType {
        if node.name == "textarea" {
            // `<textarea>` is always a string.
            return ExpectedFieldType::value("string");
        }

        if node.name == "select" {
            // `<select>` supports any `string` subtype (preserving compatibility with string
            // literal unions and string enums) or any `number | null` subtype (including `number`,
            // numeric literal unions, and numeric enums), while rejecting mixed unions such as
            // `string | null` and `string | number`.
            return ExpectedFieldType::signal("(() => string) | (() => number | null)");
        }

        if node.name != "input" {
            return ExpectedFieldType::value(self.get_unsupported_type());
        }

        match self.input_type.as_deref() {
            Some("checkbox") => return ExpectedFieldType::value("boolean"),
            Some("radio") => return ExpectedFieldType::value("string"),
            Some("number" | "range" | "datetime-local") => {
                return ExpectedFieldType::value("string | number | null")
            }
            Some("date" | "month" | "time" | "week") => {
                return ExpectedFieldType::value("string | number | Date | null")
            }
            _ => {}
        }

        // If the type is dynamic, check it as if it can be any of the types above.
        if self.has_dynamic_type {
            return ExpectedFieldType::value("string | number | boolean | Date | null");
        }

        if matches!(self.input_type.as_deref(), Some("text") | None) {
            // For text-like <input> elements, use an invariant check on the value signal.
            // WritableSignal<T> is invariant in T, so assigning it to a union of structural types
            // gives us exact type matching: only Field<string> or Field<number|null> are accepted.
            return ExpectedFieldType::signal(
                "{ (): string; set: (v: string) => void; } | { (): number | null; set: (v: number | null) => void; }",
            );
        }

        ExpectedFieldType::value("string")
    }

    fn get_unsupported_type(&self) -> &'static str {
        "never"
    }
}

struct ExpectedFieldType {
    r#type: &'static str,
    check_signal: bool,
}

impl ExpectedFieldType {
    const fn value(r#type: &'static str) -> Self {
        Self {
            r#type,
            check_signal: false,
        }
    }

    const fn signal(r#type: &'static str) -> Self {
        Self {
            r#type,
            check_signal: true,
        }
    }
}

impl<'a> TcbOp<'a> for TcbNativeFieldOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        self.execute_field(tcb, scope)?;
        Ok(None)
    }
}

/// A variation of the `TcbNativeFieldOp` with specific logic for radio buttons (upstream
/// `TcbNativeRadioButtonFieldOp`).
pub struct TcbNativeRadioButtonFieldOp<'a>(TcbNativeFieldOp<'a>);

impl<'a> TcbNativeRadioButtonFieldOp<'a> {
    pub fn new(node: &'a Element) -> Self {
        let mut op = TcbNativeFieldOp::new(node, Some("radio".to_string()));
        op.unsupported_binding_fields.remove("value");
        Self(op)
    }
}

impl<'a> TcbOp<'a> for TcbNativeRadioButtonFieldOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        self.0.execute_field(tcb, scope)?;

        let value_binding = self
            .0
            .node
            .inputs
            .iter()
            .find(|attr| attr.type_ == BindingType::Property && attr.name == "value");

        if let Some(value_binding) = value_binding {
            // Include an additional expression to check that the `value` is a string.
            let id = TcbExpr::new(tcb.allocate_id());
            let value = tcb_expression(&value_binding.value.ast, tcb, scope)?;
            let assignment = TcbExpr::new(format!("{} = {}", id.print(), value.print()))
                .with_parse_span_info(scope.spans().info(&value_binding.source_span));
            scope.add_statement(declare_variable(&id, TcbExpr::new("string")));
            scope.add_statement(assignment);
        }

        Ok(None)
    }
}

/// The inputs of a node that a field binding can be among.
fn node_inputs<'a>(node: DirectiveOwner<'a>) -> &'a [BoundAttribute] {
    match node {
        DirectiveOwner::Element(e) => &e.inputs,
        DirectiveOwner::Template(t) => &t.inputs,
        DirectiveOwner::Component(c) => &c.inputs,
        DirectiveOwner::Directive(d) => &d.inputs,
        DirectiveOwner::HostElement(h) => &h.bindings,
    }
}

/// Expands the set of bound inputs with the ones from custom field directives.
pub fn expand_bound_attributes_for_field<'a>(
    directive: &TcbDirectiveMetadata,
    node: DirectiveOwner<'a>,
    custom_form_control_type: Option<CustomFormControlType>,
) -> Option<Vec<TcbBoundAttribute<'a>>> {
    let field_binding = node_inputs(node)
        .iter()
        .find(|input| input.type_ == BindingType::Property && input.name == "formField")?;

    let mut bound_inputs: Option<Vec<TcbBoundAttribute<'a>>> = None;

    let primary_input = match custom_form_control_type {
        Some(CustomFormControlType::Value) => get_synthetic_field_bound_input(
            directive,
            "value",
            "value",
            field_binding,
            custom_form_control_type,
        ),
        Some(CustomFormControlType::Checkbox) => get_synthetic_field_bound_input(
            directive,
            "checked",
            "value",
            field_binding,
            custom_form_control_type,
        ),
        None => None,
    };

    if let Some(primary_input) = primary_input {
        bound_inputs
            .get_or_insert_with(Vec::new)
            .push(primary_input);
    }

    for name in FORM_CONTROL_INPUT_FIELDS {
        let input = get_synthetic_field_bound_input(
            directive,
            name,
            name,
            field_binding,
            custom_form_control_type,
        );

        if let Some(input) = input {
            bound_inputs.get_or_insert_with(Vec::new).push(input);
        }
    }

    bound_inputs
}

fn is_field_directive(meta: &TcbDirectiveMetadata) -> bool {
    if meta.name != "FormField" {
        return false;
    }

    // Fast path, relevant for all external users.
    if meta.r#ref.module_name.as_deref() == Some("@angular/forms/signals") {
        return true;
    }

    // Slightly slower, but more accurate path. Fallback for internal / local compilation where we
    // don't have the exact module.
    meta.has_ng_field_directive
}

fn get_synthetic_field_bound_input<'a>(
    dir: &TcbDirectiveMetadata,
    input_name: &str,
    field_property_name: &str,
    field_binding: &'a BoundAttribute,
    custom_field_type: Option<CustomFormControlType>,
) -> Option<TcbBoundAttribute<'a>> {
    let inputs = dir
        .inputs
        .get_by_binding_property_name(input_name)
        .filter(|inputs| !inputs.is_empty())?;

    let is_two_way_binding = (custom_field_type == Some(CustomFormControlType::Value)
        && input_name == "value")
        || (custom_field_type == Some(CustomFormControlType::Checkbox) && input_name == "checked");

    let access = if is_two_way_binding {
        SyntheticFieldAccess::Read
    } else if FORM_CONTROL_OPTIONAL_FIELDS.contains(&field_property_name) {
        // Some fields can be optional so we need to invoke them using a `SafeCall`.
        SyntheticFieldAccess::SafeCall
    } else {
        SyntheticFieldAccess::Call
    };

    Some(TcbBoundAttribute {
        value: TcbBoundAttributeValue::Synthetic(SyntheticFieldValue {
            field_binding_value: &field_binding.value,
            field_property_name: field_property_name.to_string(),
            access,
        }),
        source_span: &field_binding.source_span,
        key_span: Some(&field_binding.key_span),
        inputs: inputs
            .iter()
            .map(|input| TcbBoundAttributeInput {
                field_name: input.class_property_name.clone(),
                required: input.required,
                transform_type: input.transform_type.clone(),
                is_signal: input.is_signal,
                is_two_way_binding,
            })
            .collect(),
    })
}

/// Determines if a directive is a custom field and its type.
pub fn get_custom_field_directive_type(
    meta: &TcbDirectiveMetadata,
) -> Option<CustomFormControlType> {
    if has_model_input("value", meta) {
        Some(CustomFormControlType::Value)
    } else if has_model_input("checked", meta) {
        Some(CustomFormControlType::Checkbox)
    } else {
        None
    }
}

/// Determines if a directive usage is on a native field, returning the field's element
/// (`node is Element & {name: 'input' | 'select' | 'textarea'}`).
pub fn is_native_field<'a>(
    dir: &TcbDirectiveMetadata,
    node: DirectiveOwner<'a>,
    all_directive_matches: &[&TcbDirectiveMetadata],
) -> Option<&'a Element> {
    // Only applies to the `FormField` directive.
    if !is_field_directive(dir) {
        return None;
    }

    // Only applies to input, select and textarea elements.
    let DirectiveOwner::Element(element) = node else {
        return None;
    };
    if element.name != "input" && element.name != "select" && element.name != "textarea" {
        return None;
    }

    // Only applies if there are no custom fields or ControlValueAccessors.
    all_directive_matches
        .iter()
        .all(|meta| {
            get_custom_field_directive_type(meta).is_none() && !is_control_value_accessor_like(meta)
        })
        .then_some(element)
}

/// Determines if a directive is shaped like a `ControlValueAccessor`. Note that this isn't
/// 100% reliable, because we don't know if the directive was actually provided at runtime.
fn is_control_value_accessor_like(meta: &TcbDirectiveMetadata) -> bool {
    meta.public_methods.contains("writeValue")
        && meta.public_methods.contains("registerOnChange")
        && meta.public_methods.contains("registerOnTouched")
}

/// Checks whether a node has bindings that aren't supported on fields.
pub fn check_unsupported_field_bindings(
    node: DirectiveOwner<'_>,
    unsupported_binding_fields: &HashSet<&str>,
    tcb: &Context<'_>,
) {
    let inputs = node_inputs(node);

    for input in inputs {
        let unsupported = match input.type_ {
            BindingType::Property | BindingType::TwoWay => {
                unsupported_binding_fields.contains(input.name.as_str())
            }
            BindingType::Attribute => {
                unsupported_binding_fields.contains(input.name.to_lowercase().as_str())
            }
            _ => false,
        };
        if unsupported {
            tcb.oob_recorder
                .form_field_unsupported_binding(&tcb.id, FormFieldBinding::BoundAttribute(input));
        }
    }

    let attributes: &[TextAttribute] = match node {
        DirectiveOwner::Element(e) => &e.attributes,
        DirectiveOwner::Template(t) => &t.attributes,
        DirectiveOwner::Component(c) => &c.attributes,
        DirectiveOwner::Directive(d) => &d.attributes,
        DirectiveOwner::HostElement(_) => return,
    };
    for attr in attributes {
        if unsupported_binding_fields.contains(attr.name.to_lowercase().as_str()) {
            tcb.oob_recorder
                .form_field_unsupported_binding(&tcb.id, FormFieldBinding::TextAttribute(attr));
        }
    }
}

/// Gets an expression that extracts the value of a field binding.
fn extract_field_value<'a>(
    field_binding: &BoundAttribute,
    tcb: &Context<'a>,
    scope: &Scope<'_, 'a>,
) -> TcbResult<TcbExpr> {
    // Unwraps the field, e.g. `[field]="f"` turns into `f()`.
    let inner_call =
        TcbExpr::new(tcb_expression(&field_binding.value.ast, tcb, scope)?.print() + "()")
            // Note: we ignore diagnostics on this call, because it might not be callable
            // (e.g. `undefined` is passed in). Whether the value conforms to `FieldTree` is
            // checked using the common inputs op.
            .with_ignore_diagnostics();

    // Extract the value from the field, e.g. `f().value()`.
    Ok(TcbExpr::new(format!("{}.value()", inner_call.print())))
}

/// Gets an expression that extracts the value signal of a field binding (without calling it).
fn extract_field_value_signal<'a>(
    field_binding: &BoundAttribute,
    tcb: &Context<'a>,
    scope: &Scope<'_, 'a>,
) -> TcbResult<TcbExpr> {
    // Unwraps the field, e.g. `[field]="f"` turns into `f()`.
    let inner_call =
        TcbExpr::new(tcb_expression(&field_binding.value.ast, tcb, scope)?.print() + "()")
            .with_ignore_diagnostics();

    // Extract the value signal from the field, e.g. `f().value` (not called).
    Ok(TcbExpr::new(format!("{}.value", inner_call.print())))
}

/// Checks whether a directive has a model-like input with a specific name.
fn has_model_input(name: &str, meta: &TcbDirectiveMetadata) -> bool {
    meta.inputs.has_binding_property_name(name)
        && meta
            .outputs
            .has_binding_property_name(&format!("{name}Change"))
}

/// Determines whether a node is a form control based on its matching directives.
///
/// A node is a form control if it has a matching `FormField` directive, and no other directives
/// match the `field` input.
pub fn is_form_control(all_directive_matches: &[&TcbDirectiveMetadata]) -> bool {
    let mut result = false;
    for r#match in all_directive_matches {
        if r#match.inputs.has_binding_property_name("formField") {
            if !is_field_directive(r#match) {
                return false;
            }
            result = true;
        }
    }
    result
}
