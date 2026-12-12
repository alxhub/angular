//! Ops checking input bindings (upstream `typecheck/ops/inputs.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/inputs.ts

use std::collections::HashSet;
use std::sync::OnceLock;

use ng_template_parser::expression_parser::ast::BindingType;
use ng_template_parser::r3_ast::BoundAttribute;
use ng_template_parser::render3::util::is_unsafe_object_key;
use ng_template_parser::render3::view::t2_api::DirectiveOwner;
use ng_template_parser::schema::dom_element_schema_registry::DomElementSchemaRegistry;
use ng_template_parser::schema::element_schema_registry::ElementSchemaRegistry;

use crate::api::TcbDirectiveMetadata;
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::bindings::{
    get_bound_attributes, widen_binding, SyntheticFieldAccess, SyntheticFieldValue,
    TcbBoundAttributeValue,
};
use crate::ops::codegen::{declare_variable, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::{tcb_expression, unwrap_writable_signal};
use crate::ops::references::LocalSymbol;
use crate::ops::scope::Scope;
use crate::ops::signal_forms::{
    check_unsupported_field_bindings, custom_form_control_banned_input_fields,
    expand_bound_attributes_for_field, CustomFormControlType,
};

/// `R3Identifiers.InputSignalBrandWriteType`.
const INPUT_SIGNAL_BRAND_WRITE_TYPE: (&str, &str) =
    ("@angular/core", "ɵINPUT_SIGNAL_BRAND_WRITE_TYPE");

pub(crate) fn registry() -> &'static DomElementSchemaRegistry {
    static REGISTRY: OnceLock<DomElementSchemaRegistry> = OnceLock::new();
    REGISTRY.get_or_init(DomElementSchemaRegistry::new)
}

/// Translates the given attribute binding to a `TcbExpr`.
pub fn translate_input<'a>(
    value: &TcbBoundAttributeValue<'a>,
    tcb: &Context<'a>,
    scope: &Scope<'_, 'a>,
) -> TcbResult<TcbExpr> {
    match value {
        // For regular attributes with a static string value, use the represented string literal.
        TcbBoundAttributeValue::Text(value) => Ok(TcbExpr::new(TcbExpr::quote_and_escape(value))),
        // Produce an expression representing the value of the binding.
        TcbBoundAttributeValue::Ast(value) => tcb_expression(value, tcb, scope),
        TcbBoundAttributeValue::Synthetic(synthetic) => {
            translate_synthetic_field_value(synthetic, tcb, scope)
        }
    }
}

/// `tcbExpression` over the value `getSyntheticFieldBoundInput` synthesizes, printing each
/// synthesized node as the expression translator prints it:
///
/// * `Call(ASTWithSource)`: the receiver is no `PropertyRead` (it is the `ASTWithSource`), so the
///   call translates the binding's expression and calls it.
/// * `PropertyRead(call)`: the receiver is no safe navigation chain (the chain stops at the
///   `ASTWithSource`), so it is wrapped.
/// * `Call(read)`: `visitCall` prints a `PropertyRead` receiver itself, from its receiver.
/// * `SafeCall(read)`: the receiver is a `PropertyRead`, for which
///   `VeSafeLhsInferenceBugDetector` reports `false`.
///
/// None of the synthesized nodes resolves to a template entity, so only the binding's own
/// expression goes through the scope's resolution.
fn translate_synthetic_field_value<'a>(
    synthetic: &SyntheticFieldValue<'a>,
    tcb: &Context<'a>,
    scope: &Scope<'_, 'a>,
) -> TcbResult<TcbExpr> {
    let source_span = synthetic.field_binding_value.source_span;
    let name = &synthetic.field_property_name;
    // `outerCall = new Call(span, sourceSpan, fieldBinding.value, [], sourceSpan)`.
    let outer_call = || -> TcbResult<TcbExpr> {
        let expr = tcb_expression(&synthetic.field_binding_value.ast, tcb, scope)?;
        Ok(TcbExpr::new(format!("{}()", expr.print()))
            .with_parse_span_info(scope.spans().info(source_span)))
    };
    // `read = new PropertyRead(span, sourceSpan, sourceSpan, outerCall, fieldPropertyName)`.
    let read = || -> TcbResult<TcbExpr> {
        let receiver = outer_call()?.wrapped_for_type_checker();
        Ok(TcbExpr::new(format!("{}.{}", receiver.print(), name))
            .with_parse_span_info(scope.spans().info(source_span))
            .wrapped_for_type_checker()
            .with_parse_span_info(scope.spans().info(source_span)))
    };
    match synthetic.access {
        SyntheticFieldAccess::Read => read(),
        SyntheticFieldAccess::Call => {
            let property_receiver = outer_call()?.wrapped_for_type_checker();
            let expr = TcbExpr::new(format!("{}.{}", property_receiver.print(), name))
                .with_parse_span_info(scope.spans().info(source_span));
            Ok(TcbExpr::new(format!("{}()", expr.print()))
                .with_parse_span_info(scope.spans().info(source_span)))
        }
        SyntheticFieldAccess::SafeCall => {
            let expr = read()?.wrapped_for_type_checker().print();
            let node = if tcb.env.config().strict_safe_navigation_types {
                TcbExpr::new(format!("{expr}?.()"))
            } else {
                TcbExpr::new(format!("({expr}!() as any)"))
            };
            Ok(node.with_parse_span_info(scope.spans().info(source_span)))
        }
    }
}

/// A `TcbOp` which generates code to check input bindings on an element that correspond with the
/// members of a directive (upstream `TcbDirectiveInputsOp`).
///
/// Executing this operation returns nothing.
pub struct TcbDirectiveInputsOp<'a> {
    node: DirectiveOwner<'a>,
    dir: &'a TcbDirectiveMetadata,
    is_form_control: bool,
    custom_form_control_type: Option<CustomFormControlType>,
}

impl<'a> TcbDirectiveInputsOp<'a> {
    pub fn new(
        node: DirectiveOwner<'a>,
        dir: &'a TcbDirectiveMetadata,
        is_form_control: bool,
        custom_form_control_type: Option<CustomFormControlType>,
    ) -> Self {
        Self {
            node,
            dir,
            is_form_control,
            custom_form_control_type,
        }
    }

    fn check_required_inputs(&self, tcb: &Context<'a>, seen_required_inputs: &HashSet<String>) {
        let mut missing: Vec<String> = Vec::new();

        for input in &self.dir.inputs {
            if input.required && !seen_required_inputs.contains(&input.class_property_name) {
                missing.push(input.binding_property_name.clone());
            }
        }

        if !missing.is_empty() {
            tcb.oob_recorder.missing_required_inputs(
                &tcb.id,
                self.node,
                &self.dir.name,
                self.dir.is_component,
                &missing,
            );
        }
    }
}

impl<'a> TcbOp<'a> for TcbDirectiveInputsOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let mut dir_id: Option<TcbExpr> = None;
        let config = tcb.env.config();

        // TODO(joost): report duplicate properties
        let mut seen_required_inputs: HashSet<String> = HashSet::new();
        let mut bound_attrs = get_bound_attributes(self.dir, self.node);

        if self.custom_form_control_type.is_some() {
            check_unsupported_field_bindings(
                self.node,
                custom_form_control_banned_input_fields(),
                tcb,
            );
        }

        if self.custom_form_control_type.is_some() || self.is_form_control {
            if let Some(additional_bindings) = expand_bound_attributes_for_field(
                self.dir,
                self.node,
                self.custom_form_control_type,
            ) {
                bound_attrs.extend(additional_bindings);
            }
        }

        for attr in &bound_attrs {
            // For bound inputs, the property is assigned the binding expression.
            let mut assignment =
                widen_binding(translate_input(&attr.value, tcb, scope)?, tcb, &attr.value)
                    .wrapped_for_type_checker();

            for input in &attr.inputs {
                let field_name = &input.field_name;

                if input.required {
                    seen_required_inputs.insert(field_name.clone());
                }

                // Note: There is no special logic for transforms/coercion with signal inputs.
                // For signal inputs, a `transformType` will never be set as we do not capture
                // the transform in the compiler metadata. Signal inputs incorporate their
                // transform write type into their member type, and we extract it below when
                // setting the `WriteT` of such `InputSignalWithTransform<_, WriteT>`.

                let mut target = if self.dir.coerced_input_fields.contains(field_name) {
                    let r#type = match &input.transform_type {
                        Some(transform_type) => TcbExpr::new(transform_type.clone()),
                        None => {
                            // The input has a coercion declaration which should be used instead
                            // of assigning the expression into the input field directly. To
                            // achieve this, a variable is declared with a type of
                            // `typeof Directive.ngAcceptInputType_fieldName` which is then used
                            // as target of the assignment.
                            let dir_type_ref = tcb.env.reference_tcb_value(&self.dir.r#ref)?;
                            let prop_name = format!("ngAcceptInputType_{field_name}");
                            let access = if is_unsafe_object_key(field_name) {
                                format!("[{}]", TcbExpr::quote_and_escape(&prop_name))
                            } else {
                                format!(".{prop_name}")
                            };
                            TcbExpr::new(format!("typeof {}{}", dir_type_ref.print(), access))
                        }
                    };

                    let id = TcbExpr::new(tcb.allocate_id());
                    scope.add_statement(declare_variable(&id, r#type));
                    id
                } else if self.dir.undeclared_input_fields.contains(field_name) {
                    // If no coercion declaration is present nor is the field declared (i.e. the
                    // input is declared in a `@Directive` or `@Component` decorator's `inputs`
                    // property) there is no assignment target available, so this field is
                    // skipped.
                    continue;
                } else if !config.honor_access_modifiers_for_input_bindings
                    && self.dir.restricted_input_fields.contains(field_name)
                {
                    // If strict checking of access modifiers is disabled and the field is
                    // restricted (i.e. private/protected/readonly), generate an assignment into a
                    // temporary variable that has the type of the field. This achieves
                    // type-checking but circumvents the access modifiers.
                    if dir_id.is_none() {
                        dir_id = Some(scope.resolve(self.node.into(), Some(self.dir))?);
                    }
                    let dir_id_ref = dir_id.as_ref().expect("resolved above");

                    let id = TcbExpr::new(tcb.allocate_id());
                    // Note: the indexed access type is used rather than a type query with a
                    // qualified name (`typeof _t1.fieldName`) because, unlike the latter, it
                    // widens fresh literal types of `readonly` fields (e.g.
                    // `@Input() readonly showBadge = false;` must still accept a `true` binding).
                    let r#type = TcbExpr::new(format!(
                        "(typeof {})[{}]",
                        dir_id_ref.print(),
                        TcbExpr::quote_and_escape(field_name)
                    ));
                    let temp = declare_variable(&id, r#type);
                    scope.add_statement(temp);

                    if !self.dir.string_literal_input_fields.contains(field_name) {
                        if let Some(key_span) = attr.key_span {
                            // TypeScript does not treat the string literal in the indexed access
                            // type as a reference to the class member, so emit a separate type
                            // query with a qualified name that keeps a TypeScript-visible
                            // reference to the input's class member. The language service relies
                            // on it e.g. to find references to a `readonly` input. Reading the
                            // field is an error if it is private/protected, so diagnostics are
                            // ignored for this statement; the assignment into the temporary
                            // variable remains fully type-checked. Non-identifier field names
                            // cannot be expressed as a type query and are skipped.
                            scope.add_statement(
                                TcbExpr::new(format!(
                                    "null! as typeof {}.{}",
                                    dir_id_ref.print(),
                                    field_name
                                ))
                                .with_ignore_diagnostics()
                                .with_parse_span_info(scope.spans().info(key_span)),
                            );
                        }
                    }
                    id
                } else {
                    if dir_id.is_none() {
                        dir_id = Some(scope.resolve(self.node.into(), Some(self.dir))?);
                    }
                    let dir_id_ref = dir_id.as_ref().expect("resolved above");

                    // To get errors assign directly to the fields on the instance, using property
                    // access when possible. String literal fields may not be valid JS identifiers
                    // so we use literal element access instead for those cases.
                    if self.dir.string_literal_input_fields.contains(field_name) {
                        TcbExpr::new(format!(
                            "{}[{}]",
                            dir_id_ref.print(),
                            TcbExpr::quote_and_escape(field_name)
                        ))
                    } else {
                        TcbExpr::new(format!("{}.{}", dir_id_ref.print(), field_name))
                    }
                };

                // For signal inputs, we unwrap the target `InputSignal`. Note that
                // we intentionally do the following things:
                //   1. keep the direct access to `dir.[field]` so that modifiers are honored.
                //   2. follow the existing pattern where multiple targets assign a single
                //      expression. This is a significant requirement for language service
                //      auto-completion.
                if input.is_signal {
                    let input_signal_brand_write_symbol = tcb.env.reference_external_symbol(
                        INPUT_SIGNAL_BRAND_WRITE_TYPE.0,
                        INPUT_SIGNAL_BRAND_WRITE_TYPE.1,
                    );

                    target = TcbExpr::new(format!(
                        "{}[{}]",
                        target.print(),
                        input_signal_brand_write_symbol.print()
                    ));
                }

                if let Some(key_span) = attr.key_span {
                    target.add_parse_span_info(scope.spans().info(key_span));
                }

                // Two-way bindings accept `T | WritableSignal<T>` so we have to unwrap the value.
                if input.is_two_way_binding && config.allow_signals_in_two_way_bindings {
                    assignment = unwrap_writable_signal(&assignment, tcb);
                }

                // Finally the assignment is extended by assigning it into the target expression.
                assignment = TcbExpr::new(format!("{} = {}", target.print(), assignment.print()));
            }

            assignment.add_parse_span_info(scope.spans().info(attr.source_span));

            // Ignore diagnostics for text attributes if configured to do so.
            if !config.check_type_of_attributes && attr.value.is_text() {
                assignment.mark_ignore_diagnostics();
            }

            scope.add_statement(assignment);
        }

        self.check_required_inputs(tcb, &seen_required_inputs);

        Ok(None)
    }
}

/// A `TcbOp` which generates code to check "unclaimed inputs" - bindings on an element which were
/// not attributed to any directive or component, and are instead processed against the HTML
/// element itself (upstream `TcbUnclaimedInputsOp`).
///
/// Currently, only the expressions of these bindings are checked. The targets of the bindings
/// are checked against the DOM schema via a `TcbDomSchemaCheckerOp`.
///
/// Executing this operation returns nothing.
pub struct TcbUnclaimedInputsOp<'a> {
    inputs: &'a [BoundAttribute],
    target: LocalSymbol<'a>,
    claimed_inputs: Option<HashSet<String>>,
}

impl<'a> TcbUnclaimedInputsOp<'a> {
    pub fn new(
        inputs: &'a [BoundAttribute],
        target: LocalSymbol<'a>,
        claimed_inputs: Option<HashSet<String>>,
    ) -> Self {
        Self {
            inputs,
            target,
            claimed_inputs,
        }
    }
}

impl<'a> TcbOp<'a> for TcbUnclaimedInputsOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        // `this.inputs` contains only those bindings not matched by any directive. These bindings
        // go to the element itself.
        let mut el_id: Option<TcbExpr> = None;

        // TODO(alxhub): this could be more efficient.
        for binding in self.inputs {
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

            let value = TcbBoundAttributeValue::Ast(&binding.value.ast);
            let expr = widen_binding(tcb_expression(&binding.value.ast, tcb, scope)?, tcb, &value);

            if tcb.env.config().check_type_of_dom_bindings && is_property_binding {
                if binding.name != "style" && binding.name != "class" {
                    if el_id.is_none() {
                        el_id = Some(scope.resolve(self.target, None)?);
                    }
                    let el_id = el_id.as_ref().expect("resolved above");
                    // A direct binding to a property.
                    let property_name = registry().get_mapped_prop_name(&binding.name);
                    let stmt = TcbExpr::new(format!(
                        "{}[{}] = {}",
                        el_id.print(),
                        TcbExpr::quote_and_escape(property_name),
                        expr.wrapped_for_type_checker().print()
                    ))
                    .with_parse_span_info(scope.spans().info(&binding.source_span));
                    scope.add_statement(stmt);
                } else {
                    scope.add_statement(expr);
                }
            } else {
                // A binding to an animation, attribute, class or style. For now, only validate the
                // right-hand side of the expression.
                // TODO: properly check class and style bindings.
                scope.add_statement(expr);
            }
        }

        Ok(None)
    }
}
