//! Ops checking event bindings (upstream `typecheck/ops/events.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/events.ts

use std::collections::HashSet;

use ng_template_parser::expression_parser::ast::PropertyRead;
use ng_template_parser::expression_parser::ast::{ParsedEventType, AST};
use ng_template_parser::r3_ast::{BoundAttribute, BoundEvent, LetDeclaration};
use ng_template_parser::render3::view::t2_api::DirectiveOwner;

use crate::api::TcbDirectiveMetadata;
use crate::comments::ExpressionIdentifier;
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::bindings::check_split_two_way_binding;
use crate::ops::codegen::{get_statements_block, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::{default_resolve, TcbExpressionTranslator};
use crate::ops::references::LocalSymbol;
use crate::ops::scope::Scope;

const EVENT_PARAMETER: &str = "$event";

/// The type of the `$event` parameter of an event handler (upstream `EventParamType | string`).
enum EventParamType {
    /// Generates code to infer the type of `$event` based on how the listener is registered.
    Infer,
    /// Declares the type of the `$event` parameter as `any`.
    Any,
    /// An explicit type for the `$event` parameter.
    Type(String),
}

/// Similar to `tcbExpression`, this function converts the provided `AST` expression into a
/// `TcbExpr`, with special handling of the `$event` variable that can be used within event
/// bindings.
fn tcb_event_handler_expression<'a>(
    ast: &AST,
    tcb: &Context<'a>,
    scope: &Scope<'_, 'a>,
) -> TcbResult<TcbExpr> {
    let translator = TcbEventHandlerTranslator { tcb, scope };
    translator.translate(ast)
}

/// A `TcbOp` which generates code to check event bindings on an element that correspond with the
/// outputs of a directive (upstream `TcbDirectiveOutputsOp`).
///
/// Executing this operation returns nothing.
pub struct TcbDirectiveOutputsOp<'a> {
    node: DirectiveOwner<'a>,
    inputs: Option<&'a [BoundAttribute]>,
    outputs: &'a [BoundEvent],
    dir: &'a TcbDirectiveMetadata,
}

impl<'a> TcbDirectiveOutputsOp<'a> {
    pub fn new(
        node: DirectiveOwner<'a>,
        inputs: Option<&'a [BoundAttribute]>,
        outputs: &'a [BoundEvent],
        dir: &'a TcbDirectiveMetadata,
    ) -> Self {
        Self {
            node,
            inputs,
            outputs,
            dir,
        }
    }
}

impl<'a> TcbOp<'a> for TcbDirectiveOutputsOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let mut dir_id: Option<TcbExpr> = None;
        let outputs = &self.dir.outputs;
        let config = tcb.env.config();

        for output in self.outputs {
            if output.type_ == ParsedEventType::LegacyAnimation
                || !outputs.has_binding_property_name(&output.name)
            {
                continue;
            }

            if config.check_type_of_output_events {
                if let (Some(inputs), Some(input_name)) =
                    (self.inputs, output.name.strip_suffix("Change"))
                {
                    check_split_two_way_binding(input_name, output, inputs, tcb);
                }
            }
            // TODO(alxhub): consider supporting multiple fields with the same property name for
            // outputs.
            let field = &outputs
                .get_by_binding_property_name(&output.name)
                .expect("checked above")[0]
                .class_property_name;

            if dir_id.is_none() {
                dir_id = Some(scope.resolve(self.node.into(), Some(self.dir))?);
            }
            let dir_id_ref = dir_id.as_ref().expect("resolved above");
            let output_field = TcbExpr::new(format!(
                "{}[{}]",
                dir_id_ref.print(),
                TcbExpr::quote_and_escape(field)
            ))
            .with_parse_span_info(scope.spans().info(&output.key_span));

            if config.check_type_of_output_events {
                // For strict checking of directive events, generate a call to the `subscribe`
                // method on the directive's output field to let type information flow into the
                // handler function's `$event` parameter.
                let handler =
                    tcb_create_event_handler(output, tcb, scope, EventParamType::Infer, None)?;
                let call = TcbExpr::new(format!(
                    "{}.subscribe({})",
                    output_field.print(),
                    handler.print()
                ))
                .with_parse_span_info(scope.spans().info(&output.source_span));
                scope.add_statement(call);
            } else {
                // If strict checking of directive events is disabled:
                //
                // * We still generate the access to the output field as a statement in the TCB so
                //   consumers of the `TemplateTypeChecker` can still find the node for the class
                //   member for the output.
                // * Emit a handler function where the `$event` parameter has an explicit `any`
                //   type.
                scope.add_statement(output_field);
                let handler =
                    tcb_create_event_handler(output, tcb, scope, EventParamType::Any, None)?;
                scope.add_statement(handler);
            }
        }

        Ok(None)
    }
}

/// A `TcbOp` which generates code to check "unclaimed outputs" - event bindings on an element
/// which were not attributed to any directive or component, and are instead processed against
/// the HTML element itself (upstream `TcbUnclaimedOutputsOp`).
///
/// Executing this operation returns nothing.
pub struct TcbUnclaimedOutputsOp<'a> {
    target: LocalSymbol<'a>,
    outputs: &'a [BoundEvent],
    inputs: Option<&'a [BoundAttribute]>,
    claimed_outputs: Option<HashSet<String>>,
    has_directives: bool,
    has_component: bool,
}

impl<'a> TcbUnclaimedOutputsOp<'a> {
    pub fn new(
        target: LocalSymbol<'a>,
        outputs: &'a [BoundEvent],
        inputs: Option<&'a [BoundAttribute]>,
        claimed_outputs: Option<HashSet<String>>,
        has_directives: bool,
        has_component: bool,
    ) -> Self {
        Self {
            target,
            outputs,
            inputs,
            claimed_outputs,
            has_directives,
            has_component,
        }
    }
}

impl<'a> TcbOp<'a> for TcbUnclaimedOutputsOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let mut el_id: Option<TcbExpr> = None;
        let config = tcb.env.config();

        // TODO(alxhub): this could be more efficient.
        for output in self.outputs {
            if self
                .claimed_outputs
                .as_ref()
                .is_some_and(|claimed| claimed.contains(&output.name))
            {
                // Skip this event handler as it was claimed by a directive.
                continue;
            }

            if config.check_type_of_output_events {
                if let (Some(inputs), Some(input_name)) =
                    (self.inputs, output.name.strip_suffix("Change"))
                {
                    if check_split_two_way_binding(input_name, output, inputs, tcb) {
                        // Skip this event handler as the error was already handled.
                        continue;
                    }
                }
            }

            if config.check_unclaimed_event_names
                && self.has_directives
                && output.type_ == ParsedEventType::Regular
                && output.target.is_none()
            {
                if let LocalSymbol::Element(element) = self.target {
                    tcb.dom_schema_checker.check_template_element_event(
                        &tcb.id,
                        &element.name,
                        &output.name,
                        &output.key_span,
                        &tcb.schemas,
                        self.has_component,
                    );
                }
            }

            if output.type_ == ParsedEventType::LegacyAnimation {
                // Animation output bindings always have an `$event` parameter of type
                // `AnimationEvent`.
                let event_type = if config.check_type_of_animation_events {
                    EventParamType::Type(
                        tcb.env
                            .reference_external_symbol("@angular/animations", "AnimationEvent")
                            .print(),
                    )
                } else {
                    EventParamType::Any
                };

                let handler = tcb_create_event_handler(output, tcb, scope, event_type, None)?;
                scope.add_statement(handler);
            } else if output.type_ == ParsedEventType::Animation {
                let event_type = tcb
                    .env
                    .reference_external_symbol("@angular/core", "AnimationCallbackEvent");

                let handler = tcb_create_event_handler(
                    output,
                    tcb,
                    scope,
                    EventParamType::Type(event_type.print()),
                    None,
                )?;
                scope.add_statement(handler);
            } else if config.check_type_of_dom_events {
                // If strict checking of DOM events is enabled, generate a call to
                // `addEventListener` on the element instance so that TypeScript's type inference
                // for `HTMLElement.addEventListener` using `HTMLElementEventMap` to infer an
                // accurate type for `$event` depending on the event name. For unknown event
                // names, TypeScript resorts to the base `Event` type.
                let mut dom_event_assertion: Option<TcbExpr> = None;

                // Only check for `window` and `document` since in theory any target can be
                // passed.
                let target = match output.target.as_deref() {
                    Some(target @ ("window" | "document")) => TcbExpr::new(target),
                    _ => {
                        if el_id.is_none() {
                            el_id = Some(scope.resolve(self.target, None)?);
                        }
                        el_id.clone().expect("resolved above")
                    }
                };

                // By default the target of an event is `EventTarget | null`, because of bubbling
                // and custom events. This can be inconvenient in some common cases like `input`
                // elements since we don't have the ability to type cast in templates. We can
                // improve the type checking for some of these cases by inferring the target based
                // on the element it was bound to. We can only do this safely if the element is a
                // void element (e.g. `input` or `img`), because we know that it couldn't have
                // bubbled from a child. The event handler with the assertion would look as
                // follows:
                //
                // ```
                // const _t1 = document.createElement('input');
                //
                // _t1.addEventListener('input', ($event) => {
                //   ɵassertType<typeof _t1>($event.target);
                //   handler($event.target);
                // });
                // ```
                if let LocalSymbol::Element(element) = self.target {
                    if element.is_void && config.allow_dom_event_assertion {
                        let assert_util = tcb
                            .env
                            .reference_external_symbol("@angular/core", "ɵassertType");
                        dom_event_assertion = Some(TcbExpr::new(format!(
                            "{}<typeof {}>({}.target)",
                            assert_util.print(),
                            target.print(),
                            EVENT_PARAMETER
                        )));
                    }
                }

                let property_access = TcbExpr::new(format!("{}.addEventListener", target.print()))
                    .with_parse_span_info(scope.spans().info(&output.key_span));
                let handler = tcb_create_event_handler(
                    output,
                    tcb,
                    scope,
                    EventParamType::Infer,
                    dom_event_assertion,
                )?;
                let call = TcbExpr::new(format!(
                    "{}({}, {})",
                    property_access.print(),
                    TcbExpr::quote_and_escape(&output.name),
                    handler.print()
                ))
                .with_parse_span_info(scope.spans().info(&output.source_span));
                scope.add_statement(call);
            } else {
                // If strict checking of DOM inputs is disabled, emit a handler function where the
                // `$event` parameter has an explicit `any` type.
                let handler =
                    tcb_create_event_handler(output, tcb, scope, EventParamType::Any, None)?;
                scope.add_statement(handler);
            }
        }

        Ok(None)
    }
}

/// Upstream `TcbEventHandlerTranslator`.
struct TcbEventHandlerTranslator<'t, 's, 'a> {
    tcb: &'t Context<'a>,
    scope: &'t Scope<'s, 'a>,
}

impl<'a> TcbExpressionTranslator<'a> for TcbEventHandlerTranslator<'_, '_, 'a> {
    fn tcb(&self) -> &Context<'a> {
        self.tcb
    }

    fn scope(&self) -> &Scope<'_, 'a> {
        self.scope
    }

    fn resolve(&self, ast: &AST) -> TcbResult<Option<TcbExpr>> {
        // Recognize a property read on the implicit receiver corresponding with the event
        // parameter that is available in event bindings. Since this variable is a parameter of
        // the handler function that the converted expression becomes a child of, just create a
        // reference to the parameter by its name.
        if let AST::PropertyRead(read) = ast {
            if read.receiver.is_implicit_receiver() && read.name == EVENT_PARAMETER {
                return Ok(Some(
                    TcbExpr::new(EVENT_PARAMETER)
                        .with_parse_span_info(self.scope.spans().info(read.name_span)),
                ));
            }
        }

        default_resolve(self, ast)
    }

    fn is_valid_let_declaration_access(
        &self,
        _target: &'a LetDeclaration,
        _ast: &PropertyRead,
    ) -> bool {
        // Event listeners are allowed to read `@let` declarations before
        // they're declared since the callback won't be executed immediately.
        true
    }
}

/// Creates an arrow function to be used as handler function for event bindings. The handler
/// function has a single parameter `$event` and the bound event's handler `AST` represented as a
/// TypeScript expression as its body.
///
/// When `eventType` is set to `Infer`, the `$event` parameter will not have an explicit type.
/// This allows for the created handler function to have its `$event` parameter's type inferred
/// based on how it's used, to enable strict type checking of event bindings. When set to `Any`,
/// the `$event` parameter will have an explicit `any` type, effectively disabling strict type
/// checking of event bindings. Alternatively, an explicit type can be passed for the `$event`
/// parameter.
fn tcb_create_event_handler<'a>(
    event: &BoundEvent,
    tcb: &Context<'a>,
    scope: &Scope<'_, 'a>,
    event_type: EventParamType,
    assertion_expression: Option<TcbExpr>,
) -> TcbResult<TcbExpr> {
    let handler = tcb_event_handler_expression(&event.handler.ast, tcb, scope)?;
    let mut statements: Vec<TcbExpr> = Vec::new();

    if let Some(assertion_expression) = assertion_expression {
        statements.push(assertion_expression);
    }

    statements.push(handler);

    let event_param_type = match event_type {
        EventParamType::Infer => None,
        EventParamType::Any => Some("any".to_string()),
        EventParamType::Type(r#type) => Some(r#type),
    };

    // Obtain all guards that have been applied to the scope and its parents, as they have to be
    // repeated within the handler function for their narrowing to be in effect within the
    // handler.
    let guards = scope.guards();
    let mut body = format!("{{\n{} }}", get_statements_block(&statements, false));

    if let Some(guards) = guards {
        // Wrap the body in an `if` statement containing all guards that have to be applied.
        body = format!("{{ if ({}) {} }}", guards.print(), body);
    }

    let event_param = TcbExpr::new(match event_param_type {
        None => EVENT_PARAMETER.to_string(),
        Some(param_type) => format!("{EVENT_PARAMETER}: {param_type}"),
    })
    .with_expression_identifier(ExpressionIdentifier::EventParameter, None);

    // Return an arrow function instead of a function expression to preserve the `this` context.
    Ok(TcbExpr::new(format!(
        "({}): any => {}",
        event_param.print(),
        body
    )))
}
