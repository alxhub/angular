//! The t2 binder: matches directives against a template and binds its references, variables and
//! other entities (upstream `t2_binder.ts`).
//!
//! The structure follows upstream class by class: [`R3TargetBinder`] runs `Scope`,
//! `DirectiveBinder` and `TemplateBinder` over a [`Target`] and returns an [`R3BoundTarget`].
//! Upstream's maps keyed by template nodes are keyed here by the node's address (see `t2_api`),
//! and expression nodes by [`AstKey`].
//!
//! Two representation choices differ from upstream:
//!
//! - Upstream's `Scope` objects point at their parent and children. Here every `Scope` of a bind
//!   lives in one `Scopes` list and they refer to each other by index (`ScopeId`).
//! - Upstream merges a host directive matched more than once on a node into a new object
//!   (`{...directive, inputs, outputs}`). Here the merged directive is built with
//!   [`DirectiveMeta::with_inputs_and_outputs`] and kept in the binder's arena, so it is borrowed
//!   for the same lifetime as the caller's directives. This is why [`R3TargetBinder::bind`]
//!   borrows the binder for that lifetime.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/t2_binder.ts

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use indexmap::{IndexMap, IndexSet};
use typed_arena::Arena;

use crate::combined_visitor::{CombinedNode, CombinedRecursiveAstVisitor};
use crate::directive_matching::{CssSelector, SelectorMatcher, SelectorlessMatcher};
use crate::expression_parser::ast::{
    ASTWithSource, ArrowFunction, BindingPipe, PropertyRead, SafePropertyRead, AST,
};
use crate::property_mapping::{ClassPropertyMapping, InputOrOutput, IsInputOrOutput};
use crate::r3_ast::{
    BoundAttribute, BoundEvent, BoundText, BoundaryBlock, BoundaryErrorBlock, Component, Content,
    ContentBlock, DeferredBlock, DeferredBlockError, DeferredBlockLoading,
    DeferredBlockPlaceholder, DeferredTrigger, DeferredTriggerKind, Directive, Element,
    ForLoopBlock, ForLoopBlockEmpty, Icu, IcuPlaceholder, IfBlock, IfBlockBranch, LetDeclaration,
    Node, Reference, SwitchBlock, SwitchBlockCase, SwitchBlockCaseGroup, SwitchExhaustiveCheck,
    Template, TemplateAttr, TextAttribute, Variable,
};

use super::t2_api::{
    AstKey, BindingConsumer, BindingNode, BoundTarget, ConflictingHostDirectiveBinding,
    DirectiveMeta, DirectiveOwner, ForeignComponentMeta, InputOrOutputKind,
    LegacyAnimationTriggerNames, MatchSource, ReferenceTarget, ScopedNode, Target, TargetBinder,
    TemplateEntity,
};
use super::template::{parse_template, ParseTemplateOptions};
use super::util::{create_css_selector_from_node, ElementOrTemplate};

/// A node reference compared and hashed by the node's address: the identity upstream's `Map`s
/// and `Set`s key objects by.
struct ByAddress<'a, T>(&'a T);

impl<T> Clone for ByAddress<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for ByAddress<'_, T> {}
impl<T> PartialEq for ByAddress<'_, T> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}
impl<T> Eq for ByAddress<'_, T> {}
impl<T> Hash for ByAddress<'_, T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self.0, state);
    }
}

/// Computes a difference between full list (first argument) and list of items that should be
/// excluded from the full list (second argument).
fn diff(full_list: &[String], items_to_exclude: &[String]) -> Vec<String> {
    let exclude: HashSet<&String> = items_to_exclude.iter().collect();
    full_list
        .iter()
        .filter(|item| !exclude.contains(item))
        .cloned()
        .collect()
}

/// Shorthand for a map between a binding AST node and the entity it's targeting.
type BindingsMap<'a, D> = HashMap<BindingNode<'a>, BindingConsumer<'a, D>>;

/// Shorthand for a map between a reference AST node and the entity it's targeting.
type ReferenceMap<'a, D> = HashMap<ByAddress<'a, Reference>, ReferenceTarget<'a, D>>;

/// Mapping between AST nodes and the directives that have been matched on them.
type MatchedDirectives<'a, D> = IndexMap<DirectiveOwner<'a>, Vec<&'a D>>;

/// Mapping between a scoped not and the template entities that exist in it.
/// `None` represents the root scope.
type ScopedNodeEntities<'a> = HashMap<Option<ScopedNode<'a>>, HashSet<TemplateEntity<'a>>>;

/// Shorthand tuple type where a defer block is paired with its corresponding scope.
type DeferBlockScopes<'a> = Vec<(&'a DeferredBlock, ScopeId)>;

/// Host directive bindings that conflict, per node.
type ConflictingHostDirectiveBindings<'a, D> =
    IndexMap<DirectiveOwner<'a>, Vec<ConflictingHostDirectiveBinding<'a, D>>>;

/// The directive selectors and pipe names [`find_matching_directives_and_pipes`] found, split into
/// those used eagerly and the candidates for deferred loading.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatchingBuckets {
    pub regular: Vec<String>,
    pub defer_candidates: Vec<String>,
}

/// The result of [`find_matching_directives_and_pipes`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatchingDirectivesAndPipes {
    pub directives: MatchingBuckets,
    pub pipes: MatchingBuckets,
}

/// The fake directive [`find_matching_directives_and_pipes`] registers for a selector: it claims
/// no inputs or outputs and is always matched by its selector.
struct FakeDirective {
    selector: String,
    inputs: ClassPropertyMapping,
    outputs: ClassPropertyMapping,
}

impl DirectiveMeta for FakeDirective {
    type Input = InputOrOutput;

    fn name(&self) -> &str {
        ""
    }
    fn ref_key(&self) -> &str {
        ""
    }
    fn selector(&self) -> Option<&str> {
        Some(&self.selector)
    }
    fn is_component(&self) -> bool {
        false
    }
    fn inputs(&self) -> &ClassPropertyMapping {
        &self.inputs
    }
    fn outputs(&self) -> &ClassPropertyMapping {
        &self.outputs
    }
    fn export_as(&self) -> Option<&[String]> {
        None
    }
    fn is_structural(&self) -> bool {
        false
    }
    fn ng_content_selectors(&self) -> Option<&[String]> {
        None
    }
    fn preserve_whitespaces(&self) -> bool {
        false
    }
    fn animation_trigger_names(&self) -> Option<&LegacyAnimationTriggerNames> {
        None
    }
    fn match_source(&self) -> MatchSource {
        MatchSource::Selector
    }
    fn with_inputs_and_outputs(
        &self,
        inputs: ClassPropertyMapping,
        outputs: ClassPropertyMapping,
    ) -> Self {
        FakeDirective {
            selector: self.selector.clone(),
            inputs,
            outputs,
        }
    }
}

/// Given a template string and a set of available directive selectors, computes a list of
/// matching selectors and splits them into 2 buckets: (1) eagerly used in a template and (2)
/// directives used only in defer blocks. Similarly, returns 2 lists of pipes (eager and
/// deferrable).
///
/// Note: deferrable directives selectors and pipes names used in `@defer` blocks are
/// **candidates** and API caller should make sure that:
///
///  * A Component where a given template is defined is standalone
///  * Underlying dependency classes are also standalone
///  * Dependency class symbols are not eagerly used in a TS file where a host component (that
///    owns the template) is located
///
/// Panics if a selector is invalid (upstream's `CssSelector.parse` throws).
pub fn find_matching_directives_and_pipes(
    template: &str,
    directive_selectors: &[&str],
) -> MatchingDirectivesAndPipes {
    // Create a fake directive instance to account for the logic inside of the `R3TargetBinder`
    // class (which invokes the `hasBindingPropertyName` function internally).
    let fake_directives: Vec<FakeDirective> = directive_selectors
        .iter()
        .map(|selector| FakeDirective {
            selector: selector.to_string(),
            inputs: ClassPropertyMapping::empty(),
            outputs: ClassPropertyMapping::empty(),
        })
        .collect();
    let mut matcher = SelectorMatcher::<Vec<&FakeDirective>>::new();
    for fake_directive in &fake_directives {
        let css_selectors =
            CssSelector::parse(&fake_directive.selector).unwrap_or_else(|err| panic!("{err}"));
        matcher.add_selectables(&css_selectors, vec![fake_directive]);
    }
    let parsed_template = parse_template(template, "", &ParseTemplateOptions::default());
    let binder = R3TargetBinder::new(Some(DirectiveMatcher::SelectorMatcher(matcher)), None);
    let bound = binder.bind(Target {
        template: Some(&parsed_template.nodes),
        host: None,
    });

    let selector_of = |dir: &&FakeDirective| dir.selector.clone();
    let eager_directive_selectors: Vec<String> = bound
        .get_eagerly_used_directives()
        .iter()
        .map(selector_of)
        .collect();
    let all_matched_directive_selectors: Vec<String> = bound
        .get_used_directives()
        .iter()
        .map(selector_of)
        .collect();
    let eager_pipes = bound.get_eagerly_used_pipes();
    MatchingDirectivesAndPipes {
        directives: MatchingBuckets {
            defer_candidates: diff(&all_matched_directive_selectors, &eager_directive_selectors),
            regular: eager_directive_selectors,
        },
        pipes: MatchingBuckets {
            defer_candidates: diff(&bound.get_used_pipes(), &eager_pipes),
            regular: eager_pipes,
        },
    }
}

/// Object used to match template nodes to directives (upstream `DirectiveMatcher`).
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum DirectiveMatcher<'a, D> {
    SelectorMatcher(SelectorMatcher<Vec<&'a D>>),
    SelectorlessMatcher(SelectorlessMatcher<&'a D>),
}

/// Processes `Target`s with a given set of directives and performs a binding operation, which
/// returns an object similar to TypeScript's `ts.TypeChecker` that contains knowledge about the
/// target (upstream `R3TargetBinder`).
pub struct R3TargetBinder<'a, D: DirectiveMeta> {
    directive_matcher: Option<DirectiveMatcher<'a, D>>,
    foreign_component_matcher: Option<SelectorlessMatcher<ForeignComponentMeta>>,
    /// The host directives merged by `DirectiveBinder.dedupeAndMergeDirectives`, which upstream
    /// creates as new objects.
    merged_host_directives: Arena<D>,
}

impl<'a, D: DirectiveMeta> R3TargetBinder<'a, D> {
    pub fn new(
        directive_matcher: Option<DirectiveMatcher<'a, D>>,
        foreign_component_matcher: Option<SelectorlessMatcher<ForeignComponentMeta>>,
    ) -> Self {
        Self {
            directive_matcher,
            foreign_component_matcher,
            merged_host_directives: Arena::new(),
        }
    }

    /// Perform a binding operation on the given `Target` and return a `BoundTarget` which
    /// contains metadata about the types referenced in the template.
    ///
    /// Panics if the target has neither a template nor a host (upstream throws).
    pub fn bind(&'a self, target: Target<'a, D>) -> R3BoundTarget<'a, D> {
        if target.template.is_none() && target.host.is_none() {
            panic!("Empty bound targets are not supported");
        }

        let mut directives: MatchedDirectives<'a, D> = IndexMap::new();
        let mut foreign_components: HashMap<ByAddress<'a, Element>, ForeignComponentMeta> =
            HashMap::new();
        let mut eager_directives: Vec<&'a D> = Vec::new();
        let mut missing_directives: HashSet<String> = HashSet::new();
        let mut bindings: BindingsMap<'a, D> = HashMap::new();
        let mut references: ReferenceMap<'a, D> = HashMap::new();
        let mut scoped_node_entities: ScopedNodeEntities<'a> = HashMap::new();
        let mut expressions: HashMap<AstKey, TemplateEntity<'a>> = HashMap::new();
        let mut symbols: HashMap<TemplateEntity<'a>, ScopedNode<'a>> = HashMap::new();
        let mut nesting_level: HashMap<ScopedNode<'a>, usize> = HashMap::new();
        let mut used_pipes: IndexSet<String> = IndexSet::new();
        let mut eager_pipes: IndexSet<String> = IndexSet::new();
        let mut defer_blocks: DeferBlockScopes<'a> = Vec::new();
        let mut pipes: HashMap<AstKey, Vec<&'a DeferredBlock>> = HashMap::new();
        let mut conflicting_host_directive_bindings: ConflictingHostDirectiveBindings<'a, D> =
            IndexMap::new();
        let mut scopes = Scopes::default();

        if let Some(template) = target.template {
            // First, parse the template into a `Scope` structure. This operation captures the
            // syntactic scopes in the template and makes them available for later use.
            let scope = Scope::apply(&mut scopes, ScopedNodeOrNodes::Nodes(template));

            // Next, perform directive matching on the template using the `DirectiveBinder`. This
            // returns:
            //   - directives: Map of nodes (elements & ng-templates) to the directives on them.
            //   - bindings: Map of inputs, outputs, and attributes to the directive/element that
            //     claims them. TODO(alxhub): handle multiple directives claiming an
            //     input/output/etc.
            //   - references: Map of #references to their targets.
            DirectiveBinder::apply(
                template,
                self.directive_matcher.as_ref(),
                self.foreign_component_matcher.as_ref(),
                &self.merged_host_directives,
                &mut directives,
                &mut foreign_components,
                &mut eager_directives,
                &mut missing_directives,
                &mut bindings,
                &mut references,
                &mut conflicting_host_directive_bindings,
            );

            // Next, run the TemplateBinder to bind references, variables, and other entities within
            // the template. This extracts all the metadata that doesn't depend on directive
            // matching.
            TemplateBinder::apply_with_scope(
                ScopedNodeOrNodes::Nodes(template),
                &mut scopes,
                scope,
                &mut expressions,
                &mut symbols,
                &mut nesting_level,
                &mut used_pipes,
                &mut eager_pipes,
                &mut defer_blocks,
                &mut pipes,
            );

            // Finally, use the `Scope` to extract the entities present at every level of the
            // template. Note that this has to happen after the `TemplateBinder` has run, because
            // it creates the scopes of arrow functions within expressions.
            extract_scoped_node_entities(&scopes, scope, &mut scoped_node_entities);
        }

        // Bind the host element in a separate scope. Note that it only uses the
        // `TemplateBinder` since directives don't apply inside a host context.
        if let Some(host) = &target.host {
            directives.insert(
                DirectiveOwner::HostElement(host.node),
                host.directives.clone(),
            );
            let host_node = ScopedNodeOrNodes::ScopedNode(ScopedNode::HostElement(host.node));
            let scope = Scope::apply(&mut scopes, host_node);
            TemplateBinder::apply_with_scope(
                host_node,
                &mut scopes,
                scope,
                &mut expressions,
                &mut symbols,
                &mut nesting_level,
                &mut used_pipes,
                &mut eager_pipes,
                &mut defer_blocks,
                &mut pipes,
            );
        }

        R3BoundTarget::new(
            target,
            directives,
            foreign_components,
            eager_directives,
            missing_directives,
            bindings,
            references,
            expressions,
            symbols,
            nesting_level,
            scoped_node_entities,
            used_pipes,
            eager_pipes,
            defer_blocks,
            pipes,
            conflicting_host_directive_bindings,
            scopes,
        )
    }
}

impl<'a, D: DirectiveMeta> TargetBinder<'a, D> for &'a R3TargetBinder<'a, D> {
    type Bound = R3BoundTarget<'a, D>;

    fn bind(&self, target: Target<'a, D>) -> Self::Bound {
        R3TargetBinder::bind(self, target)
    }
}

/// Either a scoped node or a plain list of template nodes (`ScopedNode | Node[]`).
#[derive(Clone, Copy)]
enum ScopedNodeOrNodes<'a> {
    ScopedNode(ScopedNode<'a>),
    Nodes(&'a [Node]),
}

/// The index of a [`Scope`] in its [`Scopes`].
type ScopeId = usize;

/// Every `Scope` created by one bind, which refer to each other by [`ScopeId`] (upstream's
/// `Scope`s hold references to their parent and child scopes).
#[derive(Default)]
struct Scopes<'a> {
    scopes: Vec<Scope<'a>>,
}

impl<'a> std::ops::Index<ScopeId> for Scopes<'a> {
    type Output = Scope<'a>;

    fn index(&self, id: ScopeId) -> &Scope<'a> {
        &self.scopes[id]
    }
}

/// Represents a binding scope within a template.
///
/// Any variables, references, or other named entities declared within the template will be
/// captured and available by name in `named_entities`. Additionally, child templates will be
/// analyzed and have their child `Scope`s available in `child_scopes`.
struct Scope<'a> {
    /// Named members of the `Scope`, such as `Reference`s or `Variable`s.
    named_entities: IndexMap<&'a str, TemplateEntity<'a>>,

    /// Set of element-like nodes that belong to this scope.
    element_like_in_scope: HashSet<DirectiveOwner<'a>>,

    /// Child `Scope`s for immediately nested `ScopedNode`s.
    child_scopes: IndexMap<ScopedNode<'a>, ScopeId>,

    /// Whether this scope is deferred or if any of its ancestors are deferred.
    is_deferred: bool,

    parent_scope: Option<ScopeId>,
    root_node: Option<ScopedNode<'a>>,
}

impl<'a> Scope<'a> {
    /// Upstream's `new Scope(parentScope, rootNode)`: adds the scope to `scopes`.
    fn create(
        scopes: &mut Scopes<'a>,
        parent_scope: Option<ScopeId>,
        root_node: Option<ScopedNode<'a>>,
    ) -> ScopeId {
        let is_deferred = match parent_scope {
            Some(parent) if scopes[parent].is_deferred => true,
            _ => matches!(root_node, Some(ScopedNode::DeferredBlock(_))),
        };
        scopes.scopes.push(Scope {
            named_entities: IndexMap::new(),
            element_like_in_scope: HashSet::new(),
            child_scopes: IndexMap::new(),
            is_deferred,
            parent_scope,
            root_node,
        });
        scopes.scopes.len() - 1
    }

    fn new_root_scope(scopes: &mut Scopes<'a>) -> ScopeId {
        Scope::create(scopes, None, None)
    }

    /// Process a template (either as a `Template` sub-template with variables, or a plain array
    /// of template `Node`s) and construct its `Scope`.
    fn apply(scopes: &mut Scopes<'a>, template: ScopedNodeOrNodes<'a>) -> ScopeId {
        let scope = Scope::new_root_scope(scopes);
        ScopeBuilder { scopes, scope }.ingest(template);
        scope
    }
}

impl<'a> Scopes<'a> {
    /// Returns all enclosing `DeferredBlock`s for this scope, ordered from outermost to
    /// innermost (upstream `Scope.getEnclosingDeferBlocks`).
    fn get_enclosing_defer_blocks(&self, scope: ScopeId) -> Vec<&'a DeferredBlock> {
        let mut blocks = Vec::new();
        let mut current = Some(scope);
        while let Some(id) = current {
            if let Some(ScopedNode::DeferredBlock(block)) = self[id].root_node {
                blocks.push(block);
            }
            current = self[id].parent_scope;
        }
        blocks.reverse();
        blocks
    }

    /// Look up a variable within this `Scope` (upstream `Scope.lookup`).
    ///
    /// This can recurse into a parent `Scope` if it's available.
    fn lookup(&self, scope: ScopeId, name: &str) -> Option<TemplateEntity<'a>> {
        if let Some(entity) = self[scope].named_entities.get(name) {
            // Found in the local scope.
            Some(*entity)
        } else if let Some(parent_scope) = self[scope].parent_scope {
            // Not in the local scope, but there's a parent scope so check there.
            self.lookup(parent_scope, name)
        } else {
            // At the top level and it wasn't found.
            None
        }
    }

    /// Get the child scope for a `ScopedNode` (upstream `Scope.getChildScope`).
    ///
    /// This should always be defined.
    fn get_child_scope(&self, scope: ScopeId, node: ScopedNode<'a>) -> ScopeId {
        match self[scope].child_scopes.get(&node) {
            Some(child) => *child,
            None => panic!("Assertion error: child scope for {node:?} not found"),
        }
    }

    /// Gets the scope of an arrow function that is a direct child of `scope`, creating it if
    /// necessary (upstream `Scope.getOrCreateArrowFunctionScope`). Arrow function scopes are
    /// created lazily, because the initial pass that constructs the `Scope` tree only processes
    /// template nodes, not the expressions within them.
    fn get_or_create_arrow_function_scope(
        &mut self,
        scope: ScopeId,
        node: &'a ArrowFunction,
    ) -> ScopeId {
        let scoped_node = ScopedNode::ArrowFunction(node);
        if let Some(child) = self[scope].child_scopes.get(&scoped_node) {
            return *child;
        }
        ScopeBuilder {
            scopes: self,
            scope,
        }
        .ingest_scoped_node(scoped_node)
    }
}

/// The visitor half of upstream's `Scope` (`Scope implements Visitor`): populates the scope
/// `scope` while ingesting its nodes.
struct ScopeBuilder<'s, 'a> {
    scopes: &'s mut Scopes<'a>,
    scope: ScopeId,
}

impl<'a> ScopeBuilder<'_, 'a> {
    fn this(&mut self) -> &mut Scope<'a> {
        &mut self.scopes.scopes[self.scope]
    }

    /// Internal method to process the scoped node and populate the `Scope`.
    fn ingest(&mut self, node_or_nodes: ScopedNodeOrNodes<'a>) {
        let node = match node_or_nodes {
            ScopedNodeOrNodes::Nodes(nodes) => {
                // No overarching `Template` instance, so process the nodes directly.
                return self.visit_all(nodes);
            }
            ScopedNodeOrNodes::ScopedNode(node) => node,
        };
        match node {
            ScopedNode::Template(template) => {
                // Variables on an <ng-template> are defined in the inner scope.
                template
                    .variables
                    .iter()
                    .for_each(|node| self.visit_variable(node));

                // Process the nodes of the template.
                self.visit_all(&template.children);
            }
            ScopedNode::IfBlockBranch(block) => {
                if let Some(expression_alias) = &block.expression_alias {
                    self.visit_variable(expression_alias);
                }
                self.visit_all(&block.children);
            }
            ScopedNode::ForLoopBlock(block) => {
                self.visit_variable(&block.item);
                block
                    .context_variables
                    .iter()
                    .for_each(|v| self.visit_variable(v));
                self.visit_all(&block.children);
            }
            ScopedNode::BoundaryErrorBlock(block) => {
                block
                    .context_variables
                    .iter()
                    .for_each(|v| self.visit_variable(v));
                self.visit_all(&block.children);
            }
            ScopedNode::SwitchBlockCaseGroup(_)
            | ScopedNode::ForLoopBlockEmpty(_)
            | ScopedNode::DeferredBlock(_)
            | ScopedNode::DeferredBlockError(_)
            | ScopedNode::DeferredBlockPlaceholder(_)
            | ScopedNode::DeferredBlockLoading(_)
            | ScopedNode::ContentBlock(_)
            | ScopedNode::BoundaryBlock(_)
            | ScopedNode::Content(_) => self.visit_all(scoped_node_children(node)),
            ScopedNode::ArrowFunction(arrow) => {
                arrow.parameters.iter().for_each(|param| {
                    self.maybe_declare(TemplateEntity::ArrowFunctionIdentifierParameter(param))
                });
            }
            ScopedNode::HostElement(_) => {}
        }
    }

    fn visit_all(&mut self, nodes: &'a [Node]) {
        for node in nodes {
            self.visit_node(node);
        }
    }

    /// Upstream `node.visit(this)`.
    fn visit_node(&mut self, node: &'a Node) {
        match node {
            Node::Element(n) => self.visit_element(n),
            Node::Template(n) => self.visit_template(n),
            Node::DeferredBlock(n) => self.visit_deferred_block(n),
            Node::BoundaryBlock(n) => self.visit_boundary_block(n),
            Node::SwitchBlock(n) => self.visit_switch_block(n),
            Node::ForLoopBlock(n) => self.visit_for_loop_block(n),
            Node::IfBlock(n) => self.visit_if_block(n),
            Node::Content(n) => self.visit_content(n),
            Node::ContentBlock(n) => self.visit_content_block(n),
            Node::LetDeclaration(n) => self.visit_let_declaration(n),
            Node::Component(n) => self.visit_component(n),
            // Unused visitors.
            Node::Text(_) | Node::BoundText(_) | Node::Icu(_) | Node::UnknownBlock(_) => {}
            Node::Comment(_) => panic!("visit() not implemented for Comment"),
        }
    }

    fn visit_element(&mut self, element: &'a Element) {
        self.visit_element_like(DirectiveOwner::Element(element));
    }

    fn visit_template(&mut self, template: &'a Template) {
        self.this()
            .element_like_in_scope
            .insert(DirectiveOwner::Template(template));
        template
            .directives
            .iter()
            .for_each(|node| self.visit_directive(node));

        // References on a <ng-template> are defined in the outer scope, so capture them before
        // processing the template's child scope.
        template
            .references
            .iter()
            .for_each(|node| self.visit_reference(node));

        // Next, create an inner scope and process the template within it.
        self.ingest_scoped_node(ScopedNode::Template(template));
    }

    fn visit_variable(&mut self, variable: &'a Variable) {
        // Declare the variable if it's not already.
        self.maybe_declare(TemplateEntity::Variable(variable));
    }

    fn visit_reference(&mut self, reference: &'a Reference) {
        // Declare the variable if it's not already.
        self.maybe_declare(TemplateEntity::Reference(reference));
    }

    fn visit_deferred_block(&mut self, deferred: &'a DeferredBlock) {
        self.ingest_scoped_node(ScopedNode::DeferredBlock(deferred));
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

    fn visit_deferred_block_placeholder(&mut self, block: &'a DeferredBlockPlaceholder) {
        self.ingest_scoped_node(ScopedNode::DeferredBlockPlaceholder(block));
    }

    fn visit_deferred_block_error(&mut self, block: &'a DeferredBlockError) {
        self.ingest_scoped_node(ScopedNode::DeferredBlockError(block));
    }

    fn visit_deferred_block_loading(&mut self, block: &'a DeferredBlockLoading) {
        self.ingest_scoped_node(ScopedNode::DeferredBlockLoading(block));
    }

    fn visit_boundary_block(&mut self, block: &'a BoundaryBlock) {
        self.ingest_scoped_node(ScopedNode::BoundaryBlock(block));
        block
            .error_blocks
            .iter()
            .for_each(|node| self.visit_boundary_error_block(node));
    }

    fn visit_boundary_error_block(&mut self, block: &'a BoundaryErrorBlock) {
        self.ingest_scoped_node(ScopedNode::BoundaryErrorBlock(block));
    }

    fn visit_switch_block(&mut self, block: &'a SwitchBlock) {
        block
            .groups
            .iter()
            .for_each(|node| self.visit_switch_block_case_group(node));
    }

    fn visit_switch_block_case_group(&mut self, block: &'a SwitchBlockCaseGroup) {
        self.ingest_scoped_node(ScopedNode::SwitchBlockCaseGroup(block));
    }

    fn visit_for_loop_block(&mut self, block: &'a ForLoopBlock) {
        self.ingest_scoped_node(ScopedNode::ForLoopBlock(block));
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }

    fn visit_for_loop_block_empty(&mut self, block: &'a ForLoopBlockEmpty) {
        self.ingest_scoped_node(ScopedNode::ForLoopBlockEmpty(block));
    }

    fn visit_if_block(&mut self, block: &'a IfBlock) {
        block
            .branches
            .iter()
            .for_each(|node| self.visit_if_block_branch(node));
    }

    fn visit_if_block_branch(&mut self, block: &'a IfBlockBranch) {
        self.ingest_scoped_node(ScopedNode::IfBlockBranch(block));
    }

    fn visit_content(&mut self, content: &'a Content) {
        self.ingest_scoped_node(ScopedNode::Content(content));
    }

    fn visit_content_block(&mut self, block: &'a ContentBlock) {
        self.ingest_scoped_node(ScopedNode::ContentBlock(block));
    }

    fn visit_let_declaration(&mut self, decl: &'a LetDeclaration) {
        self.maybe_declare(TemplateEntity::LetDeclaration(decl));
    }

    fn visit_component(&mut self, component: &'a Component) {
        self.visit_element_like(DirectiveOwner::Component(component));
    }

    fn visit_directive(&mut self, directive: &'a Directive) {
        self.this()
            .element_like_in_scope
            .insert(DirectiveOwner::Directive(directive));
        directive
            .references
            .iter()
            .for_each(|current| self.visit_reference(current));
    }

    /// Upstream `visitElementLike(node: Element | Component)`.
    fn visit_element_like(&mut self, node: DirectiveOwner<'a>) {
        let (directives, references, children) = match node {
            DirectiveOwner::Element(el) => (&el.directives, &el.references, &el.children),
            DirectiveOwner::Component(c) => (&c.directives, &c.references, &c.children),
            _ => unreachable!("visit_element_like is only called for elements and components"),
        };
        directives
            .iter()
            .for_each(|current| self.visit_directive(current));
        references
            .iter()
            .for_each(|current| self.visit_reference(current));
        self.visit_all(children);
        self.this().element_like_in_scope.insert(node);
    }

    fn maybe_declare(&mut self, thing: TemplateEntity<'a>) {
        // Declare something with a name, as long as that name isn't taken.
        self.this()
            .named_entities
            .entry(thing.name())
            .or_insert(thing);
    }

    fn ingest_scoped_node(&mut self, node: ScopedNode<'a>) -> ScopeId {
        let scope = Scope::create(self.scopes, Some(self.scope), Some(node));
        ScopeBuilder {
            scopes: self.scopes,
            scope,
        }
        .ingest(ScopedNodeOrNodes::ScopedNode(node));
        self.this().child_scopes.insert(node, scope);
        scope
    }
}

/// The children of a scoped node (none for a host element or arrow function).
fn scoped_node_children(node: ScopedNode<'_>) -> &[Node] {
    match node {
        ScopedNode::Template(n) => &n.children,
        ScopedNode::SwitchBlockCaseGroup(n) => &n.children,
        ScopedNode::IfBlockBranch(n) => &n.children,
        ScopedNode::ForLoopBlock(n) => &n.children,
        ScopedNode::ForLoopBlockEmpty(n) => &n.children,
        ScopedNode::DeferredBlock(n) => &n.children,
        ScopedNode::DeferredBlockError(n) => &n.children,
        ScopedNode::DeferredBlockLoading(n) => &n.children,
        ScopedNode::DeferredBlockPlaceholder(n) => &n.children,
        ScopedNode::Content(n) => &n.children,
        ScopedNode::ContentBlock(n) => &n.children,
        ScopedNode::BoundaryBlock(n) => &n.children,
        ScopedNode::BoundaryErrorBlock(n) => &n.children,
        ScopedNode::HostElement(_) | ScopedNode::ArrowFunction(_) => &[],
    }
}

/// A component or a directive node, the nodes selectorless directives are matched on
/// (`Component | Directive`).
#[derive(Clone, Copy)]
enum ComponentOrDirective<'a> {
    Component(&'a Component),
    Directive(&'a Directive),
}

impl<'a> ComponentOrDirective<'a> {
    fn owner(&self) -> DirectiveOwner<'a> {
        match self {
            ComponentOrDirective::Component(c) => DirectiveOwner::Component(c),
            ComponentOrDirective::Directive(d) => DirectiveOwner::Directive(d),
        }
    }

    fn inputs(&self) -> &'a [BoundAttribute] {
        match self {
            ComponentOrDirective::Component(c) => &c.inputs,
            ComponentOrDirective::Directive(d) => &d.inputs,
        }
    }

    fn attributes(&self) -> &'a [TextAttribute] {
        match self {
            ComponentOrDirective::Component(c) => &c.attributes,
            ComponentOrDirective::Directive(d) => &d.attributes,
        }
    }

    fn outputs(&self) -> &'a [BoundEvent] {
        match self {
            ComponentOrDirective::Component(c) => &c.outputs,
            ComponentOrDirective::Directive(d) => &d.outputs,
        }
    }

    fn references(&self) -> &'a [Reference] {
        match self {
            ComponentOrDirective::Component(c) => &c.references,
            ComponentOrDirective::Directive(d) => &d.references,
        }
    }
}

/// The directive owner an element or a template is.
fn element_or_template_owner(node: ElementOrTemplate<'_>) -> DirectiveOwner<'_> {
    match node {
        ElementOrTemplate::Element(el) => DirectiveOwner::Element(el),
        ElementOrTemplate::Template(tmpl) => DirectiveOwner::Template(tmpl),
    }
}

/// Which of a directive's mappings an attribute binds to (`keyof Pick<DirectiveMeta, 'inputs' |
/// 'outputs'>`).
#[derive(Clone, Copy)]
enum IoType {
    Inputs,
    Outputs,
}

fn has_binding_property_name<D: DirectiveMeta>(meta: &D, io_type: IoType, name: &str) -> bool {
    match io_type {
        IoType::Inputs => meta.inputs().has_binding_property_name(name),
        IoType::Outputs => meta.outputs().has_binding_property_name(name),
    }
}

/// The name of a binding node.
fn binding_name<'a>(attribute: BindingNode<'a>) -> &'a str {
    match attribute {
        BindingNode::BoundAttribute(a) => &a.name,
        BindingNode::BoundEvent(e) => &e.name,
        BindingNode::TextAttribute(a) => &a.name,
    }
}

/// Processes a template and matches directives on nodes (elements and templates).
///
/// Usually used via the static `apply()` method.
struct DirectiveBinder<'b, 'a, D: DirectiveMeta> {
    directive_matcher: Option<&'b DirectiveMatcher<'a, D>>,
    foreign_matcher: Option<&'b SelectorlessMatcher<ForeignComponentMeta>>,
    merged_host_directives: &'a Arena<D>,
    directives: &'b mut MatchedDirectives<'a, D>,
    foreign_components: &'b mut HashMap<ByAddress<'a, Element>, ForeignComponentMeta>,
    eager_directives: &'b mut Vec<&'a D>,
    missing_directives: &'b mut HashSet<String>,
    bindings: &'b mut BindingsMap<'a, D>,
    references: &'b mut ReferenceMap<'a, D>,
    conflicting_host_directive_bindings: &'b mut ConflictingHostDirectiveBindings<'a, D>,
    // Indicates whether we are visiting elements within a `defer` block
    is_in_defer_block: bool,
}

impl<'b, 'a, D: DirectiveMeta> DirectiveBinder<'b, 'a, D> {
    /// Process a template (list of `Node`s) and perform directive matching against each node.
    ///
    /// `template` is the list of template `Node`s to match (recursively), `directive_matcher`
    /// contains the directives that are in scope for this template. Fills three maps which
    /// contain information about directives in the template: the `directives` map which lists
    /// directives matched on each node, the `bindings` map which indicates which directives
    /// claimed which bindings (inputs, outputs, etc), and the `references` map which resolves
    /// #references (`Reference`s) within the template to the named directive or template node.
    #[allow(clippy::too_many_arguments)]
    fn apply(
        template: &'a [Node],
        directive_matcher: Option<&'b DirectiveMatcher<'a, D>>,
        foreign_matcher: Option<&'b SelectorlessMatcher<ForeignComponentMeta>>,
        merged_host_directives: &'a Arena<D>,
        directives: &'b mut MatchedDirectives<'a, D>,
        foreign_components: &'b mut HashMap<ByAddress<'a, Element>, ForeignComponentMeta>,
        eager_directives: &'b mut Vec<&'a D>,
        missing_directives: &'b mut HashSet<String>,
        bindings: &'b mut BindingsMap<'a, D>,
        references: &'b mut ReferenceMap<'a, D>,
        conflicting_host_directive_bindings: &'b mut ConflictingHostDirectiveBindings<'a, D>,
    ) {
        let mut matcher = DirectiveBinder {
            directive_matcher,
            foreign_matcher,
            merged_host_directives,
            directives,
            foreign_components,
            eager_directives,
            missing_directives,
            bindings,
            references,
            conflicting_host_directive_bindings,
            is_in_defer_block: false,
        };
        matcher.ingest(template);
    }

    fn ingest(&mut self, template: &'a [Node]) {
        template.iter().for_each(|node| self.visit_node(node));
    }

    /// Upstream `node.visit(this)`.
    fn visit_node(&mut self, node: &'a Node) {
        match node {
            Node::Element(n) => self.visit_element(n),
            Node::Template(n) => self.visit_template(n),
            Node::DeferredBlock(n) => self.visit_deferred_block(n),
            Node::BoundaryBlock(n) => self.visit_boundary_block(n),
            Node::SwitchBlock(n) => self.visit_switch_block(n),
            Node::ForLoopBlock(n) => self.visit_for_loop_block(n),
            Node::IfBlock(n) => self.visit_if_block(n),
            Node::Content(n) => self.visit_content(n),
            Node::ContentBlock(n) => self.visit_content_block(n),
            Node::Component(n) => self.visit_component(n),
            // Unused visitors.
            Node::Text(_)
            | Node::BoundText(_)
            | Node::Icu(_)
            | Node::UnknownBlock(_)
            | Node::LetDeclaration(_) => {}
            Node::Comment(_) => panic!("visit() not implemented for Comment"),
        }
    }

    fn visit_all(&mut self, nodes: &'a [Node]) {
        nodes.iter().for_each(|child| self.visit_node(child));
    }

    fn visit_element(&mut self, element: &'a Element) {
        self.visit_element_or_template(ElementOrTemplate::Element(element));
    }

    fn visit_template(&mut self, template: &'a Template) {
        self.visit_element_or_template(ElementOrTemplate::Template(template));
    }

    fn visit_deferred_block(&mut self, deferred: &'a DeferredBlock) {
        let was_in_defer_block = self.is_in_defer_block;
        self.is_in_defer_block = true;
        self.visit_all(&deferred.children);
        self.is_in_defer_block = was_in_defer_block;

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

    fn visit_deferred_block_placeholder(&mut self, block: &'a DeferredBlockPlaceholder) {
        self.visit_all(&block.children);
    }

    fn visit_deferred_block_error(&mut self, block: &'a DeferredBlockError) {
        self.visit_all(&block.children);
    }

    fn visit_deferred_block_loading(&mut self, block: &'a DeferredBlockLoading) {
        self.visit_all(&block.children);
    }

    fn visit_boundary_block(&mut self, block: &'a BoundaryBlock) {
        self.visit_all(&block.children);
        block
            .error_blocks
            .iter()
            .for_each(|node| self.visit_boundary_error_block(node));
    }

    fn visit_boundary_error_block(&mut self, block: &'a BoundaryErrorBlock) {
        self.visit_all(&block.children);
    }

    fn visit_switch_block(&mut self, block: &'a SwitchBlock) {
        block
            .groups
            .iter()
            .for_each(|node| self.visit_switch_block_case_group(node));
    }

    fn visit_switch_block_case_group(&mut self, block: &'a SwitchBlockCaseGroup) {
        self.visit_all(&block.children);
    }

    fn visit_for_loop_block(&mut self, block: &'a ForLoopBlock) {
        // `item` and `contextVariables` are visited upstream, but `visitVariable` is unused.
        self.visit_all(&block.children);
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }

    fn visit_for_loop_block_empty(&mut self, block: &'a ForLoopBlockEmpty) {
        self.visit_all(&block.children);
    }

    fn visit_if_block(&mut self, block: &'a IfBlock) {
        block
            .branches
            .iter()
            .for_each(|node| self.visit_if_block_branch(node));
    }

    fn visit_if_block_branch(&mut self, block: &'a IfBlockBranch) {
        // `expressionAlias` is visited upstream, but `visitVariable` is unused.
        self.visit_all(&block.children);
    }

    fn visit_content(&mut self, content: &'a Content) {
        self.visit_all(&content.children);
    }

    fn visit_content_block(&mut self, block: &'a ContentBlock) {
        self.visit_all(&block.children);
    }

    fn visit_component(&mut self, node: &'a Component) {
        if let Some(DirectiveMatcher::SelectorlessMatcher(matcher)) = self.directive_matcher {
            let component_matches = matcher.match_name(&node.component_name);

            if !component_matches.is_empty() {
                self.track_selectorless_matches_and_directives(
                    ComponentOrDirective::Component(node),
                    component_matches,
                );
            } else {
                self.missing_directives.insert(node.component_name.clone());
            }
        }

        node.directives
            .iter()
            .for_each(|directive| self.visit_directive(directive));
        self.visit_all(&node.children);
    }

    fn visit_directive(&mut self, node: &'a Directive) {
        if let Some(DirectiveMatcher::SelectorlessMatcher(matcher)) = self.directive_matcher {
            let directives = matcher.match_name(&node.name);

            if !directives.is_empty() {
                self.track_selectorless_matches_and_directives(
                    ComponentOrDirective::Directive(node),
                    directives,
                );
            } else {
                self.missing_directives.insert(node.name.clone());
            }
        }
    }

    fn visit_element_or_template(&mut self, node: ElementOrTemplate<'a>) {
        let mut matched_directives: Vec<&'a D> = Vec::new();

        if let Some(DirectiveMatcher::SelectorMatcher(matcher)) = self.directive_matcher {
            let css_selector = create_css_selector_from_node(node);
            matcher.match_selector(
                &css_selector,
                Some(&mut |_: &CssSelector, results: &Vec<&'a D>| {
                    matched_directives.extend(results.iter().copied())
                }),
            );
            self.track_selector_based_bindings_and_directives(node, &matched_directives);
        } else {
            for r#ref in node.references() {
                if r#ref.value.trim().is_empty() {
                    self.references.insert(
                        ByAddress(r#ref),
                        match node {
                            ElementOrTemplate::Element(el) => ReferenceTarget::Element(el),
                            ElementOrTemplate::Template(tmpl) => ReferenceTarget::Template(tmpl),
                        },
                    );
                }
            }
        }

        if let (Some(foreign_matcher), ElementOrTemplate::Element(element)) =
            (self.foreign_matcher, node)
        {
            let foreign_matches = foreign_matcher.match_name(&element.name);
            if let Some(foreign_match) = foreign_matches.first() {
                if !matched_directives.is_empty() {
                    panic!(
                        "Conflict: Element '{}' matches both an Angular directive and a foreign component.",
                        element.name
                    );
                }
                // We assume at most one foreign component matches by name.
                self.foreign_components
                    .insert(ByAddress(element), foreign_match.clone());
            }
        }

        let (directives, children) = match node {
            ElementOrTemplate::Element(el) => (&el.directives, &el.children),
            ElementOrTemplate::Template(tmpl) => (&tmpl.directives, &tmpl.children),
        };
        directives
            .iter()
            .for_each(|directive| self.visit_directive(directive));
        self.visit_all(children);
    }

    fn track_matched_directives(&mut self, node: DirectiveOwner<'a>, matched_directives: &[&'a D]) {
        if !matched_directives.is_empty() {
            let directives = self.dedupe_and_merge_directives(node, matched_directives);
            if !self.is_in_defer_block {
                self.eager_directives.extend(directives.iter().copied());
            }
            self.directives.insert(node, directives);
        }
    }

    fn dedupe_and_merge_directives(
        &mut self,
        node: DirectiveOwner<'a>,
        matches: &[&'a D],
    ) -> Vec<&'a D> {
        if matches.is_empty()
            || matches
                .iter()
                .all(|dir| dir.match_source() == MatchSource::Selector)
        {
            return matches.to_vec();
        }

        let mut selector_matches: HashSet<&'a str> = HashSet::new();
        let mut host_directives: IndexMap<&'a str, Vec<&'a D>> = IndexMap::new();
        let mut merged_host_directives: HashMap<&'a str, &'a D> = HashMap::new();

        for dir in matches.iter().copied() {
            if dir.match_source() == MatchSource::Selector {
                selector_matches.insert(dir.ref_key());
            } else {
                host_directives.entry(dir.ref_key()).or_default().push(dir);
            }
        }

        for (key, directives) in host_directives {
            // Filter out host directives that also matched through the template.
            if selector_matches.contains(key) {
                continue;
            }

            if directives.len() == 1 {
                // Based on the prior loop, we should always have at least one directive.
                merged_host_directives.insert(key, directives[0]);
                continue;
            }

            let mut inputs: IndexMap<String, D::Input> = IndexMap::new();
            let mut outputs: IndexMap<String, InputOrOutput> = IndexMap::new();

            // Merge the bindings for all duplicate host directives.
            for dir in directives.iter().copied() {
                self.merge_mapping(
                    node,
                    dir,
                    InputOrOutputKind::Input,
                    &mut inputs,
                    dir.inputs(),
                );
                self.merge_mapping(
                    node,
                    dir,
                    InputOrOutputKind::Output,
                    &mut outputs,
                    dir.outputs(),
                );
            }

            let merged: &'a D =
                self.merged_host_directives
                    .alloc(directives[0].with_inputs_and_outputs(
                        ClassPropertyMapping::from_mappings(inputs),
                        ClassPropertyMapping::from_mappings(outputs),
                    ));
            merged_host_directives.insert(key, merged);
        }

        let mut result = Vec::new();
        for dir in matches.iter().copied() {
            if dir.match_source() == MatchSource::Selector {
                result.push(dir);
            } else if let Some(merged) = merged_host_directives.remove(dir.ref_key()) {
                result.push(merged);
            }
        }
        result
    }

    fn merge_mapping<T: IsInputOrOutput>(
        &mut self,
        node: DirectiveOwner<'a>,
        directive: &'a D,
        kind: InputOrOutputKind,
        accumulator: &mut IndexMap<String, T>,
        bindings: &ClassPropertyMapping<T>,
    ) {
        for binding in bindings {
            let Some(existing) = accumulator.get(binding.class_property_name()) else {
                // Untracked binding, track it.
                accumulator.insert(binding.class_property_name().to_string(), binding.clone());
                continue;
            };

            // If the binding is already tracked, but is equivalent to the existing binding, we
            // can keep it.
            if existing.binding_property_name() == binding.binding_property_name()
                && existing.class_property_name() == binding.class_property_name()
                && existing.is_signal() == binding.is_signal()
            {
                continue;
            }

            // Otherwise track the binding as conflicting so it can be reported later.
            let conflicts_for_node = self
                .conflicting_host_directive_bindings
                .entry(node)
                .or_default();
            let index = conflicts_for_node.iter().position(|current| {
                current.directive.ref_key() == directive.ref_key()
                    && current.kind == kind
                    && current.class_property_name == binding.class_property_name()
            });

            let conflict = match index {
                Some(index) => &mut conflicts_for_node[index],
                None => {
                    conflicts_for_node.push(ConflictingHostDirectiveBinding {
                        directive,
                        kind,
                        class_property_name: existing.class_property_name().to_string(),
                        conflicting_aliases: vec![existing.binding_property_name().to_string()],
                    });
                    conflicts_for_node.last_mut().expect("just pushed")
                }
            };

            // `conflictingAliases` is a `Set`.
            let alias = binding.binding_property_name();
            if !conflict.conflicting_aliases.iter().any(|a| a == alias) {
                conflict.conflicting_aliases.push(alias.to_string());
            }
        }
    }

    fn track_selectorless_matches_and_directives(
        &mut self,
        node: ComponentOrDirective<'a>,
        directives: &[&'a D],
    ) {
        if directives.is_empty() {
            return;
        }

        self.track_matched_directives(node.owner(), directives);

        let mut set_binding = |meta: &'a D, attribute: BindingNode<'a>, io_type: IoType| {
            if has_binding_property_name(meta, io_type, binding_name(attribute)) {
                self.bindings
                    .insert(attribute, BindingConsumer::Directive(meta));
            }
        };

        for directive in directives.iter().copied() {
            node.inputs().iter().for_each(|input| {
                set_binding(
                    directive,
                    BindingNode::BoundAttribute(input),
                    IoType::Inputs,
                )
            });
            node.attributes().iter().for_each(|attr| {
                set_binding(directive, BindingNode::TextAttribute(attr), IoType::Inputs)
            });
            node.outputs().iter().for_each(|output| {
                set_binding(directive, BindingNode::BoundEvent(output), IoType::Outputs)
            });
        }

        // TODO(crisbeto): currently it's unclear how references should behave under
        // selectorless, given that there's one named class which can bring in multiple host
        // directives. For the time being only register the first directive as the reference
        // target.
        for r#ref in node.references() {
            self.references.insert(
                ByAddress(r#ref),
                ReferenceTarget::Directive {
                    directive: directives[0],
                    node: node.owner(),
                },
            );
        }
    }

    fn track_selector_based_bindings_and_directives(
        &mut self,
        node: ElementOrTemplate<'a>,
        directives: &[&'a D],
    ) {
        let owner = element_or_template_owner(node);
        self.track_matched_directives(owner, directives);

        // Resolve any references that are created on this node.
        for r#ref in node.references() {
            let dir_target: Option<&'a D>;

            // If the reference expression is empty, then it matches the "primary" directive on
            // the node (if there is one). Otherwise it matches the host node itself (either an
            // element or <ng-template> node).
            if r#ref.value.trim().is_empty() {
                // This could be a reference to a component if there is one.
                dir_target = directives.iter().copied().find(|dir| dir.is_component());
            } else {
                // This should be a reference to a directive exported via exportAs.
                dir_target = directives.iter().copied().find(|dir| {
                    dir.export_as()
                        .is_some_and(|export_as| export_as.contains(&r#ref.value))
                });
                // Check if a matching directive was found.
                if dir_target.is_none() {
                    // No matching directive was found - this reference points to an unknown
                    // target. Leave it unmapped.
                    continue;
                }
            }

            let target = match dir_target {
                // This reference points to a directive.
                Some(directive) => ReferenceTarget::Directive {
                    directive,
                    node: owner,
                },
                // This reference points to the node itself.
                None => match node {
                    ElementOrTemplate::Element(el) => ReferenceTarget::Element(el),
                    ElementOrTemplate::Template(tmpl) => ReferenceTarget::Template(tmpl),
                },
            };
            self.references.insert(ByAddress(r#ref), target);
        }

        // Associate attributes/bindings on the node with directives or with the node itself.
        let mut set_attribute_binding = |attribute: BindingNode<'a>, io_type: IoType| {
            let dir = directives
                .iter()
                .copied()
                .find(|dir| has_binding_property_name(*dir, io_type, binding_name(attribute)));
            let binding = match (dir, node) {
                (Some(dir), _) => BindingConsumer::Directive(dir),
                (None, ElementOrTemplate::Element(el)) => BindingConsumer::Element(el),
                (None, ElementOrTemplate::Template(tmpl)) => BindingConsumer::Template(tmpl),
            };
            self.bindings.insert(attribute, binding);
        };

        // Node inputs (bound attributes) and text attributes can be bound to an input on a
        // directive.
        node.inputs().iter().for_each(|input| {
            set_attribute_binding(BindingNode::BoundAttribute(input), IoType::Inputs)
        });
        node.attributes().iter().for_each(|attr| {
            set_attribute_binding(BindingNode::TextAttribute(attr), IoType::Inputs)
        });
        if let ElementOrTemplate::Template(template) = node {
            for attr in &template.template_attrs {
                let attr = match attr {
                    TemplateAttr::Bound(a) => BindingNode::BoundAttribute(a),
                    TemplateAttr::Text(a) => BindingNode::TextAttribute(a),
                };
                set_attribute_binding(attr, IoType::Inputs);
            }
        }
        // Node outputs (bound events) can be bound to an output on a directive.
        node.outputs().iter().for_each(|output| {
            set_attribute_binding(BindingNode::BoundEvent(output), IoType::Outputs)
        });
    }
}

/// Processes a template and extract metadata about expressions and symbols within.
///
/// This is a companion to the `DirectiveBinder` that doesn't require knowledge of directives
/// matched within the template in order to operate.
///
/// Expressions are visited by the [`AstVisitor`] implementation (upstream's superclass
/// `RecursiveAstVisitor`), with custom logic provided by overridden methods from that visitor.
/// The template nodes are visited as upstream's superclass `CombinedRecursiveAstVisitor` does,
/// with this binder's overrides.
struct TemplateBinder<'b, 'a> {
    bindings: &'b mut HashMap<AstKey, TemplateEntity<'a>>,
    symbols: &'b mut HashMap<TemplateEntity<'a>, ScopedNode<'a>>,
    used_pipes: &'b mut IndexSet<String>,
    eager_pipes: &'b mut IndexSet<String>,
    defer_blocks: &'b mut DeferBlockScopes<'a>,
    nesting_level: &'b mut HashMap<ScopedNode<'a>, usize>,
    scopes: &'b mut Scopes<'a>,
    scope: ScopeId,
    root_node: Option<ScopedNode<'a>>,
    level: usize,
    pipes: &'b mut HashMap<AstKey, Vec<&'a DeferredBlock>>,
}

impl<'b, 'a> TemplateBinder<'b, 'a> {
    /// Process a template and extract metadata about expressions and symbols within.
    ///
    /// `node_or_nodes` are the nodes of the template to process and `scope` the `Scope` of the
    /// template being processed. Fills three maps which contain metadata about the template:
    /// `expressions` which interprets special `AST` nodes in expressions as pointing to
    /// references or variables declared within the template, `symbols` which maps those
    /// variables and references to the nested `Template` which declares them, if any, and
    /// `nesting_level` which associates each `Template` with a integer nesting level (how many
    /// levels deep within the template structure the `Template` is), starting at 1.
    #[allow(clippy::too_many_arguments)]
    fn apply_with_scope(
        node_or_nodes: ScopedNodeOrNodes<'a>,
        scopes: &'b mut Scopes<'a>,
        scope: ScopeId,
        expressions: &'b mut HashMap<AstKey, TemplateEntity<'a>>,
        symbols: &'b mut HashMap<TemplateEntity<'a>, ScopedNode<'a>>,
        nesting_level: &'b mut HashMap<ScopedNode<'a>, usize>,
        used_pipes: &'b mut IndexSet<String>,
        eager_pipes: &'b mut IndexSet<String>,
        defer_blocks: &'b mut DeferBlockScopes<'a>,
        pipes: &'b mut HashMap<AstKey, Vec<&'a DeferredBlock>>,
    ) {
        let template = match node_or_nodes {
            ScopedNodeOrNodes::ScopedNode(node @ ScopedNode::Template(_)) => Some(node),
            _ => None,
        };
        // The top-level template has nesting level 0.
        let mut binder = TemplateBinder {
            bindings: expressions,
            symbols,
            used_pipes,
            eager_pipes,
            defer_blocks,
            nesting_level,
            scopes,
            scope,
            root_node: template,
            level: 0,
            pipes,
        };
        binder.ingest(node_or_nodes);
    }

    fn ingest(&mut self, node_or_nodes: ScopedNodeOrNodes<'a>) {
        let node = match node_or_nodes {
            ScopedNodeOrNodes::Nodes(nodes) => {
                // Visit each node from the top-level template.
                return self.visit_all_template_nodes(nodes);
            }
            ScopedNodeOrNodes::ScopedNode(node) => node,
        };
        match node {
            ScopedNode::Template(template) => {
                // For <ng-template>s, process only variables and child nodes. Inputs, outputs,
                // templateAttrs, and references were all processed in the scope of the
                // containing template.
                template
                    .variables
                    .iter()
                    .for_each(|v| self.visit_variable(v));
                self.visit_all_template_nodes(&template.children);

                // Set the nesting level.
                self.nesting_level.insert(node, self.level);
            }
            ScopedNode::IfBlockBranch(block) => {
                if let Some(expression_alias) = &block.expression_alias {
                    self.visit_variable(expression_alias);
                }
                self.visit_all_template_nodes(&block.children);
                self.nesting_level.insert(node, self.level);
            }
            ScopedNode::ForLoopBlock(block) => {
                self.visit_variable(&block.item);
                block
                    .context_variables
                    .iter()
                    .for_each(|v| self.visit_variable(v));
                if let Some(track_by) = &block.track_by {
                    self.visit_ast_with_source(track_by);
                }
                self.visit_all_template_nodes(&block.children);
                self.nesting_level.insert(node, self.level);
            }
            ScopedNode::DeferredBlock(block) => {
                if self.scopes[self.scope].root_node != Some(node) {
                    panic!("Assertion error: resolved incorrect scope for deferred block {node:?}");
                }
                self.defer_blocks.push((block, self.scope));
                self.visit_all_template_nodes(&block.children);
                self.nesting_level.insert(node, self.level);
            }
            ScopedNode::BoundaryErrorBlock(block) => {
                block
                    .context_variables
                    .iter()
                    .for_each(|v| self.visit_variable(v));
                if let Some(expression) = &block.expression {
                    CombinedRecursiveAstVisitor::visit(self, CombinedNode::Ast(expression));
                }
                self.visit_all_template_nodes(&block.children);
                self.nesting_level.insert(node, self.level);
            }
            ScopedNode::SwitchBlockCaseGroup(_)
            | ScopedNode::ForLoopBlockEmpty(_)
            | ScopedNode::DeferredBlockError(_)
            | ScopedNode::DeferredBlockPlaceholder(_)
            | ScopedNode::DeferredBlockLoading(_)
            | ScopedNode::ContentBlock(_)
            | ScopedNode::BoundaryBlock(_)
            | ScopedNode::Content(_) => {
                self.visit_all_template_nodes(scoped_node_children(node));
                self.nesting_level.insert(node, self.level);
            }
            ScopedNode::HostElement(host) => {
                // Host elements are always at the top level.
                host.bindings
                    .iter()
                    .for_each(|b| self.visit_bound_attribute(b));
                host.listeners
                    .iter()
                    .for_each(|l| self.visit_bound_event(l));
                self.nesting_level.insert(node, 0);
            }
            ScopedNode::ArrowFunction(arrow) => {
                arrow.parameters.iter().for_each(|param| {
                    self.symbols.insert(
                        TemplateEntity::ArrowFunctionIdentifierParameter(param),
                        node,
                    );
                });
                CombinedRecursiveAstVisitor::visit(self, CombinedNode::Ast(&arrow.body));
            }
        }
    }

    /// Upstream `visitAllTemplateNodes` (`node.visit(this)` for each node).
    fn visit_all_template_nodes(&mut self, nodes: &'a [Node]) {
        nodes.iter().for_each(|node| self.visit_node(node));
    }

    /// Upstream `node.visit(this)` for a template node.
    fn visit_node(&mut self, node: &'a Node) {
        match node {
            Node::Text(_) | Node::UnknownBlock(_) => {}
            Node::BoundText(n) => self.visit_bound_text(n),
            Node::Element(n) => self.visit_element(n),
            Node::Template(n) => self.visit_template(n),
            Node::Content(n) => self.visit_content(n),
            Node::Icu(n) => self.visit_icu(n),
            Node::DeferredBlock(n) => self.visit_deferred_block(n),
            Node::SwitchBlock(n) => self.visit_switch_block(n),
            Node::ForLoopBlock(n) => self.visit_for_loop_block(n),
            Node::IfBlock(n) => self.visit_if_block(n),
            Node::BoundaryBlock(n) => self.visit_boundary_block(n),
            Node::LetDeclaration(n) => self.visit_let_declaration(n),
            Node::Component(n) => self.visit_component(n),
            Node::ContentBlock(n) => self.visit_content_block(n),
            Node::Comment(_) => panic!("visit() not implemented for Comment"),
        }
    }

    /// `this.visit(astWithSource)`, which visits the wrapped expression.
    fn visit_ast_with_source(&mut self, ast: &'a ASTWithSource) {
        CombinedRecursiveAstVisitor::visit(self, CombinedNode::Ast(&ast.ast));
    }

    // Template node visitors inherited from `CombinedRecursiveAstVisitor`.

    fn visit_element(&mut self, element: &'a Element) {
        element
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        element
            .outputs
            .iter()
            .for_each(|o| self.visit_bound_event(o));
        element
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        element
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));
        self.visit_all_template_nodes(&element.children);
    }

    fn visit_component(&mut self, component: &'a Component) {
        component
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        component
            .outputs
            .iter()
            .for_each(|o| self.visit_bound_event(o));
        component
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        component
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));
        self.visit_all_template_nodes(&component.children);
    }

    fn visit_directive(&mut self, directive: &'a Directive) {
        directive
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        directive
            .outputs
            .iter()
            .for_each(|o| self.visit_bound_event(o));
        directive
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));
    }

    fn visit_bound_attribute(&mut self, attribute: &'a BoundAttribute) {
        self.visit_ast_with_source(&attribute.value);
    }

    fn visit_bound_event(&mut self, attribute: &'a BoundEvent) {
        self.visit_ast_with_source(&attribute.handler);
    }

    fn visit_bound_text(&mut self, text: &'a BoundText) {
        self.visit_ast_with_source(&text.value);
    }

    fn visit_icu(&mut self, icu: &'a Icu) {
        icu.vars
            .iter()
            .for_each(|(_, var)| self.visit_bound_text(var));
        for (_, placeholder) in &icu.placeholders {
            match placeholder {
                IcuPlaceholder::Text(_) => {}
                IcuPlaceholder::BoundText(text) => self.visit_bound_text(text),
            }
        }
    }

    fn visit_deferred_trigger(&mut self, trigger: &'a DeferredTrigger) {
        match trigger {
            DeferredTrigger::Bound(trigger) => self.visit_ast_with_source(&trigger.value),
            DeferredTrigger::Viewport(trigger) => {
                if let Some(options) = &trigger.options {
                    CombinedRecursiveAstVisitor::visit_literal_map(self, options);
                }
            }
            _ => {}
        }
    }

    fn visit_switch_block(&mut self, block: &'a SwitchBlock) {
        self.visit_ast_with_source(&block.expression);
        block
            .groups
            .iter()
            .for_each(|g| self.visit_switch_block_case_group(g));
        if let Some(exhaustive_check) = &block.exhaustive_check {
            self.visit_switch_exhaustive_check(exhaustive_check);
        }
    }

    fn visit_if_block(&mut self, block: &'a IfBlock) {
        block
            .branches
            .iter()
            .for_each(|b| self.visit_if_block_branch(b));
    }

    // `TemplateBinder`'s overrides.

    fn visit_template(&mut self, template: &'a Template) {
        // First, visit inputs, outputs and template attributes of the template node.
        template
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        template
            .outputs
            .iter()
            .for_each(|o| self.visit_bound_event(o));
        template
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        for attr in &template.template_attrs {
            match attr {
                TemplateAttr::Bound(a) => self.visit_bound_attribute(a),
                TemplateAttr::Text(_) => {}
            }
        }
        template
            .references
            .iter()
            .for_each(|r| self.visit_reference(r));

        // Next, recurse into the template.
        self.ingest_scoped_node(ScopedNode::Template(template));
    }

    fn visit_variable(&mut self, variable: &'a Variable) {
        // Register the `Variable` as a symbol in the current `Template`.
        if let Some(root_node) = self.root_node {
            self.symbols
                .insert(TemplateEntity::Variable(variable), root_node);
        }
    }

    fn visit_reference(&mut self, reference: &'a Reference) {
        // Register the `Reference` as a symbol in the current `Template`.
        if let Some(root_node) = self.root_node {
            self.symbols
                .insert(TemplateEntity::Reference(reference), root_node);
        }
    }

    fn visit_deferred_block(&mut self, deferred: &'a DeferredBlock) {
        self.ingest_scoped_node(ScopedNode::DeferredBlock(deferred));
        if let Some(DeferredTrigger::Bound(when)) = deferred.triggers.get(DeferredTriggerKind::When)
        {
            self.visit_ast_with_source(&when.value);
        }
        if let Some(DeferredTrigger::Bound(when)) =
            deferred.prefetch_triggers.get(DeferredTriggerKind::When)
        {
            self.visit_ast_with_source(&when.value);
        }
        if let Some(DeferredTrigger::Bound(when)) =
            deferred.hydrate_triggers.get(DeferredTriggerKind::When)
        {
            self.visit_ast_with_source(&when.value);
        }
        if let Some(never) = deferred.hydrate_triggers.get(DeferredTriggerKind::Never) {
            self.visit_deferred_trigger(never);
        }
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

    fn visit_deferred_block_placeholder(&mut self, block: &'a DeferredBlockPlaceholder) {
        self.ingest_scoped_node(ScopedNode::DeferredBlockPlaceholder(block));
    }

    fn visit_deferred_block_error(&mut self, block: &'a DeferredBlockError) {
        self.ingest_scoped_node(ScopedNode::DeferredBlockError(block));
    }

    fn visit_deferred_block_loading(&mut self, block: &'a DeferredBlockLoading) {
        self.ingest_scoped_node(ScopedNode::DeferredBlockLoading(block));
    }

    fn visit_boundary_block(&mut self, block: &'a BoundaryBlock) {
        self.ingest_scoped_node(ScopedNode::BoundaryBlock(block));
        block
            .error_blocks
            .iter()
            .for_each(|node| self.visit_boundary_error_block(node));
    }

    fn visit_boundary_error_block(&mut self, block: &'a BoundaryErrorBlock) {
        self.ingest_scoped_node(ScopedNode::BoundaryErrorBlock(block));
    }

    fn visit_switch_block_case(&mut self, block: &'a SwitchBlockCase) {
        if let Some(expression) = &block.expression {
            self.visit_ast_with_source(expression);
        }
    }

    fn visit_switch_block_case_group(&mut self, block: &'a SwitchBlockCaseGroup) {
        block
            .cases
            .iter()
            .for_each(|case_node| self.visit_switch_block_case(case_node));
        self.ingest_scoped_node(ScopedNode::SwitchBlockCaseGroup(block));
    }

    fn visit_switch_exhaustive_check(&mut self, block: &'a SwitchExhaustiveCheck) {
        if let Some(expression) = &block.expression {
            self.visit_ast_with_source(expression);
        }
    }

    fn visit_for_loop_block(&mut self, block: &'a ForLoopBlock) {
        self.visit_ast_with_source(&block.expression);
        self.ingest_scoped_node(ScopedNode::ForLoopBlock(block));
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }

    fn visit_for_loop_block_empty(&mut self, block: &'a ForLoopBlockEmpty) {
        self.ingest_scoped_node(ScopedNode::ForLoopBlockEmpty(block));
    }

    fn visit_if_block_branch(&mut self, block: &'a IfBlockBranch) {
        if let Some(expression) = &block.expression {
            self.visit_ast_with_source(expression);
        }
        self.ingest_scoped_node(ScopedNode::IfBlockBranch(block));
    }

    fn visit_content(&mut self, content: &'a Content) {
        self.ingest_scoped_node(ScopedNode::Content(content));
    }

    fn visit_content_block(&mut self, block: &'a ContentBlock) {
        self.ingest_scoped_node(ScopedNode::ContentBlock(block));
    }

    fn visit_let_declaration(&mut self, decl: &'a LetDeclaration) {
        self.visit_ast_with_source(&decl.value);

        if let Some(root_node) = self.root_node {
            self.symbols
                .insert(TemplateEntity::LetDeclaration(decl), root_node);
        }
    }

    fn ingest_scoped_node(&mut self, node: ScopedNode<'a>) {
        let child_scope = self.scopes.get_child_scope(self.scope, node);
        let mut binder = TemplateBinder {
            bindings: &mut *self.bindings,
            symbols: &mut *self.symbols,
            used_pipes: &mut *self.used_pipes,
            eager_pipes: &mut *self.eager_pipes,
            defer_blocks: &mut *self.defer_blocks,
            nesting_level: &mut *self.nesting_level,
            scopes: &mut *self.scopes,
            scope: child_scope,
            root_node: Some(node),
            level: self.level + 1,
            pipes: &mut *self.pipes,
        };
        binder.ingest(ScopedNodeOrNodes::ScopedNode(node));
    }

    fn maybe_map(&mut self, key: AstKey, receiver: &AST, name: &str) {
        // If the receiver of the expression isn't the `ImplicitReceiver`, this isn't the root of
        // an `AST` expression that maps to a `Variable` or `Reference`.
        if !receiver.is_implicit_receiver() {
            return;
        }

        // Check whether the name exists in the current scope. If so, map it. Otherwise, the name
        // is probably a property on the top-level component context.
        if let Some(target) = self.scopes.lookup(self.scope, name) {
            self.bindings.insert(key, target);
        }
    }
}

impl<'a> CombinedRecursiveAstVisitor<'a> for TemplateBinder<'_, 'a> {
    fn visit_pipe(&mut self, ast: &'a BindingPipe) {
        self.used_pipes.insert(ast.name.clone());
        if !self.scopes[self.scope].is_deferred {
            self.eager_pipes.insert(ast.name.clone());
        }
        self.pipes.insert(
            AstKey::of_node(ast),
            self.scopes.get_enclosing_defer_blocks(self.scope),
        );
        // `super.visitPipe(ast, context)`.
        self.visit(CombinedNode::Ast(&ast.exp));
        self.visit_all(&ast.args);
    }

    // These five types of AST expressions can refer to expression roots, which could be
    // variables or references in the current scope.

    fn visit_property_read(&mut self, ast: &'a PropertyRead) {
        self.maybe_map(AstKey::of_node(ast), &ast.receiver, &ast.name);
        // `super.visitPropertyRead(ast, context)`.
        self.visit(CombinedNode::Ast(&ast.receiver));
    }

    fn visit_safe_property_read(&mut self, ast: &'a SafePropertyRead) {
        self.maybe_map(AstKey::of_node(ast), &ast.receiver, &ast.name);
        // `super.visitSafePropertyRead(ast, context)`.
        self.visit(CombinedNode::Ast(&ast.receiver));
    }

    fn visit_arrow_function(&mut self, ast: &'a ArrowFunction) {
        // Arrow functions introduce a new scope for their parameters. Note that they don't
        // create a new view so the binder for the body stays at the same nesting level.
        let child_scope = self
            .scopes
            .get_or_create_arrow_function_scope(self.scope, ast);
        let mut binder = TemplateBinder {
            bindings: &mut *self.bindings,
            symbols: &mut *self.symbols,
            used_pipes: &mut *self.used_pipes,
            eager_pipes: &mut *self.eager_pipes,
            defer_blocks: &mut *self.defer_blocks,
            nesting_level: &mut *self.nesting_level,
            scopes: &mut *self.scopes,
            scope: child_scope,
            root_node: Some(ScopedNode::ArrowFunction(ast)),
            level: self.level,
            pipes: &mut *self.pipes,
        };
        binder.ingest(ScopedNodeOrNodes::ScopedNode(ScopedNode::ArrowFunction(
            ast,
        )));
    }
}

/// Metadata container for a `Target` that allows queries for specific bits of metadata
/// (upstream `R3BoundTarget`).
///
/// See `BoundTarget` for documentation on the individual methods.
pub struct R3BoundTarget<'a, D: DirectiveMeta> {
    target: Target<'a, D>,
    directives: MatchedDirectives<'a, D>,
    foreign_components: HashMap<ByAddress<'a, Element>, ForeignComponentMeta>,
    eager_directives: Vec<&'a D>,
    missing_directives: HashSet<String>,
    bindings: BindingsMap<'a, D>,
    references: ReferenceMap<'a, D>,
    expr_targets: HashMap<AstKey, TemplateEntity<'a>>,
    symbols: HashMap<TemplateEntity<'a>, ScopedNode<'a>>,
    nesting_level: HashMap<ScopedNode<'a>, usize>,
    scoped_node_entities: ScopedNodeEntities<'a>,
    used_pipes: IndexSet<String>,
    eager_pipes: IndexSet<String>,
    pipes: HashMap<AstKey, Vec<&'a DeferredBlock>>,
    conflicting_host_directive_bindings: ConflictingHostDirectiveBindings<'a, D>,
    /// Deferred blocks, ordered as they appear in the template.
    deferred_blocks: Vec<&'a DeferredBlock>,
    /// Map of deferred blocks to their scope.
    deferred_scopes: HashMap<ByAddress<'a, DeferredBlock>, ScopeId>,
    /// The scopes `deferred_scopes` refers to.
    scopes: Scopes<'a>,
}

impl<'a, D: DirectiveMeta> R3BoundTarget<'a, D> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        target: Target<'a, D>,
        directives: MatchedDirectives<'a, D>,
        foreign_components: HashMap<ByAddress<'a, Element>, ForeignComponentMeta>,
        eager_directives: Vec<&'a D>,
        missing_directives: HashSet<String>,
        bindings: BindingsMap<'a, D>,
        references: ReferenceMap<'a, D>,
        expr_targets: HashMap<AstKey, TemplateEntity<'a>>,
        symbols: HashMap<TemplateEntity<'a>, ScopedNode<'a>>,
        nesting_level: HashMap<ScopedNode<'a>, usize>,
        scoped_node_entities: ScopedNodeEntities<'a>,
        used_pipes: IndexSet<String>,
        eager_pipes: IndexSet<String>,
        raw_deferred: DeferBlockScopes<'a>,
        pipes: HashMap<AstKey, Vec<&'a DeferredBlock>>,
        conflicting_host_directive_bindings: ConflictingHostDirectiveBindings<'a, D>,
        scopes: Scopes<'a>,
    ) -> Self {
        let deferred_blocks = raw_deferred.iter().map(|current| current.0).collect();
        let deferred_scopes = raw_deferred
            .iter()
            .map(|(block, scope)| (ByAddress(*block), *scope))
            .collect();
        Self {
            target,
            directives,
            foreign_components,
            eager_directives,
            missing_directives,
            bindings,
            references,
            expr_targets,
            symbols,
            nesting_level,
            scoped_node_entities,
            used_pipes,
            eager_pipes,
            pipes,
            conflicting_host_directive_bindings,
            deferred_blocks,
            deferred_scopes,
            scopes,
        }
    }

    /// Finds an entity with a specific name in a scope.
    ///
    /// `root_node` is the root node of the scope and `name` the name of the entity.
    fn find_entity_in_scope(
        &self,
        root_node: ScopedNode<'a>,
        name: &str,
    ) -> Option<TemplateEntity<'a>> {
        let entities = self.scoped_node_entities.get(&Some(root_node))?;
        entities
            .iter()
            .copied()
            .find(|entity| entity.name() == name)
    }

    /// Coerces a `ReferenceTarget` to an `Element`, if possible.
    fn reference_target_to_element(&self, target: ReferenceTarget<'a, D>) -> Option<&'a Element> {
        match target {
            ReferenceTarget::Element(element) => Some(element),
            ReferenceTarget::Template(_) => None,
            ReferenceTarget::Directive { node, .. } => match node {
                DirectiveOwner::Component(_)
                | DirectiveOwner::Directive(_)
                | DirectiveOwner::HostElement(_) => None,
                DirectiveOwner::Element(element) => {
                    self.reference_target_to_element(ReferenceTarget::Element(element))
                }
                DirectiveOwner::Template(template) => {
                    self.reference_target_to_element(ReferenceTarget::Template(template))
                }
            },
        }
    }
}

impl<'a, D: DirectiveMeta> BoundTarget<'a, D> for R3BoundTarget<'a, D> {
    fn target(&self) -> &Target<'a, D> {
        &self.target
    }

    fn get_entities_in_scope(&self, node: Option<ScopedNode<'a>>) -> HashSet<TemplateEntity<'a>> {
        self.scoped_node_entities
            .get(&node)
            .cloned()
            .unwrap_or_default()
    }

    fn get_directives_of_node(&self, node: DirectiveOwner<'a>) -> Option<&[&'a D]> {
        self.directives.get(&node).map(Vec::as_slice)
    }

    fn get_foreign_component(&self, element: &'a Element) -> Option<&ForeignComponentMeta> {
        self.foreign_components.get(&ByAddress(element))
    }

    fn get_reference_target(&self, r#ref: &'a Reference) -> Option<ReferenceTarget<'a, D>> {
        self.references.get(&ByAddress(r#ref)).copied()
    }

    fn get_consumer_of_binding(&self, binding: BindingNode<'a>) -> Option<BindingConsumer<'a, D>> {
        self.bindings.get(&binding).copied()
    }

    fn get_expression_target(&self, expr: AstKey) -> Option<TemplateEntity<'a>> {
        self.expr_targets.get(&expr).copied()
    }

    fn get_definition_node_of_symbol(&self, symbol: TemplateEntity<'a>) -> Option<ScopedNode<'a>> {
        self.symbols.get(&symbol).copied()
    }

    fn get_nesting_level(&self, node: ScopedNode<'a>) -> usize {
        self.nesting_level.get(&node).copied().unwrap_or(0)
    }

    fn get_used_directives(&self) -> Vec<&'a D> {
        let mut set: IndexSet<ByAddress<'a, D>> = IndexSet::new();
        self.directives.values().for_each(|dirs| {
            dirs.iter().for_each(|dir| {
                set.insert(ByAddress(*dir));
            })
        });
        set.into_iter().map(|dir| dir.0).collect()
    }

    fn get_eagerly_used_directives(&self) -> Vec<&'a D> {
        let set: IndexSet<ByAddress<'a, D>> = self
            .eager_directives
            .iter()
            .map(|dir| ByAddress(*dir))
            .collect();
        set.into_iter().map(|dir| dir.0).collect()
    }

    fn get_used_pipes(&self) -> Vec<String> {
        self.used_pipes.iter().cloned().collect()
    }

    fn get_eagerly_used_pipes(&self) -> Vec<String> {
        self.eager_pipes.iter().cloned().collect()
    }

    fn get_defer_blocks(&self) -> Vec<&'a DeferredBlock> {
        self.deferred_blocks.clone()
    }

    fn get_deferred_trigger_target(
        &self,
        block: &'a DeferredBlock,
        trigger: &'a DeferredTrigger,
    ) -> Option<&'a Element> {
        // Only triggers that refer to DOM nodes can be resolved.
        let name = match trigger {
            DeferredTrigger::Interaction(trigger) => &trigger.reference,
            DeferredTrigger::Viewport(trigger) => &trigger.reference,
            DeferredTrigger::Hover(trigger) => &trigger.reference,
            _ => return None,
        };

        let Some(name) = name else {
            let mut target: Option<&'a Element> = None;

            if let Some(placeholder) = &block.placeholder {
                for child in &placeholder.children {
                    // Skip over comment nodes. Currently by default the template parser doesn't
                    // capture comments, but we have a safeguard here just in case since it can
                    // be enabled.
                    if let Node::Comment(_) = child {
                        continue;
                    }

                    // We can only infer the trigger if there's one root element node. Any other
                    // nodes at the root make it so that we can't infer the trigger anymore.
                    if target.is_some() {
                        return None;
                    }

                    if let Node::Element(child) = child {
                        target = Some(child);
                    }
                }
            }

            return target;
        };

        let outside_ref = self.find_entity_in_scope(ScopedNode::DeferredBlock(block), name);

        // First try to resolve the target in the scope of the main deferred block. Note that we
        // skip triggers defined inside the main block itself, because they might not exist yet.
        if let Some(TemplateEntity::Reference(outside_ref)) = outside_ref {
            if self.get_definition_node_of_symbol(TemplateEntity::Reference(outside_ref))
                != Some(ScopedNode::DeferredBlock(block))
            {
                if let Some(target) = self.get_reference_target(outside_ref) {
                    return self.reference_target_to_element(target);
                }
            }
        }

        // If the trigger couldn't be found in the main block, check the
        // placeholder block which is shown before the main block has loaded.
        if let Some(placeholder) = &block.placeholder {
            let ref_in_placeholder =
                self.find_entity_in_scope(ScopedNode::DeferredBlockPlaceholder(placeholder), name);
            let target_in_placeholder = match ref_in_placeholder {
                Some(TemplateEntity::Reference(r#ref)) => self.get_reference_target(r#ref),
                _ => None,
            };

            if let Some(target_in_placeholder) = target_in_placeholder {
                return self.reference_target_to_element(target_in_placeholder);
            }
        }

        None
    }

    fn is_deferred(&self, node: DirectiveOwner<'a>) -> bool {
        !self.get_defer_blocks_of_node(node).is_empty()
    }

    fn get_defer_blocks_of_node(&self, node: DirectiveOwner<'a>) -> Vec<&'a DeferredBlock> {
        let mut blocks = Vec::new();
        for block in self.deferred_blocks.iter().copied() {
            let Some(scope) = self.deferred_scopes.get(&ByAddress(block)) else {
                continue;
            };

            let mut stack: Vec<ScopeId> = vec![*scope];

            while let Some(current) = stack.pop() {
                let current = &self.scopes[current];
                if current.element_like_in_scope.contains(&node) {
                    blocks.push(block);
                    break;
                }

                stack.extend(current.child_scopes.values().copied());
            }
        }

        blocks
    }

    fn get_defer_blocks_of_pipe(&self, ast: AstKey) -> Vec<&'a DeferredBlock> {
        self.pipes.get(&ast).cloned().unwrap_or_default()
    }

    fn referenced_directive_exists(&self, name: &str) -> bool {
        !self.missing_directives.contains(name)
    }

    fn get_conflicting_host_directive_bindings(
        &self,
        node: DirectiveOwner<'a>,
    ) -> Option<&[ConflictingHostDirectiveBinding<'a, D>]> {
        self.conflicting_host_directive_bindings
            .get(&node)
            .map(Vec::as_slice)
    }
}

/// Upstream `extractScopedNodeEntities`.
fn extract_scoped_node_entities<'a>(
    scopes: &Scopes<'a>,
    root_scope: ScopeId,
    template_entities: &mut ScopedNodeEntities<'a>,
) {
    let mut entity_map: IndexMap<Option<ScopedNode<'a>>, IndexMap<&'a str, TemplateEntity<'a>>> =
        IndexMap::new();

    fn extract_scope_entities<'a>(
        scopes: &Scopes<'a>,
        entity_map: &mut IndexMap<Option<ScopedNode<'a>>, IndexMap<&'a str, TemplateEntity<'a>>>,
        scope: ScopeId,
    ) -> IndexMap<&'a str, TemplateEntity<'a>> {
        let scope = &scopes[scope];
        if let Some(entities) = entity_map.get(&scope.root_node) {
            return entities.clone();
        }

        let current_entities = &scope.named_entities;

        let entities = match scope.parent_scope {
            Some(parent_scope) => {
                let mut entities = extract_scope_entities(scopes, entity_map, parent_scope);
                for (name, entity) in current_entities {
                    entities.insert(name, *entity);
                }
                entities
            }
            None => current_entities.clone(),
        };

        entity_map.insert(scope.root_node, entities.clone());
        entities
    }

    let mut scopes_to_process: Vec<ScopeId> = vec![root_scope];
    while let Some(scope) = scopes_to_process.pop() {
        scopes_to_process.extend(scopes[scope].child_scopes.values().copied());
        extract_scope_entities(scopes, &mut entity_map, scope);
    }

    for (template, entities) in entity_map {
        template_entities.insert(template, entities.into_values().collect());
    }
}
