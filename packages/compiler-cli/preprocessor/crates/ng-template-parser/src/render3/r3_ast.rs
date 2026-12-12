//! Render3 template AST.
//!
//! Port of `@angular/compiler/src/render3/r3_ast.ts`. Each upstream class becomes a struct of the
//! same name with the same fields; the nodes that can appear as children of a template node form
//! the [`Node`] enum. `BlockNode`'s fields (`nameSpan`, `sourceSpan`, `startSourceSpan`,
//! `endSourceSpan`) are inlined into each block struct. Upstream's `Visitor`/`RecursiveVisitor`
//! become the [`Visitor`] trait, whose default methods walk the tree as `RecursiveVisitor` does.

use crate::core::SecurityContext;
use crate::expression_parser::ast::{
    ASTWithSource, BindingType, BoundElementProperty, LiteralMap, ParsedEvent, ParsedEventType, AST,
};
use crate::i18n::I18nMeta;
use crate::parse_util::ParseSourceSpan;

/// A template node (upstream's `Node` interface, restricted to the nodes that occur as
/// children; attributes, bindings, references and variables are typed fields of their owners).
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// Only collected at the top level, with `collectCommentNodes`.
    Comment(Comment),
    Text(Text),
    BoundText(BoundText),
    Element(Element),
    Template(Template),
    Content(Content),
    Icu(Icu),
    DeferredBlock(DeferredBlock),
    SwitchBlock(SwitchBlock),
    ForLoopBlock(ForLoopBlock),
    IfBlock(IfBlock),
    BoundaryBlock(BoundaryBlock),
    UnknownBlock(UnknownBlock),
    LetDeclaration(LetDeclaration),
    Component(Component),
    ContentBlock(ContentBlock),
}

impl Node {
    pub fn source_span(&self) -> &ParseSourceSpan {
        match self {
            Node::Comment(n) => &n.source_span,
            Node::Text(n) => &n.source_span,
            Node::BoundText(n) => &n.source_span,
            Node::Element(n) => &n.source_span,
            Node::Template(n) => &n.source_span,
            Node::Content(n) => &n.source_span,
            Node::Icu(n) => &n.source_span,
            Node::DeferredBlock(n) => &n.source_span,
            Node::SwitchBlock(n) => &n.source_span,
            Node::ForLoopBlock(n) => &n.source_span,
            Node::IfBlock(n) => &n.source_span,
            Node::BoundaryBlock(n) => &n.source_span,
            Node::UnknownBlock(n) => &n.source_span,
            Node::LetDeclaration(n) => &n.source_span,
            Node::Component(n) => &n.source_span,
            Node::ContentBlock(n) => &n.source_span,
        }
    }
}

/// An R3 `Node`-like wrapper for a raw `html.Comment` node (upstream `Comment`).
#[derive(Debug, Clone, PartialEq)]
pub struct Comment {
    pub value: String,
    pub source_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    pub value: String,
    pub source_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundText {
    pub value: ASTWithSource,
    pub source_span: ParseSourceSpan,
    pub i18n: Option<I18nMeta>,
}

/// A text attribute in the template. `value_span` is absent when there is no value
/// (`<div a></div>`); `key_span` is absent for synthetic attributes from ICU expansions.
#[derive(Debug, Clone, PartialEq)]
pub struct TextAttribute {
    pub name: String,
    pub value: String,
    pub source_span: ParseSourceSpan,
    pub key_span: Option<ParseSourceSpan>,
    pub value_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundAttribute {
    pub name: String,
    pub type_: BindingType,
    pub security_context: SecurityContext,
    pub value: ASTWithSource,
    pub unit: Option<String>,
    pub source_span: ParseSourceSpan,
    pub key_span: ParseSourceSpan,
    pub value_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

impl BoundAttribute {
    /// Upstream `BoundAttribute.fromBoundElementProperty`.
    pub fn from_bound_element_property(prop: BoundElementProperty, i18n: Option<I18nMeta>) -> Self {
        let Some(key_span) = prop.key_span else {
            panic!(
                "Unexpected state: keySpan must be defined for bound attributes but was not for {}: {}",
                prop.name, prop.source_span
            );
        };
        Self {
            name: prop.name,
            type_: prop.type_,
            security_context: prop.security_context,
            value: prop.value,
            unit: prop.unit,
            source_span: prop.source_span,
            key_span,
            value_span: prop.value_span,
            i18n,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundEvent {
    pub name: String,
    pub type_: ParsedEventType,
    pub handler: ASTWithSource,
    pub target: Option<String>,
    pub phase: Option<String>,
    pub source_span: ParseSourceSpan,
    pub handler_span: ParseSourceSpan,
    pub key_span: ParseSourceSpan,
}

impl BoundEvent {
    /// Upstream `BoundEvent.fromParsedEvent`.
    pub fn from_parsed_event(event: ParsedEvent) -> Self {
        let target = (event.type_ == ParsedEventType::Regular)
            .then(|| event.target_or_phase.clone())
            .flatten();
        let phase = (event.type_ == ParsedEventType::LegacyAnimation)
            .then(|| event.target_or_phase.clone())
            .flatten();
        Self {
            name: event.name,
            type_: event.type_,
            handler: event.handler,
            target,
            phase,
            source_span: event.source_span,
            handler_span: event.handler_span,
            key_span: event.key_span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<TextAttribute>,
    pub inputs: Vec<BoundAttribute>,
    pub outputs: Vec<BoundEvent>,
    pub directives: Vec<Directive>,
    pub children: Vec<Node>,
    pub references: Vec<Reference>,
    pub is_self_closing: bool,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub is_void: bool,
    pub i18n: Option<I18nMeta>,
}

/// The spans shared by every `DeferredTrigger` subclass.
#[derive(Debug, Clone, PartialEq)]
pub struct DeferredTriggerBase {
    pub name_span: Option<ParseSourceSpan>,
    pub source_span: ParseSourceSpan,
    pub prefetch_span: Option<ParseSourceSpan>,
    pub when_or_on_source_span: Option<ParseSourceSpan>,
    pub hydrate_span: Option<ParseSourceSpan>,
}

/// Upstream `DeferredTrigger` and its subclasses.
#[derive(Debug, Clone, PartialEq)]
pub enum DeferredTrigger {
    /// `BoundDeferredTrigger`: a `when` condition.
    Bound(BoundDeferredTrigger),
    Never(DeferredTriggerBase),
    Idle(IdleDeferredTrigger),
    Immediate(DeferredTriggerBase),
    Hover(HoverDeferredTrigger),
    Timer(TimerDeferredTrigger),
    Interaction(InteractionDeferredTrigger),
    Viewport(ViewportDeferredTrigger),
}

impl DeferredTrigger {
    pub fn base(&self) -> &DeferredTriggerBase {
        match self {
            DeferredTrigger::Bound(t) => &t.base,
            DeferredTrigger::Never(b) | DeferredTrigger::Immediate(b) => b,
            DeferredTrigger::Idle(t) => &t.base,
            DeferredTrigger::Hover(t) => &t.base,
            DeferredTrigger::Timer(t) => &t.base,
            DeferredTrigger::Interaction(t) => &t.base,
            DeferredTrigger::Viewport(t) => &t.base,
        }
    }

    pub fn source_span(&self) -> &ParseSourceSpan {
        &self.base().source_span
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundDeferredTrigger {
    /// Upstream types this `AST`; the parser stores the `ASTWithSource` from `parseBinding`.
    pub value: ASTWithSource,
    pub base: DeferredTriggerBase,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IdleDeferredTrigger {
    pub timeout: Option<f64>,
    pub base: DeferredTriggerBase,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HoverDeferredTrigger {
    pub reference: Option<String>,
    pub base: DeferredTriggerBase,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimerDeferredTrigger {
    pub delay: f64,
    pub base: DeferredTriggerBase,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InteractionDeferredTrigger {
    pub reference: Option<String>,
    pub base: DeferredTriggerBase,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewportDeferredTrigger {
    pub reference: Option<String>,
    pub options: Option<LiteralMap>,
    pub base: DeferredTriggerBase,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeferredBlockPlaceholder {
    pub children: Vec<Node>,
    pub minimum_time: Option<f64>,
    pub name_span: ParseSourceSpan,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeferredBlockLoading {
    pub children: Vec<Node>,
    pub after_time: Option<f64>,
    pub minimum_time: Option<f64>,
    pub name_span: ParseSourceSpan,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeferredBlockError {
    pub children: Vec<Node>,
    pub name_span: ParseSourceSpan,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContentBlock {
    pub name: String,
    pub variables: Vec<Variable>,
    pub children: Vec<Node>,
    pub name_span: ParseSourceSpan,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundaryBlock {
    pub children: Vec<Node>,
    pub error_blocks: Vec<BoundaryErrorBlock>,
    pub name_span: ParseSourceSpan,
    pub source_span: ParseSourceSpan,
    pub main_block_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundaryErrorBlock {
    pub children: Vec<Node>,
    pub context_variables: Vec<Variable>,
    pub expression: Option<AST>,
    pub name_span: ParseSourceSpan,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

/// The kinds of `DeferredBlockTriggers` keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredTriggerKind {
    When,
    Idle,
    Immediate,
    Hover,
    Timer,
    Interaction,
    Viewport,
    Never,
}

/// Upstream `DeferredBlockTriggers`: at most one trigger of each kind, keyed by kind. The keys are
/// kept in insertion order, as upstream's `Object.keys` enumerates them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeferredBlockTriggers {
    entries: Vec<(DeferredTriggerKind, DeferredTrigger)>,
}

impl DeferredBlockTriggers {
    pub fn get(&self, kind: DeferredTriggerKind) -> Option<&DeferredTrigger> {
        self.entries
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, t)| t)
    }

    pub fn has(&self, kind: DeferredTriggerKind) -> bool {
        self.get(kind).is_some()
    }

    /// Upstream `triggers[kind] = trigger`: replaces the trigger of that kind in place, or adds it.
    pub fn set(&mut self, kind: DeferredTriggerKind, trigger: DeferredTrigger) {
        match self.entries.iter_mut().find(|(k, _)| *k == kind) {
            Some(entry) => entry.1 = trigger,
            None => self.entries.push((kind, trigger)),
        }
    }

    /// The triggers in key insertion order (upstream `Object.keys(triggers)`).
    pub fn iter(&self) -> impl Iterator<Item = (DeferredTriggerKind, &DeferredTrigger)> {
        self.entries.iter().map(|(k, t)| (*k, t))
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeferredBlock {
    pub children: Vec<Node>,
    pub triggers: DeferredBlockTriggers,
    pub prefetch_triggers: DeferredBlockTriggers,
    pub hydrate_triggers: DeferredBlockTriggers,
    pub placeholder: Option<DeferredBlockPlaceholder>,
    pub loading: Option<DeferredBlockLoading>,
    pub error: Option<DeferredBlockError>,
    pub name_span: ParseSourceSpan,
    pub source_span: ParseSourceSpan,
    pub main_block_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub defined_name: Option<String>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwitchBlock {
    /// Upstream types this `AST`; the parser stores the `ASTWithSource` from `parseBinding`.
    pub expression: ASTWithSource,
    pub groups: Vec<SwitchBlockCaseGroup>,
    /// Only captured to allow for autocompletion in the language service.
    pub unknown_blocks: Vec<UnknownBlock>,
    pub exhaustive_check: Option<SwitchExhaustiveCheck>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwitchBlockCase {
    /// Upstream types this `AST`; the parser stores the `ASTWithSource` from `parseBinding`.
    pub expression: Option<ASTWithSource>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwitchBlockCaseGroup {
    pub cases: Vec<SwitchBlockCase>,
    pub children: Vec<Node>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwitchExhaustiveCheck {
    /// Upstream types this `AST`; the parser stores the `ASTWithSource` from `parseBinding`.
    pub expression: Option<ASTWithSource>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForLoopBlock {
    pub item: Variable,
    pub expression: ASTWithSource,
    pub track_by: Option<ASTWithSource>,
    pub track_keyword_span: Option<ParseSourceSpan>,
    pub context_variables: Vec<Variable>,
    pub children: Vec<Node>,
    pub empty: Option<ForLoopBlockEmpty>,
    pub source_span: ParseSourceSpan,
    pub main_block_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForLoopBlockEmpty {
    pub children: Vec<Node>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfBlock {
    pub branches: Vec<IfBlockBranch>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfBlockBranch {
    /// Upstream types this `AST`; the parser stores the `ASTWithSource` from `parseBinding`.
    pub expression: Option<ASTWithSource>,
    pub children: Vec<Node>,
    pub expression_alias: Option<Variable>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub name_span: ParseSourceSpan,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnknownBlock {
    pub name: String,
    pub source_span: ParseSourceSpan,
    pub name_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LetDeclaration {
    pub name: String,
    /// Upstream types this `AST`; the parser stores the `ASTWithSource` from `parseBinding`.
    pub value: ASTWithSource,
    pub source_span: ParseSourceSpan,
    pub name_span: ParseSourceSpan,
    pub value_span: ParseSourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub component_name: String,
    pub tag_name: Option<String>,
    pub full_name: String,
    pub attributes: Vec<TextAttribute>,
    pub inputs: Vec<BoundAttribute>,
    pub outputs: Vec<BoundEvent>,
    pub directives: Vec<Directive>,
    pub children: Vec<Node>,
    pub references: Vec<Reference>,
    pub is_self_closing: bool,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Directive {
    pub name: String,
    pub attributes: Vec<TextAttribute>,
    pub inputs: Vec<BoundAttribute>,
    pub outputs: Vec<BoundEvent>,
    pub references: Vec<Reference>,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

/// An attribute of a template's `templateAttrs` (`BoundAttribute | TextAttribute`).
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum TemplateAttr {
    Bound(BoundAttribute),
    Text(TextAttribute),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    /// The name of the container element, if applicable. `None` is the special case of a
    /// structural directive on an `ng-template`, so the synthetic template can be told apart from
    /// the one written in the file.
    pub tag_name: Option<String>,
    pub attributes: Vec<TextAttribute>,
    pub inputs: Vec<BoundAttribute>,
    pub outputs: Vec<BoundEvent>,
    pub directives: Vec<Directive>,
    pub template_attrs: Vec<TemplateAttr>,
    pub children: Vec<Node>,
    pub references: Vec<Reference>,
    pub variables: Vec<Variable>,
    pub is_self_closing: bool,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Content {
    pub selector: String,
    pub attributes: Vec<TextAttribute>,
    pub children: Vec<Node>,
    pub is_self_closing: bool,
    pub source_span: ParseSourceSpan,
    pub start_source_span: ParseSourceSpan,
    pub end_source_span: Option<ParseSourceSpan>,
    pub i18n: Option<I18nMeta>,
}

impl Content {
    /// Upstream's `readonly name = 'ng-content'`.
    pub const NAME: &'static str = "ng-content";
}

#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    pub name: String,
    pub value: String,
    pub source_span: ParseSourceSpan,
    pub key_span: ParseSourceSpan,
    pub value_span: Option<ParseSourceSpan>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    pub name: String,
    pub value: String,
    pub source_span: ParseSourceSpan,
    pub key_span: ParseSourceSpan,
    pub value_span: Option<ParseSourceSpan>,
}

/// A value of an ICU placeholder (`Text | BoundText`).
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum IcuPlaceholder {
    Text(Text),
    BoundText(BoundText),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Icu {
    /// `{[name: string]: BoundText}`, in insertion order.
    pub vars: Vec<(String, BoundText)>,
    /// `{[name: string]: Text | BoundText}`, in insertion order.
    pub placeholders: Vec<(String, IcuPlaceholder)>,
    pub source_span: ParseSourceSpan,
    pub i18n: Option<I18nMeta>,
}

/// The host element of a directive, used only for type checking (upstream `HostElement`).
#[derive(Debug, Clone, PartialEq)]
pub struct HostElement {
    pub tag_names: Vec<String>,
    pub bindings: Vec<BoundAttribute>,
    pub listeners: Vec<BoundEvent>,
    pub source_span: ParseSourceSpan,
}

impl HostElement {
    pub fn new(
        tag_names: Vec<String>,
        bindings: Vec<BoundAttribute>,
        listeners: Vec<BoundEvent>,
        source_span: ParseSourceSpan,
    ) -> Self {
        assert!(
            !tag_names.is_empty(),
            "HostElement must have at least one tag name."
        );
        Self {
            tag_names,
            bindings,
            listeners,
            source_span,
        }
    }
}

/// Upstream `Visitor`, with `RecursiveVisitor`'s traversal as the default methods.
pub trait Visitor {
    fn visit_node(&mut self, node: &Node) {
        walk_node(self, node);
    }
    fn visit_all(&mut self, nodes: &[Node]) {
        for node in nodes {
            self.visit_node(node);
        }
    }
    fn visit_element(&mut self, element: &Element) {
        element
            .attributes
            .iter()
            .for_each(|a| self.visit_text_attribute(a));
        element
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        element
            .outputs
            .iter()
            .for_each(|a| self.visit_bound_event(a));
        element
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        self.visit_all(&element.children);
        element
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));
    }
    fn visit_template(&mut self, template: &Template) {
        template
            .attributes
            .iter()
            .for_each(|a| self.visit_text_attribute(a));
        template
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        template
            .outputs
            .iter()
            .for_each(|a| self.visit_bound_event(a));
        template
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        self.visit_all(&template.children);
        template
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));
        template
            .variables
            .iter()
            .for_each(|v| self.visit_variable(v));
    }
    fn visit_deferred_block(&mut self, deferred: &DeferredBlock) {
        // Visit the hydrate triggers first to match their insertion order.
        for (_, trigger) in deferred.hydrate_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in deferred.triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in deferred.prefetch_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        self.visit_all(&deferred.children);
        if let Some(placeholder) = &deferred.placeholder {
            self.visit_deferred_block_placeholder(placeholder);
        }
        if let Some(loading) = &deferred.loading {
            self.visit_deferred_block_loading(loading);
        }
        if let Some(error) = &deferred.error {
            self.visit_deferred_block_error(error);
        }
    }
    fn visit_deferred_block_placeholder(&mut self, block: &DeferredBlockPlaceholder) {
        self.visit_all(&block.children);
    }
    fn visit_deferred_block_error(&mut self, block: &DeferredBlockError) {
        self.visit_all(&block.children);
    }
    fn visit_deferred_block_loading(&mut self, block: &DeferredBlockLoading) {
        self.visit_all(&block.children);
    }
    fn visit_switch_block(&mut self, block: &SwitchBlock) {
        block
            .groups
            .iter()
            .for_each(|g| self.visit_switch_block_case_group(g));
    }
    fn visit_switch_block_case(&mut self, _block: &SwitchBlockCase) {}
    fn visit_switch_block_case_group(&mut self, block: &SwitchBlockCaseGroup) {
        block
            .cases
            .iter()
            .for_each(|c| self.visit_switch_block_case(c));
        self.visit_all(&block.children);
    }
    fn visit_switch_exhaustive_check(&mut self, _block: &SwitchExhaustiveCheck) {}
    fn visit_for_loop_block(&mut self, block: &ForLoopBlock) {
        self.visit_variable(&block.item);
        block
            .context_variables
            .iter()
            .for_each(|v| self.visit_variable(v));
        self.visit_all(&block.children);
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }
    fn visit_for_loop_block_empty(&mut self, block: &ForLoopBlockEmpty) {
        self.visit_all(&block.children);
    }
    fn visit_if_block(&mut self, block: &IfBlock) {
        block
            .branches
            .iter()
            .for_each(|b| self.visit_if_block_branch(b));
    }
    fn visit_if_block_branch(&mut self, block: &IfBlockBranch) {
        self.visit_all(&block.children);
        if let Some(alias) = &block.expression_alias {
            self.visit_variable(alias);
        }
    }
    fn visit_boundary_block(&mut self, block: &BoundaryBlock) {
        self.visit_all(&block.children);
        block
            .error_blocks
            .iter()
            .for_each(|b| self.visit_boundary_error_block(b));
    }
    fn visit_boundary_error_block(&mut self, block: &BoundaryErrorBlock) {
        block
            .context_variables
            .iter()
            .for_each(|v| self.visit_variable(v));
        self.visit_all(&block.children);
    }
    fn visit_content(&mut self, content: &Content) {
        self.visit_all(&content.children);
    }
    fn visit_component(&mut self, component: &Component) {
        component
            .attributes
            .iter()
            .for_each(|a| self.visit_text_attribute(a));
        component
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        component
            .outputs
            .iter()
            .for_each(|a| self.visit_bound_event(a));
        component
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        self.visit_all(&component.children);
        component
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));
    }
    fn visit_directive(&mut self, directive: &Directive) {
        directive
            .attributes
            .iter()
            .for_each(|a| self.visit_text_attribute(a));
        directive
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        directive
            .outputs
            .iter()
            .for_each(|a| self.visit_bound_event(a));
        directive
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));
    }
    fn visit_variable(&mut self, _variable: &Variable) {}
    fn visit_reference(&mut self, _reference: &Reference) {}
    fn visit_text_attribute(&mut self, _attribute: &TextAttribute) {}
    fn visit_bound_attribute(&mut self, _attribute: &BoundAttribute) {}
    fn visit_bound_event(&mut self, _attribute: &BoundEvent) {}
    fn visit_text(&mut self, _text: &Text) {}
    fn visit_bound_text(&mut self, _text: &BoundText) {}
    fn visit_icu(&mut self, _icu: &Icu) {}
    fn visit_deferred_trigger(&mut self, _trigger: &DeferredTrigger) {}
    fn visit_unknown_block(&mut self, _block: &UnknownBlock) {}
    fn visit_let_declaration(&mut self, _decl: &LetDeclaration) {}
    fn visit_content_block(&mut self, block: &ContentBlock) {
        self.visit_all(&block.children);
    }
    /// Comments are only collected at the top level and have no visit method upstream (their
    /// `visit()` throws).
    fn visit_comment(&mut self, _comment: &Comment) {
        panic!("visit() not implemented for Comment");
    }
}

/// Dispatches `node` to the matching `visit_*` method of `visitor` (upstream `Node.visit`).
pub fn walk_node<V: Visitor + ?Sized>(visitor: &mut V, node: &Node) {
    match node {
        Node::Comment(n) => visitor.visit_comment(n),
        Node::Text(n) => visitor.visit_text(n),
        Node::BoundText(n) => visitor.visit_bound_text(n),
        Node::Element(n) => visitor.visit_element(n),
        Node::Template(n) => visitor.visit_template(n),
        Node::Content(n) => visitor.visit_content(n),
        Node::Icu(n) => visitor.visit_icu(n),
        Node::DeferredBlock(n) => visitor.visit_deferred_block(n),
        Node::SwitchBlock(n) => visitor.visit_switch_block(n),
        Node::ForLoopBlock(n) => visitor.visit_for_loop_block(n),
        Node::IfBlock(n) => visitor.visit_if_block(n),
        Node::BoundaryBlock(n) => visitor.visit_boundary_block(n),
        Node::UnknownBlock(n) => visitor.visit_unknown_block(n),
        Node::LetDeclaration(n) => visitor.visit_let_declaration(n),
        Node::Component(n) => visitor.visit_component(n),
        Node::ContentBlock(n) => visitor.visit_content_block(n),
    }
}
