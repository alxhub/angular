//! Visitor that traverses all template and expression AST nodes in a template.
//!
//! Port of `@angular/compiler/src/combined_visitor.ts` (`CombinedRecursiveAstVisitor`), as the
//! compiler the TS pipeline is pinned to (`22.3.0-next.3+sha-78b6c53`) ships it: it also visits
//! the `directives` of elements and templates, and visits components and directives.
//!
//! Upstream's `visit(node: AST | t.Node)` receives any expression or template node, so the
//! visitor's `visit` takes a [`CombinedNode`]: a reference to any node the traversal reaches,
//! including the ones the Rust ASTs hold outside the [`AST`] and [`Node`] enums (attributes,
//! bindings, variables, block branches, the `TemplateLiteral` of a tagged template literal, a
//! viewport trigger's options). Its default methods walk the tree as upstream's do: `visit`
//! dispatches to the node's `visit_*` method ([`walk_combined_node`], upstream `node.visit(this)`)
//! after unwrapping an `ASTWithSource`, and each `visit_*` method reaches the node's children
//! through `visit`, except where upstream calls `child.visit(this)` directly (a `@for` block's
//! item and `@empty` block, an `@if` branch's alias and a `@switch` block's exhaustive check),
//! which bypasses an overridden `visit`, as it does upstream.
//!
//! The nodes are borrowed for `'a`, so a visitor can keep the nodes it visits.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/combined_visitor.ts

use crate::expression_parser::ast::{
    ASTWithSource, ArrowFunction, Binary, BindingPipe, Call, Chain, Conditional, EmptyExpr,
    ImplicitReceiver, Interpolation, KeyedRead, LiteralArray, LiteralMap, LiteralPrimitive,
    NonNullAssert, ParenthesizedExpression, PrefixNot, PropertyRead, RegularExpressionLiteral,
    SafeCall, SafeKeyedRead, SafePropertyRead, SpreadElement, TaggedTemplateLiteral,
    TemplateLiteral, TemplateLiteralElement, ThisReceiver, TypeofExpression, Unary, VoidExpression,
    AST,
};
use crate::r3_ast::{
    BoundAttribute, BoundEvent, BoundText, BoundaryBlock, BoundaryErrorBlock, Comment, Component,
    Content, ContentBlock, DeferredBlock, DeferredBlockError, DeferredBlockLoading,
    DeferredBlockPlaceholder, DeferredTrigger, Directive, Element, ForLoopBlock, ForLoopBlockEmpty,
    Icu, IcuPlaceholder, IfBlock, IfBlockBranch, LetDeclaration, Node, Reference, SwitchBlock,
    SwitchBlockCase, SwitchBlockCaseGroup, SwitchExhaustiveCheck, Template, TemplateAttr, Text,
    TextAttribute, UnknownBlock, Variable,
};

/// A node [`CombinedRecursiveAstVisitor::visit`] receives (upstream's `AST | t.Node`).
#[derive(Debug, Clone, Copy)]
pub enum CombinedNode<'a> {
    /// An expression node.
    Ast(&'a AST),
    /// An expression with its source, which `visit` unwraps.
    AstWithSource(&'a ASTWithSource),
    /// The template literal of a `TaggedTemplateLiteral`.
    TemplateLiteral(&'a TemplateLiteral),
    TemplateLiteralElement(&'a TemplateLiteralElement),
    /// The options of a `ViewportDeferredTrigger`.
    LiteralMap(&'a LiteralMap),
    Comment(&'a Comment),
    Text(&'a Text),
    BoundText(&'a BoundText),
    Element(&'a Element),
    Template(&'a Template),
    Content(&'a Content),
    Icu(&'a Icu),
    DeferredBlock(&'a DeferredBlock),
    DeferredBlockPlaceholder(&'a DeferredBlockPlaceholder),
    DeferredBlockLoading(&'a DeferredBlockLoading),
    DeferredBlockError(&'a DeferredBlockError),
    DeferredTrigger(&'a DeferredTrigger),
    SwitchBlock(&'a SwitchBlock),
    SwitchBlockCase(&'a SwitchBlockCase),
    SwitchBlockCaseGroup(&'a SwitchBlockCaseGroup),
    SwitchExhaustiveCheck(&'a SwitchExhaustiveCheck),
    ForLoopBlock(&'a ForLoopBlock),
    ForLoopBlockEmpty(&'a ForLoopBlockEmpty),
    IfBlock(&'a IfBlock),
    IfBlockBranch(&'a IfBlockBranch),
    BoundaryBlock(&'a BoundaryBlock),
    BoundaryErrorBlock(&'a BoundaryErrorBlock),
    UnknownBlock(&'a UnknownBlock),
    LetDeclaration(&'a LetDeclaration),
    Component(&'a Component),
    ContentBlock(&'a ContentBlock),
    Directive(&'a Directive),
    TextAttribute(&'a TextAttribute),
    BoundAttribute(&'a BoundAttribute),
    BoundEvent(&'a BoundEvent),
    Variable(&'a Variable),
    Reference(&'a Reference),
}

impl<'a> From<&'a Node> for CombinedNode<'a> {
    fn from(node: &'a Node) -> Self {
        match node {
            Node::Comment(n) => CombinedNode::Comment(n),
            Node::Text(n) => CombinedNode::Text(n),
            Node::BoundText(n) => CombinedNode::BoundText(n),
            Node::Element(n) => CombinedNode::Element(n),
            Node::Template(n) => CombinedNode::Template(n),
            Node::Content(n) => CombinedNode::Content(n),
            Node::Icu(n) => CombinedNode::Icu(n),
            Node::DeferredBlock(n) => CombinedNode::DeferredBlock(n),
            Node::SwitchBlock(n) => CombinedNode::SwitchBlock(n),
            Node::ForLoopBlock(n) => CombinedNode::ForLoopBlock(n),
            Node::IfBlock(n) => CombinedNode::IfBlock(n),
            Node::BoundaryBlock(n) => CombinedNode::BoundaryBlock(n),
            Node::UnknownBlock(n) => CombinedNode::UnknownBlock(n),
            Node::LetDeclaration(n) => CombinedNode::LetDeclaration(n),
            Node::Component(n) => CombinedNode::Component(n),
            Node::ContentBlock(n) => CombinedNode::ContentBlock(n),
        }
    }
}

impl<'a> From<&'a AST> for CombinedNode<'a> {
    fn from(ast: &'a AST) -> Self {
        CombinedNode::Ast(ast)
    }
}

impl<'a> From<&'a ASTWithSource> for CombinedNode<'a> {
    fn from(ast: &'a ASTWithSource) -> Self {
        CombinedNode::AstWithSource(ast)
    }
}

impl<'a> From<&'a TemplateAttr> for CombinedNode<'a> {
    fn from(attr: &'a TemplateAttr) -> Self {
        match attr {
            TemplateAttr::Bound(a) => CombinedNode::BoundAttribute(a),
            TemplateAttr::Text(a) => CombinedNode::TextAttribute(a),
        }
    }
}

macro_rules! impl_from {
    ($($ty:ident),* $(,)?) => {
        $(
            impl<'a> From<&'a $ty> for CombinedNode<'a> {
                fn from(node: &'a $ty) -> Self {
                    CombinedNode::$ty(node)
                }
            }
        )*
    };
}

impl_from!(
    TemplateLiteral,
    TemplateLiteralElement,
    LiteralMap,
    Comment,
    Text,
    BoundText,
    Element,
    Template,
    Content,
    Icu,
    DeferredBlock,
    DeferredBlockPlaceholder,
    DeferredBlockLoading,
    DeferredBlockError,
    DeferredTrigger,
    SwitchBlock,
    SwitchBlockCase,
    SwitchBlockCaseGroup,
    SwitchExhaustiveCheck,
    ForLoopBlock,
    ForLoopBlockEmpty,
    IfBlock,
    IfBlockBranch,
    BoundaryBlock,
    BoundaryErrorBlock,
    UnknownBlock,
    LetDeclaration,
    Component,
    ContentBlock,
    Directive,
    TextAttribute,
    BoundAttribute,
    BoundEvent,
    Variable,
    Reference,
);

/// Upstream `CombinedRecursiveAstVisitor`: `RecursiveAstVisitor`'s expression traversal and
/// `t.RecursiveVisitor`'s template traversal, every child reached through [`Self::visit`].
pub trait CombinedRecursiveAstVisitor<'a> {
    /// Upstream `visit`: unwraps an `ASTWithSource`, then dispatches to the node's `visit_*`
    /// method. An override calls [`walk_combined_node`] to continue the traversal.
    fn visit(&mut self, node: CombinedNode<'a>) {
        walk_combined_node(self, node);
    }

    /// Upstream `visitAllTemplateNodes`.
    fn visit_all_template_nodes<N>(&mut self, nodes: &'a [N])
    where
        &'a N: Into<CombinedNode<'a>>,
        Self: Sized,
    {
        for node in nodes {
            self.visit(node.into());
        }
    }

    /// Upstream `RecursiveAstVisitor.visitAll`.
    fn visit_all(&mut self, asts: &'a [AST]) {
        for ast in asts {
            self.visit(CombinedNode::Ast(ast));
        }
    }

    // Template nodes.

    fn visit_element(&mut self, element: &'a Element) {
        for n in &element.attributes {
            self.visit(n.into());
        }
        for n in &element.inputs {
            self.visit(n.into());
        }
        for n in &element.outputs {
            self.visit(n.into());
        }
        for n in &element.directives {
            self.visit(n.into());
        }
        for n in &element.references {
            self.visit(n.into());
        }
        for n in &element.children {
            self.visit(n.into());
        }
    }

    fn visit_template(&mut self, template: &'a Template) {
        for n in &template.attributes {
            self.visit(n.into());
        }
        for n in &template.inputs {
            self.visit(n.into());
        }
        for n in &template.outputs {
            self.visit(n.into());
        }
        for n in &template.directives {
            self.visit(n.into());
        }
        for n in &template.template_attrs {
            self.visit(n.into());
        }
        for n in &template.variables {
            self.visit(n.into());
        }
        for n in &template.references {
            self.visit(n.into());
        }
        for n in &template.children {
            self.visit(n.into());
        }
    }

    fn visit_content(&mut self, content: &'a Content) {
        for n in &content.children {
            self.visit(n.into());
        }
    }

    fn visit_content_block(&mut self, block: &'a ContentBlock) {
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_bound_attribute(&mut self, attribute: &'a BoundAttribute) {
        self.visit(CombinedNode::AstWithSource(&attribute.value));
    }

    fn visit_bound_event(&mut self, attribute: &'a BoundEvent) {
        self.visit(CombinedNode::AstWithSource(&attribute.handler));
    }

    fn visit_bound_text(&mut self, text: &'a BoundText) {
        self.visit(CombinedNode::AstWithSource(&text.value));
    }

    fn visit_icu(&mut self, icu: &'a Icu) {
        for (_, var) in &icu.vars {
            self.visit(CombinedNode::BoundText(var));
        }
        for (_, placeholder) in &icu.placeholders {
            self.visit(match placeholder {
                IcuPlaceholder::Text(text) => CombinedNode::Text(text),
                IcuPlaceholder::BoundText(text) => CombinedNode::BoundText(text),
            });
        }
    }

    /// Upstream `deferred.visitAll(this)`: the hydrate, main and prefetch triggers, the
    /// children, then the `@placeholder`, `@loading` and `@error` blocks.
    fn visit_deferred_block(&mut self, deferred: &'a DeferredBlock) {
        for (_, trigger) in deferred.hydrate_triggers.iter() {
            self.visit(CombinedNode::DeferredTrigger(trigger));
        }
        for (_, trigger) in deferred.triggers.iter() {
            self.visit(CombinedNode::DeferredTrigger(trigger));
        }
        for (_, trigger) in deferred.prefetch_triggers.iter() {
            self.visit(CombinedNode::DeferredTrigger(trigger));
        }
        for n in &deferred.children {
            self.visit(n.into());
        }
        if let Some(placeholder) = &deferred.placeholder {
            self.visit(CombinedNode::DeferredBlockPlaceholder(placeholder));
        }
        if let Some(loading) = &deferred.loading {
            self.visit(CombinedNode::DeferredBlockLoading(loading));
        }
        if let Some(error) = &deferred.error {
            self.visit(CombinedNode::DeferredBlockError(error));
        }
    }

    fn visit_deferred_trigger(&mut self, trigger: &'a DeferredTrigger) {
        match trigger {
            DeferredTrigger::Bound(trigger) => {
                self.visit(CombinedNode::AstWithSource(&trigger.value));
            }
            DeferredTrigger::Viewport(trigger) => {
                if let Some(options) = &trigger.options {
                    self.visit(CombinedNode::LiteralMap(options));
                }
            }
            _ => {}
        }
    }

    fn visit_deferred_block_placeholder(&mut self, block: &'a DeferredBlockPlaceholder) {
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_deferred_block_error(&mut self, block: &'a DeferredBlockError) {
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_deferred_block_loading(&mut self, block: &'a DeferredBlockLoading) {
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_switch_block(&mut self, block: &'a SwitchBlock) {
        self.visit(CombinedNode::AstWithSource(&block.expression));
        for n in &block.groups {
            self.visit(n.into());
        }
        // `block.exhaustiveCheck?.visit(this)`, not through `visit`.
        if let Some(check) = &block.exhaustive_check {
            self.visit_switch_exhaustive_check(check);
        }
    }

    fn visit_switch_block_case(&mut self, block: &'a SwitchBlockCase) {
        if let Some(expression) = &block.expression {
            self.visit(CombinedNode::AstWithSource(expression));
        }
    }

    fn visit_switch_block_case_group(&mut self, block: &'a SwitchBlockCaseGroup) {
        for n in &block.cases {
            self.visit(n.into());
        }
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_switch_exhaustive_check(&mut self, _block: &'a SwitchExhaustiveCheck) {}

    fn visit_for_loop_block(&mut self, block: &'a ForLoopBlock) {
        // `block.item.visit(this)`, not through `visit`.
        self.visit_variable(&block.item);
        for n in &block.context_variables {
            self.visit(n.into());
        }
        self.visit(CombinedNode::AstWithSource(&block.expression));
        for n in &block.children {
            self.visit(n.into());
        }
        // `block.empty?.visit(this)`, not through `visit`.
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }

    fn visit_for_loop_block_empty(&mut self, block: &'a ForLoopBlockEmpty) {
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_if_block(&mut self, block: &'a IfBlock) {
        for n in &block.branches {
            self.visit(n.into());
        }
    }

    fn visit_if_block_branch(&mut self, block: &'a IfBlockBranch) {
        if let Some(expression) = &block.expression {
            self.visit(CombinedNode::AstWithSource(expression));
        }
        // `block.expressionAlias?.visit(this)`, not through `visit`.
        if let Some(alias) = &block.expression_alias {
            self.visit_variable(alias);
        }
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_boundary_block(&mut self, block: &'a BoundaryBlock) {
        for n in &block.children {
            self.visit(n.into());
        }
        for n in &block.error_blocks {
            self.visit(n.into());
        }
    }

    fn visit_boundary_error_block(&mut self, block: &'a BoundaryErrorBlock) {
        for n in &block.context_variables {
            self.visit(n.into());
        }
        if let Some(expression) = &block.expression {
            self.visit(CombinedNode::Ast(expression));
        }
        for n in &block.children {
            self.visit(n.into());
        }
    }

    fn visit_let_declaration(&mut self, decl: &'a LetDeclaration) {
        self.visit(CombinedNode::AstWithSource(&decl.value));
    }

    fn visit_component(&mut self, component: &'a Component) {
        for n in &component.attributes {
            self.visit(n.into());
        }
        for n in &component.inputs {
            self.visit(n.into());
        }
        for n in &component.outputs {
            self.visit(n.into());
        }
        for n in &component.directives {
            self.visit(n.into());
        }
        for n in &component.references {
            self.visit(n.into());
        }
        for n in &component.children {
            self.visit(n.into());
        }
    }

    fn visit_directive(&mut self, directive: &'a Directive) {
        for n in &directive.attributes {
            self.visit(n.into());
        }
        for n in &directive.inputs {
            self.visit(n.into());
        }
        for n in &directive.outputs {
            self.visit(n.into());
        }
        for n in &directive.references {
            self.visit(n.into());
        }
    }

    fn visit_variable(&mut self, _variable: &'a Variable) {}
    fn visit_reference(&mut self, _reference: &'a Reference) {}
    fn visit_text_attribute(&mut self, _attribute: &'a TextAttribute) {}
    fn visit_text(&mut self, _text: &'a Text) {}
    fn visit_unknown_block(&mut self, _block: &'a UnknownBlock) {}

    /// Comments are only collected at the top level and have no visit method upstream (their
    /// `visit()` throws).
    fn visit_comment(&mut self, _comment: &'a Comment) {
        panic!("visit() not implemented for Comment");
    }

    // Expression nodes (`RecursiveAstVisitor`).

    fn visit_unary(&mut self, ast: &'a Unary) {
        self.visit(CombinedNode::Ast(&ast.expr));
    }
    fn visit_binary(&mut self, ast: &'a Binary) {
        self.visit(CombinedNode::Ast(&ast.left));
        self.visit(CombinedNode::Ast(&ast.right));
    }
    fn visit_chain(&mut self, ast: &'a Chain) {
        self.visit_all(&ast.expressions);
    }
    fn visit_conditional(&mut self, ast: &'a Conditional) {
        self.visit(CombinedNode::Ast(&ast.condition));
        self.visit(CombinedNode::Ast(&ast.true_exp));
        self.visit(CombinedNode::Ast(&ast.false_exp));
    }
    fn visit_pipe(&mut self, ast: &'a BindingPipe) {
        self.visit(CombinedNode::Ast(&ast.exp));
        self.visit_all(&ast.args);
    }
    fn visit_implicit_receiver(&mut self, _ast: &'a ImplicitReceiver) {}
    fn visit_this_receiver(&mut self, _ast: &'a ThisReceiver) {}
    fn visit_interpolation(&mut self, ast: &'a Interpolation) {
        self.visit_all(&ast.expressions);
    }
    fn visit_keyed_read(&mut self, ast: &'a KeyedRead) {
        self.visit(CombinedNode::Ast(&ast.receiver));
        self.visit(CombinedNode::Ast(&ast.key));
    }
    fn visit_literal_array(&mut self, ast: &'a LiteralArray) {
        self.visit_all(&ast.expressions);
    }
    fn visit_literal_map(&mut self, ast: &'a LiteralMap) {
        self.visit_all(&ast.values);
    }
    fn visit_literal_primitive(&mut self, _ast: &'a LiteralPrimitive) {}
    fn visit_prefix_not(&mut self, ast: &'a PrefixNot) {
        self.visit(CombinedNode::Ast(&ast.expression));
    }
    fn visit_typeof_expression(&mut self, ast: &'a TypeofExpression) {
        self.visit(CombinedNode::Ast(&ast.expression));
    }
    fn visit_void_expression(&mut self, ast: &'a VoidExpression) {
        self.visit(CombinedNode::Ast(&ast.expression));
    }
    fn visit_non_null_assert(&mut self, ast: &'a NonNullAssert) {
        self.visit(CombinedNode::Ast(&ast.expression));
    }
    fn visit_property_read(&mut self, ast: &'a PropertyRead) {
        self.visit(CombinedNode::Ast(&ast.receiver));
    }
    fn visit_safe_property_read(&mut self, ast: &'a SafePropertyRead) {
        self.visit(CombinedNode::Ast(&ast.receiver));
    }
    fn visit_safe_keyed_read(&mut self, ast: &'a SafeKeyedRead) {
        self.visit(CombinedNode::Ast(&ast.receiver));
        self.visit(CombinedNode::Ast(&ast.key));
    }
    fn visit_call(&mut self, ast: &'a Call) {
        self.visit(CombinedNode::Ast(&ast.receiver));
        self.visit_all(&ast.args);
    }
    fn visit_safe_call(&mut self, ast: &'a SafeCall) {
        self.visit(CombinedNode::Ast(&ast.receiver));
        self.visit_all(&ast.args);
    }
    fn visit_template_literal(&mut self, ast: &'a TemplateLiteral) {
        for (i, element) in ast.elements.iter().enumerate() {
            self.visit(CombinedNode::TemplateLiteralElement(element));
            if let Some(expression) = ast.expressions.get(i) {
                self.visit(CombinedNode::Ast(expression));
            }
        }
    }
    fn visit_template_literal_element(&mut self, _ast: &'a TemplateLiteralElement) {}
    fn visit_tagged_template_literal(&mut self, ast: &'a TaggedTemplateLiteral) {
        self.visit(CombinedNode::Ast(&ast.tag));
        self.visit(CombinedNode::TemplateLiteral(&ast.template));
    }
    fn visit_parenthesized_expression(&mut self, ast: &'a ParenthesizedExpression) {
        self.visit(CombinedNode::Ast(&ast.expression));
    }
    fn visit_arrow_function(&mut self, ast: &'a ArrowFunction) {
        self.visit(CombinedNode::Ast(&ast.body));
    }
    fn visit_regular_expression_literal(&mut self, _ast: &'a RegularExpressionLiteral) {}
    fn visit_spread_element(&mut self, ast: &'a SpreadElement) {
        self.visit(CombinedNode::Ast(&ast.expression));
    }
    fn visit_empty_expr(&mut self, _ast: &'a EmptyExpr) {}
}

/// The traversal of upstream's `CombinedRecursiveAstVisitor.visit`: visits the expression of an
/// `ASTWithSource`, and dispatches any other node to its `visit_*` method (`node.visit(this)`).
pub fn walk_combined_node<'a, V: CombinedRecursiveAstVisitor<'a> + ?Sized>(
    visitor: &mut V,
    node: CombinedNode<'a>,
) {
    match node {
        CombinedNode::AstWithSource(ast) => visitor.visit(CombinedNode::Ast(&ast.ast)),
        CombinedNode::Ast(ast) => walk_ast(visitor, ast),
        CombinedNode::TemplateLiteral(n) => visitor.visit_template_literal(n),
        CombinedNode::TemplateLiteralElement(n) => visitor.visit_template_literal_element(n),
        CombinedNode::LiteralMap(n) => visitor.visit_literal_map(n),
        CombinedNode::Comment(n) => visitor.visit_comment(n),
        CombinedNode::Text(n) => visitor.visit_text(n),
        CombinedNode::BoundText(n) => visitor.visit_bound_text(n),
        CombinedNode::Element(n) => visitor.visit_element(n),
        CombinedNode::Template(n) => visitor.visit_template(n),
        CombinedNode::Content(n) => visitor.visit_content(n),
        CombinedNode::Icu(n) => visitor.visit_icu(n),
        CombinedNode::DeferredBlock(n) => visitor.visit_deferred_block(n),
        CombinedNode::DeferredBlockPlaceholder(n) => visitor.visit_deferred_block_placeholder(n),
        CombinedNode::DeferredBlockLoading(n) => visitor.visit_deferred_block_loading(n),
        CombinedNode::DeferredBlockError(n) => visitor.visit_deferred_block_error(n),
        CombinedNode::DeferredTrigger(n) => visitor.visit_deferred_trigger(n),
        CombinedNode::SwitchBlock(n) => visitor.visit_switch_block(n),
        CombinedNode::SwitchBlockCase(n) => visitor.visit_switch_block_case(n),
        CombinedNode::SwitchBlockCaseGroup(n) => visitor.visit_switch_block_case_group(n),
        CombinedNode::SwitchExhaustiveCheck(n) => visitor.visit_switch_exhaustive_check(n),
        CombinedNode::ForLoopBlock(n) => visitor.visit_for_loop_block(n),
        CombinedNode::ForLoopBlockEmpty(n) => visitor.visit_for_loop_block_empty(n),
        CombinedNode::IfBlock(n) => visitor.visit_if_block(n),
        CombinedNode::IfBlockBranch(n) => visitor.visit_if_block_branch(n),
        CombinedNode::BoundaryBlock(n) => visitor.visit_boundary_block(n),
        CombinedNode::BoundaryErrorBlock(n) => visitor.visit_boundary_error_block(n),
        CombinedNode::UnknownBlock(n) => visitor.visit_unknown_block(n),
        CombinedNode::LetDeclaration(n) => visitor.visit_let_declaration(n),
        CombinedNode::Component(n) => visitor.visit_component(n),
        CombinedNode::ContentBlock(n) => visitor.visit_content_block(n),
        CombinedNode::Directive(n) => visitor.visit_directive(n),
        CombinedNode::TextAttribute(n) => visitor.visit_text_attribute(n),
        CombinedNode::BoundAttribute(n) => visitor.visit_bound_attribute(n),
        CombinedNode::BoundEvent(n) => visitor.visit_bound_event(n),
        CombinedNode::Variable(n) => visitor.visit_variable(n),
        CombinedNode::Reference(n) => visitor.visit_reference(n),
    }
}

/// Dispatches an expression node to its `visit_*` method (upstream `ast.visit(this)`).
fn walk_ast<'a, V: CombinedRecursiveAstVisitor<'a> + ?Sized>(visitor: &mut V, ast: &'a AST) {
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
