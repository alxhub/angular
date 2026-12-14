//! Bound attributes of directive inputs (upstream `typecheck/ops/bindings.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/bindings.ts

use ng_template_parser::expression_parser::ast::{ASTWithSource, BindingType, AST};
use ng_template_parser::ml_parser::tags::is_ng_template;
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{BoundAttribute, BoundEvent, TemplateAttr, TextAttribute};
use ng_template_parser::render3::view::t2_api::{BindingConsumer, BindingNode, DirectiveOwner};

use crate::api::TcbDirectiveMetadata;
use crate::oob::OutputConsumer;
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;

/// The value of a bound attribute (`AST | string`).
pub enum TcbBoundAttributeValue<'a> {
    /// A binding expression from the template.
    Ast(&'a AST),
    /// A text attribute's static value.
    Text(&'a str),
    /// An expression the type checker synthesizes around one from the template (the signal
    /// forms field bindings).
    Synthetic(SyntheticFieldValue<'a>),
}

impl TcbBoundAttributeValue<'_> {
    /// Whether the value is a static string (`typeof attr.value === 'string'`).
    pub fn is_text(&self) -> bool {
        matches!(self, TcbBoundAttributeValue::Text(_))
    }

    /// `value instanceof LiteralMap || value instanceof LiteralArray`.
    pub fn is_literal_map_or_array(&self) -> bool {
        // A synthesized value is a `PropertyRead`, `Call` or `SafeCall`.
        matches!(
            self,
            TcbBoundAttributeValue::Ast(AST::LiteralMap(_) | AST::LiteralArray(_))
        )
    }
}

/// How a synthetic field binding reads its field (upstream builds `read`, `Call(read)` or
/// `SafeCall(read)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntheticFieldAccess {
    Read,
    Call,
    SafeCall,
}

/// The value upstream's `getSyntheticFieldBoundInput` synthesizes for a `[formField]` binding:
/// `PropertyRead(Call(fieldBinding.value), fieldPropertyName)`, optionally called.
///
/// Upstream builds new AST nodes around the binding's `ASTWithSource`, so the template's own
/// nodes stay at the bottom of the tree and the binder still resolves them by identity. Here the
/// synthesized nodes are kept as this description and translated by
/// [`crate::ops::inputs::translate_input`] the way the expression translator translates them.
pub struct SyntheticFieldValue<'a> {
    pub field_binding_value: &'a ASTWithSource,
    pub field_property_name: String,
    pub access: SyntheticFieldAccess,
}

/// An input of a directive a bound attribute sets.
#[derive(Debug, Clone)]
pub struct TcbBoundAttributeInput {
    pub field_name: String,
    pub required: bool,
    pub is_signal: bool,
    pub transform_type: Option<String>,
    pub is_two_way_binding: bool,
}

/// Upstream `TcbBoundAttribute`.
pub struct TcbBoundAttribute<'a> {
    pub value: TcbBoundAttributeValue<'a>,
    pub source_span: &'a ParseSourceSpan,
    pub key_span: Option<&'a ParseSourceSpan>,
    pub inputs: Vec<TcbBoundAttributeInput>,
}

/// An input binding that corresponds with a field of a directive (upstream
/// `TcbDirectiveBoundInput`).
pub struct TcbDirectiveBoundInput<'v, 'a> {
    /// The name of a field on the directive that is set.
    pub field: String,
    /// The `TcbExpr` corresponding with the input binding expression.
    pub expression: TcbExpr,
    /// The input's original value expression.
    pub original_expression: &'v TcbBoundAttributeValue<'a>,
    /// The source span of the full attribute binding.
    pub source_span: &'a ParseSourceSpan,
    /// Whether the binding is part of a two-way binding.
    pub is_two_way_binding: bool,
}

/// Upstream `TcbDirectiveInput`: a bound input, or a field of a directive that does not have a
/// corresponding input binding (`TcbDirectiveUnsetInput`).
pub enum TcbDirectiveInput<'v, 'a> {
    Binding(TcbDirectiveBoundInput<'v, 'a>),
    Unset {
        /// The name of a field on the directive for which no input binding is present.
        field: String,
    },
}

impl TcbDirectiveInput<'_, '_> {
    pub fn field(&self) -> &str {
        match self {
            TcbDirectiveInput::Binding(binding) => &binding.field,
            TcbDirectiveInput::Unset { field } => field,
        }
    }
}

/// An attribute a directive input can be bound by (`BoundAttribute | TextAttribute`).
#[derive(Clone, Copy)]
enum AttributeLike<'a> {
    Bound(&'a BoundAttribute),
    Text(&'a TextAttribute),
}

pub fn get_bound_attributes<'a>(
    directive: &TcbDirectiveMetadata,
    node: DirectiveOwner<'a>,
) -> Vec<TcbBoundAttribute<'a>> {
    let mut bound_inputs: Vec<TcbBoundAttribute<'a>> = Vec::new();

    let mut process_attribute = |attr: AttributeLike<'a>| {
        // Skip non-property bindings.
        if let AttributeLike::Bound(attr) = attr {
            if attr.type_ != BindingType::Property && attr.type_ != BindingType::TwoWay {
                return;
            }
        }

        let (name, value, source_span, key_span, is_two_way_binding) = match attr {
            AttributeLike::Bound(attr) => (
                &attr.name,
                TcbBoundAttributeValue::Ast(&attr.value.ast),
                &attr.source_span,
                Some(&attr.key_span),
                attr.type_ == BindingType::TwoWay,
            ),
            AttributeLike::Text(attr) => (
                &attr.name,
                TcbBoundAttributeValue::Text(&attr.value),
                &attr.source_span,
                attr.key_span.as_ref(),
                false,
            ),
        };

        // Skip the attribute if the directive does not have an input for it.
        let Some(inputs) = directive.inputs.get_by_binding_property_name(name) else {
            return;
        };

        bound_inputs.push(TcbBoundAttribute {
            value,
            source_span,
            key_span,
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
        });
    };

    let (inputs, attributes): (&'a [BoundAttribute], &'a [TextAttribute]) = match node {
        DirectiveOwner::Template(template) => {
            if template.tag_name.as_deref().is_some_and(is_ng_template) {
                for input in &template.inputs {
                    process_attribute(AttributeLike::Bound(input));
                }
                for attr in &template.attributes {
                    process_attribute(AttributeLike::Text(attr));
                }
            }

            for attr in &template.template_attrs {
                match attr {
                    TemplateAttr::Bound(attr) => process_attribute(AttributeLike::Bound(attr)),
                    TemplateAttr::Text(attr) => process_attribute(AttributeLike::Text(attr)),
                }
            }
            return bound_inputs;
        }
        DirectiveOwner::Element(e) => (&e.inputs, &e.attributes),
        DirectiveOwner::Component(c) => (&c.inputs, &c.attributes),
        DirectiveOwner::Directive(d) => (&d.inputs, &d.attributes),
        DirectiveOwner::HostElement(_) => {
            unreachable!("host elements don't bind their own directive inputs")
        }
    };
    for input in inputs {
        process_attribute(AttributeLike::Bound(input));
    }
    for attr in attributes {
        process_attribute(AttributeLike::Text(attr));
    }

    bound_inputs
}

pub fn check_split_two_way_binding<'a>(
    input_name: &str,
    output: &'a BoundEvent,
    inputs: &'a [BoundAttribute],
    tcb: &Context<'a>,
) -> bool {
    let Some(input) = inputs.iter().find(|input| input.name == input_name) else {
        return false;
    };
    // Upstream compares the span objects by identity; a two-way binding's input and output share
    // one span object, and no other pair of bindings has equal spans.
    if input.source_span != output.source_span {
        return false;
    }
    // Input consumer should be a directive because it's claimed
    let Some(BindingConsumer::Directive(input_consumer)) = tcb
        .bound_target
        .get_consumer_of_binding(BindingNode::BoundAttribute(input))
    else {
        return false;
    };
    let output_consumer = tcb
        .bound_target
        .get_consumer_of_binding(BindingNode::BoundEvent(output));
    match output_consumer {
        None | Some(BindingConsumer::Template(_)) => false,
        Some(BindingConsumer::Element(element)) => {
            tcb.oob_recorder.split_two_way_binding(
                &tcb.id,
                input,
                output,
                input_consumer,
                OutputConsumer::Element(element),
            );
            true
        }
        Some(BindingConsumer::Directive(output_consumer)) => {
            if std::ptr::eq(&output_consumer.r#ref, &input_consumer.r#ref) {
                return false;
            }
            tcb.oob_recorder.split_two_way_binding(
                &tcb.id,
                input,
                output,
                input_consumer,
                OutputConsumer::Directive(output_consumer),
            );
            true
        }
    }
}

/// Potentially widens the type of `expr` according to the type-checking configuration.
pub fn widen_binding(
    expr: TcbExpr,
    tcb: &Context<'_>,
    original_value: &TcbBoundAttributeValue<'_>,
) -> TcbExpr {
    let config = tcb.env.config();
    if !config.check_type_of_input_bindings {
        // If checking the type of bindings is disabled, cast the resulting expression to 'any'
        // before the assignment.
        TcbExpr::new(format!("(({}) as any)", expr.print()))
    } else if !config.strict_null_input_bindings {
        if original_value.is_literal_map_or_array() {
            // Object literals and array literals should not be wrapped in non-null assertions as
            // that would cause literals to be prematurely widened, resulting in type errors when
            // assigning into a literal type.
            expr
        } else {
            // If strict null checks are disabled, erase `null` and `undefined` from the type by
            // wrapping the expression in a non-null assertion.
            TcbExpr::new(format!("({})!", expr.print()))
        }
    } else {
        // No widening is requested, use the expression as is.
        expr
    }
}
