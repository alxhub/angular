//! Template ingestion: transforms the Render3 template AST into IR operations (port of upstream
//! `ingest.ts`).
//!
//! Template expressions are converted as upstream `convertAst` does: a read of an unqualified
//! identifier becomes a [`OutputExpr::LexicalRead`], which the variable phases
//! (`generate_variables` and `resolve_names`) later resolve against the lexical scope of the view.
//! Ingest only records what each view declares: its context variables (template variables, `@if`
//! aliases, `@for` variables) and aliases (computed `@for` variables, `@error` variables).
//!
//! Cross-reference ids are allocated in the same order as upstream ingest, since the `$index` and
//! `$count` variables of `@for` blocks are named after their view's xref.
//!
//! Attributes and bindings are ingested as `BindingOp`s (or, for the bindings that only show up in
//! a template's consts, `ExtractedAttributeOp`s) carrying their `ir.BindingKind`, security context
//! and unit, which later phases (`specializeStyleBindings`, `specializeBindings`,
//! `attributeExtraction`, `resolveSanitizers`, `collectElementConsts`, ...) turn into the final ops
//! and consts.

use ng_template_parser::expression_parser::ast::{
    BindingType, LiteralMapKey, LiteralValue, ParseSpan, ParsedEventType, TemplateLiteral, AST,
};
use ng_template_parser::parse_util::ParseSourceSpan;
use std::sync::Arc;

use ng_template_parser::i18n::{I18nMeta, Message};
use ng_template_parser::ml_parser::tags::split_ns_name;
use ng_template_parser::r3_ast as t;
use ng_template_parser::schema::dom_security_schema::{MATH_ML_NAMESPACE, SVG_NAMESPACE};
use ng_template_parser::schema::element_schema_registry::ElementSchemaRegistry;

use crate::compilation::{ComponentCompilationJob, ContextVariableValue, ViewKind};
use crate::conversion::{namespace_for_key, prefix_with_namespace};
use crate::dom_security_schema::{dom_schema, SecurityContext};
use crate::ir::{
    transform_expressions_in_expression, BindingKind, BindingOp, BoundaryErrorCondition,
    BoundaryErrorInfo, ConditionalCase, CreateOp, ExtractedAttribute, Namespace, OpArena,
    RepeaterVarNames, SemanticVariable, TemplateKind, UpdateOp, VariableFlags, VariableOp,
    VisitorContextFlag, XrefId,
};
use crate::output::{
    BinaryOperator, FnParam, OutputExpr, OutputLiteralMapEntry, OutputStmt, SourceSpan,
    TemplateLiteralElement,
};

/// Tag name of the `ng-template` element.
const NG_TEMPLATE_TAG_NAME: &str = "ng-template";

/// Tag name of the `ng-content` element (upstream `t.Content.name`).
const NG_CONTENT_TAG_NAME: &str = "ng-content";

/// Prefix for any animation binding.
const ANIMATE_PREFIX: &str = "animate.";

/// Upstream `splitNsName(name)` (not fatal, so it cannot fail): the namespace prefix and local
/// name of an element or attribute name.
pub(crate) fn split_ns_name_lenient(name: &str) -> (Option<&str>, &str) {
    split_ns_name(name, false).unwrap_or((None, name))
}

/// The name upstream prints for the class of an i18n meta value in its assertion errors.
fn i18n_meta_kind(meta: &I18nMeta) -> &'static str {
    if meta.as_message().is_some() {
        "Message"
    } else if meta.as_tag_placeholder().is_some() {
        "TagPlaceholder"
    } else if meta.as_block_placeholder().is_some() {
        "BlockPlaceholder"
    } else if meta.as_container().is_some() {
        "Container"
    } else {
        "Node"
    }
}

/// Process a template AST and convert it into a `ComponentCompilation` in the intermediate
/// representation (upstream `ingestComponent`).
pub fn ingest_component(template: &[t::Node], job: &mut ComponentCompilationJob) {
    let root_xref = job.root.xref;
    ingest_nodes(root_xref, template, job);
}

/// Ingest the nodes of a template AST into the given view (upstream `ingestNodes`).
fn ingest_nodes(unit_xref: XrefId, template: &[t::Node], job: &mut ComponentCompilationJob) {
    for node in template {
        match node {
            t::Node::Element(element) => ingest_element(unit_xref, element, job),
            t::Node::Template(tmpl) => ingest_template(unit_xref, tmpl, job),
            t::Node::Content(content) => ingest_content(unit_xref, content, job),
            t::Node::Text(text) => ingest_text(unit_xref, text, None, job),
            t::Node::BoundText(text) => ingest_bound_text(unit_xref, text, None, job),
            t::Node::IfBlock(if_block) => ingest_if_block(unit_xref, if_block, job),
            t::Node::SwitchBlock(switch_block) => ingest_switch_block(unit_xref, switch_block, job),
            t::Node::DeferredBlock(defer_block) => ingest_defer_block(unit_xref, defer_block, job),
            t::Node::Icu(icu) => ingest_icu(unit_xref, icu, job),
            t::Node::ForLoopBlock(for_block) => ingest_for_block(unit_xref, for_block, job),
            t::Node::LetDeclaration(node) => ingest_let_declaration(unit_xref, node, job),
            t::Node::BoundaryBlock(boundary_block) => {
                ingest_boundary_block(unit_xref, boundary_block, job)
            }
            t::Node::Component(_) => {
                // TODO(crisbeto): account for selectorless nodes.
            }
            t::Node::Comment(_) => panic!("Unsupported template node: Comment"),
            t::Node::UnknownBlock(_) => panic!("Unsupported template node: UnknownBlock"),
            t::Node::ContentBlock(_) => panic!("Unsupported template node: ContentBlock"),
        }
    }
}

/// Ingest an element AST from the template into the given view (upstream `ingestElement`).
fn ingest_element(unit_xref: XrefId, element: &t::Element, job: &mut ComponentCompilationJob) {
    if let Some(meta) = &element.i18n {
        if meta.as_message().is_none() && meta.as_tag_placeholder().is_none() {
            panic!(
                "Unhandled i18n metadata type for element: {}",
                i18n_meta_kind(meta)
            );
        }
    }

    let id = job.allocate_xref_id();

    if job.foreign_component_names.contains(&element.name) {
        ingest_foreign_component(unit_xref, id, element, job);
        return;
    }

    let (namespace_key, element_name) = split_ns_name_lenient(&element.name);
    let tag = element_name.to_string();
    let namespace = namespace_for_key(namespace_key);

    record_i18n_placeholder(job, id, element.i18n.as_ref());
    job.source_locations
        .insert(id, element.start_source_span.start.offset);
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::ElementStart {
        xref: id,
        tag,
        const_index: None,
        local_refs: ingest_references(&element.references),
        local_ref_index: None,
        non_bindable: false,
        namespace,
        start_source_span: SourceSpan::new(element.start_source_span.clone()),
        whole_source_span: SourceSpan::new(element.source_span.clone()),
    });

    ingest_element_bindings(unit_xref, id, namespace, element, job);

    // Start i18n, if needed, goes after the element create and bindings, but before the nodes
    let i18n_block_id = element
        .i18n
        .as_ref()
        .and_then(|m| m.as_message())
        .map(|message| {
            let block_id = job.allocate_xref_id();
            let unit = job.get_view_mut(unit_xref).unwrap();
            unit.create.push_back(CreateOp::i18n_start_with_span(
                block_id,
                message.clone(),
                None,
                SourceSpan::new(element.start_source_span.clone()),
            ));
            block_id
        });

    ingest_nodes(unit_xref, &element.children, job);

    // The source span for the end op is typically the element closing tag. However, if no closing
    // tag exists, such as in `<input>`, we use the start source span instead.
    let end_span = SourceSpan::new(
        element
            .end_source_span
            .clone()
            .unwrap_or_else(|| element.start_source_span.clone()),
    );
    // If there is an i18n message associated with this element, insert i18n start and end ops.
    let unit = job.get_view_mut(unit_xref).unwrap();
    if let Some(block_id) = i18n_block_id {
        unit.create.push_back(CreateOp::I18nEnd {
            xref: block_id,
            source_span: end_span.clone(),
        });
    }
    unit.create.push_back(CreateOp::ElementEnd {
        xref: id,
        source_span: end_span,
    });
}

/// Ingest a foreign component's element AST from the template into the given view (upstream
/// `ingestForeignComponent`, together with `resolveForeignContent`, which runs immediately on the
/// ops created here): each `@content` block, then the remaining children, becomes an embedded
/// view whose render function is read into a local variable that the component's props refer to.
fn ingest_foreign_component(
    unit_xref: XrefId,
    id: XrefId,
    element: &t::Element,
    job: &mut ComponentCompilationJob,
) {
    let mut props: Vec<(String, OutputExpr)> = Vec::new();
    for attr in &element.attributes {
        set_prop(
            &mut props,
            &attr.name,
            OutputExpr::single_quote_string(attr.value.clone()),
        );
    }
    for input in &element.inputs {
        let expr = convert_ast_with_span(&input.value.ast, job, Some(&input.source_span));
        set_prop(&mut props, &input.name, expr);
    }

    let mut content_blocks: Vec<&t::ContentBlock> = Vec::new();
    let mut child_nodes: Vec<t::Node> = Vec::new();
    for child in &element.children {
        match child {
            t::Node::ContentBlock(block) => content_blocks.push(block),
            other => child_nodes.push(other.clone()),
        }
    }

    // Each content view: the block name, its variable names, and its nodes.
    let mut blocks: Vec<(&str, Vec<&str>, &[t::Node])> = content_blocks
        .iter()
        .map(|block| {
            (
                block.name.as_str(),
                block.variables.iter().map(|v| v.name.as_str()).collect(),
                block.children.as_slice(),
            )
        })
        .collect();
    if !child_nodes.is_empty() {
        blocks.push(("children", Vec::new(), &child_nodes));
    }

    let mut content_views = Vec::new();
    for (name, variables, children) in blocks {
        let block_view = job.allocate_view(Some(unit_xref), ViewKind::Template);
        let child_unit = job.get_view_mut(block_view).unwrap();
        // Leave `fn_name` and `parent_slot` unset so `phase_allocate_slots` records the
        // template op's actual slot and `phase_naming` produces unique names across sibling
        // foreign components (matching upstream `resolve_foreign_content.ts`).
        child_unit.tag_name = Some(capitalize(name));
        // @content block variables map directly to the arguments array passed to the calling
        // render function. We set the context variable's value to its index in the block's
        // variables list so that code generation resolves it to its corresponding index in the
        // arguments array.
        for (index, variable) in variables.iter().enumerate() {
            child_unit
                .set_context_variable(variable.to_string(), ContextVariableValue::Index(index));
        }
        ingest_nodes(block_view, children, job);
        job.get_view_mut(unit_xref)
            .unwrap()
            .create
            .push_back(CreateOp::dom_template(block_view));
        content_views.push((name.to_string(), block_view, !variables.is_empty()));
    }

    // Foreign components are created in the creation block. Updates are triggered reactively
    // through directly passed signal properties, alleviating the need for any explicit update
    // operations.
    let component = job
        .foreign_components
        .iter()
        .find(|(name, _)| *name == element.name)
        .map(|(_, component)| component.clone())
        .unwrap_or_default();
    let const_index = job.add_const(component);

    for (name, view, is_fn) in content_views {
        let variable = job
            .variables
            .add(SemanticVariable::identifier(name.to_lowercase(), true));
        let var_xref = job.allocate_xref_id();
        job.get_view_mut(unit_xref)
            .unwrap()
            .create
            .push_back(CreateOp::Variable(VariableOp::new(
                var_xref,
                variable,
                OutputExpr::ForeignContent {
                    view,
                    const_index,
                    is_fn,
                },
                VariableFlags::NONE,
            )));
        set_prop(
            &mut props,
            &name,
            OutputExpr::ReadVariable {
                xref: var_xref,
                name: None,
            },
        );
    }

    let props = props
        .into_iter()
        .map(|(k, v)| {
            let is_valid_ident = !k.is_empty()
                && k.chars().next().unwrap().is_ascii_alphabetic()
                && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if is_valid_ident {
                OutputLiteralMapEntry::property(k, v)
            } else {
                OutputLiteralMapEntry::quoted_property(k, v)
            }
        })
        .collect();
    job.get_view_mut(unit_xref)
        .unwrap()
        .create
        .push_back(CreateOp::ForeignComponent {
            xref: id,
            slot: 0,
            const_index,
            props,
            source_span: SourceSpan::new(element.source_span.clone()),
        });
}

/// `props.set(name, value)` on upstream's `Map`: a later value replaces an earlier one in place.
fn set_prop(props: &mut Vec<(String, OutputExpr)>, name: &str, value: OutputExpr) {
    match props.iter_mut().find(|(n, _)| n == name) {
        Some(entry) => entry.1 = value,
        None => props.push((name.to_string(), value)),
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// Upstream `isPlainTemplate`: whether `tmpl` is an `ng-template` written in the template (as
/// opposed to the template of a structural directive).
fn is_plain_template(tmpl: &t::Template) -> bool {
    split_ns_name_lenient(tmpl.tag_name.as_deref().unwrap_or("")).1 == NG_TEMPLATE_TAG_NAME
}

/// Ingest an `ng-template` node from the AST into the given view (upstream `ingestTemplate`).
fn ingest_template(unit_xref: XrefId, tmpl: &t::Template, job: &mut ComponentCompilationJob) {
    if let Some(meta) = &tmpl.i18n {
        if meta.as_message().is_none() && meta.as_tag_placeholder().is_none() {
            panic!(
                "Unhandled i18n metadata type for template: {}",
                i18n_meta_kind(meta)
            );
        }
    }

    let child_view = job.allocate_view(Some(unit_xref), ViewKind::Template);

    let (namespace_prefix, tag_name_without_namespace) = match tmpl.tag_name.as_deref() {
        Some(tag_name) => {
            let (prefix, name) = split_ns_name_lenient(tag_name);
            (prefix, Some(name.to_string()))
        }
        None => (None, None),
    };

    let namespace = namespace_for_key(namespace_prefix);
    // The template function is named after the tag (upstream `functionNameSuffix`).
    let function_name_suffix = tag_name_without_namespace
        .as_deref()
        .map(|tag| prefix_with_namespace(tag, namespace));
    let template_kind = if is_plain_template(tmpl) {
        TemplateKind::NgTemplate
    } else {
        TemplateKind::Structural
    };
    job.get_view_mut(child_view).unwrap().tag_name = function_name_suffix;
    record_i18n_placeholder(job, child_view, tmpl.i18n.as_ref());
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::DomTemplate {
        xref: child_view,
        slot: 0,
        fn_name: String::new(),
        decls: 0,
        vars: 0,
        tag: tag_name_without_namespace,
        const_index: None,
        local_refs: ingest_references(&tmpl.references),
        local_ref_index: None,
        template_kind,
        namespace,
        start_source_span: SourceSpan::new(tmpl.start_source_span.clone()),
        whole_source_span: SourceSpan::new(tmpl.source_span.clone()),
    });

    ingest_template_bindings(unit_xref, child_view, tmpl, Some(template_kind), job);
    ingest_nodes(child_view, &tmpl.children, job);

    let child_unit = job.get_view_mut(child_view).unwrap();
    for variable in &tmpl.variables {
        let value = if variable.value.is_empty() {
            "$implicit".to_string()
        } else {
            variable.value.clone()
        };
        child_unit
            .set_context_variable(variable.name.clone(), ContextVariableValue::Property(value));
    }

    // If this is a plain template and there is an i18n message associated with it, insert i18n
    // start and end ops. For structural directive templates, the i18n ops will be added when
    // ingesting the element/template the directive is placed on.
    let message = tmpl.i18n.as_ref().and_then(|m| m.as_message());
    if let (TemplateKind::NgTemplate, Some(message)) = (template_kind, message) {
        let id = job.allocate_xref_id();
        let child_unit = job.get_view_mut(child_view).unwrap();
        child_unit.create.push_front(CreateOp::i18n_start_with_span(
            id,
            message.clone(),
            None,
            SourceSpan::new(tmpl.start_source_span.clone()),
        ));
        child_unit.create.push_back(CreateOp::I18nEnd {
            xref: id,
            source_span: SourceSpan::new(
                tmpl.end_source_span
                    .clone()
                    .unwrap_or_else(|| tmpl.start_source_span.clone()),
            ),
        });
    }
}

/// Upstream `BINDING_KINDS`: the IR binding kind of each kind of bound attribute.
fn binding_kind(binding_type: BindingType) -> BindingKind {
    match binding_type {
        BindingType::Property => BindingKind::Property,
        BindingType::TwoWay => BindingKind::TwoWayProperty,
        BindingType::Attribute => BindingKind::Attribute,
        BindingType::Class => BindingKind::ClassName,
        BindingType::Style => BindingKind::StyleProperty,
        BindingType::LegacyAnimation => BindingKind::LegacyAnimation,
        BindingType::Animation => BindingKind::Animation,
    }
}

/// Upstream `asMessage`: ensures that the i18n meta, if provided, is an `i18n.Message`.
fn as_message(i18n_meta: Option<&I18nMeta>) -> Option<Arc<Message>> {
    let i18n_meta = i18n_meta?;
    match i18n_meta.as_message() {
        Some(message) => Some(message.clone()),
        None => panic!(
            "Expected i18n meta to be a Message, but got: {}",
            i18n_meta_kind(i18n_meta)
        ),
    }
}

/// The value of a binding as upstream's ingest functions receive it: an expression AST, or the
/// string of a text attribute.
enum BindingValue<'a> {
    Ast(&'a AST),
    Text(&'a str),
}

/// Upstream `convertAstWithInterpolation`.
fn convert_ast_with_interpolation(
    job: &mut ComponentCompilationJob,
    value: BindingValue<'_>,
) -> OutputExpr {
    match value {
        BindingValue::Ast(ast) => convert_ast(ast, job),
        BindingValue::Text(value) => OutputExpr::single_quote_string(value),
    }
}

/// Upstream `domSchema.securityContext(tagName, propName, isAttribute)`.
fn dom_security_context(tag_name: &str, prop_name: &str, is_attribute: bool) -> SecurityContext {
    dom_schema().security_context(tag_name, prop_name, is_attribute)
}

/// Process all of the bindings on an element in the template AST and convert them to their IR
/// representation (upstream `ingestElementBindings`).
fn ingest_element_bindings(
    unit_xref: XrefId,
    xref: XrefId,
    op_namespace: Namespace,
    element: &t::Element,
    job: &mut ComponentCompilationJob,
) {
    let mut bindings: Vec<UpdateOp> = Vec::new();

    for attr in &element.attributes {
        // Attribute literal bindings, such as `attr.foo="bar"`.
        let (ns, element_name) = split_ns_name_lenient(&element.name);
        let namespace = ns.or(match op_namespace {
            Namespace::Svg => Some(SVG_NAMESPACE),
            Namespace::MathML => Some(MATH_ML_NAMESPACE),
            Namespace::Html => None,
        });

        let security_context = dom_security_context(
            &match namespace {
                Some(namespace) => format!(":{namespace}:{element_name}"),
                None => element_name.to_string(),
            },
            &attr.name,
            true,
        );
        let expression = convert_ast_with_interpolation(job, BindingValue::Text(&attr.value));
        bindings.push(BindingOp::create_with_span(
            xref,
            BindingKind::Attribute,
            attr.name.clone(),
            expression,
            None,
            vec![security_context],
            true,
            false,
            None,
            as_message(attr.i18n.as_ref()),
            SourceSpan::new(attr.source_span.clone()),
        ));
    }

    // Upstream also logs a `console.error` warning for a binding that is both an i18n attribute
    // and a property; the compiled output is the same either way.
    for input in &element.inputs {
        // All dynamic bindings (both attribute and property bindings).
        let expression = convert_ast_with_interpolation(job, BindingValue::Ast(&input.value.ast));
        bindings.push(BindingOp::create_with_span(
            xref,
            binding_kind(input.type_),
            input.name.clone(),
            expression,
            input.unit.clone(),
            vec![input.security_context],
            false,
            false,
            None,
            as_message(input.i18n.as_ref()),
            SourceSpan::new(input.source_span.clone()),
        ));
    }

    let unit = job.get_view_mut(unit_xref).unwrap();
    for op in bindings {
        unit.update.push_back(op);
    }

    for output in &element.outputs {
        if output.type_ == ParsedEventType::LegacyAnimation && output.phase.is_none() {
            panic!("Animation listener should have a phase");
        }

        let op = match output.type_ {
            ParsedEventType::TwoWay => CreateOp::TwoWayListener {
                target: xref,
                name: output.name.clone(),
                handler_name: String::new(),
                handler_ops: make_two_way_listener_handler_ops(
                    &output.handler.ast,
                    Some(&output.handler_span),
                    job,
                ),
                has_event_param: true,
                source_span: SourceSpan::new(output.source_span.clone()),
            },
            ParsedEventType::Animation => create_animation_listener_op(
                xref,
                &output.name,
                &output.handler.ast,
                Some(&output.handler_span),
                SourceSpan::new(output.source_span.clone()),
                job,
            ),
            ParsedEventType::Regular | ParsedEventType::LegacyAnimation => {
                create_listener_op(xref, output, job)
            }
        };
        job.get_view_mut(unit_xref).unwrap().create.push_back(op);
    }

    // If any of the bindings on this element have an i18n message, then an i18n attrs
    // configuration op is also required. (Upstream's check, `bindings.some(...) !== null`, is
    // always true; `removeUnusedI18nAttributesOps` removes the unneeded ones.)
    let i18n_attributes_xref = job.allocate_xref_id();
    job.get_view_mut(unit_xref)
        .unwrap()
        .create
        .push_back(CreateOp::I18nAttributes {
            xref: i18n_attributes_xref,
            target: xref,
            config_const_index: 0,
        });
}

/// Upstream `ir.createListenerOp` for an element or template output: a legacy animation
/// listener keeps its trigger name and phase, which the naming phase combines.
fn create_listener_op(
    target: XrefId,
    output: &t::BoundEvent,
    job: &mut ComponentCompilationJob,
) -> CreateOp {
    let is_legacy_animation_listener = output.type_ == ParsedEventType::LegacyAnimation;
    CreateOp::Listener {
        target,
        name: output.name.clone(),
        handler_name: String::new(),
        handler_ops: make_listener_handler_ops_with_span(
            &output.handler.ast,
            Some(&output.handler_span),
            job,
        ),
        // Set by `resolve_dollar_event`.
        has_event_param: false,
        event_target: output.target.clone(),
        is_legacy_animation_listener,
        legacy_animation_phase: if is_legacy_animation_listener {
            output.phase.clone()
        } else {
            None
        },
        source_span: SourceSpan::new(output.source_span.clone()),
    }
}

/// Upstream `ir.createAnimationListenerOp`: the listener of an `(animate.enter)` /
/// `(animate.leave)` output.
pub(crate) fn create_animation_listener_op(
    target: XrefId,
    name: &str,
    handler: &AST,
    handler_span: Option<&ParseSourceSpan>,
    source_span: SourceSpan,
    job: &mut ComponentCompilationJob,
) -> CreateOp {
    let handler_ops = make_listener_handler_ops_with_span(handler, handler_span, job);
    if name.ends_with("enter") {
        CreateOp::AnimateEnterListener {
            target,
            name: name.to_string(),
            handler_name: String::new(),
            handler_ops,
            has_event_param: false,
            source_span,
        }
    } else {
        CreateOp::AnimateLeaveListener {
            target,
            name: name.to_string(),
            handler_name: String::new(),
            handler_ops,
            has_event_param: false,
            source_span,
        }
    }
}

/// What upstream `createTemplateBinding` returns for a binding: an IR binding op, an extracted
/// attribute, or `None` if the binding should be skipped.
enum TemplateBinding {
    Binding(UpdateOp),
    ExtractedAttribute(CreateOp),
}

/// Process all of the bindings on a template in the template AST and convert them to their IR
/// representation (upstream `ingestTemplateBindings`).
fn ingest_template_bindings(
    unit_xref: XrefId,
    xref: XrefId,
    template: &t::Template,
    template_kind: Option<TemplateKind>,
    job: &mut ComponentCompilationJob,
) {
    let mut bindings: Vec<Option<TemplateBinding>> = Vec::new();
    for attr in &template.template_attrs {
        match attr {
            t::TemplateAttr::Text(attr) => {
                let security_context = dom_security_context(NG_TEMPLATE_TAG_NAME, &attr.name, true);
                bindings.push(create_template_binding(
                    job,
                    xref,
                    BindingType::Attribute,
                    &attr.name,
                    BindingValue::Text(&attr.value),
                    None,
                    security_context,
                    true,
                    template_kind,
                    as_message(attr.i18n.as_ref()),
                    SourceSpan::new(attr.source_span.clone()),
                ));
            }
            t::TemplateAttr::Bound(attr) => {
                bindings.push(create_template_binding(
                    job,
                    xref,
                    attr.type_,
                    &attr.name,
                    BindingValue::Ast(&attr.value.ast),
                    attr.unit.clone(),
                    attr.security_context,
                    true,
                    template_kind,
                    as_message(attr.i18n.as_ref()),
                    SourceSpan::new(attr.source_span.clone()),
                ));
            }
        }
    }

    for attr in &template.attributes {
        // Attribute literal bindings, such as `attr.foo="bar"`.
        let security_context = dom_security_context(NG_TEMPLATE_TAG_NAME, &attr.name, true);
        bindings.push(create_template_binding(
            job,
            xref,
            BindingType::Attribute,
            &attr.name,
            BindingValue::Text(&attr.value),
            None,
            security_context,
            false,
            template_kind,
            as_message(attr.i18n.as_ref()),
            SourceSpan::new(attr.source_span.clone()),
        ));
    }

    for input in &template.inputs {
        // Dynamic bindings (both attribute and property bindings).
        bindings.push(create_template_binding(
            job,
            xref,
            input.type_,
            &input.name,
            BindingValue::Ast(&input.value.ast),
            input.unit.clone(),
            input.security_context,
            false,
            template_kind,
            as_message(input.i18n.as_ref()),
            SourceSpan::new(input.source_span.clone()),
        ));
    }

    let unit = job.get_view_mut(unit_xref).unwrap();
    let mut update_ops = Vec::new();
    for binding in bindings.into_iter().flatten() {
        match binding {
            TemplateBinding::ExtractedAttribute(op) => {
                unit.create.push_back(op);
            }
            TemplateBinding::Binding(op) => update_ops.push(op),
        }
    }
    for op in update_ops {
        unit.update.push_back(op);
    }

    for output in &template.outputs {
        if output.type_ == ParsedEventType::LegacyAnimation && output.phase.is_none() {
            panic!("Animation listener should have a phase");
        }

        if template_kind == Some(TemplateKind::NgTemplate) {
            let op = if output.type_ == ParsedEventType::TwoWay {
                CreateOp::TwoWayListener {
                    target: xref,
                    name: output.name.clone(),
                    handler_name: String::new(),
                    handler_ops: make_two_way_listener_handler_ops(
                        &output.handler.ast,
                        Some(&output.handler_span),
                        job,
                    ),
                    has_event_param: true,
                    source_span: SourceSpan::new(output.source_span.clone()),
                }
            } else {
                create_listener_op(xref, output, job)
            };
            job.get_view_mut(unit_xref).unwrap().create.push_back(op);
        }
        if template_kind == Some(TemplateKind::Structural)
            && output.type_ != ParsedEventType::LegacyAnimation
        {
            // Animation bindings are excluded from the structural template's const array.
            let security_context = dom_security_context(NG_TEMPLATE_TAG_NAME, &output.name, false);
            job.get_view_mut(unit_xref)
                .unwrap()
                .create
                .push_back(ExtractedAttribute::create(
                    xref,
                    BindingKind::Property,
                    None,
                    output.name.clone(),
                    None,
                    None,
                    None,
                    vec![security_context],
                ));
        }
    }

    // TODO: Perhaps we could do this in a phase? (It likely wouldn't change the slot indices.)
    let i18n_attributes_xref = job.allocate_xref_id();
    job.get_view_mut(unit_xref)
        .unwrap()
        .create
        .push_back(CreateOp::I18nAttributes {
            xref: i18n_attributes_xref,
            target: xref,
            config_const_index: 0,
        });
}

/// Helper to ingest an individual binding on a template, either an explicit `ng-template`, or an
/// implicit template created via structural directive (upstream `createTemplateBinding`).
///
/// Bindings on templates are *extremely* tricky. Some of this behavior is intuitively incorrect
/// (see upstream for the details of each case).
#[allow(clippy::too_many_arguments)]
fn create_template_binding(
    job: &mut ComponentCompilationJob,
    xref: XrefId,
    binding_type: BindingType,
    name: &str,
    value: BindingValue<'_>,
    unit: Option<String>,
    security_context: SecurityContext,
    is_structural_template_attribute: bool,
    template_kind: Option<TemplateKind>,
    i18n_message: Option<Arc<Message>>,
    source_span: SourceSpan,
) -> Option<TemplateBinding> {
    let is_text_binding = matches!(value, BindingValue::Text(_));
    // If this is a structural template, then several kinds of bindings should not result in an
    // update instruction.
    if template_kind == Some(TemplateKind::Structural) {
        if !is_structural_template_attribute {
            match binding_type {
                BindingType::Property | BindingType::Class | BindingType::Style => {
                    // Because this binding doesn't really target the ng-template, it must be a
                    // binding on an inner node of a structural template. We can't skip it
                    // entirely, because we still need it on the ng-template's consts (e.g. for
                    // the purposes of directive matching). However, we should not generate an
                    // update instruction for it.
                    return Some(TemplateBinding::ExtractedAttribute(
                        ExtractedAttribute::create(
                            xref,
                            BindingKind::Property,
                            None,
                            name,
                            None,
                            None,
                            i18n_message,
                            vec![security_context],
                        ),
                    ));
                }
                BindingType::TwoWay => {
                    return Some(TemplateBinding::ExtractedAttribute(
                        ExtractedAttribute::create(
                            xref,
                            BindingKind::TwoWayProperty,
                            None,
                            name,
                            None,
                            None,
                            i18n_message,
                            vec![security_context],
                        ),
                    ));
                }
                _ => {}
            }
        }

        if !is_text_binding
            && matches!(
                binding_type,
                BindingType::Attribute | BindingType::LegacyAnimation | BindingType::Animation
            )
        {
            // Again, this binding doesn't really target the ng-template; it actually targets the
            // element inside the structural template. In the case of non-text attribute or
            // animation bindings, the binding doesn't even show up on the ng-template const
            // array, so we just skip it entirely.
            return None;
        }
    }

    let mut kind = binding_kind(binding_type);

    if template_kind == Some(TemplateKind::NgTemplate) {
        // We know we are dealing with bindings directly on an explicit ng-template. Static
        // attribute bindings should be collected into the const array as k/v pairs. Property
        // bindings should result in a `property` instruction, and `AttributeMarker.Bindings`
        // const entries.
        //
        // The difficulty is with dynamic attribute, style, and class bindings. These don't really
        // make sense on an `ng-template` and should probably be parser errors. However,
        // TemplateDefinitionBuilder generates `property` instructions for them, and so we do that
        // as well.
        if matches!(binding_type, BindingType::Class | BindingType::Style)
            || (binding_type == BindingType::Attribute && !is_text_binding)
        {
            // TODO: These cases should be parse errors.
            kind = BindingKind::Property;
        }
    }

    let expression = convert_ast_with_interpolation(job, value);
    Some(TemplateBinding::Binding(BindingOp::create_with_span(
        xref,
        kind,
        name,
        expression,
        unit,
        vec![security_context],
        is_text_binding,
        is_structural_template_attribute,
        template_kind,
        i18n_message,
        source_span,
    )))
}

/// Upstream `ingestReferences`: the local references of an element or template.
fn ingest_references(references: &[t::Reference]) -> Vec<(String, String)> {
    references
        .iter()
        .map(|r| (r.name.clone(), r.value.clone()))
        .collect()
}

/// Records the i18n placeholder (a `TagPlaceholder` or `BlockPlaceholder`) of an element,
/// projection or view inside an i18n block.
fn record_i18n_placeholder(
    job: &mut ComponentCompilationJob,
    xref: XrefId,
    meta: Option<&I18nMeta>,
) {
    let Some(placeholder) = meta.and_then(crate::ir::I18nPlaceholderRef::from_meta) else {
        return;
    };
    job.i18n_placeholders.insert(xref, placeholder);
}

/// Upstream `makeListenerHandlerOps`: each expression of the action becomes a statement, and the
/// last one is returned.
pub(crate) fn make_listener_handler_ops(
    handler: &AST,
    job: &mut ComponentCompilationJob,
) -> OpArena<UpdateOp> {
    make_listener_handler_ops_with_span(handler, None, job)
}

pub(crate) fn make_listener_handler_ops_with_span(
    handler: &AST,
    handler_span: Option<&ParseSourceSpan>,
    job: &mut ComponentCompilationJob,
) -> OpArena<UpdateOp> {
    let handler_exprs: Vec<&AST> = match handler {
        AST::Chain(chain) => chain.expressions.iter().collect(),
        other => vec![other],
    };
    if handler_exprs.is_empty() {
        panic!("Expected listener to have non-empty expression list.");
    }
    let mut expressions: Vec<OutputExpr> = handler_exprs
        .into_iter()
        .map(|e| convert_ast_with_span(e, job, handler_span))
        .collect();
    let return_expr = expressions.pop().unwrap();
    let mut handler_ops = OpArena::new();
    for expr in expressions {
        handler_ops.push_back(UpdateOp::Statement(OutputStmt::expression(expr)));
    }
    handler_ops.push_back(UpdateOp::Statement(OutputStmt::return_expr(return_expr)));
    handler_ops
}

/// Upstream `makeTwoWayListenerHandlerOps`: the handler sets the bound target to `$event` and
/// returns `$event`.
fn make_two_way_listener_handler_ops(
    handler: &AST,
    handler_span: Option<&ParseSourceSpan>,
    job: &mut ComponentCompilationJob,
) -> OpArena<UpdateOp> {
    let handler = match handler {
        AST::Chain(chain) if chain.expressions.len() == 1 => &chain.expressions[0],
        // This is validated during parsing already, but we do it here just in case.
        AST::Chain(_) => panic!("Expected two-way listener to have a single expression."),
        other => other,
    };
    let handler_expr = convert_ast_with_span(handler, job, handler_span);
    let event_reference = OutputExpr::lexical_read("$event");
    let two_way_set_expr = OutputExpr::TwoWayBindingSet {
        target: Box::new(handler_expr),
        value: Box::new(event_reference.clone()),
    };
    let mut handler_ops = OpArena::new();
    handler_ops.push_back(UpdateOp::Statement(OutputStmt::expression(
        two_way_set_expr,
    )));
    handler_ops.push_back(UpdateOp::Statement(OutputStmt::return_expr(
        event_reference,
    )));
    handler_ops
}

/// Ingest a content node from the AST into the given view (upstream `ingestContent`).
fn ingest_content(unit_xref: XrefId, content: &t::Content, job: &mut ComponentCompilationJob) {
    if let Some(meta) = &content.i18n {
        if meta.as_tag_placeholder().is_none() {
            panic!(
                "Unhandled i18n metadata type for element: {}",
                i18n_meta_kind(meta)
            );
        }
    }

    // Don't capture default content that's only made up of empty text nodes and comments.
    // Note that we process the default content before the projection in order to match the
    // insertion order at runtime.
    let fallback_view = content
        .children
        .iter()
        .any(|child| match child {
            t::Node::Comment(_) => false,
            t::Node::Text(text) => !text.value.trim().is_empty(),
            _ => true,
        })
        .then(|| {
            let fallback_view = job.allocate_view(Some(unit_xref), ViewKind::ProjectionFallback);
            ingest_nodes(fallback_view, &content.children, job);
            fallback_view
        });

    // The selectors of the projections, for `ngContentSelectors`.
    job.content_selectors.push(content.selector.clone());

    let id = job.allocate_xref_id();
    record_i18n_placeholder(job, id, content.i18n.as_ref());
    for attr in &content.attributes {
        // `t.Content.name` is always `ng-content`.
        let security_context = dom_security_context(NG_CONTENT_TAG_NAME, &attr.name, true);
        let op = BindingOp::create_with_span(
            id,
            BindingKind::Attribute,
            attr.name.clone(),
            OutputExpr::single_quote_string(attr.value.clone()),
            None,
            vec![security_context],
            true,
            false,
            None,
            as_message(attr.i18n.as_ref()),
            SourceSpan::new(attr.source_span.clone()),
        );
        job.get_view_mut(unit_xref).unwrap().update.push_back(op);
    }
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::Projection {
        xref: id,
        slot: 0,
        selector: content.selector.clone(),
        attributes: None,
        selector_index: 0,
        fallback_view_xref: fallback_view,
        source_span: SourceSpan::new(content.source_span.clone()),
    });
}

/// Ingest a literal text node from the AST into the given view (upstream `ingestText`).
fn ingest_text(
    unit_xref: XrefId,
    text: &t::Text,
    icu_placeholder: Option<String>,
    job: &mut ComponentCompilationJob,
) {
    let xref = job.allocate_xref_id();
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::Text {
        xref,
        initial_value: text.value.clone(),
        icu_placeholder,
        source_span: SourceSpan::new(text.source_span.clone()),
    });
}

/// Ingest an interpolated text node from the AST into the given view (upstream
/// `ingestBoundText`).
fn ingest_bound_text(
    unit_xref: XrefId,
    text: &t::BoundText,
    icu_placeholder: Option<String>,
    job: &mut ComponentCompilationJob,
) {
    let AST::Interpolation(value) = &text.value.ast else {
        panic!("AssertionError: expected Interpolation for BoundText node");
    };
    if let Some(meta) = &text.i18n {
        if meta.as_container().is_none() {
            panic!(
                "Unhandled i18n metadata type for text interpolation: {}",
                i18n_meta_kind(meta)
            );
        }
    }

    let i18n_placeholders: Vec<String> = text
        .i18n
        .as_ref()
        .and_then(|m| m.as_container())
        .map(|container| {
            container
                .children
                .iter()
                .filter_map(|n| match n {
                    ng_template_parser::i18n::Node::Placeholder(ph) => Some(ph.name.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    if !i18n_placeholders.is_empty() && i18n_placeholders.len() != value.expressions.len() {
        panic!(
            "Unexpected number of i18n placeholders ({}) for BoundText with {} expressions",
            value.expressions.len(),
            value.expressions.len()
        );
    }

    let text_xref = job.allocate_xref_id();
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::Text {
        xref: text_xref,
        initial_value: String::new(),
        icu_placeholder,
        source_span: SourceSpan::new(text.source_span.clone()),
    });
    let expressions = value
        .expressions
        .iter()
        .map(|e| convert_ast(e, job))
        .collect();
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.update.push_back(UpdateOp::InterpolateText {
        target: text_xref,
        strings: value.strings.clone(),
        expressions,
        i18n_placeholders,
        source_span: SourceSpan::new(text.source_span.clone()),
    });
}

/// Ingest an `@if` block into the given view (upstream `ingestIfBlock`).
fn ingest_if_block(unit_xref: XrefId, if_block: &t::IfBlock, job: &mut ComponentCompilationJob) {
    let mut first_xref = None;
    let mut conditions = Vec::with_capacity(if_block.branches.len());
    for (i, if_case) in if_block.branches.iter().enumerate() {
        let c_view = job.allocate_view(Some(unit_xref), ViewKind::Conditional);
        let tag_name =
            ingest_control_flow_insertion_point(unit_xref, c_view, &if_case.children, job);

        if let Some(alias) = &if_case.expression_alias {
            job.get_view_mut(c_view)
                .unwrap()
                .set_context_variable(alias.name.clone(), ContextVariableValue::CtxRef);
        }

        if let Some(meta) = &if_case.i18n {
            if meta.as_block_placeholder().is_none() {
                panic!(
                    "Unhandled i18n metadata type for if block: {}",
                    i18n_meta_kind(meta)
                );
            }
        }
        record_i18n_placeholder(job, c_view, if_case.i18n.as_ref());

        let unit = job.get_view_mut(unit_xref).unwrap();
        unit.create.push_back(if i == 0 {
            CreateOp::ConditionalCreate {
                xref: c_view,
                view_xref: c_view,
                tag: tag_name,
                const_index: None,
                source_span: SourceSpan::new(if_case.source_span.clone()),
            }
        } else {
            CreateOp::ConditionalBranchCreate {
                xref: c_view,
                view_xref: c_view,
                tag: tag_name,
                const_index: None,
                boundary_error: None,
                source_span: SourceSpan::new(if_case.source_span.clone()),
            }
        });
        first_xref.get_or_insert(c_view);

        let case_expr = if_case
            .expression
            .as_ref()
            .map(|expression| convert_ast(&expression.ast, job));
        conditions.push(ConditionalCase {
            expr: case_expr,
            target: c_view,
            alias: if_case.expression_alias.as_ref().map(|a| a.name.clone()),
        });
        ingest_nodes(c_view, &if_case.children, job);
    }
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.update.push_back(UpdateOp::Conditional {
        target: first_xref.unwrap_or(unit_xref),
        test: None,
        conditions,
        processed: None,
        context_value: None,
        source_span: SourceSpan::new(if_block.source_span.clone()),
    });
}

/// Ingest an `@boundary` block into the given view (upstream `ingestBoundaryBlock`): a
/// `BoundaryCreate` op followed by one `ConditionalBranchCreate` per view (the primary view, then
/// each `@error` view, which plays the part of upstream's `BoundaryErrorCreate`), plus a `Boundary`
/// update op that selects the view to render.
fn ingest_boundary_block(
    unit_xref: XrefId,
    boundary_block: &t::BoundaryBlock,
    job: &mut ComponentCompilationJob,
) {
    // 1. Process primary block first to get its view xref for BoundaryCreateOp
    let primary_view = job.allocate_view(Some(unit_xref), ViewKind::BoundaryPrimary);
    // Angular currently passes no i18n placeholder for boundary views; recording the blocks'
    // placeholders lets boundaries inside i18n blocks contribute their views to the message.
    record_i18n_placeholder(job, primary_view, boundary_block.i18n.as_ref());
    let primary_tag_name =
        ingest_control_flow_insertion_point(unit_xref, primary_view, &boundary_block.children, job);

    // Create BoundaryCreateOp for the container itself, using the primary view xref!
    let boundary_xref = job.allocate_xref_id();
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::BoundaryCreate {
        xref: boundary_xref,
    });
    unit.create.push_back(CreateOp::ConditionalBranchCreate {
        xref: primary_view,
        view_xref: primary_view,
        tag: primary_tag_name,
        const_index: None,
        boundary_error: None,
        source_span: SourceSpan::new(boundary_block.source_span.clone()),
    });

    let mut conditions = Vec::with_capacity(boundary_block.error_blocks.len());

    // 2. Process @error blocks (fallbacks)
    for error_block in &boundary_block.error_blocks {
        let error_view = job.allocate_view(Some(unit_xref), ViewKind::BoundaryError);
        record_i18n_placeholder(job, error_view, error_block.i18n.as_ref());

        // Create branch creation operation
        let context_variables: Vec<(String, String)> = error_block
            .context_variables
            .iter()
            .map(|v| (v.name.clone(), v.value.clone()))
            .collect();
        let unit = job.get_view_mut(unit_xref).unwrap();
        unit.create.push_back(CreateOp::ConditionalBranchCreate {
            xref: error_view,
            view_xref: error_view,
            tag: None,
            const_index: None,
            boundary_error: Some(BoundaryErrorInfo {
                boundary: boundary_xref,
                context_variables: context_variables.clone(),
            }),
            source_span: SourceSpan::new(error_block.source_span.clone()),
        });

        // Expression case
        let case_expr = error_block
            .expression
            .as_ref()
            .map(|expression| convert_ast(expression, job));
        conditions.push(BoundaryErrorCondition {
            expr: case_expr,
            target: error_view,
        });

        for (name, value) in &context_variables {
            let alias = job.variables.add(SemanticVariable::alias(
                name.clone(),
                OutputExpr::read_prop(OutputExpr::context(error_view), value),
            ));
            job.get_view_mut(error_view).unwrap().aliases.push(alias);
        }
        ingest_nodes(error_view, &error_block.children, job);
    }

    ingest_nodes(primary_view, &boundary_block.children, job);

    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.update.push_back(UpdateOp::Boundary {
        target: boundary_xref,
        primary: primary_view,
        conditions,
        processed_expr: None,
    });
}

/// Ingest an `@switch` block into the given view (upstream `ingestSwitchBlock`).
fn ingest_switch_block(
    unit_xref: XrefId,
    switch_block: &t::SwitchBlock,
    job: &mut ComponentCompilationJob,
) {
    // Don't ingest empty switches since they won't render anything.
    if switch_block.groups.is_empty() {
        return;
    }

    let mut first_xref = None;
    let mut conditions = Vec::new();
    for (i, switch_case_group) in switch_block.groups.iter().enumerate() {
        let c_view = job.allocate_view(Some(unit_xref), ViewKind::Case);
        let tag_name = ingest_control_flow_insertion_point(
            unit_xref,
            c_view,
            &switch_case_group.children,
            job,
        );
        if let Some(meta) = &switch_case_group.i18n {
            if meta.as_block_placeholder().is_none() {
                panic!(
                    "Unhandled i18n metadata type for switch block: {}",
                    i18n_meta_kind(meta)
                );
            }
        }
        record_i18n_placeholder(job, c_view, switch_case_group.i18n.as_ref());

        let unit = job.get_view_mut(unit_xref).unwrap();
        unit.create.push_back(if i == 0 {
            CreateOp::ConditionalCreate {
                xref: c_view,
                view_xref: c_view,
                tag: tag_name,
                const_index: None,
                source_span: SourceSpan::new(switch_case_group.source_span.clone()),
            }
        } else {
            CreateOp::ConditionalBranchCreate {
                xref: c_view,
                view_xref: c_view,
                tag: tag_name,
                const_index: None,
                boundary_error: None,
                source_span: SourceSpan::new(switch_case_group.source_span.clone()),
            }
        });
        first_xref.get_or_insert(c_view);

        for switch_case in &switch_case_group.cases {
            let case_expr = switch_case.expression.as_ref().map(|expression| {
                convert_ast_with_span(&expression.ast, job, Some(&switch_block.start_source_span))
            });
            conditions.push(ConditionalCase {
                expr: case_expr,
                target: c_view,
                alias: None,
            });
        }
        ingest_nodes(c_view, &switch_case_group.children, job);
    }
    let test = convert_ast(&switch_block.expression.ast, job);
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.update.push_back(UpdateOp::Conditional {
        target: first_xref.unwrap_or(unit_xref),
        test: Some(test),
        conditions,
        processed: None,
        context_value: None,
        source_span: SourceSpan::new(switch_block.source_span.clone()),
    });
}

/// Upstream `ingestDeferView`: allocates and ingests a secondary view of a `@defer` block.
fn ingest_defer_view(
    unit_xref: XrefId,
    kind: ViewKind,
    i18n_meta: Option<&I18nMeta>,
    children: &[t::Node],
    job: &mut ComponentCompilationJob,
) -> XrefId {
    if let Some(meta) = i18n_meta {
        if meta.as_block_placeholder().is_none() {
            panic!("Unhandled i18n metadata type for defer block");
        }
    }
    let secondary_view = job.allocate_view(Some(unit_xref), kind);
    record_i18n_placeholder(job, secondary_view, i18n_meta);
    ingest_nodes(secondary_view, children, job);
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create
        .push_back(CreateOp::dom_template(secondary_view));
    secondary_view
}

/// Upstream `ingestDeferBlock`.
fn ingest_defer_block(
    unit_xref: XrefId,
    defer_block: &t::DeferredBlock,
    job: &mut ComponentCompilationJob,
) {
    // Upstream asserts that every block has an entry under `PerBlock`; a block without one is
    // emitted without a dependency function.
    let own_resolver_fn = match &job.defer_meta {
        crate::compilation::DeferMetadata::PerBlock { blocks } => {
            let span = crate::compilation::defer_block_key(defer_block);
            blocks
                .iter()
                .find(|(block_span, _)| *block_span == span)
                .and_then(|(_, resolver_fn)| resolver_fn.clone())
        }
        crate::compilation::DeferMetadata::PerComponent { .. } => None,
    };

    // Generate the defer main view and all secondary views.
    let main = ingest_defer_view(
        unit_xref,
        ViewKind::Defer,
        defer_block.i18n.as_ref(),
        &defer_block.children,
        job,
    );
    let loading = defer_block.loading.as_ref().map(|loading| {
        ingest_defer_view(
            unit_xref,
            ViewKind::DeferLoading,
            loading.i18n.as_ref(),
            &loading.children,
            job,
        )
    });
    let placeholder = defer_block.placeholder.as_ref().map(|placeholder| {
        ingest_defer_view(
            unit_xref,
            ViewKind::DeferPlaceholder,
            placeholder.i18n.as_ref(),
            &placeholder.children,
            job,
        )
    });
    let error = defer_block.error.as_ref().map(|error| {
        ingest_defer_view(
            unit_xref,
            ViewKind::DeferError,
            error.i18n.as_ref(),
            &error.children,
            job,
        )
    });

    // Create the main defer op, and ops for all secondary views.
    let defer_xref = job.allocate_xref_id();
    let loading_minimum_time = defer_block
        .loading
        .as_ref()
        .and_then(|l| l.minimum_time)
        .map(|time| time as u64);
    let loading_after_time = defer_block
        .loading
        .as_ref()
        .and_then(|l| l.after_time)
        .map(|time| time as u64);
    let loading_timing = (loading_after_time.is_some() || loading_minimum_time.is_some())
        .then_some((loading_after_time, loading_minimum_time));
    let placeholder_minimum = defer_block
        .placeholder
        .as_ref()
        .and_then(|p| p.minimum_time)
        .map(|time| time as u64);
    let resolver_fn = job.all_deferrable_deps_fn.clone();
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::Defer {
        xref: defer_xref,
        main_view_xref: main,
        loading_view_xref: loading,
        placeholder_view_xref: placeholder,
        error_view_xref: error,
        slot: 0,
        main_slot: 0,
        loading_slot: None,
        placeholder_slot: None,
        error_slot: None,
        own_resolver_fn,
        resolver_fn,
        loading_config_index: None,
        placeholder_config_index: None,
        enable_timer_scheduling: false,
        flags: calc_defer_block_flags(defer_block),
        loading_timing,
        placeholder_minimum,
    });

    // Configure all defer `on` conditions.
    let mut defer_on_ops: Vec<CreateOp> = Vec::new();
    let mut defer_when_ops: Vec<UpdateOp> = Vec::new();

    // Ingest the hydrate triggers first since they set up all the other triggers during SSR.
    ingest_defer_triggers(
        DeferOpModifierKind::Hydrate,
        &defer_block.hydrate_triggers,
        &mut defer_on_ops,
        &mut defer_when_ops,
        defer_xref,
        job,
    );
    ingest_defer_triggers(
        DeferOpModifierKind::None,
        &defer_block.triggers,
        &mut defer_on_ops,
        &mut defer_when_ops,
        defer_xref,
        job,
    );
    ingest_defer_triggers(
        DeferOpModifierKind::Prefetch,
        &defer_block.prefetch_triggers,
        &mut defer_on_ops,
        &mut defer_when_ops,
        defer_xref,
        job,
    );

    // If no (non-prefetching or hydrating) defer triggers were provided, default to `idle`.
    let has_concrete_trigger = defer_on_ops.iter().any(|op| {
        matches!(
            op,
            CreateOp::DeferOnIdle { .. }
                | CreateOp::DeferOnImmediate
                | CreateOp::DeferOnTimer { .. }
                | CreateOp::DeferOnHover { .. }
                | CreateOp::DeferOnInteraction { .. }
                | CreateOp::DeferOnViewport { .. }
                | CreateOp::DeferOnNever
        )
    }) || defer_when_ops
        .iter()
        .any(|op| matches!(op, UpdateOp::DeferWhen { .. }));
    if !has_concrete_trigger {
        defer_on_ops.push(CreateOp::DeferOnIdle { delay: None });
    }

    let unit = job.get_view_mut(unit_xref).unwrap();
    for op in defer_on_ops {
        unit.create.push_back(op);
    }
    for op in defer_when_ops {
        unit.update.push_back(op);
    }
}

/// Upstream `calcDeferBlockFlags`: `TDeferDetailsFlags.HasHydrateTriggers` (1) when the block has
/// hydrate triggers.
fn calc_defer_block_flags(defer_block_details: &t::DeferredBlock) -> Option<u32> {
    (!defer_block_details.hydrate_triggers.is_empty()).then_some(1)
}

/// Upstream `DeferOpModifierKind`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DeferOpModifierKind {
    None,
    Prefetch,
    Hydrate,
}

/// Upstream `ingestDeferTriggers`: the triggers of each kind, in a fixed order.
fn ingest_defer_triggers(
    modifier: DeferOpModifierKind,
    triggers: &t::DeferredBlockTriggers,
    on_ops: &mut Vec<CreateOp>,
    when_ops: &mut Vec<UpdateOp>,
    defer_xref: XrefId,
    job: &mut ComponentCompilationJob,
) {
    use t::DeferredTriggerKind as Kind;
    if let Some(t::DeferredTrigger::Idle(idle)) = triggers.get(Kind::Idle) {
        let delay = idle.timeout.map(|timeout| timeout as u64);
        on_ops.push(match modifier {
            DeferOpModifierKind::None => CreateOp::DeferOnIdle { delay },
            DeferOpModifierKind::Prefetch => CreateOp::DeferPrefetchOnIdle { delay },
            DeferOpModifierKind::Hydrate => CreateOp::DeferHydrateOnIdle { delay },
        });
    }
    if triggers.has(Kind::Immediate) {
        on_ops.push(match modifier {
            DeferOpModifierKind::None => CreateOp::DeferOnImmediate,
            DeferOpModifierKind::Prefetch => CreateOp::DeferPrefetchOnImmediate,
            DeferOpModifierKind::Hydrate => CreateOp::DeferHydrateOnImmediate,
        });
    }
    if let Some(t::DeferredTrigger::Timer(timer)) = triggers.get(Kind::Timer) {
        let delay = timer.delay as u64;
        on_ops.push(match modifier {
            DeferOpModifierKind::None => CreateOp::DeferOnTimer { delay },
            DeferOpModifierKind::Prefetch => CreateOp::DeferPrefetchOnTimer { delay },
            DeferOpModifierKind::Hydrate => CreateOp::DeferHydrateOnTimer { delay },
        });
    }
    if let Some(t::DeferredTrigger::Hover(hover)) = triggers.get(Kind::Hover) {
        let target_name = hover.reference.clone();
        on_ops.push(match modifier {
            DeferOpModifierKind::None => CreateOp::DeferOnHover {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
            },
            DeferOpModifierKind::Prefetch => CreateOp::DeferPrefetchOnHover {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
            },
            DeferOpModifierKind::Hydrate => CreateOp::DeferHydrateOnHover {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
            },
        });
    }
    if let Some(t::DeferredTrigger::Interaction(interaction)) = triggers.get(Kind::Interaction) {
        let target_name = interaction.reference.clone();
        on_ops.push(match modifier {
            DeferOpModifierKind::None => CreateOp::DeferOnInteraction {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
            },
            DeferOpModifierKind::Prefetch => CreateOp::DeferPrefetchOnInteraction {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
            },
            DeferOpModifierKind::Hydrate => CreateOp::DeferHydrateOnInteraction {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
            },
        });
    }
    if let Some(t::DeferredTrigger::Viewport(viewport)) = triggers.get(Kind::Viewport) {
        let target_name = viewport.reference.clone();
        let options = viewport.options.as_ref().map(|options| {
            convert_ast_with_span(
                &AST::LiteralMap(options.clone()),
                job,
                Some(&viewport.base.source_span),
            )
        });
        on_ops.push(match modifier {
            DeferOpModifierKind::None => CreateOp::DeferOnViewport {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
                options,
            },
            DeferOpModifierKind::Prefetch => CreateOp::DeferPrefetchOnViewport {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
                options,
            },
            DeferOpModifierKind::Hydrate => CreateOp::DeferHydrateOnViewport {
                target_name,
                target_xref: None,
                target_slot: None,
                walk_step: None,
                options,
            },
        });
    }
    if triggers.has(Kind::Never) {
        on_ops.push(match modifier {
            DeferOpModifierKind::None => CreateOp::DeferOnNever,
            DeferOpModifierKind::Prefetch => CreateOp::DeferPrefetchOnNever,
            DeferOpModifierKind::Hydrate => CreateOp::DeferHydrateNever,
        });
    }
    if let Some(t::DeferredTrigger::Bound(when)) = triggers.get(Kind::When) {
        if matches!(when.value.ast, AST::Interpolation(_)) {
            // TemplateDefinitionBuilder supports this case, but it's very strange to me. What
            // would it even mean?
            job.errors
                .push("Unexpected interpolation in defer block when trigger".to_string());
        } else {
            let expr = convert_ast_with_span(&when.value.ast, job, Some(&when.base.source_span));
            let source_span = SourceSpan::new(when.base.source_span.clone());
            when_ops.push(match modifier {
                DeferOpModifierKind::None => UpdateOp::DeferWhen {
                    target: defer_xref,
                    expr,
                    source_span,
                },
                DeferOpModifierKind::Prefetch => UpdateOp::DeferPrefetchWhen {
                    target: defer_xref,
                    expr,
                    source_span,
                },
                DeferOpModifierKind::Hydrate => UpdateOp::DeferHydrateWhen {
                    target: defer_xref,
                    expr,
                    source_span,
                },
            });
        }
    }
}

/// Ingests an ICU expression (upstream `ingestIcu`).
fn ingest_icu(unit_xref: XrefId, icu: &t::Icu, job: &mut ComponentCompilationJob) {
    // The ICU's message consists of a single ICU node (`isSingleI18nIcu`).
    let single_icu =
        icu.i18n
            .as_ref()
            .and_then(|m| m.as_message())
            .and_then(|message| match message.nodes.as_slice() {
                [ng_template_parser::i18n::Node::Icu(icu_node)] => Some((message, icu_node)),
                _ => None,
            });
    let Some((message, icu_node)) = single_icu else {
        panic!(
            "Unhandled i18n metadata type for ICU: {}",
            icu.i18n.as_ref().map_or("undefined", i18n_meta_kind)
        );
    };
    let xref = job.allocate_xref_id();
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::IcuStart {
        xref,
        message: message.clone(),
        message_placeholder: icu_node.name.clone().unwrap_or_default(),
        context: None,
    });
    enum IcuEntry<'a> {
        BoundText(&'a t::BoundText),
        Text(&'a t::Text),
    }
    let mut entries: ng_template_parser::i18n::JsMap<IcuEntry<'_>> =
        ng_template_parser::i18n::JsMap::new();
    for (placeholder, text) in &icu.vars {
        entries.insert(placeholder.clone(), IcuEntry::BoundText(text));
    }
    for (placeholder, text) in &icu.placeholders {
        let entry = match text {
            t::IcuPlaceholder::BoundText(text) => IcuEntry::BoundText(text),
            t::IcuPlaceholder::Text(text) => IcuEntry::Text(text),
        };
        entries.insert(placeholder.clone(), entry);
    }
    for (placeholder, entry) in entries.iter() {
        match entry {
            IcuEntry::BoundText(text) => {
                ingest_bound_text(unit_xref, text, Some(placeholder.clone()), job);
            }
            IcuEntry::Text(text) => {
                ingest_text(unit_xref, text, Some(placeholder.clone()), job);
            }
        }
    }
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::IcuEnd { xref });
}

/// Ingest an `@for` block into the given view (upstream `ingestForBlock`).
fn ingest_for_block(
    unit_xref: XrefId,
    for_block: &t::ForLoopBlock,
    job: &mut ComponentCompilationJob,
) {
    let repeater_view = job.allocate_view(Some(unit_xref), ViewKind::For);

    // We copy TemplateDefinitionBuilder's scheme of creating names for `$count` and `$index`
    // that are suffixed with special information, to disambiguate which level of nested loop
    // the below aliases refer to.
    let index_name = format!("ɵ$index_{}", repeater_view.0);
    let count_name = format!("ɵ$count_{}", repeater_view.0);
    let mut index_var_names: Vec<String> = Vec::new();

    // Set all the context variables and aliases available in the repeater.
    job.get_view_mut(repeater_view)
        .unwrap()
        .set_context_variable(
            for_block.item.name.clone(),
            ContextVariableValue::Property(for_block.item.value.clone()),
        );

    for variable in &for_block.context_variables {
        if variable.value == "$index" && !index_var_names.contains(&variable.name) {
            index_var_names.push(variable.name.clone());
        }
        if variable.name == "$index" {
            let view = job.get_view_mut(repeater_view).unwrap();
            view.set_context_variable(
                "$index",
                ContextVariableValue::Property(variable.value.clone()),
            );
            view.set_context_variable(
                index_name.clone(),
                ContextVariableValue::Property(variable.value.clone()),
            );
        } else if variable.name == "$count" {
            let view = job.get_view_mut(repeater_view).unwrap();
            view.set_context_variable(
                "$count",
                ContextVariableValue::Property(variable.value.clone()),
            );
            view.set_context_variable(
                count_name.clone(),
                ContextVariableValue::Property(variable.value.clone()),
            );
        } else {
            let alias = job.variables.add(SemanticVariable::alias(
                variable.name.clone(),
                get_computed_for_loop_variable_expression(variable, &index_name, &count_name),
            ));
            job.get_view_mut(repeater_view).unwrap().aliases.push(alias);
        }
    }

    let track = match &for_block.track_by {
        // `@for` without a `track` is invalid and it produces a parser error.
        // Put a placeholder here so we don't need to account for it throughout the pipeline.
        None => OutputExpr::variable("$index"),
        Some(track_by) => {
            let base = convert_source_span(track_by.span, Some(&for_block.source_span));
            convert_ast_with_span(&track_by.ast, job, base.as_ref())
        }
    };

    ingest_nodes(repeater_view, &for_block.children, job);

    let mut empty_view = None;
    let mut empty_tag_name = None;
    if let Some(empty) = &for_block.empty {
        let view = job.allocate_view(Some(unit_xref), ViewKind::ForEmpty);
        if let Some(meta) = &empty.i18n {
            if meta.as_block_placeholder().is_none() {
                panic!("AssertionError: Unhandled i18n metadata type or @empty");
            }
        }
        record_i18n_placeholder(job, view, empty.i18n.as_ref());
        ingest_nodes(view, &empty.children, job);
        empty_tag_name = ingest_control_flow_insertion_point(unit_xref, view, &empty.children, job);
        empty_view = Some(view);
    }

    if let Some(meta) = &for_block.i18n {
        if meta.as_block_placeholder().is_none() {
            panic!("AssertionError: Unhandled i18n metadata type or @for");
        }
    }
    record_i18n_placeholder(job, repeater_view, for_block.i18n.as_ref());

    let tag_name =
        ingest_control_flow_insertion_point(unit_xref, repeater_view, &for_block.children, job);
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::RepeaterCreate {
        xref: repeater_view,
        item_view_xref: repeater_view,
        empty_view_xref: empty_view,
        tag: tag_name,
        const_index: None,
        empty_tag: empty_tag_name,
        empty_const_index: None,
        track,
        track_by_ops: None,
        track_by_fn: None,
        var_names: RepeaterVarNames {
            index: index_var_names,
            implicit: for_block.item.name.clone(),
        },
        uses_component_instance: false,
        source_span: SourceSpan::new(for_block.source_span.clone()),
    });

    let expr_base = convert_source_span(for_block.expression.span, Some(&for_block.source_span));
    let expression = convert_ast_with_span(&for_block.expression.ast, job, expr_base.as_ref());
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.update.push_back(UpdateOp::Repeater {
        target: repeater_view,
        collection: expression,
        source_span: SourceSpan::new(for_block.source_span.clone()),
    });
}

/// Gets an expression that represents a variable in an `@for` loop (upstream
/// `getComputedForLoopVariableExpression`), from the loop-specific `$index` and `$count` names.
fn get_computed_for_loop_variable_expression(
    variable: &t::Variable,
    index_name: &str,
    count_name: &str,
) -> OutputExpr {
    let index = || OutputExpr::lexical_read(index_name);
    match variable.value.as_str() {
        "$index" => index(),
        "$count" => OutputExpr::lexical_read(count_name),
        "$first" => OutputExpr::binary(BinaryOperator::Identical, index(), OutputExpr::number(0.0)),
        "$last" => OutputExpr::binary(
            BinaryOperator::Identical,
            index(),
            OutputExpr::binary(
                BinaryOperator::Minus,
                OutputExpr::lexical_read(count_name),
                OutputExpr::number(1.0),
            ),
        ),
        "$even" => OutputExpr::binary(
            BinaryOperator::Identical,
            OutputExpr::binary(BinaryOperator::Modulo, index(), OutputExpr::number(2.0)),
            OutputExpr::number(0.0),
        ),
        "$odd" => OutputExpr::binary(
            BinaryOperator::NotIdentical,
            OutputExpr::binary(BinaryOperator::Modulo, index(), OutputExpr::number(2.0)),
            OutputExpr::number(0.0),
        ),
        other => panic!("AssertionError: unknown @for loop variable {other}"),
    }
}

/// Upstream `ingestLetDeclaration`.
fn ingest_let_declaration(
    unit_xref: XrefId,
    node: &t::LetDeclaration,
    job: &mut ComponentCompilationJob,
) {
    let target = job.allocate_xref_id();
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.create.push_back(CreateOp::DeclareLet {
        xref: target,
        declared_name: node.name.clone(),
        source_span: SourceSpan::new(node.source_span.clone()),
    });
    let value = convert_ast_with_span(&node.value.ast, job, Some(&node.value_span));
    let unit = job.get_view_mut(unit_xref).unwrap();
    unit.update.push_back(UpdateOp::StoreLet {
        target,
        declared_name: node.name.clone(),
        value,
        source_span: SourceSpan::new(node.source_span.clone()),
    });
}

/// Upstream `ingestControlFlowInsertionPoint`.
///
/// With the directive-based control flow users were able to conditionally project content using
/// the `*` syntax. E.g. `<div *ngIf="expr" projectMe></div>` will be projected into
/// `<ng-content select="[projectMe]"/>`, because the attributes and tag name from the `div` are
/// copied to the template via the template creation instruction. With `@if` and `@for` that is
/// not the case, because the conditional is placed *around* elements, rather than *on* them.
/// This function covers the most common case by doing the same copying when a control flow node
/// has *one and only one* root element or template node: the root's static attributes and the
/// names of its inputs are recorded for the view, and its tag name is returned.
fn ingest_control_flow_insertion_point(
    unit_xref: XrefId,
    xref: XrefId,
    children: &[t::Node],
    job: &mut ComponentCompilationJob,
) -> Option<String> {
    let mut root: Option<(&str, &[t::TextAttribute], &[t::BoundAttribute])> = None;

    for child in children {
        // Skip over comment nodes and @let declarations since
        // it doesn't matter where they end up in the DOM.
        if matches!(child, t::Node::Comment(_) | t::Node::LetDeclaration(_)) {
            continue;
        }

        // We can only infer the tag name/attributes if there's a single root node.
        if root.is_some() {
            return None;
        }

        // Root nodes can only elements or templates with a tag name (e.g. `<div *foo></div>`).
        match child {
            t::Node::Element(element) if !job.foreign_component_names.contains(&element.name) => {
                root = Some((&element.name, &element.attributes, &element.inputs));
            }
            t::Node::Template(tmpl) if tmpl.tag_name.is_some() => {
                root = Some((
                    tmpl.tag_name.as_deref().unwrap(),
                    &tmpl.attributes,
                    &tmpl.inputs,
                ));
            }
            _ => return None,
        }
    }

    // If we've found a single root node, its tag name and attributes can be
    // copied to the surrounding template to be used for content projection.
    let (raw_tag_name, attributes, inputs) = root?;
    // Collect the static attributes for content projection purposes.
    for attr in attributes {
        if !attr.name.starts_with(ANIMATE_PREFIX) {
            let security_context = dom_security_context(NG_TEMPLATE_TAG_NAME, &attr.name, true);
            let op = BindingOp::create(
                xref,
                BindingKind::Attribute,
                attr.name.clone(),
                OutputExpr::single_quote_string(attr.value.clone()),
                None,
                vec![security_context],
                true,
                false,
                None,
                as_message(attr.i18n.as_ref()),
            );
            job.get_view_mut(unit_xref).unwrap().update.push_back(op);
        }
    }

    // Also collect the inputs since they participate in content projection as well.
    // Note that TDB used to collect the outputs as well, but it wasn't passing them into
    // the template instruction. Here we just don't collect them.
    for attr in inputs {
        if !matches!(
            attr.type_,
            BindingType::LegacyAnimation | BindingType::Animation | BindingType::Attribute
        ) {
            let security_context = dom_security_context(NG_TEMPLATE_TAG_NAME, &attr.name, true);
            let op = ExtractedAttribute::create(
                xref,
                BindingKind::Property,
                None,
                attr.name.clone(),
                None,
                None,
                None,
                vec![security_context],
            );
            job.get_view_mut(unit_xref).unwrap().create.push_back(op);
        }
    }

    // Strip the namespace (e.g. `:svg:svg`), because content projection matches against the
    // plain tag name.
    let tag_name = split_ns_name_lenient(raw_tag_name).1;

    // Don't pass along `ng-template` tag name since it enables directive matching.
    (tag_name != NG_TEMPLATE_TAG_NAME).then(|| tag_name.to_string())
}

/// Creates an absolute `ParseSourceSpan` from a relative expression `ParseSpan` (upstream
/// `convertSourceSpan` in `ingest.ts`).
fn convert_source_span(
    span: ParseSpan,
    base_source_span: Option<&ParseSourceSpan>,
) -> Option<ParseSourceSpan> {
    let base = base_source_span?;
    let start = base.start.move_by(span.start as isize);
    let end = base.start.move_by(span.end as isize);
    let full_start = base.full_start.move_by(span.start as isize);
    Some(ParseSourceSpan::with_full_start(
        start, end, full_start, None,
    ))
}

/// Convert a template AST expression into an output AST expression (upstream `convertAst`).
pub fn convert_ast(expr: &AST, job: &mut ComponentCompilationJob) -> OutputExpr {
    convert_ast_with_span(expr, job, None)
}

/// Convert a template AST expression into an output AST expression, attaching source spans
/// relative to `base_source_span` on nodes mapped by `ExpressionTranslatorVisitor`.
pub fn convert_ast_with_span(
    expr: &AST,
    job: &mut ComponentCompilationJob,
    base_source_span: Option<&ParseSourceSpan>,
) -> OutputExpr {
    match expr {
        AST::PropertyRead(read) => {
            if read.receiver.is_implicit_receiver() {
                OutputExpr::lexical_read(read.name.clone())
            } else {
                OutputExpr::read_prop(
                    convert_ast_with_span(&read.receiver, job, base_source_span),
                    &read.name,
                )
            }
        }
        AST::Call(call) => {
            let receiver = convert_ast_with_span(&call.receiver, job, base_source_span);
            let args = call
                .args
                .iter()
                .map(|a| convert_ast_with_span(a, job, base_source_span))
                .collect();
            let span = SourceSpan::from_opt(convert_source_span(call.span, base_source_span));
            OutputExpr::call(receiver, args).with_span(span)
        }
        AST::LiteralPrimitive(literal) => {
            let expr = match &literal.value {
                LiteralValue::Null => OutputExpr::null(),
                LiteralValue::Undefined => OutputExpr::undefined(),
                LiteralValue::Boolean(b) => OutputExpr::bool(*b),
                LiteralValue::Number(n) => OutputExpr::number(*n),
                LiteralValue::String(s) => OutputExpr::single_quote_string(s.clone()),
            };
            let span = SourceSpan::from_opt(convert_source_span(literal.span, base_source_span));
            expr.with_span(span)
        }
        AST::Unary(unary) => OutputExpr::UnaryOperator(crate::output::UnaryOperatorExpr {
            op: unary_operator(&unary.operator),
            expr: Box::new(convert_ast_with_span(&unary.expr, job, base_source_span)),
            is_prefix: unary.is_prefix,
        }),
        AST::Binary(binary) => {
            let binary_op = match binary.operation.as_str() {
                "==" => BinaryOperator::Equals,
                "!=" => BinaryOperator::NotEquals,
                "===" => BinaryOperator::Identical,
                "!==" => BinaryOperator::NotIdentical,
                "-" => BinaryOperator::Minus,
                "+" => BinaryOperator::Plus,
                "/" => BinaryOperator::Divide,
                "*" => BinaryOperator::Multiply,
                "%" => BinaryOperator::Modulo,
                "**" => BinaryOperator::Exponentiation,
                "&&" => BinaryOperator::And,
                "||" => BinaryOperator::Or,
                "&" => BinaryOperator::BitwiseAnd,
                "|" => BinaryOperator::BitwiseOr,
                "<" => BinaryOperator::Lower,
                "<=" => BinaryOperator::LowerEquals,
                ">" => BinaryOperator::Bigger,
                ">=" => BinaryOperator::BiggerEquals,
                "??" => BinaryOperator::NullishCoalesce,
                "in" => BinaryOperator::In,
                "instanceof" => BinaryOperator::InstanceOf,
                "=" => BinaryOperator::Assign,
                "+=" => BinaryOperator::PlusAssign,
                "-=" => BinaryOperator::MinusAssign,
                "*=" => BinaryOperator::MultiplyAssign,
                "/=" => BinaryOperator::DivideAssign,
                "%=" => BinaryOperator::ModuloAssign,
                "**=" => BinaryOperator::ExponentiationAssign,
                "&&=" => BinaryOperator::AndAssign,
                "||=" => BinaryOperator::OrAssign,
                "??=" => BinaryOperator::NullishCoalesceAssign,
                _ => BinaryOperator::Equals,
            };
            OutputExpr::binary(
                binary_op,
                convert_ast_with_span(&binary.left, job, base_source_span),
                convert_ast_with_span(&binary.right, job, base_source_span),
            )
        }
        // Upstream converts `this` to the root view's context. (An implicit receiver only occurs
        // as the receiver of a read, which is handled above.)
        AST::ThisReceiver(_) | AST::ImplicitReceiver(_) => OutputExpr::context(job.root.xref),
        AST::KeyedRead(read) => {
            let receiver = convert_ast_with_span(&read.receiver, job, base_source_span);
            let key = convert_ast_with_span(&read.key, job, base_source_span);
            OutputExpr::read_key(receiver, key)
        }
        AST::Chain(chain) => {
            let mut iter = chain.expressions.iter();
            let Some(first) = iter.next() else {
                return OutputExpr::undefined();
            };
            let first = convert_ast_with_span(first, job, base_source_span);
            iter.fold(first, |acc, e| {
                OutputExpr::binary(
                    BinaryOperator::Comma,
                    acc,
                    convert_ast_with_span(e, job, base_source_span),
                )
            })
        }
        AST::LiteralMap(map) => {
            let expr = OutputExpr::LiteralMap(
                map.keys
                    .iter()
                    .zip(&map.values)
                    .map(|(key, value)| {
                        let value = convert_ast_with_span(value, job, base_source_span);
                        match key {
                            LiteralMapKey::Spread(_) => OutputLiteralMapEntry::Spread(value),
                            LiteralMapKey::Property(property) => OutputLiteralMapEntry::Property {
                                key: property.key.clone(),
                                quoted: property.quoted,
                                value,
                                leading_comments: Vec::new(),
                            },
                        }
                    })
                    .collect(),
            );
            let span = SourceSpan::from_opt(convert_source_span(map.span, base_source_span));
            expr.with_span(span)
        }
        AST::LiteralArray(array) => OutputExpr::LiteralArray(
            array
                .expressions
                .iter()
                .map(|i| convert_ast_with_span(i, job, base_source_span))
                .collect(),
        ),
        AST::Conditional(conditional) => OutputExpr::conditional(
            convert_ast_with_span(&conditional.condition, job, base_source_span),
            convert_ast_with_span(&conditional.true_exp, job, base_source_span),
            convert_ast_with_span(&conditional.false_exp, job, base_source_span),
        ),
        // A non-null assertion shouldn't impact generated instructions, so we can just drop it.
        AST::NonNullAssert(assert) => {
            convert_ast_with_span(&assert.expression, job, base_source_span)
        }
        AST::BindingPipe(pipe) => {
            // As upstream, the pipe's xref is allocated before its arguments are converted.
            let pipe_xref = job.allocate_xref_id();
            let lowered_exp = convert_ast_with_span(&pipe.exp, job, base_source_span);
            let lowered_args = pipe
                .args
                .iter()
                .map(|a| convert_ast_with_span(a, job, base_source_span))
                .collect();
            OutputExpr::pipe_bind_with_xref(
                pipe_xref,
                pipe.name.clone(),
                0,
                0,
                lowered_exp,
                lowered_args,
            )
        }
        AST::SafeKeyedRead(read) => {
            let receiver = convert_ast_with_span(&read.receiver, job, base_source_span);
            let key = convert_ast_with_span(&read.key, job, base_source_span);
            OutputExpr::safe_read_key(receiver, key)
        }
        AST::SafePropertyRead(read) => {
            if read.receiver.is_implicit_receiver() {
                OutputExpr::lexical_read(read.name.clone())
            } else {
                OutputExpr::safe_read_prop(
                    convert_ast_with_span(&read.receiver, job, base_source_span),
                    &read.name,
                )
            }
        }
        AST::SafeCall(call) => {
            let receiver = convert_ast_with_span(&call.receiver, job, base_source_span);
            let args = call
                .args
                .iter()
                .map(|a| convert_ast_with_span(a, job, base_source_span))
                .collect();
            let span = SourceSpan::from_opt(convert_source_span(call.span, base_source_span));
            OutputExpr::safe_call(receiver, args).with_span(span)
        }
        AST::EmptyExpr(_) => OutputExpr::Empty,
        AST::PrefixNot(not) => OutputExpr::UnaryOperator(crate::output::UnaryOperatorExpr {
            op: crate::output::UnaryOperator::Not,
            expr: Box::new(convert_ast_with_span(
                &not.expression,
                job,
                base_source_span,
            )),
            is_prefix: true,
        }),
        AST::TypeofExpression(typeof_expr) => {
            OutputExpr::UnaryOperator(crate::output::UnaryOperatorExpr {
                op: crate::output::UnaryOperator::Typeof,
                expr: Box::new(convert_ast_with_span(
                    &typeof_expr.expression,
                    job,
                    base_source_span,
                )),
                is_prefix: true,
            })
        }
        AST::VoidExpression(void) => OutputExpr::UnaryOperator(crate::output::UnaryOperatorExpr {
            op: crate::output::UnaryOperator::Void,
            expr: Box::new(convert_ast_with_span(
                &void.expression,
                job,
                base_source_span,
            )),
            is_prefix: true,
        }),
        AST::TemplateLiteral(template) => convert_template_literal(template, job, base_source_span),
        AST::TaggedTemplateLiteral(tagged) => {
            let expr = OutputExpr::TaggedTemplateLiteral {
                tag: Box::new(convert_ast_with_span(&tagged.tag, job, base_source_span)),
                template: Box::new(convert_template_literal(
                    &tagged.template,
                    job,
                    base_source_span,
                )),
            };
            let span = SourceSpan::from_opt(convert_source_span(tagged.span, base_source_span));
            expr.with_span(span)
        }
        AST::ParenthesizedExpression(parenthesized) => {
            let lowered = convert_ast_with_span(&parenthesized.expression, job, base_source_span);
            if matches!(
                lowered.unwrap_span(),
                OutputExpr::PipeBind { .. } | OutputExpr::PipeBindVariadic { .. }
            ) {
                lowered
            } else {
                OutputExpr::parenthesized(lowered)
            }
        }
        AST::RegularExpressionLiteral(regex) => {
            let expr = OutputExpr::RegularExpression {
                pattern: regex.body.clone(),
                flags: regex.flags.clone().unwrap_or_default(),
            };
            expr.with_span(SourceSpan::from_opt(base_source_span.cloned()))
        }
        AST::SpreadElement(spread) => OutputExpr::Spread(Box::new(convert_ast_with_span(
            &spread.expression,
            job,
            base_source_span,
        ))),
        AST::ArrowFunction(arrow) => {
            let arrow = OutputExpr::ArrowFunctionExpr {
                params: arrow
                    .parameters
                    .iter()
                    .map(|p| FnParam::with_type(p.name.clone(), "any"))
                    .collect(),
                body: Box::new(convert_ast_with_span(&arrow.body, job, base_source_span)),
                return_type: Some("any".into()),
            };
            update_parameter_references(arrow)
        }
        AST::Interpolation(interpolation) => OutputExpr::Interpolation {
            strings: interpolation.strings.clone(),
            expressions: interpolation
                .expressions
                .iter()
                .map(|e| convert_ast_with_span(e, job, base_source_span))
                .collect(),
        },
    }
}

/// Upstream `convertTemplateLiteral`.
fn convert_template_literal(
    ast: &TemplateLiteral,
    job: &mut ComponentCompilationJob,
    base_source_span: Option<&ParseSourceSpan>,
) -> OutputExpr {
    let expr = OutputExpr::TemplateLiteral {
        elements: ast
            .elements
            .iter()
            .map(|el| {
                TemplateLiteralElement::new(&el.text).with_source_span(SourceSpan::from_opt(
                    convert_source_span(el.span, base_source_span),
                ))
            })
            .collect(),
        expressions: ast
            .expressions
            .iter()
            .map(|e| convert_ast_with_span(e, job, base_source_span))
            .collect(),
    };
    let span = SourceSpan::from_opt(convert_source_span(ast.span, base_source_span));
    expr.with_span(span)
}

/// When an arrow function in the expression AST is converted into the output AST, all of its
/// top-level reads become [`OutputExpr::LexicalRead`] because the output AST doesn't have a
/// concept of a variable read. This corrects the ones that point to parameters (upstream
/// `updateParameterReferences`).
fn update_parameter_references(mut root: OutputExpr) -> OutputExpr {
    let mut parameter_names: Vec<String> = match &root {
        OutputExpr::ArrowFunctionExpr { params, .. } => {
            params.iter().map(|p| p.name.clone()).collect()
        }
        _ => Vec::new(),
    };
    transform_expressions_in_expression(
        &mut root,
        &mut |expr, _flags| {
            match &expr {
                OutputExpr::ArrowFunctionExpr { params, .. } => {
                    for param in params {
                        if !parameter_names.contains(&param.name) {
                            parameter_names.push(param.name.clone());
                        }
                    }
                }
                OutputExpr::LexicalRead(name) if parameter_names.contains(name) => {
                    return OutputExpr::variable(name.clone());
                }
                _ => {}
            }
            expr
        },
        VisitorContextFlag::NONE,
    );
    root
}

/// Maps an expression-AST unary operator to its output-AST unary operator (`UNARY_OPERATORS` in
/// upstream `conversion.ts`).
pub fn unary_operator(op: &str) -> crate::output::UnaryOperator {
    match op {
        "+" => crate::output::UnaryOperator::Plus,
        "-" => crate::output::UnaryOperator::Minus,
        "++" => crate::output::UnaryOperator::Increment,
        "--" => crate::output::UnaryOperator::Decrement,
        _ => panic!("AssertionError: unknown unary operator {op}"),
    }
}
