//! Port of ngp's `src/extended_diagnostics/checks/interpolated_signal_not_invoked.ts`.

use std::collections::HashSet;

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::expression_parser::ast::{BindingType, PropertyRead, AST};
use ng_template_parser::ml_parser::tags::is_ng_template;
use ng_template_parser::r3_ast::{BoundAttribute, Node, TemplateAttr};
use ng_template_parser::render3::view::t2_api::{AstKey, DirectiveOwner, TemplateEntity};
use ng_typecheck::api::TcbDirectiveMetadata;

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

/// Names of known signal instance properties.
const SIGNAL_INSTANCE_PROPERTIES: [&str; 3] = ["set", "update", "asReadonly"];

/// Names of known function instance properties.
/// https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Function#instance_properties
const FUNCTION_INSTANCE_PROPERTIES: [&str; 3] = ["name", "length", "prototype"];

/// Ensures Signals are invoked when used in template interpolations, property bindings, and
/// control flow expressions.
///
/// Mirrors `InterpolatedSignalCheck` in
/// `ngtsc/typecheck/extended/checks/interpolated_signal_not_invoked/index.ts`. The signal members
/// of the component are the analyzer's signal facts (`ClassMetadata.signalMembers`): the paths of
/// the class's members (and their nested members) that hold signals, which upstream asks the type
/// checker for.
#[derive(Default)]
struct InterpolatedSignalCheck {
    signal_members: HashSet<String>,
}

impl<'a> TemplateCheck<'a> for InterpolatedSignalCheck {
    fn code(&self) -> ErrorCode {
        ErrorCode::InterpolatedSignalNotInvoked
    }

    fn run(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        template: &'a [Node],
    ) -> Vec<Diagnostic> {
        let members = &component.class_meta.signal_members;
        if members.is_empty() {
            return Vec::new();
        }
        self.signal_members = members.iter().cloned().collect();
        let diagnostics = template_check_with_visitor_run(self, ctx, component, template);
        self.signal_members = HashSet::new();
        diagnostics
    }
}

impl<'a> TemplateCheckWithVisitor<'a> for InterpolatedSignalCheck {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        match node {
            // interpolations like `{{ mySignal }}`
            CombinedNode::Ast(AST::Interpolation(node)) => node
                .expressions
                .iter()
                .map(|item| match item {
                    AST::PrefixNot(prefix_not) => &*prefix_not.expression,
                    item => item,
                })
                .filter_map(|item| match item {
                    AST::PropertyRead(read) => Some(read),
                    _ => None,
                })
                .flat_map(|item| build_diagnostic_for_signal(ctx, item, &self.signal_members))
                .collect(),
            // check bound inputs like `[prop]="mySignal"` on an element or inline template
            CombinedNode::Element(node) if !node.inputs.is_empty() => {
                // Allow signals to be passed directly to foreign components, without invocation.
                if ctx.bound_target.get_foreign_component(node).is_some() {
                    return Vec::new();
                }
                let directives_of_element = ctx
                    .bound_target
                    .get_directives_of_node(DirectiveOwner::Element(node));
                node.inputs
                    .iter()
                    .flat_map(|input| {
                        check_bound_attribute(
                            ctx,
                            directives_of_element,
                            input,
                            &self.signal_members,
                        )
                    })
                    .collect()
            }
            CombinedNode::Template(node)
                if node.tag_name.as_deref().is_some_and(is_ng_template) =>
            {
                let directives_of_element = ctx
                    .bound_target
                    .get_directives_of_node(DirectiveOwner::Template(node));
                let input_diagnostics = node.inputs.iter().flat_map(|input| {
                    check_bound_attribute(ctx, directives_of_element, input, &self.signal_members)
                });
                let template_attr_diagnostics =
                    node.template_attrs.iter().flat_map(|attr| match attr {
                        TemplateAttr::Bound(attr) => check_bound_attribute(
                            ctx,
                            directives_of_element,
                            attr,
                            &self.signal_members,
                        ),
                        TemplateAttr::Text(_) => Vec::new(),
                    });
                input_diagnostics.chain(template_attr_diagnostics).collect()
            }
            // if blocks like `@if(mySignal) { ... }`
            CombinedNode::IfBlock(node) => node
                .branches
                .iter()
                .filter_map(|branch| branch.expression.as_ref())
                .map(|expr| match &expr.ast {
                    AST::PrefixNot(prefix_not) => &*prefix_not.expression,
                    ast => ast,
                })
                .filter_map(|ast| match ast {
                    AST::PropertyRead(read) => Some(read),
                    _ => None,
                })
                .flat_map(|item| build_diagnostic_for_signal(ctx, item, &self.signal_members))
                .collect(),
            // switch blocks like `@switch(mySignal) { ... }`
            CombinedNode::SwitchBlock(node) => {
                let expression = match &node.expression.ast {
                    AST::PrefixNot(prefix_not) => &*prefix_not.expression,
                    ast => ast,
                };
                match expression {
                    AST::PropertyRead(expression) => {
                        build_diagnostic_for_signal(ctx, expression, &self.signal_members)
                    }
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }
}

fn check_bound_attribute<'a>(
    ctx: &TemplateContext<'_, 'a>,
    directives_of_element: Option<&[&'a TcbDirectiveMetadata]>,
    node: &'a BoundAttribute,
    signal_members: &HashSet<String>,
) -> Vec<Diagnostic> {
    // Skip the check if the node is an input binding on a matched directive/component.
    if directives_of_element.is_some_and(|dirs| {
        dirs.iter().any(|dir| {
            dir.inputs
                .get_by_binding_property_name(&node.name)
                .is_some()
        })
    }) {
        return Vec::new();
    }

    let property_reads = get_property_reads(&node.value.ast);
    if property_reads.is_empty() {
        return Vec::new();
    }

    if matches!(
        node.type_,
        BindingType::Property
            | BindingType::Class
            | BindingType::Style
            | BindingType::Attribute
            | BindingType::Animation
            | BindingType::LegacyAnimation
    ) {
        return property_reads
            .into_iter()
            .flat_map(|node_ast| build_diagnostic_for_signal(ctx, node_ast, signal_members))
            .collect();
    }

    Vec::new()
}

fn get_property_reads(ast: &AST) -> Vec<&PropertyRead> {
    match ast {
        AST::PrefixNot(prefix_not) => match &*prefix_not.expression {
            AST::PropertyRead(read) => vec![read],
            _ => Vec::new(),
        },
        AST::PropertyRead(read) => vec![read],
        AST::Conditional(conditional) => {
            let mut reads = get_property_reads(&conditional.condition);
            reads.extend(get_property_reads(&conditional.true_exp));
            reads.extend(get_property_reads(&conditional.false_exp));
            reads
        }
        AST::ParenthesizedExpression(parenthesized) => {
            get_property_reads(&parenthesized.expression)
        }
        AST::NonNullAssert(non_null) => get_property_reads(&non_null.expression),
        _ => Vec::new(),
    }
}

fn build_diagnostic_for_signal<'a>(
    ctx: &TemplateContext<'_, 'a>,
    node: &'a PropertyRead,
    signal_members: &HashSet<String>,
) -> Vec<Diagnostic> {
    if is_known_signal_expression(node, ctx, signal_members) {
        let error_string = format_extended_error(
            ErrorCode::InterpolatedSignalNotInvoked,
            Some(&format!(
                "{} is a function and should be invoked: {}()}}",
                node.name, node.name
            )),
        );
        return vec![ctx.make_template_diagnostic(node.name_span, error_string, None)];
    }

    if !FUNCTION_INSTANCE_PROPERTIES.contains(&node.name.as_str())
        && !SIGNAL_INSTANCE_PROPERTIES.contains(&node.name.as_str())
    {
        return Vec::new();
    }

    let AST::PropertyRead(receiver) = &*node.receiver else {
        return Vec::new();
    };

    if is_known_signal_expression(receiver, ctx, signal_members) {
        let error_string = format_extended_error(
            ErrorCode::InterpolatedSignalNotInvoked,
            Some(&format!(
                "{} is a function and should be invoked: {}()",
                receiver.name, receiver.name
            )),
        );
        return vec![ctx.make_template_diagnostic(receiver.name_span, error_string, None)];
    }

    Vec::new()
}

fn is_known_signal_expression<'a>(
    node: &'a PropertyRead,
    ctx: &TemplateContext<'_, 'a>,
    signal_members: &HashSet<String>,
) -> bool {
    let path = resolve_property_read_path(
        AstKey::of_node(node),
        &node.receiver,
        &node.name,
        ctx,
        &mut HashSet::new(),
    );
    path.is_some_and(|path| signal_members.contains(&path))
}

/// `resolveComponentMemberPath`: the path of the component member `ast` reads (`a.b.c`),
/// following `@let` declarations, or `None` if it reads anything else.
fn resolve_component_member_path<'a>(
    ast: &'a AST,
    ctx: &TemplateContext<'_, 'a>,
    visited: &mut HashSet<TemplateEntity<'a>>,
) -> Option<String> {
    let mut ast = ast;
    loop {
        match ast {
            AST::ParenthesizedExpression(parenthesized) => ast = &parenthesized.expression,
            AST::NonNullAssert(non_null) => ast = &non_null.expression,
            _ => break,
        }
    }

    match ast {
        AST::PropertyRead(read) => resolve_property_read_path(
            AstKey::of_node(read),
            &read.receiver,
            &read.name,
            ctx,
            visited,
        ),
        AST::SafePropertyRead(read) => resolve_property_read_path(
            AstKey::of_node(read),
            &read.receiver,
            &read.name,
            ctx,
            visited,
        ),
        _ => None,
    }
}

/// The `PropertyRead | SafePropertyRead` case of `resolveComponentMemberPath`, for the read
/// identified by `key` of `name` from `receiver`.
fn resolve_property_read_path<'a>(
    key: AstKey,
    receiver: &'a AST,
    name: &str,
    ctx: &TemplateContext<'_, 'a>,
    visited: &mut HashSet<TemplateEntity<'a>>,
) -> Option<String> {
    match receiver {
        AST::ThisReceiver(_) => Some(name.to_string()),
        AST::ImplicitReceiver(_) => match ctx.bound_target.get_expression_target(key) {
            None => Some(name.to_string()),
            Some(target @ TemplateEntity::LetDeclaration(decl)) => {
                if !visited.insert(target) {
                    return None;
                }
                // `resolveComponentMemberPath(target.value)` unwraps the `ASTWithSource`.
                resolve_component_member_path(&decl.value.ast, ctx, visited)
            }
            // TODO: Support signal members on referenced directives/components once
            // signalMembers is exposed on directive metadata.
            Some(TemplateEntity::Reference(_)) => None,
            Some(TemplateEntity::Variable(_)) => None,
            Some(TemplateEntity::ArrowFunctionIdentifierParameter(_)) => None,
        },
        receiver => {
            let receiver_path = resolve_component_member_path(receiver, ctx, visited)?;
            Some(format!("{receiver_path}.{name}"))
        }
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::InterpolatedSignalNotInvoked,
    name: extended_template_diagnostic_name::INTERPOLATED_SIGNAL_NOT_INVOKED,
    create: |_| Some(Box::new(InterpolatedSignalCheck::default())),
};
