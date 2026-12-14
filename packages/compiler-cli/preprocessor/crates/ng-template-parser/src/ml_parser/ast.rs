//! The HTML AST.
//!
//! Port of `@angular/compiler/src/ml_parser/ast.ts`.
//!
//! Upstream's `Node` union also covers the nodes that only appear in typed fields (`Attribute`,
//! `ExpansionCase`, `BlockParameter`, `Directive`, `StartTagComment`); here [`Node`] holds the
//! nodes that appear in `children`/`rootNodes`, and [`NodeRef`] stands for the full union when
//! visiting.

use super::tokens::{InterpolatedAttributeToken, InterpolatedTextToken};
use crate::i18n::I18nMeta;
use crate::parse_util::ParseSourceSpan;

/// A node that appears in a children list (`rootNodes`, `Element.children`, ...).
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(Text),
    Comment(Comment),
    Expansion(Expansion),
    Block(Block),
    LetDeclaration(LetDeclaration),
    Component(Component),
}

impl Node {
    /// Upstream `BaseNode.sourceSpan`.
    pub fn source_span(&self) -> &ParseSourceSpan {
        match self {
            Node::Element(n) => &n.source_span,
            Node::Text(n) => &n.source_span,
            Node::Comment(n) => &n.source_span,
            Node::Expansion(n) => &n.source_span,
            Node::Block(n) => &n.source_span,
            Node::LetDeclaration(n) => &n.source_span,
            Node::Component(n) => &n.source_span,
        }
    }
}

/// Upstream `Text`.
#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    pub value: String,
    pub source_span: ParseSourceSpan,
    pub tokens: Vec<InterpolatedTextToken>,
    pub i18n: Option<I18nMeta>,
}

impl Text {
    pub fn new(
        value: String,
        source_span: ParseSourceSpan,
        tokens: Vec<InterpolatedTextToken>,
        i18n: Option<I18nMeta>,
    ) -> Self {
        Self {
            value,
            source_span,
            tokens,
            i18n,
        }
    }
}

/// Upstream `Expansion`.
#[derive(Debug, Clone, PartialEq)]
pub struct Expansion {
    pub switch_value: String,
    pub type_: String,
    pub cases: Vec<ExpansionCase>,
    pub source_span: ParseSourceSpan,
    pub switch_value_source_span: ParseSourceSpan,
    pub i18n: Option<I18nMeta>,
}

/// Upstream `ExpansionCase`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpansionCase {
    pub value: String,
    pub expression: Vec<Node>,
    pub source_span: ParseSourceSpan,
    pub value_source_span: ParseSourceSpan,
    pub exp_source_span: ParseSourceSpan,
}

/// Upstream `Attribute`.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
    pub source_span: ParseSourceSpan,
    pub key_span: Option<ParseSourceSpan>,
    pub value_span: Option<ParseSourceSpan>,
    pub value_tokens: Option<Vec<InterpolatedAttributeToken>>,
    pub i18n: Option<I18nMeta>,
}

/// Upstream `StartTagComment`: a `//` or `/* */` comment inside a start tag.
#[derive(Debug, Clone, PartialEq)]
pub struct StartTagComment {
    pub value: String,
    /// `"single"` or `"multi"`.
    pub type_: String,
    pub source_span: ParseSourceSpan,
}

/// Upstream `Element`.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<Attribute>,
    pub directives: Vec<Directive>,
    pub children: Vec<Node>,
    pub is_self_closing: bool,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub is_void: bool,
    pub i18n: Option<I18nMeta>,
    pub comments: Vec<StartTagComment>,
}

/// Upstream `Comment`.
#[derive(Debug, Clone, PartialEq)]
pub struct Comment {
    pub value: Option<String>,
    pub source_span: ParseSourceSpan,
}

/// Upstream `Block`.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub name: String,
    pub parameters: Vec<BlockParameter>,
    pub children: Vec<Node>,
    pub source_span: ParseSourceSpan,
    pub name_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

/// Upstream `Component` (selectorless syntax).
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub component_name: String,
    pub tag_name: Option<String>,
    pub full_name: String,
    pub attrs: Vec<Attribute>,
    pub directives: Vec<Directive>,
    pub children: Vec<Node>,
    pub is_self_closing: bool,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
    pub comments: Vec<StartTagComment>,
}

/// Upstream `Directive` (selectorless syntax).
#[derive(Debug, Clone, PartialEq)]
pub struct Directive {
    pub name: String,
    pub attrs: Vec<Attribute>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
}

/// Upstream `BlockParameter`.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockParameter {
    pub expression: String,
    pub source_span: ParseSourceSpan,
}

/// Upstream `LetDeclaration`.
#[derive(Debug, Clone, PartialEq)]
pub struct LetDeclaration {
    pub name: String,
    pub value: String,
    pub source_span: ParseSourceSpan,
    pub name_span: ParseSourceSpan,
    pub value_span: ParseSourceSpan,
}

/// A reference to any node of upstream's `Node` union, as passed to [`Visitor::visit`].
#[derive(Debug, Clone, Copy)]
pub enum NodeRef<'a> {
    Attribute(&'a Attribute),
    Comment(&'a Comment),
    Element(&'a Element),
    Expansion(&'a Expansion),
    ExpansionCase(&'a ExpansionCase),
    Text(&'a Text),
    Block(&'a Block),
    BlockParameter(&'a BlockParameter),
    LetDeclaration(&'a LetDeclaration),
    Component(&'a Component),
    Directive(&'a Directive),
    StartTagComment(&'a StartTagComment),
}

impl NodeRef<'_> {
    /// Upstream `BaseNode.sourceSpan`.
    pub fn source_span(&self) -> &ParseSourceSpan {
        match self {
            NodeRef::Attribute(n) => &n.source_span,
            NodeRef::Comment(n) => &n.source_span,
            NodeRef::Element(n) => &n.source_span,
            NodeRef::Expansion(n) => &n.source_span,
            NodeRef::ExpansionCase(n) => &n.source_span,
            NodeRef::Text(n) => &n.source_span,
            NodeRef::Block(n) => &n.source_span,
            NodeRef::BlockParameter(n) => &n.source_span,
            NodeRef::LetDeclaration(n) => &n.source_span,
            NodeRef::Component(n) => &n.source_span,
            NodeRef::Directive(n) => &n.source_span,
            NodeRef::StartTagComment(n) => &n.source_span,
        }
    }
}

/// Upstream `Visitor`. A `None` result stands for upstream's falsy results, which `visitAll`
/// drops.
pub trait Visitor {
    type Result;

    /// Returning `Some` from `visit()` will prevent [`visit_all`] from the call to the typed
    /// method and result returned will become the result included in [`visit_all`]'s result.
    fn visit(&mut self, _node: NodeRef<'_>) -> Option<Self::Result> {
        None
    }

    fn visit_element(&mut self, element: &Element) -> Option<Self::Result>;
    fn visit_attribute(&mut self, attribute: &Attribute) -> Option<Self::Result>;
    fn visit_text(&mut self, text: &Text) -> Option<Self::Result>;
    fn visit_comment(&mut self, comment: &Comment) -> Option<Self::Result>;
    fn visit_expansion(&mut self, expansion: &Expansion) -> Option<Self::Result>;
    fn visit_expansion_case(&mut self, expansion_case: &ExpansionCase) -> Option<Self::Result>;
    fn visit_block(&mut self, block: &Block) -> Option<Self::Result>;
    fn visit_block_parameter(&mut self, parameter: &BlockParameter) -> Option<Self::Result>;
    fn visit_let_declaration(&mut self, decl: &LetDeclaration) -> Option<Self::Result>;
    fn visit_component(&mut self, component: &Component) -> Option<Self::Result>;
    fn visit_directive(&mut self, directive: &Directive) -> Option<Self::Result>;
    fn visit_start_tag_comment(&mut self, _comment: &StartTagComment) -> Option<Self::Result> {
        None
    }
}

/// A node that can be visited (upstream `BaseNode.visit`).
pub trait Visitable {
    fn as_node_ref(&self) -> NodeRef<'_>;

    fn visit<V: Visitor + ?Sized>(&self, visitor: &mut V) -> Option<V::Result> {
        match self.as_node_ref() {
            NodeRef::Attribute(n) => visitor.visit_attribute(n),
            NodeRef::Comment(n) => visitor.visit_comment(n),
            NodeRef::Element(n) => visitor.visit_element(n),
            NodeRef::Expansion(n) => visitor.visit_expansion(n),
            NodeRef::ExpansionCase(n) => visitor.visit_expansion_case(n),
            NodeRef::Text(n) => visitor.visit_text(n),
            NodeRef::Block(n) => visitor.visit_block(n),
            NodeRef::BlockParameter(n) => visitor.visit_block_parameter(n),
            NodeRef::LetDeclaration(n) => visitor.visit_let_declaration(n),
            NodeRef::Component(n) => visitor.visit_component(n),
            NodeRef::Directive(n) => visitor.visit_directive(n),
            NodeRef::StartTagComment(n) => visitor.visit_start_tag_comment(n),
        }
    }
}

impl Visitable for Node {
    fn as_node_ref(&self) -> NodeRef<'_> {
        match self {
            Node::Element(n) => NodeRef::Element(n),
            Node::Text(n) => NodeRef::Text(n),
            Node::Comment(n) => NodeRef::Comment(n),
            Node::Expansion(n) => NodeRef::Expansion(n),
            Node::Block(n) => NodeRef::Block(n),
            Node::LetDeclaration(n) => NodeRef::LetDeclaration(n),
            Node::Component(n) => NodeRef::Component(n),
        }
    }
}

macro_rules! impl_visitable {
    ($($ty:ident),*) => {
        $(impl Visitable for $ty {
            fn as_node_ref(&self) -> NodeRef<'_> {
                NodeRef::$ty(self)
            }
        })*
    };
}

impl_visitable!(
    Attribute,
    Comment,
    Element,
    Expansion,
    ExpansionCase,
    Text,
    Block,
    BlockParameter,
    LetDeclaration,
    Component,
    Directive,
    StartTagComment
);

/// Upstream `visitAll`.
pub fn visit_all<V: Visitor + ?Sized, N: Visitable>(
    visitor: &mut V,
    nodes: &[N],
) -> Vec<V::Result> {
    nodes
        .iter()
        .filter_map(|ast| {
            visitor
                .visit(ast.as_node_ref())
                .or_else(|| ast.visit(visitor))
        })
        .collect()
}
