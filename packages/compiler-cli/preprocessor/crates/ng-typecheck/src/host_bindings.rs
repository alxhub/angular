//! Creation of the host element of a directive, used to type-check its host bindings (upstream
//! `typecheck/host_bindings.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/host_bindings.ts

use ng_template_parser::binding_parser::BindingParser;
use ng_template_parser::directive_matching::CssSelector;
use ng_template_parser::expression_parser::ast::{
    ASTWithSource, AbsoluteSourceSpan, BindingType, Call, ImplicitReceiver, KeyedRead,
    LiteralPrimitive, LiteralValue, ParseSpan, ParsedEvent, ParsedEventType, PropertyRead,
    TemplateLiteral, ThisReceiver, AST,
};
use ng_template_parser::make_binding_parser;
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{BoundAttribute, BoundEvent, HostElement};
use ng_template_parser::schema::dom_security_schema::SecurityContext;

/// Comment attached to an AST node that serves as a guard to distinguish nodes
/// used for type checking host bindings from ones used for templates.
pub const HOST_BINDING_GUARD_COMMENT_TEXT: &str = "hostBindingsBlockGuard";

/// Upstream's `ParseSpan(-1, -1)`: the dummy span of synthesized expressions, which isn't used
/// for type checking. `ParseSpan` offsets are unsigned here, so `usize::MAX` stands for `-1`.
const DUMMY_SPAN: ParseSpan = ParseSpan {
    start: usize::MAX,
    end: usize::MAX,
};

/// The kind of a [`StaticSourceNode`] (`'string' | 'identifier'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticSourceNodeKind {
    String,
    Identifier,
}

/// Represents information extracted from the source AST (upstream `SourceNode`).
#[derive(Debug, Clone, PartialEq)]
pub enum SourceNode {
    Static(StaticSourceNode),
    /// `{kind: 'unspecified', sourceSpan}`.
    Unspecified {
        source_span: ParseSourceSpan,
    },
}

impl SourceNode {
    /// Location information about the node.
    pub fn source_span(&self) -> &ParseSourceSpan {
        match self {
            SourceNode::Static(node) => &node.source_span,
            SourceNode::Unspecified { source_span } => source_span,
        }
    }

    /// The node if it is a static string (`node.kind === 'string'`).
    fn as_string(&self) -> Option<&StaticSourceNode> {
        match self {
            SourceNode::Static(node) if node.kind == StaticSourceNodeKind::String => Some(node),
            _ => None,
        }
    }
}

/// A `SourceNode` which represents a static expression (upstream `StaticSourceNode`).
#[derive(Debug, Clone, PartialEq)]
pub struct StaticSourceNode {
    pub kind: StaticSourceNodeKind,
    /// Raw source code of the node (e.g. strings include the quotes).
    pub source: String,
    /// Actual text of the node (e.g. value inside the quotes in strings).
    pub text: String,
    /// Location information about the node.
    pub source_span: ParseSourceSpan,
}

/// A single binding inside the `host` object of a directive (upstream
/// `HostObjectLiteralBinding`).
#[derive(Debug, Clone, PartialEq)]
pub struct HostObjectLiteralBinding {
    /// Node representing the key of the binding.
    pub key: SourceNode,
    /// Node representing the value of the binding.
    pub value: SourceNode,
    /// Location information about the entire binding.
    pub source_span: ParseSourceSpan,
}

/// A single binding declared by a `@HostListener` decorator on a class member (upstream
/// `HostListenerDecorator`).
#[derive(Debug, Clone, PartialEq)]
pub struct HostListenerDecorator {
    /// Node declaring the name of the event (e.g. first argument of `@HostListener`).
    pub event_name: Option<SourceNode>,
    /// Node representing the name of the member that was decorated.
    pub member_name: StaticSourceNode,
    /// Location information about the member that the decorator is set on.
    pub member_span: ParseSourceSpan,
    /// Arguments passed to the event.
    pub arguments: Vec<SourceNode>,
    /// Location information about the decorator.
    pub decorator_span: ParseSourceSpan,
}

/// A single binding declared by the `@HostBinding` decorator on a class member (upstream
/// `HostBindingDecorator`).
#[derive(Debug, Clone, PartialEq)]
pub struct HostBindingDecorator {
    /// Node representing the name of the member that was decorated.
    pub member_name: StaticSourceNode,
    /// Location information about the member that the decorator is set on.
    pub member_span: ParseSourceSpan,
    /// Arguments passed into the decorator
    pub arguments: Vec<SourceNode>,
    /// Location information about the decorator.
    pub decorator_span: ParseSourceSpan,
}

/// The kind of class whose host element is created (`'component' | 'directive'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostElementType {
    Component,
    Directive,
}

impl HostElementType {
    pub fn as_str(self) -> &'static str {
        match self {
            HostElementType::Component => "component",
            HostElementType::Directive => "directive",
        }
    }
}

/// Creates an AST node that represents the host element of a directive.
/// Can return `None` if there are no valid bindings to be checked.
pub fn create_host_element(
    type_: HostElementType,
    selector: Option<&str>,
    name_span: &ParseSourceSpan,
    host_object_literal_bindings: &[HostObjectLiteralBinding],
    host_binding_decorators: &[HostBindingDecorator],
    host_listener_decorators: &[HostListenerDecorator],
) -> Option<HostElement> {
    let mut bindings: Vec<BoundAttribute> = Vec::new();
    let mut listeners: Vec<BoundEvent> = Vec::new();
    let mut parser: Option<BindingParser<'static>> = None;

    for binding in host_object_literal_bindings {
        // We only support type checking of static bindings.
        let parser = parser.get_or_insert_with(|| make_binding_parser(false));
        create_node_from_host_literal_property(binding, parser, &mut bindings, &mut listeners);
    }

    for decorator in host_binding_decorators {
        create_node_from_binding_decorator(decorator, &mut bindings);
    }

    for decorator in host_listener_decorators {
        let parser = parser.get_or_insert_with(|| make_binding_parser(false));
        create_node_from_listener_decorator(decorator, parser, &mut listeners);
    }

    // The element will be a no-op if there are no bindings.
    if bindings.is_empty() && listeners.is_empty() {
        return None;
    }

    let mut tag_names: Vec<String> = Vec::new();

    if let Some(selector) = selector {
        // Upstream's `CssSelector.parse` throws on invalid selectors; those are reported when
        // the directive is analyzed, so an invalid selector contributes no tag names here.
        let parts = CssSelector::parse(selector).unwrap_or_default();

        for part in parts {
            if let Some(element) = part.element {
                tag_names.push(element);
            }
        }
    }

    // If none of the selectors have a tag name, fall back to `ng-component`/`ng-directive`.
    // This is how the runtime handles components without tag names as well.
    if tag_names.is_empty() {
        tag_names.push(format!("ng-{}", type_.as_str()));
    }

    Some(HostElement::new(
        tag_names,
        bindings,
        listeners,
        name_span.clone(),
    ))
}

/// Creates an AST node that can be used as a guard in `if` statements to distinguish TypeScript
/// nodes used for checking host bindings from ones used for checking templates.
pub fn create_host_bindings_block_guard() -> String {
    // Note that the comment text is quite generic. This doesn't really matter, because it is
    // used only inside a TCB and there's no way for users to produce a comment there.
    // `true /*hostBindingsBlockGuard*/`.
    // Wrap the expression in parentheses to ensure that the comment is attached to the correct node.
    format!("(true /*{HOST_BINDING_GUARD_COMMENT_TEXT}*/)")
}

/// If possible, creates and tracks the relevant AST node for a binding declared
/// through a property on the `host` literal.
fn create_node_from_host_literal_property(
    binding: &HostObjectLiteralBinding,
    parser: &mut BindingParser<'_>,
    bindings: &mut Vec<BoundAttribute>,
    listeners: &mut Vec<BoundEvent>,
) {
    // TODO(crisbeto): surface parsing errors here, because currently they just get ignored.
    // They'll still get reported when the handler tries to parse the bindings, but here we
    // can highlight the nodes more accurately.
    let HostObjectLiteralBinding {
        key,
        value,
        source_span,
    } = binding;

    let (Some(key), Some(value)) = (key.as_string(), value.as_string()) else {
        return;
    };

    if let Some(name) = key
        .text
        .strip_prefix('[')
        .and_then(|text| text.strip_suffix(']'))
    {
        let (attr_name, type_) = infer_bound_attribute(name);
        let mut ast = parser.parse_binding(
            &value.text,
            true,
            &value.source_span,
            value.source_span.start.offset,
        );
        if !ast.errors.is_empty() {
            return; // See TODO above.
        }

        fixup_spans(&mut ast, value);
        bindings.push(BoundAttribute {
            name: attr_name,
            type_,
            security_context: SecurityContext::None,
            value: ast,
            unit: None,
            source_span: source_span.clone(),
            key_span: key.source_span.clone(),
            value_span: Some(value.source_span.clone()),
            i18n: None,
        });
    } else if let Some(name) = key
        .text
        .strip_prefix('(')
        .and_then(|text| text.strip_suffix(')'))
    {
        let mut events: Vec<ParsedEvent> = Vec::new();

        parser.parse_event(
            name,
            &value.text,
            false,
            source_span,
            &value.source_span,
            &mut Vec::new(),
            &mut events,
            &key.source_span,
        );

        if events.is_empty() || !events[0].handler.errors.is_empty() {
            return; // See TODO above.
        }

        let mut event = events.swap_remove(0);
        fixup_spans(&mut event.handler, value);
        listeners.push(BoundEvent::from_parsed_event(event));
    }
}

/// If possible, creates and tracks a bound attribute node from a `HostBinding` decorator.
fn create_node_from_binding_decorator(
    decorator: &HostBindingDecorator,
    bindings: &mut Vec<BoundAttribute>,
) {
    let args = &decorator.arguments;

    // The first parameter is optional. If omitted, the name
    // of the class member is used as the property.
    let name_node: &StaticSourceNode = if args.is_empty() {
        &decorator.member_name
    } else if let Some(arg) = args[0].as_string() {
        arg
    } else {
        return;
    };

    // We can't synthesize a fake expression here and pass it through the binding parser, because
    // it constructs all the spans based on the source code origin and they aren't easily mappable
    // back to the source. E.g. `@HostBinding('foo') id = '123'` in source code would look
    // something like `[foo]="this.id"` in the AST. Instead we construct the expressions
    // manually here. Note that we use a dummy span with -1/-1 as offsets, because it isn't
    // used for type checking and constructing it accurately would take some effort.
    let span = DUMMY_SPAN;
    let property_start = decorator.member_span.start.offset;
    let receiver = AST::ThisReceiver(ThisReceiver {
        span,
        source_span: AbsoluteSourceSpan::new(property_start, property_start),
    });
    let name_span = AbsoluteSourceSpan::new(
        name_node.source_span.start.offset,
        name_node.source_span.end.offset,
    );
    let read = member_read(&decorator.member_name, span, name_span, receiver);
    let (attr_name, type_) = infer_bound_attribute(&name_node.text);

    bindings.push(BoundAttribute {
        name: attr_name,
        type_,
        security_context: SecurityContext::None,
        value: ast_with_source(read),
        unit: None,
        source_span: decorator.decorator_span.clone(),
        key_span: name_node.source_span.clone(),
        value_span: Some(decorator.decorator_span.clone()),
        i18n: None,
    });
}

/// If possible, creates and tracks a bound event node from a `HostBinding` decorator.
fn create_node_from_listener_decorator(
    decorator: &HostListenerDecorator,
    parser: &mut BindingParser<'_>,
    listeners: &mut Vec<BoundEvent>,
) {
    let Some(event_name_node) = decorator
        .event_name
        .as_ref()
        .and_then(SourceNode::as_string)
    else {
        return;
    };

    // We can't synthesize a fake expression here and pass it through the binding parser, because
    // it constructs all the spans based on the source code origin and they aren't easily mappable
    // back to the source. E.g. `@HostListener('foo') handleFoo() {}` in source code would look
    // something like `(foo)="handleFoo()"` in the AST. Instead we construct the expressions
    // manually here. Note that we use a dummy span with -1/-1 as offsets, because it isn't
    // used for type checking and constructing it accurately would take some effort.
    let dummy_span = DUMMY_SPAN;
    let mut arg_nodes: Vec<AST> = Vec::new();
    let method_start = decorator.member_span.start.offset;
    let method_receiver = AST::ThisReceiver(ThisReceiver {
        span: dummy_span,
        source_span: AbsoluteSourceSpan::new(method_start, method_start),
    });
    let name_span = AbsoluteSourceSpan::new(
        decorator.member_name.source_span.start.offset,
        decorator.member_name.source_span.end.offset,
    );
    let receiver = member_read(
        &decorator.member_name,
        dummy_span,
        name_span,
        method_receiver,
    );

    for arg in &decorator.arguments {
        // If the parameter is a static string, parse it using the binding parser since it can be any
        // expression, otherwise treat it as `any` so the rest of the parameters can be checked.
        if let Some(arg) = arg.as_string() {
            let span = &arg.source_span;
            let mut ast = parser.parse_binding(&arg.text, true, span, span.start.offset);
            fixup_spans(&mut ast, arg);
            // Upstream pushes the `ASTWithSource`, which is an `AST` there and translates as
            // the expression it wraps; the expression enum here has no such variant.
            arg_nodes.push(ast.ast);
        } else {
            // Represents `$any(0)`. We need to construct it manually in order to set the right spans.
            let expression_span = AbsoluteSourceSpan::new(
                arg.source_span().start.offset,
                arg.source_span().end.offset,
            );
            let any_read = AST::PropertyRead(PropertyRead {
                span: dummy_span,
                source_span: expression_span,
                name_span: expression_span,
                receiver: Box::new(AST::ImplicitReceiver(ImplicitReceiver {
                    span: dummy_span,
                    source_span: expression_span,
                })),
                name: "$any".to_string(),
            });
            let any_call = AST::Call(Call {
                span: dummy_span,
                source_span: expression_span,
                receiver: Box::new(any_read),
                args: vec![AST::LiteralPrimitive(LiteralPrimitive {
                    span: dummy_span,
                    source_span: expression_span,
                    value: LiteralValue::Number(0.0),
                })],
                argument_span: expression_span,
            });
            arg_nodes.push(any_call);
        }
    }

    let call_node = AST::Call(Call {
        span: dummy_span,
        source_span: name_span,
        receiver: Box::new(receiver),
        args: arg_nodes,
        // Upstream passes the `ParseSpan(-1, -1)` as the argument span.
        argument_span: AbsoluteSourceSpan::new(dummy_span.start, dummy_span.end),
    });
    let type_: ParsedEventType;
    let event_name: String;
    let phase: Option<String>;
    let target: Option<String>;

    if event_name_node.text.starts_with('@') {
        let parsed_name = BindingParser::parse_legacy_animation_event_name(&event_name_node.text);
        type_ = ParsedEventType::LegacyAnimation;
        event_name = parsed_name.0;
        phase = parsed_name.1;
        target = None;
    } else {
        let parsed_name = BindingParser::parse_event_listener_name(&event_name_node.text);
        type_ = if parsed_name.0.starts_with("animate.") {
            ParsedEventType::Animation
        } else {
            ParsedEventType::Regular
        };
        event_name = parsed_name.0;
        target = parsed_name.1;
        phase = None;
    }

    listeners.push(BoundEvent {
        name: event_name,
        type_,
        handler: ast_with_source(call_node),
        target,
        phase,
        source_span: decorator.decorator_span.clone(),
        handler_span: decorator.decorator_span.clone(),
        key_span: event_name_node.source_span.clone(),
    });
}

/// Reads the decorated member off `receiver`: `receiver['name']` for members with string names,
/// else `receiver.name`.
fn member_read(
    member_name: &StaticSourceNode,
    span: ParseSpan,
    name_span: AbsoluteSourceSpan,
    receiver: AST,
) -> AST {
    match member_name.kind {
        StaticSourceNodeKind::String => AST::KeyedRead(KeyedRead {
            span,
            source_span: name_span,
            receiver: Box::new(receiver),
            key: Box::new(AST::LiteralPrimitive(LiteralPrimitive {
                span,
                source_span: name_span,
                value: LiteralValue::String(member_name.text.clone()),
            })),
        }),
        StaticSourceNodeKind::Identifier => AST::PropertyRead(PropertyRead {
            span,
            source_span: name_span,
            name_span,
            receiver: Box::new(receiver),
            name: member_name.text.clone(),
        }),
    }
}

/// Wraps a synthesized expression into the `ASTWithSource` bound attributes and events hold.
/// Upstream stores the bare `AST` there; the wrapper carries the expression's own spans and no
/// source, so it is transparent to the code reading it.
fn ast_with_source(ast: AST) -> ASTWithSource {
    ASTWithSource {
        span: ast.span(),
        source_span: ast.source_span(),
        ast,
        source: None,
        location: String::new(),
        errors: Vec::new(),
    }
}

/// Infers the attribute name and binding type of a bound attribute based on its raw name.
fn infer_bound_attribute(name: &str) -> (String, BindingType) {
    const ATTR_PREFIX: &str = "attr.";
    const CLASS_PREFIX: &str = "class.";
    const STYLE_PREFIX: &str = "style.";
    const ANIMATION_PREFIX: &str = "animate.";
    const LEGACY_ANIMATION_PREFIX: &str = "@";

    // Infer the binding type based on the prefix.
    if let Some(attr_name) = name.strip_prefix(ATTR_PREFIX) {
        (attr_name.to_string(), BindingType::Attribute)
    } else if let Some(attr_name) = name.strip_prefix(CLASS_PREFIX) {
        (attr_name.to_string(), BindingType::Class)
    } else if let Some(attr_name) = name.strip_prefix(STYLE_PREFIX) {
        (attr_name.to_string(), BindingType::Style)
    } else if name.starts_with(ANIMATION_PREFIX) {
        (name.to_string(), BindingType::Animation)
    } else if let Some(attr_name) = name.strip_prefix(LEGACY_ANIMATION_PREFIX) {
        (attr_name.to_string(), BindingType::LegacyAnimation)
    } else {
        (name.to_string(), BindingType::Property)
    }
}

/// Adjusts the spans of a parsed AST so that they're appropriate for a host bindings context.
fn fixup_spans(ast: &mut ASTWithSource, node: &StaticSourceNode) {
    // When parsing the initializer as a property/event binding, we use `.text` which excludes escaped
    // quotes and is generally what we want, because preserving them would result in a parser error,
    // however it has the downside in that the spans of the expressions following the escaped
    // characters are no longer accurate relative to the source code. The more escaped characters
    // there are before a node, the more inaccurate its span will be. If we detect cases like that,
    // we override the spans of all nodes following the escaped string to point to the entire
    // initializer string so that we don't surface diagnostics with mangled spans. This isn't ideal,
    // but is likely rare in user code. See upstream for the workarounds that were attempted and
    // ultimately discarded.
    let Some(escape_index) = node
        .source
        .get(1..)
        .and_then(|rest| rest.find('\\'))
        .map(|index| index + 1)
    else {
        return;
    };

    let start = node.source_span.start.offset;
    let end = node.source_span.end.offset;
    let new_span = ParseSpan::new(0, end - start);
    let new_source_span = AbsoluteSourceSpan::new(start, end);
    // `ASTWithSource.visit` dispatches straight to the wrapped expression, so the visitor's
    // `visit` (the replacement) only runs on the expression's descendants.
    ReplaceSpanVisitor {
        after_index: escape_index,
        override_span: new_span,
        override_source_span: new_source_span,
    }
    .visit_children(&mut ast.ast);
}

/// Visitor that replaces the spans of all nodes with new ones,
/// if they're defined after a specific index.
struct ReplaceSpanVisitor {
    after_index: usize,
    override_span: ParseSpan,
    override_source_span: AbsoluteSourceSpan,
}

impl ReplaceSpanVisitor {
    /// Upstream's `visit` override.
    fn visit(&mut self, ast: &mut AST) {
        // Only nodes after the index need to be adjusted, but all nodes should be visited.
        let span = ast.span();
        if span.start >= self.after_index || span.end >= self.after_index {
            self.replace_spans(ast);
        }
        self.visit_children(ast);
    }

    fn visit_all(&mut self, asts: &mut [AST]) {
        for ast in asts {
            self.visit(ast);
        }
    }

    /// Sets `span` and `sourceSpan` of `ast`, plus the `nameSpan` of `ASTWithName` nodes and the
    /// `argumentSpan` of calls.
    fn replace_spans(&self, ast: &mut AST) {
        let span = self.override_span;
        let source_span = self.override_source_span;
        macro_rules! replace {
            ($node:expr) => {{
                $node.span = span;
                $node.source_span = source_span;
            }};
        }
        match ast {
            AST::PropertyRead(n) => {
                replace!(n);
                n.name_span = source_span;
            }
            AST::SafePropertyRead(n) => {
                replace!(n);
                n.name_span = source_span;
            }
            AST::BindingPipe(n) => {
                replace!(n);
                n.name_span = source_span;
            }
            AST::Call(n) => {
                replace!(n);
                n.argument_span = source_span;
            }
            AST::SafeCall(n) => {
                replace!(n);
                n.argument_span = source_span;
            }
            AST::EmptyExpr(n) => replace!(n),
            AST::ImplicitReceiver(n) => replace!(n),
            AST::ThisReceiver(n) => replace!(n),
            AST::Chain(n) => replace!(n),
            AST::Conditional(n) => replace!(n),
            AST::KeyedRead(n) => replace!(n),
            AST::SafeKeyedRead(n) => replace!(n),
            AST::LiteralPrimitive(n) => replace!(n),
            AST::LiteralArray(n) => replace!(n),
            AST::SpreadElement(n) => replace!(n),
            AST::LiteralMap(n) => replace!(n),
            AST::Interpolation(n) => replace!(n),
            AST::Binary(n) => replace!(n),
            AST::Unary(n) => replace!(n),
            AST::PrefixNot(n) => replace!(n),
            AST::TypeofExpression(n) => replace!(n),
            AST::VoidExpression(n) => replace!(n),
            AST::NonNullAssert(n) => replace!(n),
            AST::TaggedTemplateLiteral(n) => replace!(n),
            AST::TemplateLiteral(n) => replace!(n),
            AST::ParenthesizedExpression(n) => replace!(n),
            AST::ArrowFunction(n) => replace!(n),
            AST::RegularExpressionLiteral(n) => replace!(n),
        }
    }

    /// Upstream `RecursiveAstVisitor`'s `visit*` methods: visits the children of `ast`.
    fn visit_children(&mut self, ast: &mut AST) {
        match ast {
            AST::Unary(n) => self.visit(&mut n.expr),
            AST::Binary(n) => {
                self.visit(&mut n.left);
                self.visit(&mut n.right);
            }
            AST::Chain(n) => self.visit_all(&mut n.expressions),
            AST::Conditional(n) => {
                self.visit(&mut n.condition);
                self.visit(&mut n.true_exp);
                self.visit(&mut n.false_exp);
            }
            AST::BindingPipe(n) => {
                self.visit(&mut n.exp);
                self.visit_all(&mut n.args);
            }
            AST::Interpolation(n) => self.visit_all(&mut n.expressions),
            AST::KeyedRead(n) => {
                self.visit(&mut n.receiver);
                self.visit(&mut n.key);
            }
            AST::LiteralArray(n) => self.visit_all(&mut n.expressions),
            AST::LiteralMap(n) => self.visit_all(&mut n.values),
            AST::PrefixNot(n) => self.visit(&mut n.expression),
            AST::TypeofExpression(n) => self.visit(&mut n.expression),
            AST::VoidExpression(n) => self.visit(&mut n.expression),
            AST::NonNullAssert(n) => self.visit(&mut n.expression),
            AST::PropertyRead(n) => self.visit(&mut n.receiver),
            AST::SafePropertyRead(n) => self.visit(&mut n.receiver),
            AST::SafeKeyedRead(n) => {
                self.visit(&mut n.receiver);
                self.visit(&mut n.key);
            }
            AST::Call(n) => {
                self.visit(&mut n.receiver);
                self.visit_all(&mut n.args);
            }
            AST::SafeCall(n) => {
                self.visit(&mut n.receiver);
                self.visit_all(&mut n.args);
            }
            AST::TemplateLiteral(n) => self.visit_template_literal(n),
            AST::TaggedTemplateLiteral(n) => {
                self.visit(&mut n.tag);
                // `this.visit(ast.template)`: the template literal is a node of its own.
                self.visit_template_literal_node(&mut n.template);
            }
            AST::ParenthesizedExpression(n) => self.visit(&mut n.expression),
            AST::ArrowFunction(n) => self.visit(&mut n.body),
            AST::SpreadElement(n) => self.visit(&mut n.expression),
            AST::EmptyExpr(_)
            | AST::ImplicitReceiver(_)
            | AST::ThisReceiver(_)
            | AST::LiteralPrimitive(_)
            | AST::RegularExpressionLiteral(_) => {}
        }
    }

    /// `visit` on a template literal held outside an [`AST`] (the template of a tagged
    /// template literal).
    fn visit_template_literal_node(&mut self, ast: &mut TemplateLiteral) {
        if ast.span.start >= self.after_index || ast.span.end >= self.after_index {
            ast.span = self.override_span;
            ast.source_span = self.override_source_span;
        }
        self.visit_template_literal(ast);
    }

    fn visit_template_literal(&mut self, ast: &mut TemplateLiteral) {
        // Iterate in the declaration order. Note that there will
        // always be one expression less than the number of elements.
        for (i, element) in ast.elements.iter_mut().enumerate() {
            // `this.visit(element)`: elements are nodes without children.
            if element.span.start >= self.after_index || element.span.end >= self.after_index {
                element.span = self.override_span;
                element.source_span = self.override_source_span;
            }

            if let Some(expression) = ast.expressions.get_mut(i) {
                self.visit(expression);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile};

    use super::*;

    /// A class declaration whose snippets the tests point source nodes at.
    struct Source {
        file: Arc<ParseSourceFile>,
    }

    impl Source {
        fn new(content: &str) -> Self {
            Self {
                file: ParseSourceFile::new(content, "test.ts"),
            }
        }

        fn span_of(&self, snippet: &str) -> ParseSourceSpan {
            let start = self
                .file
                .content
                .find(snippet)
                .unwrap_or_else(|| panic!("{snippet:?} not in source"));
            let end = start + snippet.len();
            ParseSourceSpan::new(
                ParseLocation::new(self.file.clone(), start, 0, start),
                ParseLocation::new(self.file.clone(), end, 0, end),
            )
        }

        /// A string literal node; `snippet` includes the quotes.
        fn string(&self, snippet: &str, text: &str) -> StaticSourceNode {
            StaticSourceNode {
                kind: StaticSourceNodeKind::String,
                source: snippet.to_string(),
                text: text.to_string(),
                source_span: self.span_of(snippet),
            }
        }

        fn identifier(&self, name: &str) -> StaticSourceNode {
            StaticSourceNode {
                kind: StaticSourceNodeKind::Identifier,
                source: name.to_string(),
                text: name.to_string(),
                source_span: self.span_of(name),
            }
        }

        fn literal_binding(
            &self,
            (key, key_text): (&str, &str),
            (value, value_text): (&str, &str),
        ) -> HostObjectLiteralBinding {
            let key = self.string(key, key_text);
            let value = self.string(value, value_text);
            let source_span =
                ParseSourceSpan::new(key.source_span.start.clone(), value.source_span.end.clone());
            HostObjectLiteralBinding {
                key: SourceNode::Static(key),
                value: SourceNode::Static(value),
                source_span,
            }
        }
    }

    fn abs(span: &ParseSourceSpan) -> AbsoluteSourceSpan {
        AbsoluteSourceSpan::new(span.start.offset, span.end.offset)
    }

    fn host_element(
        selector: Option<&str>,
        literals: &[HostObjectLiteralBinding],
        bindings: &[HostBindingDecorator],
        listeners: &[HostListenerDecorator],
        source: &Source,
    ) -> HostElement {
        create_host_element(
            HostElementType::Directive,
            selector,
            &source.span_of("Dir"),
            literals,
            bindings,
            listeners,
        )
        .expect("a host element")
    }

    #[test]
    fn guard() {
        assert_eq!(
            create_host_bindings_block_guard(),
            "(true /*hostBindingsBlockGuard*/)"
        );
    }

    #[test]
    fn no_bindings_create_no_element() {
        let source = Source::new("class Dir {}");
        assert_eq!(
            create_host_element(
                HostElementType::Component,
                Some("my-comp"),
                &source.span_of("Dir"),
                &[],
                &[],
                &[],
            ),
            None
        );
    }

    #[test]
    fn tag_names_come_from_the_selector() {
        let source = Source::new(r#"host: {'[title]': 'value'} class Dir {}"#);
        let literal = source.literal_binding(("'[title]'", "[title]"), ("'value'", "value"));
        let element = host_element(
            Some("button[foo], a, .cls"),
            std::slice::from_ref(&literal),
            &[],
            &[],
            &source,
        );
        assert_eq!(element.tag_names, ["button", "a"]);
        assert_eq!(element.source_span, source.span_of("Dir"));

        let element = host_element(
            Some(".cls"),
            std::slice::from_ref(&literal),
            &[],
            &[],
            &source,
        );
        assert_eq!(element.tag_names, ["ng-directive"]);
        let element = create_host_element(
            HostElementType::Component,
            None,
            &source.span_of("Dir"),
            &[literal],
            &[],
            &[],
        )
        .unwrap();
        assert_eq!(element.tag_names, ["ng-component"]);
    }

    #[test]
    fn literal_property_bindings() {
        let source = Source::new(
            r#"host: {'[attr.aria-label]': 'label', '[class.on]': 'on', '[style.width.px]': 'w', '[@anim]': 'a', '[animate.enter]': 'b', 'title': 'static', '[x]': 'a b'} class Dir {}"#,
        );
        let literals = [
            source.literal_binding(
                ("'[attr.aria-label]'", "[attr.aria-label]"),
                ("'label'", "label"),
            ),
            source.literal_binding(("'[class.on]'", "[class.on]"), ("'on'", "on")),
            source.literal_binding(("'[style.width.px]'", "[style.width.px]"), ("'w'", "w")),
            source.literal_binding(("'[@anim]'", "[@anim]"), ("'a'", "a")),
            source.literal_binding(("'[animate.enter]'", "[animate.enter]"), ("'b'", "b")),
            // Neither a property nor an event binding.
            source.literal_binding(("'title'", "title"), ("'static'", "static")),
            // Parse errors are ignored.
            source.literal_binding(("'[x]'", "[x]"), ("'a b'", "a b")),
        ];
        let element = host_element(None, &literals, &[], &[], &source);
        let summary: Vec<(&str, BindingType)> = element
            .bindings
            .iter()
            .map(|b| (b.name.as_str(), b.type_))
            .collect();
        assert_eq!(
            summary,
            [
                ("aria-label", BindingType::Attribute),
                ("on", BindingType::Class),
                ("width.px", BindingType::Style),
                ("anim", BindingType::LegacyAnimation),
                ("animate.enter", BindingType::Animation),
            ]
        );
        assert!(element.listeners.is_empty());

        let binding = &element.bindings[0];
        assert_eq!(binding.security_context, SecurityContext::None);
        assert_eq!(binding.source_span, literals[0].source_span);
        assert_eq!(binding.key_span, source.span_of("'[attr.aria-label]'"));
        assert_eq!(binding.value_span, Some(source.span_of("'label'")));
        let AST::PropertyRead(read) = &binding.value.ast else {
            panic!("expected a property read, got {:?}", binding.value.ast);
        };
        assert_eq!(read.name, "label");
        // The expression is parsed at the start offset of the value's span.
        let value_start = source.span_of("'label'").start.offset;
        assert_eq!(
            read.source_span,
            AbsoluteSourceSpan::new(value_start, value_start + "label".len())
        );
    }

    #[test]
    fn literal_event_bindings() {
        let source = Source::new(
            r#"host: {'(window:resize)': 'onResize($event)', '(click)': ''} class Dir {}"#,
        );
        let literals = [source.literal_binding(
            ("'(window:resize)'", "(window:resize)"),
            ("'onResize($event)'", "onResize($event)"),
        )];
        let element = host_element(None, &literals, &[], &[], &source);
        assert!(element.bindings.is_empty());
        let [listener] = element.listeners.as_slice() else {
            panic!("expected one listener");
        };
        assert_eq!(listener.name, "resize");
        assert_eq!(listener.target.as_deref(), Some("window"));
        assert_eq!(listener.type_, ParsedEventType::Regular);
        assert_eq!(listener.source_span, literals[0].source_span);
        assert_eq!(listener.handler_span, source.span_of("'onResize($event)'"));
        assert_eq!(listener.key_span, source.span_of("'(window:resize)'"));
        assert!(matches!(listener.handler.ast, AST::Call(_)));
    }

    #[test]
    fn unspecified_literal_nodes_are_skipped() {
        let source = Source::new(r#"host: {'[title]': someConstant} class Dir {}"#);
        let literal = HostObjectLiteralBinding {
            key: SourceNode::Static(source.string("'[title]'", "[title]")),
            value: SourceNode::Unspecified {
                source_span: source.span_of("someConstant"),
            },
            source_span: source.span_of("'[title]': someConstant"),
        };
        assert_eq!(
            create_host_element(
                HostElementType::Directive,
                None,
                &source.span_of("Dir"),
                &[literal],
                &[],
                &[],
            ),
            None
        );
    }

    #[test]
    fn host_binding_decorators() {
        let source = Source::new(
            r#"class Dir { @HostBinding('class.active') isActive = true; @HostBinding() 'aria-label' = ''; @HostBinding(someName) ignored = 1; }"#,
        );
        let decorators = [
            HostBindingDecorator {
                member_name: source.identifier("isActive"),
                member_span: source.span_of("isActive = true;"),
                arguments: vec![SourceNode::Static(
                    source.string("'class.active'", "class.active"),
                )],
                decorator_span: source.span_of("@HostBinding('class.active')"),
            },
            HostBindingDecorator {
                member_name: source.string("'aria-label'", "aria-label"),
                member_span: source.span_of("'aria-label' = '';"),
                arguments: Vec::new(),
                decorator_span: source.span_of("@HostBinding()"),
            },
            HostBindingDecorator {
                member_name: source.identifier("ignored"),
                member_span: source.span_of("ignored = 1;"),
                arguments: vec![SourceNode::Unspecified {
                    source_span: source.span_of("someName"),
                }],
                decorator_span: source.span_of("@HostBinding(someName)"),
            },
        ];
        let element = host_element(None, &[], &decorators, &[], &source);
        let [active, label] = element.bindings.as_slice() else {
            panic!("expected two bindings, got {:?}", element.bindings);
        };

        assert_eq!(active.name, "active");
        assert_eq!(active.type_, BindingType::Class);
        assert_eq!(active.source_span, decorators[0].decorator_span);
        assert_eq!(active.key_span, source.span_of("'class.active'"));
        assert_eq!(
            active.value_span,
            Some(decorators[0].decorator_span.clone())
        );
        let name_span = abs(&source.span_of("'class.active'"));
        let AST::PropertyRead(read) = &active.value.ast else {
            panic!("expected `this.isActive`, got {:?}", active.value.ast);
        };
        assert_eq!(read.name, "isActive");
        assert_eq!((read.source_span, read.name_span), (name_span, name_span));
        assert_eq!(read.span, DUMMY_SPAN);
        let AST::ThisReceiver(receiver) = read.receiver.as_ref() else {
            panic!("expected a `this` receiver");
        };
        let member_start = decorators[0].member_span.start.offset;
        assert_eq!(
            receiver.source_span,
            AbsoluteSourceSpan::new(member_start, member_start)
        );
        assert_eq!(active.value.source_span, name_span);

        // Members with string names are read with a keyed read; without arguments the member
        // name is the property.
        assert_eq!(label.name, "aria-label");
        assert_eq!(label.type_, BindingType::Property);
        assert_eq!(label.key_span, source.span_of("'aria-label'"));
        let AST::KeyedRead(read) = &label.value.ast else {
            panic!("expected `this['aria-label']`, got {:?}", label.value.ast);
        };
        let AST::LiteralPrimitive(key) = read.key.as_ref() else {
            panic!("expected a literal key");
        };
        assert_eq!(key.value, LiteralValue::String("aria-label".to_string()));
    }

    #[test]
    fn host_listener_decorators() {
        let source = Source::new(
            r#"class Dir { @HostListener('document:keydown', ['$event.key', someArg]) onKey(k, a) {} @HostListener('@anim.Done') onAnim() {} @HostListener(eventName) ignored() {} }"#,
        );
        let decorators = [
            HostListenerDecorator {
                event_name: Some(SourceNode::Static(
                    source.string("'document:keydown'", "document:keydown"),
                )),
                member_name: source.identifier("onKey"),
                member_span: source.span_of("onKey(k, a) {}"),
                arguments: vec![
                    SourceNode::Static(source.string("'$event.key'", "$event.key")),
                    SourceNode::Unspecified {
                        source_span: source.span_of("someArg"),
                    },
                ],
                decorator_span: source
                    .span_of("@HostListener('document:keydown', ['$event.key', someArg])"),
            },
            HostListenerDecorator {
                event_name: Some(SourceNode::Static(
                    source.string("'@anim.Done'", "@anim.Done"),
                )),
                member_name: source.identifier("onAnim"),
                member_span: source.span_of("onAnim() {}"),
                arguments: Vec::new(),
                decorator_span: source.span_of("@HostListener('@anim.Done')"),
            },
            HostListenerDecorator {
                event_name: Some(SourceNode::Unspecified {
                    source_span: source.span_of("eventName"),
                }),
                member_name: source.identifier("ignored"),
                member_span: source.span_of("ignored() {}"),
                arguments: Vec::new(),
                decorator_span: source.span_of("@HostListener(eventName)"),
            },
        ];
        let element = host_element(None, &[], &[], &decorators, &source);
        let [keydown, anim] = element.listeners.as_slice() else {
            panic!("expected two listeners, got {:?}", element.listeners);
        };

        assert_eq!(keydown.name, "keydown");
        assert_eq!(keydown.target.as_deref(), Some("document"));
        assert_eq!(keydown.phase, None);
        assert_eq!(keydown.type_, ParsedEventType::Regular);
        assert_eq!(keydown.source_span, decorators[0].decorator_span);
        assert_eq!(keydown.handler_span, decorators[0].decorator_span);
        assert_eq!(keydown.key_span, source.span_of("'document:keydown'"));
        let AST::Call(call) = &keydown.handler.ast else {
            panic!("expected a call, got {:?}", keydown.handler.ast);
        };
        assert_eq!(call.source_span, abs(&source.span_of("onKey")));
        let AST::PropertyRead(method) = call.receiver.as_ref() else {
            panic!("expected `this.onKey`");
        };
        assert_eq!(method.name, "onKey");
        assert!(matches!(method.receiver.as_ref(), AST::ThisReceiver(_)));
        let [key_arg, any_arg] = call.args.as_slice() else {
            panic!("expected two arguments");
        };
        // String arguments are parsed as expressions.
        let AST::PropertyRead(key_read) = key_arg else {
            panic!("expected `$event.key`, got {key_arg:?}");
        };
        assert_eq!(key_read.name, "key");
        // Other arguments become `$any(0)` spanning the argument.
        let any_span = abs(&source.span_of("someArg"));
        let AST::Call(any_call) = any_arg else {
            panic!("expected `$any(0)`, got {any_arg:?}");
        };
        assert_eq!(
            (any_call.source_span, any_call.argument_span),
            (any_span, any_span)
        );
        let AST::PropertyRead(any_read) = any_call.receiver.as_ref() else {
            panic!("expected `$any`");
        };
        assert_eq!(any_read.name, "$any");
        assert!(matches!(
            any_read.receiver.as_ref(),
            AST::ImplicitReceiver(_)
        ));
        assert!(matches!(
            any_call.args.as_slice(),
            [AST::LiteralPrimitive(LiteralPrimitive {
                value: LiteralValue::Number(n),
                ..
            })] if *n == 0.0
        ));

        // Legacy animation listeners keep the `@` in their name and lowercase the phase.
        assert_eq!(anim.name, "@anim");
        assert_eq!(anim.phase.as_deref(), Some("done"));
        assert_eq!(anim.target, None);
        assert_eq!(anim.type_, ParsedEventType::LegacyAnimation);
    }

    #[test]
    fn escaped_strings_fix_up_the_spans_of_following_nodes() {
        let source = Source::new(r#"host: {'[title]': 'a + \'b\' + c'} class Dir {}"#);
        let value_source = r#"'a + \'b\' + c'"#;
        let literal =
            source.literal_binding(("'[title]'", "[title]"), (value_source, "a + 'b' + c"));
        let element = host_element(None, &[literal], &[], &[], &source);
        let value = &element.bindings[0].value;
        let value_span = source.span_of(value_source);
        let start = value_span.start.offset;
        let whole = AbsoluteSourceSpan::new(start, value_span.end.offset);
        let override_span = ParseSpan::new(0, value_span.end.offset - start);

        // `(a + 'b') + c`: the root is not visited by the replacement.
        let AST::Binary(root) = &value.ast else {
            panic!("expected a binary, got {:?}", value.ast);
        };
        assert_eq!(root.span, ParseSpan::new(0, "a + 'b' + c".len()));
        // The left side ends after the escape, so it is replaced, but `a` is before it.
        let AST::Binary(left) = root.left.as_ref() else {
            panic!("expected a binary");
        };
        assert_eq!((left.span, left.source_span), (override_span, whole));
        let AST::PropertyRead(a) = left.left.as_ref() else {
            panic!("expected `a`");
        };
        assert_eq!(a.source_span, AbsoluteSourceSpan::new(start, start + 1));
        let AST::PropertyRead(c) = root.right.as_ref() else {
            panic!("expected `c`");
        };
        assert_eq!(
            (c.span, c.source_span, c.name_span),
            (override_span, whole, whole)
        );
        // `this` receivers of the replaced reads are visited as well.
        let AST::ImplicitReceiver(receiver) = c.receiver.as_ref() else {
            panic!("expected an implicit receiver");
        };
        assert_eq!(receiver.source_span, whole);
    }

    #[test]
    fn spans_are_kept_without_escapes() {
        let source = Source::new(r#"host: {'[title]': 'a + c'} class Dir {}"#);
        let literal = source.literal_binding(("'[title]'", "[title]"), ("'a + c'", "a + c"));
        let element = host_element(None, &[literal], &[], &[], &source);
        let AST::Binary(root) = &element.bindings[0].value.ast else {
            panic!("expected a binary");
        };
        let start = source.span_of("'a + c'").start.offset;
        assert_eq!(
            root.right.source_span(),
            AbsoluteSourceSpan::new(start + 4, start + 5)
        );
    }
}
