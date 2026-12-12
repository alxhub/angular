//! AST of Angular template expressions.
//!
//! Port of `@angular/compiler/src/expression_parser/ast.ts`. Upstream's class hierarchy rooted at
//! `AST` becomes the [`AST`] enum, one variant per concrete class, each holding a struct of the
//! same name with the class's fields (every node carries `span` and `source_span`, and the
//! `ASTWithName` subclasses a `name_span`). Upstream's `AstVisitor`/`RecursiveAstVisitor` become
//! the [`AstVisitor`] trait, whose default methods walk the tree as `RecursiveAstVisitor` does.

use crate::parse_util::{ParseError, ParseSourceSpan};

/// A span relative to the start of the parsed expression (upstream `ParseSpan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParseSpan {
    pub start: usize,
    pub end: usize,
}

impl ParseSpan {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Upstream `toAbsolute`.
    pub fn to_absolute(self, absolute_offset: usize) -> AbsoluteSourceSpan {
        AbsoluteSourceSpan::new(absolute_offset + self.start, absolute_offset + self.end)
    }
}

/// The absolute position of a text span in a source file (upstream `AbsoluteSourceSpan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbsoluteSourceSpan {
    pub start: usize,
    pub end: usize,
}

impl AbsoluteSourceSpan {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// An expression AST node (upstream `AST` and its subclasses).
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, PartialEq)]
pub enum AST {
    EmptyExpr(EmptyExpr),
    ImplicitReceiver(ImplicitReceiver),
    ThisReceiver(ThisReceiver),
    Chain(Chain),
    Conditional(Conditional),
    PropertyRead(PropertyRead),
    SafePropertyRead(SafePropertyRead),
    KeyedRead(KeyedRead),
    SafeKeyedRead(SafeKeyedRead),
    BindingPipe(BindingPipe),
    LiteralPrimitive(LiteralPrimitive),
    LiteralArray(LiteralArray),
    SpreadElement(SpreadElement),
    LiteralMap(LiteralMap),
    Interpolation(Interpolation),
    Binary(Binary),
    Unary(Unary),
    PrefixNot(PrefixNot),
    TypeofExpression(TypeofExpression),
    VoidExpression(VoidExpression),
    NonNullAssert(NonNullAssert),
    Call(Call),
    SafeCall(SafeCall),
    TaggedTemplateLiteral(TaggedTemplateLiteral),
    TemplateLiteral(TemplateLiteral),
    ParenthesizedExpression(ParenthesizedExpression),
    ArrowFunction(ArrowFunction),
    RegularExpressionLiteral(RegularExpressionLiteral),
}

macro_rules! node {
    ($(#[$meta:meta])* $name:ident { $($(#[$fmeta:meta])* $field:ident : $ty:ty),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            pub span: ParseSpan,
            pub source_span: AbsoluteSourceSpan,
            $($(#[$fmeta])* pub $field: $ty,)*
        }
    };
}

node!(EmptyExpr {});
node!(ImplicitReceiver {});
node!(ThisReceiver {});
node!(
    /// Multiple expressions separated by a semicolon.
    Chain { expressions: Vec<AST> }
);
node!(Conditional {
    condition: Box<AST>,
    true_exp: Box<AST>,
    false_exp: Box<AST>,
});
node!(PropertyRead {
    name_span: AbsoluteSourceSpan,
    receiver: Box<AST>,
    name: String,
});
node!(SafePropertyRead {
    name_span: AbsoluteSourceSpan,
    receiver: Box<AST>,
    name: String,
});
node!(KeyedRead {
    receiver: Box<AST>,
    key: Box<AST>,
});
node!(SafeKeyedRead {
    receiver: Box<AST>,
    key: Box<AST>,
});
node!(BindingPipe {
    exp: Box<AST>,
    name: String,
    args: Vec<AST>,
    pipe_type: BindingPipeType,
    name_span: AbsoluteSourceSpan,
});
node!(LiteralPrimitive {
    value: LiteralValue
});
node!(LiteralArray { expressions: Vec<AST> });
node!(SpreadElement { expression: Box<AST> });
node!(LiteralMap {
    keys: Vec<LiteralMapKey>,
    values: Vec<AST>,
});
node!(Interpolation {
    strings: Vec<String>,
    expressions: Vec<AST>,
});
node!(Binary {
    operation: String,
    left: Box<AST>,
    right: Box<AST>,
});
node!(
    /// Upstream `Unary`, created through `createMinus`, `createPlus`, `createPrefixUpdate` and
    /// `createPostfixUpdate`.
    Unary {
        operator: String,
        expr: Box<AST>,
        is_prefix: bool,
    }
);
node!(PrefixNot { expression: Box<AST> });
node!(TypeofExpression { expression: Box<AST> });
node!(VoidExpression { expression: Box<AST> });
node!(NonNullAssert { expression: Box<AST> });
node!(Call {
    receiver: Box<AST>,
    args: Vec<AST>,
    argument_span: AbsoluteSourceSpan,
});
node!(SafeCall {
    receiver: Box<AST>,
    args: Vec<AST>,
    argument_span: AbsoluteSourceSpan,
});
node!(TaggedTemplateLiteral {
    tag: Box<AST>,
    template: TemplateLiteral,
});
node!(TemplateLiteral {
    elements: Vec<TemplateLiteralElement>,
    expressions: Vec<AST>,
});
node!(TemplateLiteralElement { text: String });
node!(ParenthesizedExpression { expression: Box<AST> });
node!(ArrowFunction {
    parameters: Vec<ArrowFunctionIdentifierParameter>,
    body: Box<AST>,
});
node!(RegularExpressionLiteral {
    body: String,
    flags: Option<String>,
});

/// Upstream `ArrowFunctionIdentifierParameter`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArrowFunctionIdentifierParameter {
    pub name: String,
    pub span: ParseSpan,
    pub source_span: AbsoluteSourceSpan,
}

/// Possible types for a pipe (upstream `BindingPipeType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingPipeType {
    /// Pipe is being referenced by its name, e.g. `{{123 | foo}}`.
    ReferencedByName,
    /// Pipe is being referenced by its class name, e.g. `{{123 | FooPipe}}`.
    ReferencedDirectly,
}

/// The value of a [`LiteralPrimitive`]: `string | number | boolean | null | undefined`.
#[derive(Debug, Clone, PartialEq)]
pub enum LiteralValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Null,
    Undefined,
}

/// A key of a [`LiteralMap`] (upstream `LiteralMapKey`).
#[derive(Debug, Clone, PartialEq)]
pub enum LiteralMapKey {
    Property(LiteralMapPropertyKey),
    Spread(LiteralMapSpreadKey),
}

/// Upstream `LiteralMapPropertyKey`.
#[derive(Debug, Clone, PartialEq)]
pub struct LiteralMapPropertyKey {
    pub key: String,
    pub quoted: bool,
    pub span: ParseSpan,
    pub source_span: AbsoluteSourceSpan,
    pub is_shorthand_initialized: bool,
}

/// Upstream `LiteralMapSpreadKey`.
#[derive(Debug, Clone, PartialEq)]
pub struct LiteralMapSpreadKey {
    pub span: ParseSpan,
    pub source_span: AbsoluteSourceSpan,
}

/// Upstream `Binary.isAssignmentOperation`.
pub fn is_assignment_operation(op: &str) -> bool {
    matches!(
        op,
        "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "**=" | "&&=" | "||=" | "??="
    )
}

/// Upstream `Unary.isUpdateOperation`.
pub fn is_update_operation(op: &str) -> bool {
    op == "++" || op == "--"
}

impl AST {
    pub fn span(&self) -> ParseSpan {
        self.spans().0
    }

    pub fn source_span(&self) -> AbsoluteSourceSpan {
        self.spans().1
    }

    fn spans(&self) -> (ParseSpan, AbsoluteSourceSpan) {
        macro_rules! spans {
            ($($variant:ident),*) => {
                match self {
                    $(AST::$variant(n) => (n.span, n.source_span),)*
                }
            };
        }
        spans!(
            EmptyExpr,
            ImplicitReceiver,
            ThisReceiver,
            Chain,
            Conditional,
            PropertyRead,
            SafePropertyRead,
            KeyedRead,
            SafeKeyedRead,
            BindingPipe,
            LiteralPrimitive,
            LiteralArray,
            SpreadElement,
            LiteralMap,
            Interpolation,
            Binary,
            Unary,
            PrefixNot,
            TypeofExpression,
            VoidExpression,
            NonNullAssert,
            Call,
            SafeCall,
            TaggedTemplateLiteral,
            TemplateLiteral,
            ParenthesizedExpression,
            ArrowFunction,
            RegularExpressionLiteral
        )
    }

    /// Whether this is an [`ImplicitReceiver`] (upstream `instanceof ImplicitReceiver`, which
    /// excludes `ThisReceiver` since it no longer extends it).
    pub fn is_implicit_receiver(&self) -> bool {
        matches!(self, AST::ImplicitReceiver(_))
    }

    pub fn is_empty_expr(&self) -> bool {
        matches!(self, AST::EmptyExpr(_))
    }
}

/// Upstream `unwrapWriteTarget`: unwraps any parentheses and non-null assertions around the
/// target of a write operation.
pub fn unwrap_write_target(ast: &AST) -> &AST {
    let mut current = ast;
    loop {
        match current {
            AST::ParenthesizedExpression(p) => current = &p.expression,
            AST::NonNullAssert(n) => current = &n.expression,
            _ => return current,
        }
    }
}

/// An expression AST together with its source text and parse errors (upstream `ASTWithSource`).
#[derive(Debug, Clone, PartialEq)]
pub struct ASTWithSource {
    pub span: ParseSpan,
    pub source_span: AbsoluteSourceSpan,
    pub ast: AST,
    pub source: Option<String>,
    pub location: String,
    pub errors: Vec<ParseError>,
}

impl ASTWithSource {
    pub fn new(
        ast: AST,
        source: Option<String>,
        location: impl Into<String>,
        absolute_offset: usize,
        errors: Vec<ParseError>,
    ) -> Self {
        let len = source.as_deref().map_or(0, str::len);
        Self {
            span: ParseSpan::new(0, len),
            source_span: AbsoluteSourceSpan::new(absolute_offset, absolute_offset + len),
            ast,
            source,
            location: location.into(),
            errors,
        }
    }
}

impl std::fmt::Display for ASTWithSource {
    /// Upstream `toString`: `${source} in ${location}`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.source {
            Some(source) => write!(f, "{} in {}", source, self.location),
            None => write!(f, "null in {}", self.location),
        }
    }
}

/// A key-value pair of a microsyntax expression (upstream `TemplateBinding`).
#[derive(Debug, Clone, PartialEq)]
pub enum TemplateBinding {
    Variable(VariableBinding),
    Expression(ExpressionBinding),
}

impl TemplateBinding {
    pub fn source_span(&self) -> AbsoluteSourceSpan {
        match self {
            TemplateBinding::Variable(b) => b.source_span,
            TemplateBinding::Expression(b) => b.source_span,
        }
    }

    pub fn key(&self) -> &TemplateBindingIdentifier {
        match self {
            TemplateBinding::Variable(b) => &b.key,
            TemplateBinding::Expression(b) => &b.key,
        }
    }
}

/// Upstream `VariableBinding`: `let item`, `let x = y` or `index as i`.
#[derive(Debug, Clone, PartialEq)]
pub struct VariableBinding {
    /// Entire span of the binding.
    pub source_span: AbsoluteSourceSpan,
    /// Name of the LHS along with its span.
    pub key: TemplateBindingIdentifier,
    /// Optional value for the RHS along with its span.
    pub value: Option<TemplateBindingIdentifier>,
}

/// Upstream `ExpressionBinding`: `of items`, `trackBy: func` or `*ngIf="cond"`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionBinding {
    /// Entire span of the binding.
    pub source_span: AbsoluteSourceSpan,
    /// Binding name, like ngForOf, along with its span.
    pub key: TemplateBindingIdentifier,
    /// Optional expression for the RHS.
    pub value: Option<ASTWithSource>,
}

/// Upstream `TemplateBindingIdentifier`.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateBindingIdentifier {
    pub source: String,
    pub span: AbsoluteSourceSpan,
}

/// Visitor over expression ASTs (upstream `AstVisitor`). The default methods walk every node as
/// upstream's `RecursiveAstVisitor` does; override [`AstVisitor::visit`] to selectively visit.
pub trait AstVisitor {
    fn visit(&mut self, ast: &AST) {
        walk_ast(self, ast);
    }
    fn visit_all(&mut self, asts: &[AST]) {
        for ast in asts {
            self.visit(ast);
        }
    }
    fn visit_unary(&mut self, ast: &Unary) {
        self.visit(&ast.expr);
    }
    fn visit_binary(&mut self, ast: &Binary) {
        self.visit(&ast.left);
        self.visit(&ast.right);
    }
    fn visit_chain(&mut self, ast: &Chain) {
        self.visit_all(&ast.expressions);
    }
    fn visit_conditional(&mut self, ast: &Conditional) {
        self.visit(&ast.condition);
        self.visit(&ast.true_exp);
        self.visit(&ast.false_exp);
    }
    fn visit_pipe(&mut self, ast: &BindingPipe) {
        self.visit(&ast.exp);
        self.visit_all(&ast.args);
    }
    fn visit_implicit_receiver(&mut self, _ast: &ImplicitReceiver) {}
    fn visit_this_receiver(&mut self, _ast: &ThisReceiver) {}
    fn visit_interpolation(&mut self, ast: &Interpolation) {
        self.visit_all(&ast.expressions);
    }
    fn visit_keyed_read(&mut self, ast: &KeyedRead) {
        self.visit(&ast.receiver);
        self.visit(&ast.key);
    }
    fn visit_literal_array(&mut self, ast: &LiteralArray) {
        self.visit_all(&ast.expressions);
    }
    fn visit_literal_map(&mut self, ast: &LiteralMap) {
        self.visit_all(&ast.values);
    }
    fn visit_literal_primitive(&mut self, _ast: &LiteralPrimitive) {}
    fn visit_prefix_not(&mut self, ast: &PrefixNot) {
        self.visit(&ast.expression);
    }
    fn visit_typeof_expression(&mut self, ast: &TypeofExpression) {
        self.visit(&ast.expression);
    }
    fn visit_void_expression(&mut self, ast: &VoidExpression) {
        self.visit(&ast.expression);
    }
    fn visit_non_null_assert(&mut self, ast: &NonNullAssert) {
        self.visit(&ast.expression);
    }
    fn visit_property_read(&mut self, ast: &PropertyRead) {
        self.visit(&ast.receiver);
    }
    fn visit_safe_property_read(&mut self, ast: &SafePropertyRead) {
        self.visit(&ast.receiver);
    }
    fn visit_safe_keyed_read(&mut self, ast: &SafeKeyedRead) {
        self.visit(&ast.receiver);
        self.visit(&ast.key);
    }
    fn visit_call(&mut self, ast: &Call) {
        self.visit(&ast.receiver);
        self.visit_all(&ast.args);
    }
    fn visit_safe_call(&mut self, ast: &SafeCall) {
        self.visit(&ast.receiver);
        self.visit_all(&ast.args);
    }
    fn visit_template_literal(&mut self, ast: &TemplateLiteral) {
        // Iterate in the declaration order: there is always one expression fewer than elements.
        for (i, element) in ast.elements.iter().enumerate() {
            self.visit_template_literal_element(element);
            if let Some(expression) = ast.expressions.get(i) {
                self.visit(expression);
            }
        }
    }
    fn visit_template_literal_element(&mut self, _ast: &TemplateLiteralElement) {}
    fn visit_tagged_template_literal(&mut self, ast: &TaggedTemplateLiteral) {
        self.visit(&ast.tag);
        self.visit_template_literal(&ast.template);
    }
    fn visit_parenthesized_expression(&mut self, ast: &ParenthesizedExpression) {
        self.visit(&ast.expression);
    }
    fn visit_arrow_function(&mut self, ast: &ArrowFunction) {
        self.visit(&ast.body);
    }
    fn visit_regular_expression_literal(&mut self, _ast: &RegularExpressionLiteral) {}
    fn visit_spread_element(&mut self, ast: &SpreadElement) {
        self.visit(&ast.expression);
    }
    fn visit_empty_expr(&mut self, _ast: &EmptyExpr) {}
}

/// Dispatches `ast` to the matching `visit_*` method of `visitor` (upstream `AST.visit`).
pub fn walk_ast<V: AstVisitor + ?Sized>(visitor: &mut V, ast: &AST) {
    match ast {
        AST::EmptyExpr(n) => visitor.visit_empty_expr(n),
        AST::ImplicitReceiver(n) => visitor.visit_implicit_receiver(n),
        AST::ThisReceiver(n) => visitor.visit_this_receiver(n),
        AST::Chain(n) => visitor.visit_chain(n),
        AST::Conditional(n) => visitor.visit_conditional(n),
        AST::PropertyRead(n) => visitor.visit_property_read(n),
        AST::SafePropertyRead(n) => visitor.visit_safe_property_read(n),
        AST::KeyedRead(n) => visitor.visit_keyed_read(n),
        AST::SafeKeyedRead(n) => visitor.visit_safe_keyed_read(n),
        AST::BindingPipe(n) => visitor.visit_pipe(n),
        AST::LiteralPrimitive(n) => visitor.visit_literal_primitive(n),
        AST::LiteralArray(n) => visitor.visit_literal_array(n),
        AST::SpreadElement(n) => visitor.visit_spread_element(n),
        AST::LiteralMap(n) => visitor.visit_literal_map(n),
        AST::Interpolation(n) => visitor.visit_interpolation(n),
        AST::Binary(n) => visitor.visit_binary(n),
        AST::Unary(n) => visitor.visit_unary(n),
        AST::PrefixNot(n) => visitor.visit_prefix_not(n),
        AST::TypeofExpression(n) => visitor.visit_typeof_expression(n),
        AST::VoidExpression(n) => visitor.visit_void_expression(n),
        AST::NonNullAssert(n) => visitor.visit_non_null_assert(n),
        AST::Call(n) => visitor.visit_call(n),
        AST::SafeCall(n) => visitor.visit_safe_call(n),
        AST::TaggedTemplateLiteral(n) => visitor.visit_tagged_template_literal(n),
        AST::TemplateLiteral(n) => visitor.visit_template_literal(n),
        AST::ParenthesizedExpression(n) => visitor.visit_parenthesized_expression(n),
        AST::ArrowFunction(n) => visitor.visit_arrow_function(n),
        AST::RegularExpressionLiteral(n) => visitor.visit_regular_expression_literal(n),
    }
}

// Bindings

/// Upstream `ParsedProperty`.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedProperty {
    pub name: String,
    pub expression: ASTWithSource,
    pub type_: ParsedPropertyType,
    pub source_span: ParseSourceSpan,
    pub key_span: ParseSourceSpan,
    pub value_span: Option<ParseSourceSpan>,
}

impl ParsedProperty {
    pub fn new(
        name: String,
        expression: ASTWithSource,
        type_: ParsedPropertyType,
        source_span: ParseSourceSpan,
        key_span: ParseSourceSpan,
        value_span: Option<ParseSourceSpan>,
    ) -> Self {
        Self {
            name,
            expression,
            type_,
            source_span,
            key_span,
            value_span,
        }
    }

    pub fn is_literal(&self) -> bool {
        self.type_ == ParsedPropertyType::LiteralAttr
    }

    pub fn is_legacy_animation(&self) -> bool {
        self.type_ == ParsedPropertyType::LegacyAnimation
    }

    pub fn is_animation(&self) -> bool {
        self.type_ == ParsedPropertyType::Animation
    }
}

/// Upstream `ParsedPropertyType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsedPropertyType {
    Default,
    LiteralAttr,
    LegacyAnimation,
    TwoWay,
    Animation,
}

/// Upstream `ParsedEventType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsedEventType {
    /// DOM or Directive event.
    Regular,
    /// Legacy animation specific event.
    LegacyAnimation,
    /// Event side of a two-way binding (e.g. `[(property)]="expression"`).
    TwoWay,
    /// Animation specific event.
    Animation,
}

/// Upstream `ParsedEvent`. Regular events have a target, legacy animation events a phase.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedEvent {
    pub name: String,
    pub target_or_phase: Option<String>,
    pub type_: ParsedEventType,
    pub handler: ASTWithSource,
    pub source_span: ParseSourceSpan,
    pub handler_span: ParseSourceSpan,
    pub key_span: ParseSourceSpan,
}

/// A variable declaration in a microsyntax expression (upstream `ParsedVariable`).
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedVariable {
    pub name: String,
    pub value: String,
    pub source_span: ParseSourceSpan,
    pub key_span: ParseSourceSpan,
    pub value_span: Option<ParseSourceSpan>,
}

/// Upstream `BindingType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingType {
    /// A regular binding to a property (e.g. `[property]="expression"`).
    Property,
    /// A binding to an element attribute (e.g. `[attr.name]="expression"`).
    Attribute,
    /// A binding to a CSS class (e.g. `[class.name]="condition"`).
    Class,
    /// A binding to a style rule (e.g. `[style.rule]="expression"`).
    Style,
    /// A binding to a legacy animation reference (e.g. `[animate.key]="expression"`).
    LegacyAnimation,
    /// Property side of a two-way binding (e.g. `[(property)]="expression"`).
    TwoWay,
    /// A binding to an animation CSS class or function (e.g. `[animate.leave]="expression"`).
    Animation,
}

/// Upstream `BoundElementProperty`.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundElementProperty {
    pub name: String,
    pub type_: BindingType,
    pub security_context: crate::core::SecurityContext,
    pub value: ASTWithSource,
    pub unit: Option<String>,
    pub source_span: ParseSourceSpan,
    pub key_span: Option<ParseSourceSpan>,
    pub value_span: Option<ParseSourceSpan>,
}
