//! Intermediate Output AST definitions mirroring Angular's `output_ast.ts`.

use ng_template_parser::parse_util::ParseSourceSpan;

use crate::ir::XrefId;

/// Optional [`ParseSourceSpan`] carried by Output AST and IR nodes for template source maps.
/// Excluded from `PartialEq` so AST equivalence checks (such as `ConstantPool` deduplication)
/// match upstream `Expression.isEquivalent`, which ignores `sourceSpan`.
#[derive(Debug, Clone, Default)]
pub struct SourceSpan(pub Option<Box<ParseSourceSpan>>);

impl SourceSpan {
    pub const NONE: Self = Self(None);

    pub fn new(span: ParseSourceSpan) -> Self {
        Self(Some(Box::new(span)))
    }

    pub fn from_opt(span: Option<ParseSourceSpan>) -> Self {
        Self(span.map(Box::new))
    }

    pub fn as_deref(&self) -> Option<&ParseSourceSpan> {
        self.0.as_deref()
    }

    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }
}

impl PartialEq for SourceSpan {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LiteralValue {
    Null,
    Undefined,
    String(String),
    SingleQuoteString(String),
    Number(f64),
    Bool(bool),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FnParam {
    pub name: String,
    pub type_name: Option<String>,
}

impl FnParam {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            type_name: None,
        }
    }

    pub fn with_type(name: impl Into<String>, type_name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            type_name: Some(type_name.into()),
        }
    }
}

impl<T: Into<String>> From<T> for FnParam {
    fn from(name: T) -> Self {
        Self::new(name)
    }
}

pub trait IntoModule {
    fn into_module(self) -> Option<String>;
}

impl IntoModule for Option<&str> {
    fn into_module(self) -> Option<String> {
        self.map(|s| s.to_string())
    }
}

impl IntoModule for Option<String> {
    fn into_module(self) -> Option<String> {
        self
    }
}

impl IntoModule for &str {
    fn into_module(self) -> Option<String> {
        Some(self.to_string())
    }
}

impl IntoModule for String {
    fn into_module(self) -> Option<String> {
        Some(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOperator {
    Equals,
    NotEquals,
    Identical,
    NotIdentical,
    Minus,
    Plus,
    Divide,
    Multiply,
    Modulo,
    And,
    Or,
    BitwiseAnd,
    BitwiseOr,
    Lower,
    LowerEquals,
    Bigger,
    BiggerEquals,
    NullishCoalesce,
    Assign,
    Exponentiation,
    In,
    InstanceOf,
    PlusAssign,
    MinusAssign,
    MultiplyAssign,
    DivideAssign,
    ModuloAssign,
    ExponentiationAssign,
    AndAssign,
    OrAssign,
    NullishCoalesceAssign,
    Comma,
}

impl BinaryOperator {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Equals => "==",
            Self::NotEquals => "!=",
            Self::Identical => "===",
            Self::NotIdentical => "!==",
            Self::Minus => "-",
            Self::Plus => "+",
            Self::Divide => "/",
            Self::Multiply => "*",
            Self::Modulo => "%",
            Self::And => "&&",
            Self::Or => "||",
            Self::BitwiseAnd => "&",
            Self::BitwiseOr => "|",
            Self::Lower => "<",
            Self::LowerEquals => "<=",
            Self::Bigger => ">",
            Self::BiggerEquals => ">=",
            Self::NullishCoalesce => "??",
            Self::Assign => "=",
            Self::Exponentiation => "**",
            Self::In => "in",
            Self::InstanceOf => "instanceof",
            Self::PlusAssign => "+=",
            Self::MinusAssign => "-=",
            Self::MultiplyAssign => "*=",
            Self::DivideAssign => "/=",
            Self::ModuloAssign => "%=",
            Self::ExponentiationAssign => "**=",
            Self::AndAssign => "&&=",
            Self::OrAssign => "||=",
            Self::NullishCoalesceAssign => "??=",
            Self::Comma => ",",
        }
    }

    pub fn is_assignment(&self) -> bool {
        matches!(
            self,
            Self::Assign
                | Self::PlusAssign
                | Self::MinusAssign
                | Self::MultiplyAssign
                | Self::DivideAssign
                | Self::ModuloAssign
                | Self::ExponentiationAssign
                | Self::AndAssign
                | Self::OrAssign
                | Self::NullishCoalesceAssign
        )
    }

    /// Precedence order for JavaScript binary operators.
    /// Higher numbers bind tighter.
    pub fn precedence(&self) -> u8 {
        match self {
            Self::Assign
            | Self::PlusAssign
            | Self::MinusAssign
            | Self::MultiplyAssign
            | Self::DivideAssign
            | Self::ModuloAssign
            | Self::ExponentiationAssign
            | Self::AndAssign
            | Self::OrAssign
            | Self::NullishCoalesceAssign => 2,
            Self::NullishCoalesce => 4,
            Self::Or => 5,
            Self::And => 6,
            Self::BitwiseOr => 7,
            Self::BitwiseAnd => 9,
            Self::Equals | Self::NotEquals | Self::Identical | Self::NotIdentical => 10,
            Self::Lower
            | Self::LowerEquals
            | Self::Bigger
            | Self::BiggerEquals
            | Self::In
            | Self::InstanceOf => 11,
            Self::Plus | Self::Minus => 13,
            Self::Multiply | Self::Divide | Self::Modulo => 14,
            Self::Exponentiation => 15,
            Self::Comma => 1,
        }
    }
}

/// One text element of a template literal (upstream `TemplateLiteralElementExpr`).
///
/// `text` is the cooked value; `raw_text` is what is printed between the
/// backticks.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateLiteralElement {
    pub text: String,
    pub raw_text: String,
    pub source_span: SourceSpan,
}

impl TemplateLiteralElement {
    /// An element from its cooked text. As upstream does when no `rawText` is
    /// given, the raw text is "faked" by escaping `\` (which would otherwise
    /// start an escape sequence) and the template control sequences `` ` ``
    /// and `${`.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            raw_text: escape_for_template_literal(&escape_slashes(text)),
            source_span: SourceSpan::NONE,
        }
    }

    /// An element whose raw text was produced by the caller (e.g. a
    /// `$localize` message part with its meta block already escaped).
    pub fn with_raw_text(text: String, raw_text: String) -> Self {
        Self {
            text,
            raw_text,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn with_source_span(mut self, source_span: SourceSpan) -> Self {
        self.source_span = source_span;
        self
    }
}

/// Upstream `escapeSlashes` (output_ast.ts).
pub fn escape_slashes(text: &str) -> String {
    text.replace('\\', "\\\\")
}

/// Upstream `escapeForTemplateLiteral` (output_ast.ts).
pub fn escape_for_template_literal(text: &str) -> String {
    text.replace('`', "\\`").replace("${", "$\\{")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOperator {
    Minus,
    Plus,
    Not,
    Typeof,
    Void,
    Increment,
    Decrement,
}

impl UnaryOperator {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Minus => "-",
            Self::Plus => "+",
            Self::Not => "!",
            Self::Typeof => "typeof ",
            Self::Void => "void ",
            Self::Increment => "++",
            Self::Decrement => "--",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnaryOperatorExpr {
    pub op: UnaryOperator,
    pub expr: Box<OutputExpr>,
    /// Whether the operator precedes its operand (`++x`) or follows it
    /// (`x++`). Only increment/decrement can be postfix.
    pub is_prefix: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReadPropExpr {
    pub receiver: Box<OutputExpr>,
    pub name: String,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReadKeyExpr {
    pub receiver: Box<OutputExpr>,
    pub index: Box<OutputExpr>,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputLiteralMapEntry {
    /// Upstream `o.LiteralMapPropertyAssignment`, with its `leadingComments`.
    Property {
        key: String,
        quoted: bool,
        value: OutputExpr,
        leading_comments: Vec<LeadingComment>,
    },
    Spread(OutputExpr),
}

impl OutputLiteralMapEntry {
    pub fn property(key: impl Into<String>, value: OutputExpr) -> Self {
        Self::Property {
            key: key.into(),
            quoted: false,
            value,
            leading_comments: Vec::new(),
        }
    }

    pub fn quoted_property(key: impl Into<String>, value: OutputExpr) -> Self {
        Self::Property {
            key: key.into(),
            quoted: true,
            value,
            leading_comments: Vec::new(),
        }
    }
}

impl From<(String, OutputExpr)> for OutputLiteralMapEntry {
    fn from((k, v): (String, OutputExpr)) -> Self {
        Self::Property {
            key: k,
            quoted: false,
            value: v,
            leading_comments: Vec::new(),
        }
    }
}

impl From<(&str, OutputExpr)> for OutputLiteralMapEntry {
    fn from((k, v): (&str, OutputExpr)) -> Self {
        Self::Property {
            key: k.to_string(),
            quoted: false,
            value: v,
            leading_comments: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub enum OutputExpr {
    #[default]
    Empty,
    ReadVar(String),
    ReadProp(ReadPropExpr),
    ReadKey(ReadKeyExpr),
    Parenthesized(Box<OutputExpr>),
    UnaryOperator(UnaryOperatorExpr),
    Literal(LiteralValue),
    LiteralArray(Vec<OutputExpr>),
    LiteralMap(Vec<OutputLiteralMapEntry>),
    Spread(Box<OutputExpr>),
    RegularExpression {
        pattern: String,
        flags: String,
    },
    TemplateLiteral {
        elements: Vec<TemplateLiteralElement>,
        expressions: Vec<OutputExpr>,
    },
    TaggedTemplateLiteral {
        tag: Box<OutputExpr>,
        template: Box<OutputExpr>,
    },
    Block(Vec<OutputStmt>),
    FunctionExpr {
        name: Option<String>,
        params: Vec<FnParam>,
        body: Vec<OutputStmt>,
        return_type: Option<String>,
    },
    BinaryOperatorExpr {
        op: BinaryOperator,
        lhs: Box<OutputExpr>,
        rhs: Box<OutputExpr>,
    },
    InvokeFunctionExpr {
        fn_expr: Box<OutputExpr>,
        args: Vec<OutputExpr>,
        optional: bool,
    },
    /// Upstream `o.InstantiateExpr`: `new classExpr(...args)`.
    InstantiateExpr {
        class_expr: Box<OutputExpr>,
        args: Vec<OutputExpr>,
    },
    ExternalExpr {
        module: Option<String>,
        name: String,
    },
    ConditionalExpr {
        condition: Box<OutputExpr>,
        true_expr: Box<OutputExpr>,
        false_expr: Box<OutputExpr>,
    },
    PipeBind {
        pipe_xref: Option<XrefId>,
        name: String,
        slot: usize,
        var_offset: usize,
        exp: Box<OutputExpr>,
        args: Vec<OutputExpr>,
    },
    PipeBindVariadic {
        pipe_xref: Option<XrefId>,
        name: String,
        slot: usize,
        var_offset: usize,
        num_args: usize,
        args_expr: Box<OutputExpr>,
    },
    PureFunctionExpr {
        var_offset: usize,
        fn_expr: Option<Box<OutputExpr>>,
        fn_name: String,
        args: Vec<OutputExpr>,
    },
    ArrowFunctionExpr {
        params: Vec<FnParam>,
        body: Box<OutputExpr>,
        return_type: Option<String>,
    },
    ContextLetReference {
        target: XrefId,
        slot: usize,
    },
    Reference {
        target: XrefId,
        offset: usize,
        slot: usize,
    },
    WrappedNodeExpr(String),
    Interpolation {
        strings: Vec<String>,
        expressions: Vec<OutputExpr>,
    },
    AssignTemporary {
        expr: Box<OutputExpr>,
        xref: XrefId,
        name: Option<String>,
    },
    ReadTemporary {
        xref: XrefId,
        name: Option<String>,
    },
    SafeTernary {
        guard: Box<OutputExpr>,
        expr: Box<OutputExpr>,
    },
    SafeNavigationMigration(Box<OutputExpr>),
    ConstCollected(Box<OutputExpr>),
    LexicalRead(String),
    Context(XrefId),
    /// The runtime state of the `@boundary` whose create op has this xref
    /// (upstream `ir.BoundaryStateExpr`). Resolved by `resolve_boundaries` to a
    /// `ɵɵgetBoundary(slot)` read.
    BoundaryState(XrefId),
    /// Placeholder for an expression that is not valid in its context (e.g. an
    /// illegal `@let` forward reference). Reified as `ɵɵinvalid()`.
    Invalid,
    /// A reference to a [`crate::ir::VariableOp`] by its xref (upstream `ir.ReadVariableExpr`).
    /// `name` is assigned by the naming phase.
    ReadVariable {
        xref: XrefId,
        name: Option<String>,
    },
    /// Runtime operation to navigate to the next view context in the view hierarchy (upstream
    /// `ir.NextContextExpr`).
    NextContext {
        steps: usize,
    },
    /// Runtime operation to snapshot the current view context (upstream `ir.GetCurrentViewExpr`).
    GetCurrentView,
    /// Runtime operation to restore a snapshotted view (upstream `ir.RestoreViewExpr`).
    RestoreView(RestoreViewTarget),
    /// Runtime operation to reset the current view context after `RestoreView` (upstream
    /// `ir.ResetViewExpr`).
    ResetView(Box<OutputExpr>),
    /// Stores the value of an `@let` declaration (upstream `ir.StoreLetExpr`).
    StoreLet {
        target: XrefId,
        value: Box<OutputExpr>,
    },
    /// The context of a view, as read from within a `track` function (upstream
    /// `ir.TrackContextExpr`), which reifies to `this`.
    TrackContext(XrefId),
    /// The slot of the op with the given xref, as a literal (upstream `ir.SlotLiteralExpr`).
    SlotLiteral(XrefId),
    /// A two-way binding set operation (upstream `ir.TwoWayBindingSetExpr`).
    TwoWayBindingSet {
        target: Box<OutputExpr>,
        value: Box<OutputExpr>,
    },
    /// An arrow function in a template expression which has been extracted into a factory, with
    /// its own ops (upstream `ir.ArrowFunctionExpr`).
    IrArrowFunction(Box<IrArrowFunction>),
    /// The render function of a content view of a foreign component (upstream
    /// `ir.ForeignContentExpr`).
    ForeignContent {
        /// The content view.
        view: XrefId,
        /// The foreign component's index in the consts array.
        const_index: usize,
        /// Whether the view takes parameters (a render-props block).
        is_fn: bool,
    },
    /// A dynamic `import()` of a module (upstream `o.DynamicImportExpr` with a string URL).
    DynamicImport(String),
    /// An expression printed after leading comments (upstream's `Expression.leadingComments`,
    /// which every upstream expression carries).
    WithLeadingComments {
        expr: Box<OutputExpr>,
        comments: Vec<LeadingComment>,
    },
    /// An expression carrying a template source span for source-map generation (upstream's
    /// `Expression.sourceSpan` on nodes to which `ExpressionTranslatorVisitor` attaches a
    /// source-map range).
    WithSourceSpan {
        expr: Box<OutputExpr>,
        span: SourceSpan,
    },
    /// A `$localize` tagged template literal with per-part and per-placeholder source spans
    /// (upstream `o.LocalizedString`). Boxed to keep `size_of::<OutputExpr>()` small for deep
    /// instruction chains on constrained WASM/test stacks.
    LocalizedString(Box<LocalizedStringExpr>),
}

/// `PartialEq` for `OutputExpr` ignores `WithSourceSpan` wrappers, matching upstream
/// `Expression.isEquivalent` (which ignores `sourceSpan` regardless of whether one side carries a
/// span and the other does not, e.g. `@let` vs `{{ ... }}` pure-function deduplication).
impl PartialEq for OutputExpr {
    fn eq(&self, other: &Self) -> bool {
        let lhs = self.unwrap_span();
        let rhs = other.unwrap_span();
        match lhs {
            Self::Empty => matches!(rhs, Self::Empty),
            Self::ReadVar(a) => matches!(rhs, Self::ReadVar(b) if a == b),
            Self::ReadProp(a) => matches!(rhs, Self::ReadProp(b) if a == b),
            Self::ReadKey(a) => matches!(rhs, Self::ReadKey(b) if a == b),
            Self::Parenthesized(a) => matches!(rhs, Self::Parenthesized(b) if a == b),
            Self::UnaryOperator(a) => matches!(rhs, Self::UnaryOperator(b) if a == b),
            Self::Literal(a) => matches!(rhs, Self::Literal(b) if a == b),
            Self::LiteralArray(a) => matches!(rhs, Self::LiteralArray(b) if a == b),
            Self::LiteralMap(a) => matches!(rhs, Self::LiteralMap(b) if a == b),
            Self::Spread(a) => matches!(rhs, Self::Spread(b) if a == b),
            Self::RegularExpression { pattern, flags } => {
                matches!(rhs, Self::RegularExpression { pattern: p, flags: f } if pattern == p && flags == f)
            }
            Self::TemplateLiteral {
                elements,
                expressions,
            } => {
                matches!(rhs, Self::TemplateLiteral { elements: el, expressions: ex } if elements == el && expressions == ex)
            }
            Self::TaggedTemplateLiteral { tag, template } => {
                matches!(rhs, Self::TaggedTemplateLiteral { tag: t, template: tmpl } if tag == t && template == tmpl)
            }
            Self::Block(a) => matches!(rhs, Self::Block(b) if a == b),
            Self::FunctionExpr {
                name,
                params,
                body,
                return_type,
            } => matches!(
                rhs,
                Self::FunctionExpr { name: n, params: p, body: b, return_type: r }
                    if name == n && params == p && body == b && return_type == r
            ),
            Self::BinaryOperatorExpr { op, lhs, rhs: r_expr } => matches!(
                rhs,
                Self::BinaryOperatorExpr { op: o, lhs: l, rhs: r }
                    if op == o && lhs == l && r_expr == r
            ),
            Self::InvokeFunctionExpr {
                fn_expr,
                args,
                optional,
            } => matches!(
                rhs,
                Self::InvokeFunctionExpr { fn_expr: f, args: a, optional: o }
                    if fn_expr == f && args == a && optional == o
            ),
            Self::InstantiateExpr { class_expr, args } => matches!(
                rhs,
                Self::InstantiateExpr { class_expr: c, args: a } if class_expr == c && args == a
            ),
            Self::ExternalExpr { module, name } => matches!(
                rhs,
                Self::ExternalExpr { module: m, name: n } if module == m && name == n
            ),
            Self::ConditionalExpr {
                condition,
                true_expr,
                false_expr,
            } => matches!(
                rhs,
                Self::ConditionalExpr { condition: c, true_expr: t, false_expr: f }
                    if condition == c && true_expr == t && false_expr == f
            ),
            Self::PipeBind {
                pipe_xref,
                name,
                slot,
                var_offset,
                exp,
                args,
            } => matches!(
                rhs,
                Self::PipeBind { pipe_xref: px, name: n, slot: s, var_offset: v, exp: e, args: a }
                    if pipe_xref == px && name == n && slot == s && var_offset == v && exp == e && args == a
            ),
            Self::PipeBindVariadic {
                pipe_xref,
                name,
                slot,
                var_offset,
                num_args,
                args_expr,
            } => matches!(
                rhs,
                Self::PipeBindVariadic { pipe_xref: px, name: n, slot: s, var_offset: v, num_args: na, args_expr: ae }
                    if pipe_xref == px && name == n && slot == s && var_offset == v && num_args == na && args_expr == ae
            ),
            Self::PureFunctionExpr {
                var_offset,
                fn_expr,
                fn_name,
                args,
            } => matches!(
                rhs,
                Self::PureFunctionExpr { var_offset: v, fn_expr: fe, fn_name: fnm, args: a }
                    if var_offset == v && fn_expr == fe && fn_name == fnm && args == a
            ),
            Self::ArrowFunctionExpr {
                params,
                body,
                return_type,
            } => matches!(
                rhs,
                Self::ArrowFunctionExpr { params: p, body: b, return_type: r }
                    if params == p && body == b && return_type == r
            ),
            Self::ContextLetReference { target, slot } => matches!(
                rhs,
                Self::ContextLetReference { target: t, slot: s } if target == t && slot == s
            ),
            Self::Reference {
                target,
                offset,
                slot,
            } => matches!(
                rhs,
                Self::Reference { target: t, offset: o, slot: s }
                    if target == t && offset == o && slot == s
            ),
            Self::WrappedNodeExpr(a) => matches!(rhs, Self::WrappedNodeExpr(b) if a == b),
            Self::Interpolation {
                strings,
                expressions,
            } => matches!(
                rhs,
                Self::Interpolation { strings: s, expressions: e }
                    if strings == s && expressions == e
            ),
            Self::AssignTemporary { expr, xref, name } => matches!(
                rhs,
                Self::AssignTemporary { expr: e, xref: x, name: n }
                    if expr == e && xref == x && name == n
            ),
            Self::ReadTemporary { xref, name } => matches!(
                rhs,
                Self::ReadTemporary { xref: x, name: n } if xref == x && name == n
            ),
            Self::SafeTernary { guard, expr } => matches!(
                rhs,
                Self::SafeTernary { guard: g, expr: e } if guard == g && expr == e
            ),
            Self::SafeNavigationMigration(a) => {
                matches!(rhs, Self::SafeNavigationMigration(b) if a == b)
            }
            Self::ConstCollected(a) => matches!(rhs, Self::ConstCollected(b) if a == b),
            Self::LexicalRead(a) => matches!(rhs, Self::LexicalRead(b) if a == b),
            Self::Context(a) => matches!(rhs, Self::Context(b) if a == b),
            Self::BoundaryState(a) => matches!(rhs, Self::BoundaryState(b) if a == b),
            Self::Invalid => matches!(rhs, Self::Invalid),
            Self::ReadVariable { xref, name } => matches!(
                rhs,
                Self::ReadVariable { xref: x, name: n } if xref == x && name == n
            ),
            Self::NextContext { steps } => matches!(rhs, Self::NextContext { steps: s } if steps == s),
            Self::GetCurrentView => matches!(rhs, Self::GetCurrentView),
            Self::RestoreView(a) => matches!(rhs, Self::RestoreView(b) if a == b),
            Self::ResetView(a) => matches!(rhs, Self::ResetView(b) if a == b),
            Self::StoreLet { target, value } => matches!(
                rhs,
                Self::StoreLet { target: t, value: v } if target == t && value == v
            ),
            Self::TrackContext(a) => matches!(rhs, Self::TrackContext(b) if a == b),
            Self::SlotLiteral(a) => matches!(rhs, Self::SlotLiteral(b) if a == b),
            Self::TwoWayBindingSet { target, value } => matches!(
                rhs,
                Self::TwoWayBindingSet { target: t, value: v } if target == t && value == v
            ),
            Self::IrArrowFunction(a) => matches!(rhs, Self::IrArrowFunction(b) if a == b),
            Self::ForeignContent {
                view,
                const_index,
                is_fn,
            } => matches!(
                rhs,
                Self::ForeignContent { view: v, const_index: c, is_fn: f }
                    if view == v && const_index == c && is_fn == f
            ),
            Self::DynamicImport(a) => matches!(rhs, Self::DynamicImport(b) if a == b),
            Self::WithLeadingComments { expr, comments } => matches!(
                rhs,
                Self::WithLeadingComments { expr: e, comments: c }
                    if expr == e && comments == c
            ),
            Self::WithSourceSpan { .. } => unreachable!("unwrap_span strips WithSourceSpan"),
            Self::LocalizedString(a) => matches!(rhs, Self::LocalizedString(b) if a == b),
        }
    }
}

/// Boxed payload for [`OutputExpr::LocalizedString`].
#[derive(Debug, Clone, PartialEq)]
pub struct LocalizedStringExpr {
    pub head: TemplateLiteralElement,
    pub parts: Vec<TemplateLiteralElement>,
    pub expressions: Vec<OutputExpr>,
    pub placeholder_spans: Vec<SourceSpan>,
    pub source_span: SourceSpan,
}

/// The view a [`OutputExpr::RestoreView`] restores (upstream `RestoreViewExpr.view`): a view
/// xref until `resolve_names` replaces it with the expression reading the saved view.
#[derive(Debug, Clone, PartialEq)]
pub enum RestoreViewTarget {
    Static(XrefId),
    Dynamic(Box<OutputExpr>),
}

/// The data of an [`OutputExpr::IrArrowFunction`] (upstream `ir.ArrowFunctionExpr`). Upstream
/// keeps each such expression in its unit's `functions` set as well as in the expression tree;
/// here the expression owns its ops and `index` records its position in that set (the order the
/// functions were generated in), so the unit's functions can be visited in upstream order.
#[derive(Debug, Clone, PartialEq)]
pub struct IrArrowFunction {
    pub index: usize,
    pub params: Vec<FnParam>,
    pub body: OutputExpr,
    pub ops: crate::ir::OpArena<crate::ir::UpdateOp>,
    pub var_offset: Option<usize>,
}

impl IrArrowFunction {
    /// Name of the context parameter of the arrow function factory (upstream `contextName`).
    pub const CONTEXT_NAME: &'static str = "ctx";
    /// Name of the view parameter of the arrow function factory (upstream `currentViewName`).
    pub const CURRENT_VIEW_NAME: &'static str = "view";
}

impl OutputExpr {
    pub fn const_collected(expr: OutputExpr) -> Self {
        Self::ConstCollected(Box::new(expr))
    }

    pub fn lexical_read(name: impl Into<String>) -> Self {
        Self::LexicalRead(name.into())
    }

    pub fn context(xref: XrefId) -> Self {
        Self::Context(xref)
    }

    pub fn boundary_state(boundary: XrefId) -> Self {
        Self::BoundaryState(boundary)
    }

    pub fn variable(name: impl Into<String>) -> Self {
        Self::ReadVar(name.into())
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::Literal(LiteralValue::String(value.into()))
    }

    pub fn single_quote_string(value: impl Into<String>) -> Self {
        Self::Literal(LiteralValue::SingleQuoteString(value.into()))
    }

    pub fn number(value: impl Into<f64>) -> Self {
        Self::Literal(LiteralValue::Number(value.into()))
    }

    pub fn bool(value: bool) -> Self {
        Self::Literal(LiteralValue::Bool(value))
    }

    pub fn null() -> Self {
        Self::Literal(LiteralValue::Null)
    }

    pub fn undefined() -> Self {
        Self::Literal(LiteralValue::Undefined)
    }

    pub fn array(entries: Vec<OutputExpr>) -> Self {
        Self::LiteralArray(entries)
    }

    pub fn map(entries: impl IntoIterator<Item = impl Into<OutputLiteralMapEntry>>) -> Self {
        Self::LiteralMap(entries.into_iter().map(Into::into).collect())
    }

    pub fn spread(expr: OutputExpr) -> Self {
        Self::Spread(Box::new(expr))
    }

    pub fn regex(pattern: impl Into<String>, flags: impl Into<String>) -> Self {
        Self::RegularExpression {
            pattern: pattern.into(),
            flags: flags.into(),
        }
    }

    /// A template literal from the cooked text of its elements.
    pub fn template_literal(elements: Vec<String>, expressions: Vec<OutputExpr>) -> Self {
        Self::TemplateLiteral {
            elements: elements
                .iter()
                .map(|text| TemplateLiteralElement::new(text))
                .collect(),
            expressions,
        }
    }

    pub fn tagged_template_literal(tag: OutputExpr, template: OutputExpr) -> Self {
        Self::TaggedTemplateLiteral {
            tag: Box::new(tag),
            template: Box::new(template),
        }
    }

    pub fn fn_expr(name: Option<String>, params: Vec<FnParam>, body: Vec<OutputStmt>) -> Self {
        Self::FunctionExpr {
            name,
            params,
            body,
            return_type: None,
        }
    }

    pub fn fn_expr_with_return_type(
        name: Option<String>,
        params: Vec<FnParam>,
        body: Vec<OutputStmt>,
        return_type: Option<String>,
    ) -> Self {
        Self::FunctionExpr {
            name,
            params,
            body,
            return_type,
        }
    }

    pub fn fn_unnamed(params: Vec<impl Into<FnParam>>, body: Vec<OutputStmt>) -> Self {
        Self::FunctionExpr {
            name: None,
            params: params.into_iter().map(Into::into).collect(),
            body,
            return_type: None,
        }
    }

    pub fn binary(op: BinaryOperator, lhs: OutputExpr, rhs: OutputExpr) -> Self {
        Self::BinaryOperatorExpr {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    pub fn conditional(
        condition: OutputExpr,
        true_expr: OutputExpr,
        false_expr: OutputExpr,
    ) -> Self {
        Self::ConditionalExpr {
            condition: Box::new(condition),
            true_expr: Box::new(true_expr),
            false_expr: Box::new(false_expr),
        }
    }

    pub fn call(fn_expr: OutputExpr, args: Vec<OutputExpr>) -> Self {
        Self::InvokeFunctionExpr {
            fn_expr: Box::new(fn_expr),
            args,
            optional: false,
        }
    }

    pub fn assign_temporary(expr: OutputExpr, xref: XrefId) -> Self {
        Self::AssignTemporary {
            expr: Box::new(expr),
            xref,
            name: None,
        }
    }

    pub fn read_temporary(xref: XrefId) -> Self {
        Self::ReadTemporary { xref, name: None }
    }

    pub fn safe_ternary(guard: OutputExpr, expr: OutputExpr) -> Self {
        Self::SafeTernary {
            guard: Box::new(guard),
            expr: Box::new(expr),
        }
    }

    pub fn safe_call(fn_expr: OutputExpr, args: Vec<OutputExpr>) -> Self {
        Self::InvokeFunctionExpr {
            fn_expr: Box::new(fn_expr),
            args,
            optional: true,
        }
    }

    pub fn invoke(fn_expr: OutputExpr, args: Vec<OutputExpr>) -> Self {
        Self::call(fn_expr, args)
    }

    /// Upstream `new o.InstantiateExpr(classExpr, args)`.
    pub fn instantiate(class_expr: OutputExpr, args: Vec<OutputExpr>) -> Self {
        Self::InstantiateExpr {
            class_expr: Box::new(class_expr),
            args,
        }
    }

    pub fn external(module: impl IntoModule, name: impl Into<String>) -> Self {
        Self::ExternalExpr {
            module: module.into_module(),
            name: name.into(),
        }
    }

    pub fn wrapped(raw: impl Into<String>) -> Self {
        Self::WrappedNodeExpr(raw.into())
    }

    pub fn pipe_bind(
        name: impl Into<String>,
        slot: usize,
        var_offset: usize,
        exp: OutputExpr,
        args: Vec<OutputExpr>,
    ) -> Self {
        Self::PipeBind {
            pipe_xref: None,
            name: name.into(),
            slot,
            var_offset,
            exp: Box::new(exp),
            args,
        }
    }

    pub fn pipe_bind_with_xref(
        pipe_xref: XrefId,
        name: impl Into<String>,
        slot: usize,
        var_offset: usize,
        exp: OutputExpr,
        args: Vec<OutputExpr>,
    ) -> Self {
        Self::PipeBind {
            pipe_xref: Some(pipe_xref),
            name: name.into(),
            slot,
            var_offset,
            exp: Box::new(exp),
            args,
        }
    }

    pub fn pipe_bind_variadic(
        name: impl Into<String>,
        slot: usize,
        var_offset: usize,
        num_args: usize,
        args_expr: OutputExpr,
    ) -> Self {
        Self::PipeBindVariadic {
            pipe_xref: None,
            name: name.into(),
            slot,
            var_offset,
            num_args,
            args_expr: Box::new(args_expr),
        }
    }

    pub fn pipe_bind_variadic_with_xref(
        pipe_xref: XrefId,
        name: impl Into<String>,
        slot: usize,
        var_offset: usize,
        num_args: usize,
        args_expr: OutputExpr,
    ) -> Self {
        Self::PipeBindVariadic {
            pipe_xref: Some(pipe_xref),
            name: name.into(),
            slot,
            var_offset,
            num_args,
            args_expr: Box::new(args_expr),
        }
    }

    pub fn pure_function(
        var_offset: usize,
        fn_name: impl Into<String>,
        args: Vec<OutputExpr>,
    ) -> Self {
        Self::PureFunctionExpr {
            var_offset,
            fn_expr: None,
            fn_name: fn_name.into(),
            args,
        }
    }

    pub fn pure_function_with_fn(fn_expr: OutputExpr, args: Vec<OutputExpr>) -> Self {
        Self::PureFunctionExpr {
            var_offset: 0,
            fn_expr: Some(Box::new(fn_expr)),
            fn_name: String::new(),
            args,
        }
    }

    pub fn arrow_function(
        params: Vec<FnParam>,
        body: OutputExpr,
        return_type: Option<String>,
    ) -> Self {
        Self::ArrowFunctionExpr {
            params,
            body: Box::new(body),
            return_type,
        }
    }

    pub fn read_prop(receiver: OutputExpr, name: impl Into<String>) -> Self {
        Self::ReadProp(ReadPropExpr {
            receiver: Box::new(receiver),
            name: name.into(),
            optional: false,
        })
    }

    pub fn safe_read_prop(receiver: OutputExpr, name: impl Into<String>) -> Self {
        Self::ReadProp(ReadPropExpr {
            receiver: Box::new(receiver),
            name: name.into(),
            optional: true,
        })
    }

    pub fn read_key(receiver: OutputExpr, index: OutputExpr) -> Self {
        Self::ReadKey(ReadKeyExpr {
            receiver: Box::new(receiver),
            index: Box::new(index),
            optional: false,
        })
    }

    pub fn safe_read_key(receiver: OutputExpr, index: OutputExpr) -> Self {
        Self::ReadKey(ReadKeyExpr {
            receiver: Box::new(receiver),
            index: Box::new(index),
            optional: true,
        })
    }

    pub fn parenthesized(expr: OutputExpr) -> Self {
        Self::Parenthesized(Box::new(expr))
    }

    pub fn unary(op: UnaryOperator, expr: OutputExpr) -> Self {
        Self::UnaryOperator(UnaryOperatorExpr {
            op,
            expr: Box::new(expr),
            is_prefix: true,
        })
    }

    pub fn prop(self, name: impl Into<String>) -> Self {
        Self::read_prop(self, name)
    }

    pub fn safe_prop(self, name: impl Into<String>) -> Self {
        Self::safe_read_prop(self, name)
    }

    pub fn key(self, index: OutputExpr) -> Self {
        Self::read_key(self, index)
    }

    pub fn safe_key(self, index: OutputExpr) -> Self {
        Self::safe_read_key(self, index)
    }

    pub fn call_method(self, args: Vec<OutputExpr>) -> Self {
        Self::call(self, args)
    }

    pub fn binary_op(self, op: BinaryOperator, rhs: OutputExpr) -> Self {
        Self::binary(op, self, rhs)
    }

    pub fn with_span(self, span: SourceSpan) -> Self {
        if !span.is_some() {
            return self;
        }
        match self {
            Self::WithSourceSpan { expr, .. } => Self::WithSourceSpan { expr, span },
            other => Self::WithSourceSpan {
                expr: Box::new(other),
                span,
            },
        }
    }

    pub fn unwrap_span(&self) -> &OutputExpr {
        let mut current = self;
        while let Self::WithSourceSpan { expr, .. } = current {
            current = expr;
        }
        current
    }

    pub fn source_span(&self) -> Option<&ParseSourceSpan> {
        match self {
            Self::WithSourceSpan { span, .. } => span.as_deref(),
            Self::LocalizedString(loc) => loc.source_span.as_deref(),
            _ => None,
        }
    }

    pub fn to_stmt(self) -> OutputStmt {
        OutputStmt::ExpressionStmt(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VarModifier {
    Var,
    Let,
    Const,
}

/// A comment printed before a statement (upstream `o.LeadingComment`).
#[derive(Debug, Clone, PartialEq)]
pub struct LeadingComment {
    pub text: String,
    pub multiline: bool,
    pub trailing_newline: bool,
}

impl LeadingComment {
    /// Upstream `o.leadingComment`.
    pub fn new(text: impl Into<String>, multiline: bool, trailing_newline: bool) -> Self {
        Self {
            text: text.into(),
            multiline,
            trailing_newline,
        }
    }

    /// Upstream `tsIgnoreComment` (render3/util.ts).
    pub fn ts_ignore() -> Self {
        Self::new("@ts-ignore", true, true)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputStmt {
    IfStmt {
        condition: OutputExpr,
        true_case: Vec<OutputStmt>,
        false_case: Vec<OutputStmt>,
    },
    ExpressionStmt(OutputExpr),
    /// Upstream `o.ReturnStatement`, with its `leadingComments`.
    ReturnStmt {
        value: Option<OutputExpr>,
        leading_comments: Vec<LeadingComment>,
    },
    DeclareVarStmt {
        name: String,
        value: Option<OutputExpr>,
        modifier: VarModifier,
        type_name: Option<String>,
    },
    DeclareFnStmt {
        name: String,
        params: Vec<FnParam>,
        body: Vec<OutputStmt>,
        return_type: Option<String>,
    },
    Comment(String),
}

impl OutputStmt {
    pub fn if_stmt(
        condition: OutputExpr,
        true_case: Vec<OutputStmt>,
        false_case: Vec<OutputStmt>,
    ) -> Self {
        Self::IfStmt {
            condition,
            true_case,
            false_case,
        }
    }

    pub fn if_then(condition: OutputExpr, true_case: Vec<OutputStmt>) -> Self {
        Self::if_stmt(condition, true_case, Vec::new())
    }

    pub fn expression(expr: OutputExpr) -> Self {
        Self::ExpressionStmt(expr)
    }

    pub fn return_stmt(value: Option<OutputExpr>) -> Self {
        Self::ReturnStmt {
            value,
            leading_comments: Vec::new(),
        }
    }

    pub fn return_expr(value: OutputExpr) -> Self {
        Self::return_stmt(Some(value))
    }

    /// A return statement with leading comments (upstream
    /// `new o.ReturnStatement(value, sourceSpan, leadingComments)`).
    pub fn return_with_comments(value: OutputExpr, leading_comments: Vec<LeadingComment>) -> Self {
        Self::ReturnStmt {
            value: Some(value),
            leading_comments,
        }
    }

    pub fn declare_var(name: impl Into<String>, value: Option<OutputExpr>) -> Self {
        Self::DeclareVarStmt {
            name: name.into(),
            value,
            modifier: VarModifier::Var,
            type_name: None,
        }
    }

    pub fn declare_let(name: impl Into<String>) -> Self {
        Self::DeclareVarStmt {
            name: name.into(),
            value: None,
            modifier: VarModifier::Let,
            type_name: None,
        }
    }

    pub fn declare_const(
        name: impl Into<String>,
        value: OutputExpr,
        type_name: Option<String>,
    ) -> Self {
        Self::DeclareVarStmt {
            name: name.into(),
            value: Some(value),
            modifier: VarModifier::Const,
            type_name,
        }
    }
}
