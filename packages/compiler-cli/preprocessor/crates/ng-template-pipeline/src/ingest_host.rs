//! Ingestion of a directive's or component's host bindings into a host binding compilation job.
//!
//! Port of upstream `ingestHostBinding` (`ingest.ts`) and of the part of
//! `createHostBindingsFunction` (`render3/view/compiler.ts`) that parses the host metadata with
//! the `BindingParser` (`createBoundHostProperties`, `createDirectiveHostEventAsts`).
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/ingest.ts

use ng_template_parser::binding_parser::{calc_possible_security_contexts, BindingParser};
use ng_template_parser::expression_parser::ast::{
    ParsedEvent, ParsedEventType, ParsedProperty, AST,
};
use ng_template_parser::parse_util::{ParseError, ParseSourceSpan};
use ng_template_parser::schema::element_schema_registry::ElementSchemaRegistry;

use crate::compilation::{CompilationJobKind, ComponentCompilationJob};
use crate::dom_security_schema::{dom_schema, SecurityContext};
use crate::ingest::{convert_ast, create_animation_listener_op, make_listener_handler_ops};
use crate::ir::{BindingKind, BindingOp, CreateOp};
use crate::output::OutputExpr;

/// The host metadata of a directive or component (upstream `R3HostMetadata`, the result of
/// `parseHostBindings` over the `host` object with `@HostBinding`/`@HostListener` merged in).
#[derive(Debug, Clone, Default)]
pub struct R3HostMetadata {
    /// Static attributes, including the special `style` and `class` attributes (in that order,
    /// after the others, as `createHostBindingsFunction` adds them).
    pub attributes: Vec<(String, OutputExpr)>,
    /// Event bindings: the name between the parentheses and the handler source.
    pub listeners: Vec<(String, String)>,
    /// Property bindings: the name between the brackets and the expression source.
    pub properties: Vec<(String, String)>,
}

/// Upstream `HostBindingInput`: the host bindings as the binding parser parsed them.
#[derive(Debug, Clone)]
pub struct HostBindingInput {
    pub component_name: String,
    pub component_selector: String,
    pub properties: Vec<ParsedProperty>,
    pub attributes: Vec<(String, OutputExpr)>,
    pub events: Vec<ParsedEvent>,
}

/// The parsing half of upstream `createHostBindingsFunction`: the host properties and listeners
/// of `meta`, parsed by `binding_parser` against `type_source_span`.
pub fn create_host_binding_input(
    meta: &R3HostMetadata,
    type_source_span: &ParseSourceSpan,
    binding_parser: &mut BindingParser<'_>,
    selector: &str,
    name: &str,
) -> HostBindingInput {
    let properties =
        binding_parser.create_bound_host_properties(&meta.properties, type_source_span);
    // Calculate host event bindings
    let events = binding_parser.create_directive_host_event_asts(&meta.listeners, type_source_span);
    HostBindingInput {
        component_name: name.to_string(),
        component_selector: selector.to_string(),
        properties,
        attributes: meta.attributes.clone(),
        events,
    }
}

/// Upstream `ingestHostBinding`: ingests host bindings into `job`, which becomes a host binding
/// job (upstream `HostBindingCompilationJob`, always compiled in `TemplateCompilationMode.DomOnly`).
pub fn ingest_host_binding(
    input: &HostBindingInput,
    binding_parser: &mut BindingParser<'_>,
    job: &mut ComponentCompilationJob,
) -> Result<(), String> {
    job.kind = CompilationJobKind::Host;
    job.has_directive_dependencies = false;
    job.fn_suffix = "HostBindings".to_string();
    for property in &input.properties {
        let mut name = property.name.as_str();
        let mut binding_kind = BindingKind::Property;
        // TODO: this should really be handled in the parser.
        if let Some(stripped) = name.strip_prefix("attr.") {
            name = stripped;
            binding_kind = BindingKind::Attribute;
        }
        if property.is_legacy_animation() {
            binding_kind = BindingKind::LegacyAnimation;
        }
        if property.is_animation() {
            binding_kind = BindingKind::Animation;
        }
        if binding_kind == BindingKind::Attribute {
            let report = dom_schema().validate_attribute(name);
            if report.error {
                binding_parser.errors.push(ParseError::new(
                    property.source_span.clone(),
                    report.msg.unwrap_or_default(),
                ));
            }
        } else if binding_kind == BindingKind::Property
            && !name.starts_with("class.")
            && !name.starts_with("style.")
        {
            let report = dom_schema().validate_property(name);
            if report.error {
                binding_parser.errors.push(ParseError::new(
                    property.source_span.clone(),
                    report.msg.unwrap_or_default(),
                ));
            }
        }
        let security_contexts = calc_host_binding_security_contexts(
            binding_parser,
            &input.component_selector,
            name,
            binding_kind == BindingKind::Attribute,
        );
        ingest_dom_property(job, property, name, binding_kind, security_contexts);
    }
    for (name, expr) in &input.attributes {
        let security_contexts = calc_host_binding_security_contexts(
            binding_parser,
            &input.component_selector,
            name,
            true,
        );
        ingest_host_attribute(job, name, expr, security_contexts);
    }
    for event in &input.events {
        ingest_host_event(job, event)?;
    }
    Ok(())
}

/// Upstream `ingestDomProperty`.
fn ingest_dom_property(
    job: &mut ComponentCompilationJob,
    property: &ParsedProperty,
    name: &str,
    binding_kind: BindingKind,
    security_contexts: Vec<SecurityContext>,
) {
    // An interpolation's expressions are converted one by one, which is what `convert_ast` does
    // for an `Interpolation`.
    let expression = convert_ast(&property.expression.ast, job);
    let op = BindingOp::create(
        job.root.xref,
        binding_kind,
        name,
        expression,
        None,
        security_contexts,
        false,
        false,
        None,
        /* TODO: How do Host bindings handle i18n attrs? */ None,
    );
    job.root.update.push_back(op);
}

/// Upstream `ingestHostAttribute`.
fn ingest_host_attribute(
    job: &mut ComponentCompilationJob,
    name: &str,
    value: &OutputExpr,
    security_contexts: Vec<SecurityContext>,
) {
    let attr_binding = BindingOp::create(
        job.root.xref,
        BindingKind::Attribute,
        name,
        value.clone(),
        None,
        security_contexts,
        // Host attributes should always be extracted to const hostAttrs, even if they are not
        // *strictly* text literals.
        true,
        false,
        None,
        /* TODO */ None,
    );
    job.root.update.push_back(attr_binding);
}

/// Upstream `ingestHostEvent`.
fn ingest_host_event(job: &mut ComponentCompilationJob, event: &ParsedEvent) -> Result<(), String> {
    let root = job.root.xref;
    if event.type_ == ParsedEventType::Animation {
        let op = create_animation_listener_op(
            root,
            &event.name,
            &event.handler.ast,
            Some(&event.handler_span),
            crate::output::SourceSpan::new(event.source_span.clone()),
            job,
        );
        job.root.create.push_back(op);
        return Ok(());
    }
    let handler_ops = match &event.handler.ast {
        // An empty action has no handler ops.
        AST::EmptyExpr(_) => crate::ir::OpArena::new(),
        handler => make_listener_handler_ops(handler, job),
    };
    let (phase, target) = if event.type_ != ParsedEventType::LegacyAnimation {
        (None, event.target_or_phase.clone())
    } else {
        (event.target_or_phase.clone(), None)
    };
    if let Some(target) = &target {
        // Upstream's reify throws on an unknown global target; reify cannot fail here, so the
        // target is checked as the listener is ingested.
        if crate::phases::reify::global_target_resolver(target).is_none() {
            return Err(format!(
                "Unexpected global target '{}' defined for '{}' event. Supported list of global targets: window,document,body.",
                target, event.name
            ));
        }
    }
    job.root.create.push_back(CreateOp::Listener {
        target: root,
        name: event.name.clone(),
        handler_name: String::new(),
        handler_ops,
        // Set by `resolve_dollar_event`.
        has_event_param: false,
        event_target: target,
        is_legacy_animation_listener: phase.is_some(),
        legacy_animation_phase: phase,
        source_span: crate::output::SourceSpan::new(event.source_span.clone()),
    });
    Ok(())
}

/// Port of upstream `verifyHostBindings` (render3/view/compiler.ts): the errors the binding
/// parser reports creating the listeners (`createDirectiveHostEventAsts`) and properties
/// (`createBoundHostProperties`) of `meta`, then `validateNoEventBindings`'s security errors.
pub fn verify_host_bindings(
    meta: &R3HostMetadata,
    source_span: &ParseSourceSpan,
) -> Vec<ParseError> {
    // TODO: abstract out host bindings verification logic and use it instead of creating
    // events and properties ASTs to detect errors (FW-996).
    let mut binding_parser = ng_template_parser::make_binding_parser(false);
    binding_parser.create_directive_host_event_asts(&meta.listeners, source_span);
    binding_parser.create_bound_host_properties(&meta.properties, source_span);
    validate_no_event_bindings(meta, &mut binding_parser, source_span);
    binding_parser.errors
}

/// Upstream `validateNoEventBindings`: no host binding may bind an event attribute or property.
fn validate_no_event_bindings(
    meta: &R3HostMetadata,
    binding_parser: &mut BindingParser<'_>,
    source_span: &ParseSourceSpan,
) {
    for (prop, _) in &meta.properties {
        if prop.starts_with("class.") || prop.starts_with("style.") {
            continue;
        }
        let is_attr = prop.starts_with("attr.");
        let bound_name = if is_attr { &prop[5..] } else { prop.as_str() };
        if bound_name.starts_with(':') {
            let (type_, capitalized_type) = if is_attr {
                ("attribute", "Attribute")
            } else {
                ("property", "Property")
            };
            binding_parser.errors.push(ParseError::new(
                source_span.clone(),
                format!(
                    "Invalid {type_} name '{bound_name}'. {capitalized_type} names cannot start with a colon."
                ),
            ));
            continue;
        }
        let local_name = match bound_name.rfind(':') {
            Some(colon_idx) => &bound_name[colon_idx + 1..],
            None => bound_name,
        };

        if local_name.to_lowercase().starts_with("on") {
            let error_type = if is_attr { "attribute" } else { "property" };
            let suggestion = format!("({})=...", local_name.get(2..).unwrap_or_default());
            let mut msg = format!(
                "Binding to event {error_type} '{bound_name}' is disallowed for security reasons, please use {suggestion}"
            );
            if !is_attr {
                msg.push_str(&format!(
                    "\nIf '{prop}' is a directive input, make sure the directive is imported by the current module."
                ));
            }
            binding_parser
                .errors
                .push(ParseError::new(source_span.clone(), msg));
        }
    }
}

/// Upstream `calcHostBindingSecurityContexts`: host bindings can run against a concrete host
/// whose element differs from the declaring selector, so the contexts of every known element
/// are considered as well.
fn calc_host_binding_security_contexts(
    binding_parser: &BindingParser<'_>,
    selector: &str,
    name: &str,
    is_attribute: bool,
) -> Vec<SecurityContext> {
    let declaring_selector_contexts =
        binding_parser.calc_possible_security_contexts(selector, name, is_attribute);
    let dom_schema = dom_schema();
    let concrete_host_contexts = calc_possible_security_contexts(
        dom_schema,
        None,
        dom_schema.get_mapped_prop_name(name),
        is_attribute,
    );
    let concrete_host_non_none_contexts: Vec<SecurityContext> = concrete_host_contexts
        .iter()
        .copied()
        .filter(|context| *context != SecurityContext::None)
        .collect();
    let concrete_host_non_none_count = concrete_host_non_none_contexts.len();
    let has_concrete_host_none_context =
        concrete_host_non_none_count != concrete_host_contexts.len();

    // Host bindings can run against a concrete host whose element name differs from the
    // declaring selector, including dynamic root components whose TNode name is `#host`.
    if has_concrete_host_none_context && concrete_host_non_none_count > 0 {
        return concrete_host_contexts;
    }

    if concrete_host_non_none_contexts
        .iter()
        .any(|context| !declaring_selector_contexts.contains(context))
    {
        return concrete_host_contexts;
    }

    declaring_selector_contexts
        .into_iter()
        .filter(|context| *context != SecurityContext::None)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::ConstantPool;
    use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile};

    fn meta(properties: &[(&str, &str)], listeners: &[(&str, &str)]) -> R3HostMetadata {
        R3HostMetadata {
            properties: properties
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            attributes: Vec::new(),
            listeners: listeners
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn type_source_span() -> ParseSourceSpan {
        let start = ParseLocation::new(ParseSourceFile::new("", "dir.ts"), 0, 0, 0);
        ParseSourceSpan::new(start.clone(), start)
    }

    fn compile(meta: &R3HostMetadata) -> Result<crate::HostBindingCompilationResult, String> {
        crate::compile_host_bindings(
            meta,
            &type_source_span(),
            "[dir]",
            "Dir",
            &mut ConstantPool::new(),
            false,
        )
    }

    #[test]
    fn rejects_pipes_in_host_bindings() {
        // `Parser.parseSimpleBinding`: host binding expressions cannot contain pipes (ngtsc
        // reports NG5001 for the class).
        let err = compile(&meta(&[("title", "value | uppercase")], &[])).unwrap_err();
        assert!(err.contains("cannot contain pipes"), "{}", err);
    }

    #[test]
    fn rejects_unknown_global_targets() {
        let err = compile(&meta(&[], &[("frame:load", "onLoad()")])).unwrap_err();
        assert!(err.contains("Unexpected global target 'frame'"), "{}", err);
    }

    #[test]
    fn host_security_contexts_follow_the_declaring_selector() {
        let binding_parser = ng_template_parser::make_binding_parser(false);
        let sanitizer = |selector: &str, name: &str, attr: bool| {
            crate::phases::resolve_sanitizers::resolve_sanitizer(
                &calc_host_binding_security_contexts(&binding_parser, selector, name, attr),
            )
            .map(|e| e.to_js())
        };
        // Any host: `href` is a URL on some elements and a resource URL on others.
        assert_eq!(
            sanitizer("[dir]", "href", false).as_deref(),
            Some("i0.ɵɵsanitizeUrlOrResourceUrl")
        );
        // HTML everywhere it applies.
        assert_eq!(
            sanitizer("[dir]", "innerHtml", false).as_deref(),
            Some("i0.ɵɵsanitizeHtml")
        );
        assert_eq!(sanitizer("[dir]", "title", false), None);
    }

    #[test]
    fn validates_colon_prefixed_and_namespaced_event_host_bindings() {
        let span = type_source_span();
        let errors_for = |prop: &str| -> Vec<String> {
            verify_host_bindings(&meta(&[(prop, "this.val")], &[]), &span)
                .into_iter()
                .map(|e| e.msg)
                .collect()
        };

        assert_eq!(
            errors_for("attr.onclick"),
            vec![
                "Binding to event attribute 'onclick' is disallowed for security reasons, please use (click)=..."
            ]
        );
        assert_eq!(
            errors_for("attr.:onclick"),
            vec!["Invalid attribute name ':onclick'. Attribute names cannot start with a colon."]
        );
        assert_eq!(
            errors_for("attr.::onclick"),
            vec!["Invalid attribute name '::onclick'. Attribute names cannot start with a colon."]
        );
        assert_eq!(
            errors_for("attr.svg:onclick"),
            vec![
                "Binding to event attribute 'svg:onclick' is disallowed for security reasons, please use (click)=..."
            ]
        );
        assert_eq!(
            errors_for("attr.:href"),
            vec!["Invalid attribute name ':href'. Attribute names cannot start with a colon."]
        );
        assert_eq!(
            errors_for(":onclick"),
            vec!["Invalid property name ':onclick'. Property names cannot start with a colon."]
        );
        assert_eq!(
            errors_for("svg:onclick"),
            vec![
                "Binding to event property 'svg:onclick' is disallowed for security reasons, please use (click)=...\nIf 'svg:onclick' is a directive input, make sure the directive is imported by the current module."
            ]
        );
        assert_eq!(
            errors_for("style!:onclick"),
            vec![
                "Binding to event property 'style!:onclick' is disallowed for security reasons, please use (click)=...\nIf 'style!:onclick' is a directive input, make sure the directive is imported by the current module."
            ]
        );
        assert_eq!(
            errors_for("class!:onclick"),
            vec![
                "Binding to event property 'class!:onclick' is disallowed for security reasons, please use (click)=...\nIf 'class!:onclick' is a directive input, make sure the directive is imported by the current module."
            ]
        );
        assert!(compile(&meta(&[("style!:onclick", "handler")], &[])).is_err());
        assert!(compile(&meta(&[("class!:onclick", "handler")], &[])).is_err());
        assert!(errors_for("class.hover:online").is_empty());
        assert!(errors_for("style.color:only").is_empty());
        assert!(compile(&meta(
            &[
                ("class.hover:online", "this.isOnline"),
                ("style.color:only", "this.colorOnly"),
            ],
            &[]
        ))
        .is_ok());
    }
}
