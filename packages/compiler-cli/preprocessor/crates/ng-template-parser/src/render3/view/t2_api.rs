//! The t2 binding API: the inputs and results of binding a template (upstream `t2_api.ts`).
//!
//! t2 is the replacement for the `TemplateDefinitionBuilder`. It handles the operations of
//! analyzing Angular templates, extracting semantic info, and ultimately producing a template
//! definition function which renders the template using Ivy instructions.
//!
//! t2 data is also utilized by the template type-checking facilities to understand a template
//! enough to generate type-checking code for it.
//!
//! Upstream keys its maps by the identity of template and expression nodes. Here nodes are
//! borrowed for the lifetime `'a` of the bound template and compared by address: the unions of
//! node types upstream spells as TypeScript unions (`ScopedNode`, `DirectiveOwner`,
//! `TemplateEntity`, `ReferenceTarget`) are enums of references whose `PartialEq`/`Hash` compare
//! the referenced node's address, and expression nodes are keyed by [`AstKey`].
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/t2_api.ts

use std::any::TypeId;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

use crate::expression_parser::ast::{ArrowFunction, ArrowFunctionIdentifierParameter, AST};
use crate::property_mapping::{ClassPropertyMapping, InputOrOutput, IsInputOrOutput};
use crate::r3_ast::{
    BoundAttribute, BoundEvent, BoundaryBlock, BoundaryErrorBlock, Component, Content,
    ContentBlock, DeferredBlock, DeferredBlockError, DeferredBlockLoading,
    DeferredBlockPlaceholder, DeferredTrigger, Directive, Element, ForLoopBlock, ForLoopBlockEmpty,
    HostElement, IfBlockBranch, LetDeclaration, Node, Reference, SwitchBlockCaseGroup, Template,
    TextAttribute, Variable,
};

/// The address of a node, the identity upstream's `Map`s key nodes by.
fn addr<T>(node: &T) -> usize {
    node as *const T as usize
}

/// Implements address-based equality and hashing for an enum of node references.
///
/// The variant takes part in the identity along with the address: a node stored by value at the
/// start of another (such as a `@defer` block's `@placeholder`, which the compiler may lay out
/// first in `DeferredBlock`) shares its address with it.
macro_rules! identity_enum {
    ($name:ident { $($variant:ident),* $(,)? }) => {
        impl PartialEq for $name<'_> {
            fn eq(&self, other: &Self) -> bool {
                std::mem::discriminant(self) == std::mem::discriminant(other)
                    && self.key() == other.key()
            }
        }
        impl Eq for $name<'_> {}
        impl Hash for $name<'_> {
            fn hash<H: Hasher>(&self, state: &mut H) {
                std::mem::discriminant(self).hash(state);
                self.key().hash(state);
            }
        }
        impl $name<'_> {
            /// The referenced node's address, which identifies it.
            pub fn key(&self) -> usize {
                match self {
                    $($name::$variant(n) => addr(*n),)*
                }
            }
        }
    };
}

/// The identity of an expression AST node (upstream keys `Map<AST, …>` by the node object).
///
/// It is the type and address of the variant's struct, so a node reached as `&AST` and the same
/// node reached as its concrete struct (`&PropertyRead`, as visitors receive it) share one key.
/// The type takes part because a node stored by value at the start of another (such as the
/// `TemplateLiteral` of a `TaggedTemplateLiteral`) may share its address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AstKey(TypeId, usize);

impl AstKey {
    /// The key of `ast`.
    pub fn of(ast: &AST) -> Self {
        match ast {
            AST::EmptyExpr(n) => Self::of_node(n),
            AST::ImplicitReceiver(n) => Self::of_node(n),
            AST::ThisReceiver(n) => Self::of_node(n),
            AST::Chain(n) => Self::of_node(n),
            AST::Conditional(n) => Self::of_node(n),
            AST::PropertyRead(n) => Self::of_node(n),
            AST::SafePropertyRead(n) => Self::of_node(n),
            AST::KeyedRead(n) => Self::of_node(n),
            AST::SafeKeyedRead(n) => Self::of_node(n),
            AST::BindingPipe(n) => Self::of_node(n),
            AST::LiteralPrimitive(n) => Self::of_node(n),
            AST::LiteralArray(n) => Self::of_node(n),
            AST::SpreadElement(n) => Self::of_node(n),
            AST::LiteralMap(n) => Self::of_node(n),
            AST::Interpolation(n) => Self::of_node(n),
            AST::Binary(n) => Self::of_node(n),
            AST::Unary(n) => Self::of_node(n),
            AST::PrefixNot(n) => Self::of_node(n),
            AST::TypeofExpression(n) => Self::of_node(n),
            AST::VoidExpression(n) => Self::of_node(n),
            AST::NonNullAssert(n) => Self::of_node(n),
            AST::Call(n) => Self::of_node(n),
            AST::SafeCall(n) => Self::of_node(n),
            AST::TaggedTemplateLiteral(n) => Self::of_node(n),
            AST::TemplateLiteral(n) => Self::of_node(n),
            AST::ParenthesizedExpression(n) => Self::of_node(n),
            AST::ArrowFunction(n) => Self::of_node(n),
            AST::RegularExpressionLiteral(n) => Self::of_node(n),
        }
    }

    /// The key of a concrete expression node struct (such as a `&PropertyRead`).
    pub fn of_node<T: 'static>(node: &T) -> Self {
        Self(TypeId::of::<T>(), addr(node))
    }
}

/// Node that has a `Scope` associated with it (upstream `ScopedNode`).
///
/// Upstream's union omits `BoundaryBlock` and `BoundaryErrorBlock`, yet its binder gives both a
/// scope (`ingestScopedNode`) and keys them in its `ScopedNode` maps; TypeScript accepts that
/// structurally, so here they are variants of their own.
#[derive(Debug, Clone, Copy)]
pub enum ScopedNode<'a> {
    Template(&'a Template),
    SwitchBlockCaseGroup(&'a SwitchBlockCaseGroup),
    IfBlockBranch(&'a IfBlockBranch),
    ForLoopBlock(&'a ForLoopBlock),
    ForLoopBlockEmpty(&'a ForLoopBlockEmpty),
    DeferredBlock(&'a DeferredBlock),
    DeferredBlockError(&'a DeferredBlockError),
    DeferredBlockLoading(&'a DeferredBlockLoading),
    DeferredBlockPlaceholder(&'a DeferredBlockPlaceholder),
    Content(&'a Content),
    ContentBlock(&'a ContentBlock),
    HostElement(&'a HostElement),
    BoundaryBlock(&'a BoundaryBlock),
    BoundaryErrorBlock(&'a BoundaryErrorBlock),
    ArrowFunction(&'a ArrowFunction),
}

identity_enum!(ScopedNode {
    Template,
    SwitchBlockCaseGroup,
    IfBlockBranch,
    ForLoopBlock,
    ForLoopBlockEmpty,
    DeferredBlock,
    DeferredBlockError,
    DeferredBlockLoading,
    DeferredBlockPlaceholder,
    Content,
    ContentBlock,
    HostElement,
    BoundaryBlock,
    BoundaryErrorBlock,
    ArrowFunction,
});

/// Possible values that a reference can be resolved to (upstream `ReferenceTarget`).
#[derive(Debug)]
pub enum ReferenceTarget<'a, D> {
    /// A directive (or component) on `node`. `node` is never a host element.
    Directive {
        directive: &'a D,
        node: DirectiveOwner<'a>,
    },
    Element(&'a Element),
    Template(&'a Template),
}

impl<D> Clone for ReferenceTarget<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<D> Copy for ReferenceTarget<'_, D> {}

impl<D> PartialEq for ReferenceTarget<'_, D> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                ReferenceTarget::Directive {
                    directive: a,
                    node: an,
                },
                ReferenceTarget::Directive {
                    directive: b,
                    node: bn,
                },
            ) => std::ptr::eq(*a, *b) && an == bn,
            (ReferenceTarget::Element(a), ReferenceTarget::Element(b)) => std::ptr::eq(*a, *b),
            (ReferenceTarget::Template(a), ReferenceTarget::Template(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

/// Entity that is local to the template and defined within the template (upstream
/// `TemplateEntity`).
#[derive(Debug, Clone, Copy)]
pub enum TemplateEntity<'a> {
    Reference(&'a Reference),
    Variable(&'a Variable),
    LetDeclaration(&'a LetDeclaration),
    ArrowFunctionIdentifierParameter(&'a ArrowFunctionIdentifierParameter),
}

identity_enum!(TemplateEntity {
    Reference,
    Variable,
    LetDeclaration,
    ArrowFunctionIdentifierParameter,
});

impl<'a> TemplateEntity<'a> {
    /// The entity's name.
    pub fn name(&self) -> &'a str {
        match self {
            TemplateEntity::Reference(r) => &r.name,
            TemplateEntity::Variable(v) => &v.name,
            TemplateEntity::LetDeclaration(l) => &l.name,
            TemplateEntity::ArrowFunctionIdentifierParameter(p) => &p.name,
        }
    }

    /// Start offset of the entity's source span.
    pub fn source_span_start(&self) -> usize {
        match self {
            TemplateEntity::Reference(r) => r.source_span.start.offset,
            TemplateEntity::Variable(v) => v.source_span.start.offset,
            TemplateEntity::LetDeclaration(l) => l.source_span.start.offset,
            TemplateEntity::ArrowFunctionIdentifierParameter(p) => p.source_span.start,
        }
    }
}

/// Nodes that can have directives applied to them (upstream `DirectiveOwner`).
#[derive(Debug, Clone, Copy)]
pub enum DirectiveOwner<'a> {
    Element(&'a Element),
    Template(&'a Template),
    Component(&'a Component),
    Directive(&'a Directive),
    HostElement(&'a HostElement),
}

identity_enum!(DirectiveOwner {
    Element,
    Template,
    Component,
    Directive,
    HostElement,
});

/// A binding a directive or element can claim (`BoundAttribute | BoundEvent | TextAttribute`).
#[derive(Debug, Clone, Copy)]
pub enum BindingNode<'a> {
    BoundAttribute(&'a BoundAttribute),
    BoundEvent(&'a BoundEvent),
    TextAttribute(&'a TextAttribute),
}

identity_enum!(BindingNode {
    BoundAttribute,
    BoundEvent,
    TextAttribute,
});

/// The consumer of a binding (`DirectiveT | Element | Template`), as
/// [`BoundTarget::get_consumer_of_binding`] returns it.
#[derive(Debug)]
pub enum BindingConsumer<'a, D> {
    Directive(&'a D),
    Element(&'a Element),
    Template(&'a Template),
}

impl<D> Clone for BindingConsumer<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<D> Copy for BindingConsumer<'_, D> {}

impl<D> PartialEq for BindingConsumer<'_, D> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (BindingConsumer::Directive(a), BindingConsumer::Directive(b)) => std::ptr::eq(*a, *b),
            (BindingConsumer::Element(a), BindingConsumer::Element(b)) => std::ptr::eq(*a, *b),
            (BindingConsumer::Template(a), BindingConsumer::Template(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

/// Whether a conflicting host directive binding is an input or an output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputOrOutputKind {
    Input,
    Output,
}

/// Information about a host directive binding that was exposed under conflicting aliases
/// (upstream `ConflictingHostDirectiveBinding`).
#[derive(Debug, Clone)]
pub struct ConflictingHostDirectiveBinding<'a, D> {
    /// Metadata of the directive that the binding belongs to.
    pub directive: &'a D,
    /// Name of the class member that the binding would write into.
    pub class_property_name: String,
    /// Aliases that caused the conflict, in insertion order.
    pub conflicting_aliases: Vec<String>,
    /// Type of the binding.
    pub kind: InputOrOutputKind,
}

/// The host of a [`Target`]: the host element and the directives applied to it.
#[derive(Debug)]
pub struct TargetHost<'a, D> {
    pub node: &'a HostElement,
    pub directives: Vec<&'a D>,
}

/// A logical target for analysis, which could contain a template or other types of bindings
/// (upstream `Target`).
#[derive(Debug)]
pub struct Target<'a, D> {
    pub template: Option<&'a [Node]>,
    pub host: Option<TargetHost<'a, D>>,
}

/// A data structure which captures the animation trigger names that are statically resolvable
/// and whether some names could not be statically evaluated (upstream
/// `LegacyAnimationTriggerNames`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LegacyAnimationTriggerNames {
    pub includes_dynamic_animations: bool,
    pub static_trigger_names: Vec<String>,
}

/// Metadata regarding a directive that's needed to match it against template elements. This is
/// provided by a consumer of the t2 APIs (upstream `DirectiveMeta`).
pub trait DirectiveMeta {
    /// The mapping type of the directive's inputs (upstream's `ClassPropertyMapping` is
    /// covariant, so a consumer's richer input mappings stand in for `InputOrOutput`).
    type Input: IsInputOrOutput;

    /// Name of the directive class (used for debugging).
    fn name(&self) -> &str;

    /// `ref.key`: key that uniquely identifies the reference to the directive declaration site.
    fn ref_key(&self) -> &str;

    /// The selector for the directive or `null` if there isn't one.
    fn selector(&self) -> Option<&str>;

    /// Whether the directive is a component.
    fn is_component(&self) -> bool;

    /// Set of inputs which this directive claims.
    ///
    /// Goes from property names to field names.
    fn inputs(&self) -> &ClassPropertyMapping<Self::Input>;

    /// Set of outputs which this directive claims.
    ///
    /// Goes from property names to field names.
    fn outputs(&self) -> &ClassPropertyMapping<InputOrOutput>;

    /// Name under which the directive is exported, if any (exportAs in Angular).
    ///
    /// `None` otherwise
    fn export_as(&self) -> Option<&[String]>;

    /// Whether the directive is a structural directive (e.g. `<div *ngIf></div>`).
    fn is_structural(&self) -> bool;

    /// If the directive is a component, includes the selectors of its `ng-content` elements.
    fn ng_content_selectors(&self) -> Option<&[String]>;

    /// Whether the template of the component preserves whitespaces.
    fn preserve_whitespaces(&self) -> bool;

    /// The name of animations that the user defines in the component.
    /// Only includes the animation names.
    fn animation_trigger_names(&self) -> Option<&LegacyAnimationTriggerNames>;

    /// Way in which the directive was matched.
    fn match_source(&self) -> MatchSource;

    /// A copy of this directive with its inputs and outputs replaced: upstream's
    /// `{...directive, inputs, outputs}`, which the binder uses to merge the bindings of a host
    /// directive matched more than once on a node.
    fn with_inputs_and_outputs(
        &self,
        inputs: ClassPropertyMapping<Self::Input>,
        outputs: ClassPropertyMapping<InputOrOutput>,
    ) -> Self
    where
        Self: Sized;
}

/// Metadata of a foreign component matched in a template (upstream `ForeignComponentMeta`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignComponentMeta {
    pub name: String,
}

/// Possible ways that a directive can be matched (upstream `MatchSource`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatchSource {
    /// The directive was matched by its selector.
    Selector,
    /// The directive was applied as a host directive.
    HostDirective,
}

/// Interface to the binding API, which processes a template and returns an object similar to the
/// `ts.TypeChecker` (upstream `TargetBinder`).
///
/// The returned `BoundTarget` has an API for extracting information about the processed target.
pub trait TargetBinder<'a, D: DirectiveMeta> {
    type Bound: BoundTarget<'a, D>;
    fn bind(&self, target: Target<'a, D>) -> Self::Bound;
}

/// Result of performing the binding operation against a `Target` (upstream `BoundTarget`).
///
/// The original `Target` is accessible, as well as a suite of methods for extracting binding
/// information regarding the `Target`.
pub trait BoundTarget<'a, D: DirectiveMeta> {
    /// Get the original `Target` that was bound.
    fn target(&self) -> &Target<'a, D>;

    /// For a given template node (either an `Element` or a `Template`), get the set of directives
    /// which matched the node, if any.
    fn get_directives_of_node(&self, node: DirectiveOwner<'a>) -> Option<&[&'a D]>;

    /// Gets the metadata of a foreign component that matched an element, if any.
    fn get_foreign_component(&self, element: &'a Element) -> Option<&ForeignComponentMeta>;

    /// For a given `Reference`, get the reference's target - either an `Element`, a `Template`,
    /// or a directive on a particular node.
    fn get_reference_target(&self, r#ref: &'a Reference) -> Option<ReferenceTarget<'a, D>>;

    /// For a given binding, get the entity to which the binding is being made.
    ///
    /// This will either be a directive or the node itself.
    fn get_consumer_of_binding(&self, binding: BindingNode<'a>) -> Option<BindingConsumer<'a, D>>;

    /// If the given `AST` expression refers to a `Reference` or `Variable` within the `Target`,
    /// then return that.
    ///
    /// Otherwise, returns `None`.
    ///
    /// This is only defined for `AST` expressions that read or write to a property of an
    /// `ImplicitReceiver`.
    fn get_expression_target(&self, expr: AstKey) -> Option<TemplateEntity<'a>>;

    /// Given a particular `Reference` or `Variable`, get the `ScopedNode` which created it.
    ///
    /// All `Variable`s are defined on node, so this will always return a value for a `Variable`
    /// from the `Target`. Returns `None` otherwise.
    fn get_definition_node_of_symbol(&self, symbol: TemplateEntity<'a>) -> Option<ScopedNode<'a>>;

    /// Get the nesting level of a particular `ScopedNode`.
    ///
    /// This starts at 1 for top-level nodes within the `Target` and increases for nodes
    /// nested at deeper levels.
    fn get_nesting_level(&self, node: ScopedNode<'a>) -> usize;

    /// Get all `Reference`s and `Variables` visible within the given `ScopedNode` (or at the top
    /// level, if `None` is passed).
    fn get_entities_in_scope(&self, node: Option<ScopedNode<'a>>) -> HashSet<TemplateEntity<'a>>;

    /// Get a list of all the directives used by the target, including directives from `@defer`
    /// blocks.
    fn get_used_directives(&self) -> Vec<&'a D>;

    /// Get a list of eagerly used directives from the target. Note: this list *excludes*
    /// directives from `@defer` blocks.
    fn get_eagerly_used_directives(&self) -> Vec<&'a D>;

    /// Get a list of all the pipes used by the target, including pipes from `@defer` blocks.
    fn get_used_pipes(&self) -> Vec<String>;

    /// Get a list of eagerly used pipes from the target. Note: this list *excludes* pipes from
    /// `@defer` blocks.
    fn get_eagerly_used_pipes(&self) -> Vec<String>;

    /// Get a list of all `@defer` blocks used by the target.
    fn get_defer_blocks(&self) -> Vec<&'a DeferredBlock>;

    /// Gets the element that a specific deferred block trigger is targeting.
    fn get_deferred_trigger_target(
        &self,
        block: &'a DeferredBlock,
        trigger: &'a DeferredTrigger,
    ) -> Option<&'a Element>;

    /// Whether a given node is located in a `@defer` block.
    fn is_deferred(&self, node: DirectiveOwner<'a>) -> bool;

    /// Gets the defer blocks that a given node is located in.
    fn get_defer_blocks_of_node(&self, node: DirectiveOwner<'a>) -> Vec<&'a DeferredBlock>;

    /// Gets the defer blocks that a given pipe is used in.
    ///
    /// The pipe is identified by its [`AstKey`] (`AstKey::of_node(&BindingPipe)`), so callers
    /// can look it up without holding a borrow of the template.
    fn get_defer_blocks_of_pipe(&self, ast: AstKey) -> Vec<&'a DeferredBlock>;

    /// Checks whether a component/directive that was referenced directly in the template exists.
    fn referenced_directive_exists(&self, name: &str) -> bool;

    /// Gets the host directive bindings that conflict on a given node.
    fn get_conflicting_host_directive_bindings(
        &self,
        node: DirectiveOwner<'a>,
    ) -> Option<&[ConflictingHostDirectiveBinding<'a, D>]>;
}
