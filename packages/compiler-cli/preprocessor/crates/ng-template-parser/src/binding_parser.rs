//! Parses bindings in templates and in the directive host area.
//!
//! Port of `@angular/compiler/src/template_parser/binding_parser.ts`.

use crate::core::SecurityContext;
use crate::directive_matching::CssSelector;
use crate::expression_parser::ast::{
    ASTWithSource, AbsoluteSourceSpan, BindingType, BoundElementProperty, ParsedEvent,
    ParsedEventType, ParsedProperty, ParsedPropertyType, ParsedVariable, TemplateBinding, AST,
};
use crate::expression_parser::parser::{InterpolatedToken, NoInterpolatedTokens};
use crate::expression_parser::Parser;
use crate::ml_parser::tags::{merge_ns_and_name, split_ns_name};
use crate::parse_util::{ParseError, ParseErrorLevel, ParseSourceSpan};
use crate::schema::element_schema_registry::ElementSchemaRegistry;
use crate::util::{namespace_css_variable, split_at_colon, split_at_period};

const PROPERTY_PARTS_SEPARATOR: &str = ".";
const ATTRIBUTE_PREFIX: &str = "attr";
const ANIMATE_PREFIX: &str = "animate";
const CLASS_PREFIX: &str = "class";
const STYLE_PREFIX: &str = "style";
const TEMPLATE_ATTR_PREFIX: &str = "*";
const LEGACY_ANIMATE_PROP_PREFIX: &str = "animate-";

/// `SVG_NAMESPACE` / `MATH_ML_NAMESPACE` (template/pipeline/src/namespaces.ts).
const SVG_NAMESPACE: &str = "svg";
const MATH_ML_NAMESPACE: &str = "math";

/// Parses bindings in templates and in the directive host area (upstream `BindingParser`).
pub struct BindingParser<'a> {
    expr_parser: Parser,
    schema_registry: &'a dyn ElementSchemaRegistry,
    pub errors: Vec<ParseError>,
}

impl<'a> BindingParser<'a> {
    pub fn new(expr_parser: Parser, schema_registry: &'a dyn ElementSchemaRegistry) -> Self {
        Self {
            expr_parser,
            schema_registry,
            errors: Vec::new(),
        }
    }

    pub fn expr_parser(&self) -> &Parser {
        &self.expr_parser
    }

    /// Upstream `createBoundHostProperties`. Host property values that are not strings are
    /// reported by the caller before they reach the binding parser, so every value here is the
    /// expression source.
    pub fn create_bound_host_properties(
        &mut self,
        properties: &[(String, String)],
        source_span: &ParseSourceSpan,
    ) -> Vec<ParsedProperty> {
        let mut bound_props = Vec::new();
        for (prop_name, expression) in properties {
            // Use the `sourceSpan` for `keySpan`. This isn't really accurate, but neither is the
            // sourceSpan, as it represents the sourceSpan of the host itself rather than the
            // source of the host binding (which doesn't exist in the template).
            self.parse_property_binding(
                prop_name,
                expression,
                true,
                false,
                source_span,
                source_span.start.offset,
                None,
                &mut Vec::new(),
                &mut bound_props,
                source_span,
            );
        }
        bound_props
    }

    /// Upstream `createDirectiveHostEventAsts`.
    pub fn create_directive_host_event_asts(
        &mut self,
        host_listeners: &[(String, String)],
        source_span: &ParseSourceSpan,
    ) -> Vec<ParsedEvent> {
        let mut target_events = Vec::new();
        for (prop_name, expression) in host_listeners {
            // Use the `sourceSpan` for `keySpan` and `handlerSpan`; see
            // `create_bound_host_properties`.
            self.parse_event(
                prop_name,
                expression,
                /* is_assignment_event */ false,
                source_span,
                source_span,
                &mut Vec::new(),
                &mut target_events,
                source_span,
            );
        }
        target_events
    }

    /// Upstream `parseInterpolation`: `None` when `value` has no interpolation.
    pub fn parse_interpolation<T: InterpolatedToken>(
        &mut self,
        value: &str,
        source_span: &ParseSourceSpan,
        interpolated_tokens: Option<&[T]>,
    ) -> Option<ASTWithSource> {
        let absolute_offset = source_span.full_start.offset;
        let ast = self.expr_parser.parse_interpolation(
            value,
            source_span,
            absolute_offset,
            interpolated_tokens,
        )?;
        self.errors.extend(ast.errors.iter().cloned());
        Some(ast)
    }

    /// Upstream `parseInterpolationExpression`: parses `expression` as a single expression that
    /// would normally appear within `{{` and `}}`, as used for the switch expression of ICUs.
    pub fn parse_interpolation_expression(
        &mut self,
        expression: &str,
        source_span: &ParseSourceSpan,
    ) -> ASTWithSource {
        let absolute_offset = source_span.start.offset;
        let ast = self.expr_parser.parse_interpolation_expression(
            expression,
            source_span,
            absolute_offset,
        );
        self.errors.extend(ast.errors.iter().cloned());
        ast
    }

    /// Upstream `parseInlineTemplateBinding`: parses the bindings of a microsyntax expression
    /// and converts them to `ParsedProperty` or `ParsedVariable`.
    #[allow(clippy::too_many_arguments)]
    pub fn parse_inline_template_binding(
        &mut self,
        tpl_key: &str,
        tpl_value: &str,
        source_span: &ParseSourceSpan,
        absolute_value_offset: usize,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_props: &mut Vec<ParsedProperty>,
        target_vars: &mut Vec<ParsedVariable>,
        is_ivy_ast: bool,
    ) {
        let absolute_key_offset = source_span.start.offset + TEMPLATE_ATTR_PREFIX.len();
        let bindings = self.parse_template_bindings(
            tpl_key,
            tpl_value,
            source_span,
            absolute_key_offset,
            absolute_value_offset,
        );

        for binding in bindings {
            // sourceSpan is for the entire HTML attribute. bindingSpan is for a particular
            // binding within the microsyntax expression so it's more narrow than sourceSpan.
            let binding_span = move_parse_source_span(source_span, binding.source_span());
            let key = binding.key().source.clone();
            let key_span = move_parse_source_span(source_span, binding.key().span);
            match binding {
                TemplateBinding::Variable(variable) => {
                    let value = variable
                        .value
                        .as_ref()
                        .map_or_else(|| "$implicit".to_string(), |v| v.source.clone());
                    let value_span = variable
                        .value
                        .as_ref()
                        .map(|v| move_parse_source_span(source_span, v.span));
                    target_vars.push(ParsedVariable {
                        name: key,
                        value,
                        source_span: binding_span,
                        key_span,
                        value_span,
                    });
                }
                TemplateBinding::Expression(expression) => match expression.value {
                    Some(value) => {
                        let src_span = if is_ivy_ast {
                            binding_span
                        } else {
                            source_span.clone()
                        };
                        let value_span =
                            move_parse_source_span(source_span, value.ast.source_span());
                        self.parse_property_ast(
                            &key,
                            value,
                            false,
                            src_span,
                            key_span,
                            Some(value_span),
                            target_matchable_attrs,
                            target_props,
                        );
                    }
                    None => {
                        target_matchable_attrs.push((key.clone(), String::new()));
                        // Since this is a literal attribute with no RHS, source span should be
                        // just the key span.
                        self.parse_literal_attr(
                            &key,
                            None,
                            &key_span,
                            absolute_value_offset,
                            None,
                            target_matchable_attrs,
                            target_props,
                            &key_span,
                        );
                    }
                },
            }
        }
    }

    /// Upstream `_parseTemplateBindings`.
    fn parse_template_bindings(
        &mut self,
        tpl_key: &str,
        tpl_value: &str,
        source_span: &ParseSourceSpan,
        absolute_key_offset: usize,
        absolute_value_offset: usize,
    ) -> Vec<TemplateBinding> {
        let bindings_result = self.expr_parser.parse_template_bindings(
            tpl_key,
            tpl_value,
            source_span,
            absolute_key_offset,
            absolute_value_offset,
        );
        self.errors.extend(bindings_result.errors);
        for warning in bindings_result.warnings {
            self.report_error(&warning, source_span, ParseErrorLevel::Warning);
        }
        bindings_result.template_bindings
    }

    /// Upstream `parseLiteralAttr`.
    #[allow(clippy::too_many_arguments)]
    pub fn parse_literal_attr(
        &mut self,
        name: &str,
        value: Option<&str>,
        source_span: &ParseSourceSpan,
        absolute_offset: usize,
        value_span: Option<&ParseSourceSpan>,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_props: &mut Vec<ParsedProperty>,
        key_span: &ParseSourceSpan,
    ) {
        if is_legacy_animation_label(name) {
            let name = &name[1..];
            let key_span = move_parse_source_span(
                key_span,
                AbsoluteSourceSpan::new(key_span.start.offset + 1, key_span.end.offset),
            );
            if value.is_some_and(|v| !v.is_empty()) {
                self.report_error(
                    "Assigning animation triggers via @prop=\"exp\" attributes with an expression is invalid. Use property bindings (e.g. [@prop]=\"exp\") or use an attribute without a value (e.g. @prop) instead.",
                    source_span,
                    ParseErrorLevel::Error,
                );
            }
            self.parse_legacy_animation(
                name,
                value,
                source_span,
                absolute_offset,
                key_span,
                value_span.cloned(),
                target_matchable_attrs,
                target_props,
            );
        } else {
            target_props.push(ParsedProperty::new(
                name.to_string(),
                self.expr_parser
                    .wrap_literal_primitive(value, "", absolute_offset),
                ParsedPropertyType::LiteralAttr,
                source_span.clone(),
                key_span.clone(),
                value_span.cloned(),
            ));
        }
    }

    /// Upstream `parsePropertyBinding`.
    #[allow(clippy::too_many_arguments)]
    pub fn parse_property_binding(
        &mut self,
        name: &str,
        expression: &str,
        is_host: bool,
        is_part_of_assignment_binding: bool,
        source_span: &ParseSourceSpan,
        absolute_offset: usize,
        value_span: Option<&ParseSourceSpan>,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_props: &mut Vec<ParsedProperty>,
        key_span: &ParseSourceSpan,
    ) {
        if name.is_empty() {
            self.report_error(
                "Property name is missing in binding",
                source_span,
                ParseErrorLevel::Error,
            );
        }

        let mut name = name;
        let mut key_span = key_span.clone();
        let mut is_legacy_animation_prop = false;
        if let Some(stripped) = name.strip_prefix(LEGACY_ANIMATE_PROP_PREFIX) {
            is_legacy_animation_prop = true;
            name = stripped;
            key_span = move_parse_source_span(
                &key_span,
                AbsoluteSourceSpan::new(
                    key_span.start.offset + LEGACY_ANIMATE_PROP_PREFIX.len(),
                    key_span.end.offset,
                ),
            );
        } else if is_legacy_animation_label(name) {
            is_legacy_animation_prop = true;
            name = &name[1..];
            key_span = move_parse_source_span(
                &key_span,
                AbsoluteSourceSpan::new(key_span.start.offset + 1, key_span.end.offset),
            );
        }

        if is_legacy_animation_prop {
            self.parse_legacy_animation(
                name,
                Some(expression),
                source_span,
                absolute_offset,
                key_span,
                value_span.cloned(),
                target_matchable_attrs,
                target_props,
            );
        } else if name.starts_with(&format!("{ANIMATE_PREFIX}{PROPERTY_PARTS_SEPARATOR}")) {
            let ast = self.parse_binding(
                expression,
                is_host,
                value_span.unwrap_or(source_span),
                absolute_offset,
            );
            self.parse_animation(
                name,
                ast,
                source_span.clone(),
                key_span,
                value_span.cloned(),
                target_matchable_attrs,
                target_props,
            );
        } else {
            let ast = self.parse_binding(
                expression,
                is_host,
                value_span.unwrap_or(source_span),
                absolute_offset,
            );
            self.parse_property_ast(
                name,
                ast,
                is_part_of_assignment_binding,
                source_span.clone(),
                key_span,
                value_span.cloned(),
                target_matchable_attrs,
                target_props,
            );
        }
    }

    /// Upstream `parsePropertyInterpolation`: whether `value` held an interpolation.
    #[allow(clippy::too_many_arguments)]
    pub fn parse_property_interpolation<T: InterpolatedToken>(
        &mut self,
        name: &str,
        value: &str,
        source_span: &ParseSourceSpan,
        value_span: Option<&ParseSourceSpan>,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_props: &mut Vec<ParsedProperty>,
        key_span: &ParseSourceSpan,
        interpolated_tokens: Option<&[T]>,
    ) -> bool {
        let Some(expr) = self.parse_interpolation(
            value,
            value_span.unwrap_or(source_span),
            interpolated_tokens,
        ) else {
            return false;
        };
        self.parse_property_ast(
            name,
            expr,
            false,
            source_span.clone(),
            key_span.clone(),
            value_span.cloned(),
            target_matchable_attrs,
            target_props,
        );
        true
    }

    /// Upstream `_parsePropertyAst`.
    #[allow(clippy::too_many_arguments)]
    fn parse_property_ast(
        &mut self,
        name: &str,
        ast: ASTWithSource,
        is_part_of_assignment_binding: bool,
        source_span: ParseSourceSpan,
        key_span: ParseSourceSpan,
        value_span: Option<ParseSourceSpan>,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_props: &mut Vec<ParsedProperty>,
    ) {
        target_matchable_attrs.push((name.to_string(), ast.source.clone().unwrap_or_default()));
        target_props.push(ParsedProperty::new(
            name.to_string(),
            ast,
            if is_part_of_assignment_binding {
                ParsedPropertyType::TwoWay
            } else {
                ParsedPropertyType::Default
            },
            source_span,
            key_span,
            value_span,
        ));
    }

    /// Upstream `_parseAnimation`.
    #[allow(clippy::too_many_arguments)]
    fn parse_animation(
        &mut self,
        name: &str,
        ast: ASTWithSource,
        source_span: ParseSourceSpan,
        key_span: ParseSourceSpan,
        value_span: Option<ParseSourceSpan>,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_props: &mut Vec<ParsedProperty>,
    ) {
        target_matchable_attrs.push((name.to_string(), ast.source.clone().unwrap_or_default()));
        target_props.push(ParsedProperty::new(
            name.to_string(),
            ast,
            ParsedPropertyType::Animation,
            source_span,
            key_span,
            value_span,
        ));
    }

    /// Upstream `_parseLegacyAnimation`.
    #[allow(clippy::too_many_arguments)]
    fn parse_legacy_animation(
        &mut self,
        name: &str,
        expression: Option<&str>,
        source_span: &ParseSourceSpan,
        absolute_offset: usize,
        key_span: ParseSourceSpan,
        value_span: Option<ParseSourceSpan>,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_props: &mut Vec<ParsedProperty>,
    ) {
        if name.is_empty() {
            self.report_error(
                "Animation trigger is missing",
                source_span,
                ParseErrorLevel::Error,
            );
        }

        // This will occur when a @trigger is not paired with an expression. For animations it is
        // valid to not have an expression since */void states will be applied by angular when
        // the element is attached/detached.
        let expression = expression.filter(|e| !e.is_empty()).unwrap_or("undefined");
        let ast = self.parse_binding(
            expression,
            false,
            value_span.as_ref().unwrap_or(source_span),
            absolute_offset,
        );
        target_matchable_attrs.push((name.to_string(), ast.source.clone().unwrap_or_default()));
        target_props.push(ParsedProperty::new(
            name.to_string(),
            ast,
            ParsedPropertyType::LegacyAnimation,
            source_span.clone(),
            key_span,
            value_span,
        ));
    }

    /// Upstream `parseBinding`.
    pub fn parse_binding(
        &mut self,
        value: &str,
        is_host_binding: bool,
        source_span: &ParseSourceSpan,
        absolute_offset: usize,
    ) -> ASTWithSource {
        let ast = if is_host_binding {
            self.expr_parser
                .parse_simple_binding(value, source_span, absolute_offset)
        } else {
            self.expr_parser
                .parse_binding(value, source_span, absolute_offset)
        };
        self.errors.extend(ast.errors.iter().cloned());
        ast
    }

    /// Upstream `createBoundElementProperty`.
    pub fn create_bound_element_property(
        &mut self,
        element_selector: Option<&str>,
        bound_prop: ParsedProperty,
        skip_validation: bool,
        map_property_name: bool,
    ) -> BoundElementProperty {
        if bound_prop.is_legacy_animation() {
            return BoundElementProperty {
                name: bound_prop.name,
                type_: BindingType::LegacyAnimation,
                security_context: SecurityContext::None,
                value: bound_prop.expression,
                unit: None,
                source_span: bound_prop.source_span,
                key_span: Some(bound_prop.key_span),
                value_span: bound_prop.value_span,
            };
        }

        let mut unit: Option<String> = None;
        let mut binding_type: Option<BindingType> = None;
        let mut bound_property_name: Option<String> = None;
        let parts: Vec<&str> = bound_prop.name.split(PROPERTY_PARTS_SEPARATOR).collect();
        let mut security_contexts: Vec<SecurityContext> = Vec::new();

        // Check for special cases (prefix style, attr, class).
        if parts.len() > 1 {
            if parts[0] == ATTRIBUTE_PREFIX {
                let mut name = parts[1..].join(PROPERTY_PARTS_SEPARATOR);
                if !skip_validation || name.starts_with(':') {
                    self.validate_property_or_attribute_name(&name, &bound_prop.source_span, true);
                }
                security_contexts = calc_possible_security_contexts(
                    self.schema_registry,
                    element_selector,
                    &name,
                    true,
                );

                if let Some(ns_separator_idx) = name.find(':') {
                    let ns = name[..ns_separator_idx].to_string();
                    let local = name[ns_separator_idx + 1..].to_string();
                    name = merge_ns_and_name(&ns, &local);
                }
                bound_property_name = Some(name);
                binding_type = Some(BindingType::Attribute);
            } else if parts[0] == CLASS_PREFIX {
                // Class names can contain dots (e.g. `px-3.5`), so everything after the prefix is
                // the name.
                bound_property_name = Some(parts[1..].join(PROPERTY_PARTS_SEPARATOR));
                binding_type = Some(BindingType::Class);
                security_contexts = vec![SecurityContext::None];
            } else if parts[0] == STYLE_PREFIX {
                unit = parts.get(2).map(|u| u.to_string());
                let bound_name = parts[1];
                bound_property_name = Some(if !bound_name.starts_with("--") {
                    bound_name.to_string()
                } else {
                    namespace_css_variable(bound_name)
                });
                binding_type = Some(BindingType::Style);
                security_contexts = vec![SecurityContext::Style];
            } else if parts[0] == ANIMATE_PREFIX {
                bound_property_name = Some(bound_prop.name.clone());
                binding_type = Some(BindingType::Animation);
                security_contexts = vec![SecurityContext::None];
            }
        }

        // If not a special case, use the full property name.
        if bound_property_name.is_none() {
            let mapped_prop_name = self
                .schema_registry
                .get_mapped_prop_name(&bound_prop.name)
                .to_string();
            let name = if map_property_name {
                mapped_prop_name.clone()
            } else {
                bound_prop.name.clone()
            };
            let (ns, local_name) =
                split_ns_name(&name, false).expect("split_ns_name is infallible when not fatal");
            let ns_and_local_name = ns.map(|ns| (ns.to_string(), local_name.to_string()));
            let property_binding_type = if ns_and_local_name.is_some() {
                BindingType::Attribute
            } else if bound_prop.type_ == ParsedPropertyType::TwoWay {
                BindingType::TwoWay
            } else {
                BindingType::Property
            };
            security_contexts = calc_possible_security_contexts(
                self.schema_registry,
                element_selector,
                &mapped_prop_name,
                property_binding_type == BindingType::Attribute,
            );
            if let Some((ns, local_name)) = &ns_and_local_name {
                if !skip_validation || local_name.to_lowercase().starts_with("on") {
                    self.validate_property_or_attribute_name(
                        &format!("{ns}:{local_name}"),
                        &bound_prop.source_span,
                        true,
                    );
                }
            } else if !skip_validation || name.starts_with(':') {
                self.validate_property_or_attribute_name(
                    &mapped_prop_name,
                    &bound_prop.source_span,
                    false,
                );
            }
            binding_type = Some(property_binding_type);
            bound_property_name = Some(name);
        }

        BoundElementProperty {
            name: bound_property_name.unwrap_or_default(),
            type_: binding_type.unwrap_or(BindingType::Property),
            security_context: security_contexts
                .first()
                .copied()
                .unwrap_or(SecurityContext::None),
            value: bound_prop.expression,
            unit,
            source_span: bound_prop.source_span,
            key_span: Some(bound_prop.key_span),
            value_span: bound_prop.value_span,
        }
    }

    /// Upstream `parseEvent`.
    #[allow(clippy::too_many_arguments)]
    pub fn parse_event(
        &mut self,
        name: &str,
        expression: &str,
        is_assignment_event: bool,
        source_span: &ParseSourceSpan,
        handler_span: &ParseSourceSpan,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_events: &mut Vec<ParsedEvent>,
        key_span: &ParseSourceSpan,
    ) {
        if name.is_empty() {
            self.report_error(
                "Event name is missing in binding",
                source_span,
                ParseErrorLevel::Error,
            );
        }

        if is_legacy_animation_label(name) {
            let name = &name[1..];
            let key_span = move_parse_source_span(
                key_span,
                AbsoluteSourceSpan::new(key_span.start.offset + 1, key_span.end.offset),
            );
            self.parse_legacy_animation_event(
                name,
                expression,
                source_span,
                handler_span,
                target_events,
                key_span,
            );
        } else {
            self.parse_regular_event(
                name,
                expression,
                is_assignment_event,
                source_span,
                handler_span,
                target_matchable_attrs,
                target_events,
                key_span,
            );
        }
    }

    /// Upstream `calcPossibleSecurityContexts` (the method).
    pub fn calc_possible_security_contexts(
        &self,
        selector: &str,
        prop_name: &str,
        is_attribute: bool,
    ) -> Vec<SecurityContext> {
        let prop = self.schema_registry.get_mapped_prop_name(prop_name);
        calc_possible_security_contexts(self.schema_registry, Some(selector), prop, is_attribute)
    }

    /// Upstream `parseEventListenerName`: `(eventName, target)`.
    pub fn parse_event_listener_name(raw_name: &str) -> (String, Option<String>) {
        let [target, event_name] = split_at_colon(raw_name, [None, Some(raw_name)]);
        (
            event_name.unwrap_or_default().to_string(),
            target.map(str::to_string),
        )
    }

    /// Upstream `parseLegacyAnimationEventName`: `(eventName, phase)`.
    pub fn parse_legacy_animation_event_name(raw_name: &str) -> (String, Option<String>) {
        let [event_name, phase] = split_at_period(raw_name, [Some(raw_name), None]);
        (
            event_name.unwrap_or_default().to_string(),
            phase.map(str::to_lowercase),
        )
    }

    /// Upstream `_parseLegacyAnimationEvent`.
    fn parse_legacy_animation_event(
        &mut self,
        name: &str,
        expression: &str,
        source_span: &ParseSourceSpan,
        handler_span: &ParseSourceSpan,
        target_events: &mut Vec<ParsedEvent>,
        key_span: ParseSourceSpan,
    ) {
        let (event_name, phase) = Self::parse_legacy_animation_event_name(name);
        let ast = self.parse_action(expression, handler_span);
        target_events.push(ParsedEvent {
            name: event_name.clone(),
            target_or_phase: phase.clone(),
            type_: ParsedEventType::LegacyAnimation,
            handler: ast,
            source_span: source_span.clone(),
            handler_span: handler_span.clone(),
            key_span,
        });

        if event_name.is_empty() {
            self.report_error(
                "Animation event name is missing in binding",
                source_span,
                ParseErrorLevel::Error,
            );
        }
        match phase.filter(|p| !p.is_empty()) {
            Some(phase) => {
                if phase != "start" && phase != "done" {
                    self.report_error(
                        &format!(
                            "The provided animation output phase value \"{phase}\" for \"@{event_name}\" is not supported (use start or done)"
                        ),
                        source_span,
                        ParseErrorLevel::Error,
                    );
                }
            }
            None => self.report_error(
                &format!(
                    "The animation trigger output event (@{event_name}) is missing its phase value name (start or done are currently supported)"
                ),
                source_span,
                ParseErrorLevel::Error,
            ),
        }
    }

    /// Upstream `_parseRegularEvent`.
    #[allow(clippy::too_many_arguments)]
    fn parse_regular_event(
        &mut self,
        name: &str,
        expression: &str,
        is_assignment_event: bool,
        source_span: &ParseSourceSpan,
        handler_span: &ParseSourceSpan,
        target_matchable_attrs: &mut Vec<(String, String)>,
        target_events: &mut Vec<ParsedEvent>,
        key_span: &ParseSourceSpan,
    ) {
        // long format: 'target: eventName'
        let (event_name, target) = Self::parse_event_listener_name(name);
        let prev_error_count = self.errors.len();
        let ast = self.parse_action(expression, handler_span);
        let is_valid = self.errors.len() == prev_error_count;
        target_matchable_attrs.push((name.to_string(), ast.source.clone().unwrap_or_default()));

        // Don't try to validate assignment events if there were other parsing errors to avoid
        // adding more noise to the error logs.
        if is_assignment_event && is_valid && !is_allowed_assignment_event(&ast.ast) {
            self.report_error(
                "Unsupported expression in a two-way binding",
                source_span,
                ParseErrorLevel::Error,
            );
        }

        let mut event_type = ParsedEventType::Regular;
        if is_assignment_event {
            event_type = ParsedEventType::TwoWay;
        }
        if name.starts_with(&format!("{ANIMATE_PREFIX}{PROPERTY_PARTS_SEPARATOR}")) {
            event_type = ParsedEventType::Animation;
        }

        target_events.push(ParsedEvent {
            name: event_name,
            target_or_phase: target,
            type_: event_type,
            handler: ast,
            source_span: source_span.clone(),
            handler_span: handler_span.clone(),
            key_span: key_span.clone(),
        });
        // Don't detect directives for event names for now, so don't add the event name to the
        // matchableAttrs.
    }

    /// Upstream `_parseAction`.
    fn parse_action(&mut self, value: &str, source_span: &ParseSourceSpan) -> ASTWithSource {
        let absolute_offset = source_span.start.offset;
        let ast = self
            .expr_parser
            .parse_action(value, source_span, absolute_offset);
        self.errors.extend(ast.errors.iter().cloned());
        if ast.ast.is_empty_expr() {
            self.report_error(
                "Empty expressions are not allowed",
                source_span,
                ParseErrorLevel::Error,
            );
            return self.expr_parser.wrap_literal_primitive_at(
                Some("ERROR"),
                source_span,
                absolute_offset,
            );
        }
        ast
    }

    /// Upstream `_reportError`.
    fn report_error(
        &mut self,
        message: &str,
        source_span: &ParseSourceSpan,
        level: ParseErrorLevel,
    ) {
        self.errors
            .push(ParseError::with_level(source_span.clone(), message, level));
    }

    /// Upstream `_validatePropertyOrAttributeName`.
    fn validate_property_or_attribute_name(
        &mut self,
        prop_name: &str,
        source_span: &ParseSourceSpan,
        is_attr: bool,
    ) {
        let report = if is_attr {
            self.schema_registry.validate_attribute(prop_name)
        } else {
            self.schema_registry.validate_property(prop_name)
        };
        if report.error {
            let msg = report.msg.unwrap_or_default();
            self.report_error(&msg, source_span, ParseErrorLevel::Error);
        }
    }
}

/// Upstream `_isAllowedAssignmentEvent`: whether a parsed AST may be used within the event side
/// of a two-way binding.
fn is_allowed_assignment_event(ast: &AST) -> bool {
    match ast {
        AST::NonNullAssert(assert) => is_allowed_assignment_event(&assert.expression),
        AST::Call(call)
            if call.args.len() == 1
                && matches!(
                    &*call.receiver,
                    AST::PropertyRead(read)
                        if read.name == "$any" && read.receiver.is_implicit_receiver()
                ) =>
        {
            is_allowed_assignment_event(&call.args[0])
        }
        AST::PropertyRead(_) | AST::KeyedRead(_) => !has_recursive_safe_receiver(ast),
        _ => false,
    }
}

/// Upstream `hasRecursiveSafeReceiver`.
fn has_recursive_safe_receiver(ast: &AST) -> bool {
    match ast {
        AST::SafePropertyRead(_) | AST::SafeKeyedRead(_) => true,
        AST::ParenthesizedExpression(p) => has_recursive_safe_receiver(&p.expression),
        AST::PropertyRead(read) => has_recursive_safe_receiver(&read.receiver),
        AST::KeyedRead(read) => has_recursive_safe_receiver(&read.receiver),
        AST::Call(call) => has_recursive_safe_receiver(&call.receiver),
        _ => false,
    }
}

fn is_legacy_animation_label(name: &str) -> bool {
    name.starts_with('@')
}

/// Upstream `calcPossibleSecurityContexts` (the function).
pub fn calc_possible_security_contexts(
    registry: &dyn ElementSchemaRegistry,
    selector: Option<&str>,
    prop_name: &str,
    is_attribute: bool,
) -> Vec<SecurityContext> {
    let (namespace_key, base_selector) = match selector {
        Some(selector) => {
            let (ns, name) = split_ns_name(selector, false).unwrap_or((None, selector));
            (ns.map(str::to_string), Some(name.to_string()))
        }
        None => (None, None),
    };
    let name_to_context = |el_name: &str| {
        let (ns_str, name) = split_ns_name(el_name, false).unwrap_or((None, el_name));
        let ns = ns_str.map(str::to_string).or_else(|| namespace_key.clone());
        let full_name = match ns {
            Some(ns) if !ns.is_empty() => format!(":{ns}:{name}"),
            _ => name.to_string(),
        };
        registry.security_context(&full_name, prop_name, is_attribute)
    };

    let all_known_elements: Vec<String> = registry
        .all_known_element_names()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut ctxs: Vec<SecurityContext> = Vec::new();
    match base_selector {
        None => ctxs.extend(all_known_elements.iter().map(|el| name_to_context(el))),
        Some(base_selector) => {
            // Upstream lets `CssSelector.parse` throw on an invalid selector; the analyzer reports
            // invalid selectors, so they contribute no element names here.
            for selector in CssSelector::parse(&base_selector).unwrap_or_default() {
                let mut element_names: Vec<String> = match &selector.element {
                    Some(element) => vec![element.clone()],
                    None => all_known_elements.clone(),
                };
                if let Some(element) = &selector.element {
                    if !registry.has_element(element, &[]) {
                        let svg_element = format!(":{SVG_NAMESPACE}:{element}");
                        let math_element = format!(":{MATH_ML_NAMESPACE}:{element}");
                        if registry.has_element(&svg_element, &[]) {
                            element_names = vec![svg_element];
                        } else if registry.has_element(&math_element, &[]) {
                            element_names = vec![math_element];
                        }
                    }
                }
                let not_element_names: Vec<Option<String>> = selector
                    .not_selectors
                    .iter()
                    .filter(|s| s.is_element_selector())
                    .map(|s| s.element.as_ref().map(|e| e.to_lowercase()))
                    .collect();
                let is_excluded =
                    |name: &str| not_element_names.iter().any(|n| n.as_deref() == Some(name));
                for el_name in element_names {
                    let lower = el_name.to_lowercase();
                    let local = split_ns_name(&lower, true).map_or(lower.as_str(), |(_, l)| l);
                    if !is_excluded(&lower) && !is_excluded(local) {
                        ctxs.push(name_to_context(&el_name));
                    }
                }
            }
        }
    }
    if ctxs.is_empty() {
        return vec![SecurityContext::None];
    }
    // `Array.from(new Set(ctxs)).sort()`: the values are single digits, so the default
    // (string) sort orders them numerically.
    let mut unique: Vec<SecurityContext> = Vec::new();
    for ctx in ctxs {
        if !unique.contains(&ctx) {
            unique.push(ctx);
        }
    }
    unique.sort_by_key(|ctx| *ctx as u8);
    unique
}

/// Upstream `moveParseSourceSpan`: a new span based off `source_span`, moved to the absolute
/// offsets of `absolute_span`.
pub fn move_parse_source_span(
    source_span: &ParseSourceSpan,
    absolute_span: AbsoluteSourceSpan,
) -> ParseSourceSpan {
    // The difference of two absolute offsets provides the relative offset.
    let start_diff = absolute_span.start as isize - source_span.start.offset as isize;
    let end_diff = absolute_span.end as isize - source_span.end.offset as isize;
    ParseSourceSpan::with_full_start(
        source_span.start.move_by(start_diff),
        source_span.end.move_by(end_diff),
        source_span.full_start.move_by(start_diff),
        source_span.details.clone(),
    )
}

/// A `null` list of interpolated tokens, for callers of `parse_interpolation` without tokens.
pub type NoTokens = NoInterpolatedTokens;
