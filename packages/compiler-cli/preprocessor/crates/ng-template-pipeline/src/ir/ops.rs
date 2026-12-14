//! IR operation definitions and cross-reference identifiers.

use std::sync::Arc;

use ng_template_parser::core::SecurityContext;
use ng_template_parser::i18n::Message;

use super::arena::OpArena;
use super::i18n::{I18nMessageData, I18nParamValue, OrderedMap};
use super::variable::VariableOp;
use crate::output::{OutputExpr, OutputStmt, SourceSpan};

/// Cross-reference ID used to link together related template IR operations across creation and update passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct XrefId(pub u32);

impl std::fmt::Display for XrefId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "xref:{}", self.0)
    }
}

/// Distinguishes different kinds of IR operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpKind {
    ListEnd,
    Statement,
    Variable,
    ExtractedAttribute,
    ElementStart,
    Element,
    ElementEnd,
    ContainerStart,
    Container,
    ContainerEnd,
    Template,
    DisableBindings,
    EnableBindings,
    Text,
    Advance,
    Binding,
    Property,
    TwoWayProperty,
    InterpolateText,
    Attribute,
    StyleProp,
    ClassProp,
    StyleMap,
    ClassMap,
    Listener,
    TwoWayListener,
    Pipe,
    ProjectionDef,
    Projection,
    ConditionalCreate,
    ConditionalBranchCreate,
    BoundaryCreate,
    RepeaterCreate,
    Conditional,
    Boundary,
    Repeater,
    DomTemplate,
    Defer,
    EnableIncrementalHydrationRuntime,
    DeferOnIdle,
    DeferOnViewport,
    DeferOnInteraction,
    DeferOnHover,
    DeferOnImmediate,
    DeferOnTimer,
    DeferOnNever,
    DeferPrefetchOnIdle,
    DeferPrefetchOnViewport,
    DeferPrefetchOnInteraction,
    DeferPrefetchOnHover,
    DeferPrefetchOnImmediate,
    DeferPrefetchOnTimer,
    DeferPrefetchOnNever,
    DeferHydrateOnIdle,
    DeferHydrateOnViewport,
    DeferHydrateOnInteraction,
    DeferHydrateOnHover,
    DeferHydrateOnImmediate,
    DeferHydrateOnTimer,
    DeferHydrateNever,
    DeferWhen,
    DeferPrefetchWhen,
    DeferHydrateWhen,
    DeclareLet,
    StoreLet,
    ControlCreate,
    Control,
    DomProperty,
    AnimationBinding,
    AnimateEnter,
    AnimateLeave,
    AnimateEnterListener,
    AnimateLeaveListener,
    Namespace,
    ForeignComponent,
    ForeignContent,
    SourceLocation,
    I18nStart,
    I18nEnd,
    I18n,
    I18nAttributes,
    I18nContext,
    I18nExpression,
    I18nApply,
    I18nMessage,
    IcuStart,
    IcuEnd,
    IcuPlaceholder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum I18nContextKind {
    RootI18n,
    Icu,
    Attr,
}

/// The contexts in which an i18n expression can be used (`I18nExpressionFor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum I18nExpressionFor {
    /// This expression is used as a value (i.e. inside an i18n block).
    Text,
    /// This expression is used in a binding.
    Attribute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum I18nParamResolutionTime {
    Creation,
    Postprocessing,
}

pub type SlotId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Namespace {
    #[default]
    Html,
    Svg,
    MathML,
}

/// The kind of a binding, attribute or extracted attribute (upstream `ir.BindingKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindingKind {
    /// Static attributes.
    Attribute,
    /// Class bindings.
    ClassName,
    /// Style bindings.
    StyleProperty,
    /// Dynamic property bindings.
    Property,
    /// Property or attribute bindings on a template.
    Template,
    /// Internationalized attributes.
    I18n,
    /// Legacy animation property bindings.
    LegacyAnimation,
    /// Property side of a two-way binding.
    TwoWayProperty,
    /// Property side of an animation binding.
    Animation,
}

/// The kind of a template (upstream `ir.TemplateKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TemplateKind {
    /// An explicit `<ng-template>`.
    NgTemplate,
    /// The template of a structural directive (`<div *ngIf>`).
    Structural,
    /// The template of a control flow or `@defer` block.
    Block,
}

/// Whether an animation binding is a static string or a bound value (upstream
/// `ir.AnimationBindingKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationBindingKind {
    String,
    Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalBranch {
    pub xref: XrefId,
    pub view_xref: XrefId,
    pub tag: Option<String>,
    pub const_index: Option<usize>,
    pub is_template_root: bool,
}

impl ConditionalBranch {
    pub fn new(xref: XrefId, view_xref: XrefId) -> Self {
        Self {
            xref,
            view_xref,
            tag: None,
            const_index: None,
            is_template_root: false,
        }
    }

    pub fn with_root(
        xref: XrefId,
        view_xref: XrefId,
        tag: Option<String>,
        const_index: Option<usize>,
        is_template_root: bool,
    ) -> Self {
        Self {
            xref,
            view_xref,
            tag,
            const_index,
            is_template_root,
        }
    }
}

/// The names of the context variables of a `@for` block that the track expression may read
/// (upstream `RepeaterVarNames`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RepeaterVarNames {
    /// The names aliasing `$index` (including `$index` itself, when declared).
    pub index: Vec<String>,
    /// The name of the item variable.
    pub implicit: String,
}

/// One branch of an [`UpdateOp::Conditional`] (upstream `ir.ConditionalCaseExpr`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalCase {
    /// The expression tested for this case, or `None` for an `@else` / `@default` case.
    pub expr: Option<OutputExpr>,
    /// The view (and its create op) displayed when this case matches.
    pub target: XrefId,
    /// The alias of an `@if (expr; as alias)` condition.
    pub alias: Option<String>,
}

/// What upstream's `BoundaryErrorCreateOp` adds to a branch create op: the boundary the
/// `@error` view belongs to and the view's context variables.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundaryErrorInfo {
    /// The `BoundaryCreate` op of the boundary.
    pub boundary: XrefId,
    /// The `(name, value)` pairs of the `@error` block's context variables.
    pub context_variables: Vec<(String, String)>,
}

/// One `@error` branch of an [`UpdateOp::Boundary`] (upstream
/// `ir.ConditionalCaseExpr` as used by `ir.BoundaryOp`).
#[derive(Debug, Clone, PartialEq)]
pub struct BoundaryErrorCondition {
    /// The `when` condition, or `None` for the unconditional fallback.
    pub expr: Option<OutputExpr>,
    /// The `@error` view (and its `ConditionalBranchCreate` op).
    pub target: XrefId,
}

/// Operations executed during the creation (initial render) phase of a view.
#[derive(Debug, Clone, PartialEq)]
pub enum CreateOp {
    ElementStart {
        xref: XrefId,
        tag: String,
        /// The index of the element's attributes in the consts array (upstream
        /// `ElementOrContainerOpBase.attributes`), set by `collect_element_consts`.
        const_index: Option<usize>,
        local_refs: Vec<(String, String)>,
        local_ref_index: Option<usize>,
        non_bindable: bool,
        namespace: Namespace,
        start_source_span: SourceSpan,
        whole_source_span: SourceSpan,
    },
    Element {
        xref: XrefId,
        tag: String,
        /// The index of the element's attributes in the consts array (upstream
        /// `ElementOrContainerOpBase.attributes`), set by `collect_element_consts`.
        const_index: Option<usize>,
        local_refs: Vec<(String, String)>,
        local_ref_index: Option<usize>,
        non_bindable: bool,
        namespace: Namespace,
        whole_source_span: SourceSpan,
    },
    Namespace(Namespace),
    ControlCreate {
        target: XrefId,
        source_span: SourceSpan,
    },
    DisableBindings,
    EnableBindings,
    DeclareLet {
        xref: XrefId,
        declared_name: String,
        source_span: SourceSpan,
    },
    ElementEnd {
        xref: XrefId,
        source_span: SourceSpan,
    },
    ContainerStart {
        xref: XrefId,
        slot: usize,
        const_index: Option<usize>,
        local_ref_index: Option<usize>,
        local_refs: Vec<(String, String)>,
        non_bindable: bool,
        start_source_span: SourceSpan,
        whole_source_span: SourceSpan,
    },
    Container {
        xref: XrefId,
        slot: usize,
        const_index: Option<usize>,
        local_ref_index: Option<usize>,
        local_refs: Vec<(String, String)>,
        non_bindable: bool,
        whole_source_span: SourceSpan,
    },
    ContainerEnd {
        xref: XrefId,
        source_span: SourceSpan,
    },
    Text {
        xref: XrefId,
        initial_value: String,
        /// The placeholder for this text in its parent ICU, if this text is part of an ICU.
        icu_placeholder: Option<String>,
        source_span: SourceSpan,
    },
    ProjectionDef {
        def: Option<OutputExpr>,
    },
    Projection {
        xref: XrefId,
        slot: usize,
        selector_index: usize,
        selector: String,
        /// The shared const literal of the projection's attributes (upstream
        /// `ProjectionOp.attributes`), set by `collect_element_consts`.
        attributes: Option<OutputExpr>,
        fallback_view_xref: Option<XrefId>,
        source_span: SourceSpan,
    },
    Listener {
        target: XrefId,
        name: String,
        handler_name: String,
        /// The ops of the handler function (upstream `ListenerOp.handlerOps`).
        handler_ops: OpArena<UpdateOp>,
        has_event_param: bool,
        /// The global event target (`window`, `document` or `body`) of a `target:event`
        /// listener (upstream `ListenerOp.eventTarget`).
        event_target: Option<String>,
        /// Whether this is a legacy animation listener (`(@trigger.phase)`); the naming phase
        /// names it `@trigger.phase` (upstream `ListenerOp.isLegacyAnimationListener`).
        is_legacy_animation_listener: bool,
        /// The phase of a legacy animation listener (upstream `legacyAnimationPhase`).
        legacy_animation_phase: Option<String>,
        source_span: SourceSpan,
    },
    TwoWayListener {
        target: XrefId,
        name: String,
        handler_name: String,
        handler_ops: OpArena<UpdateOp>,
        has_event_param: bool,
        source_span: SourceSpan,
    },
    ConditionalCreate {
        xref: XrefId,
        view_xref: XrefId,
        tag: Option<String>,
        const_index: Option<usize>,
        source_span: SourceSpan,
    },
    ConditionalBranchCreate {
        xref: XrefId,
        view_xref: XrefId,
        tag: Option<String>,
        const_index: Option<usize>,
        /// Set for the `@error` views of an `@boundary` (upstream `BoundaryErrorCreateOp`).
        boundary_error: Option<BoundaryErrorInfo>,
        source_span: SourceSpan,
    },
    /// Declares the container of an `@boundary` block (`ɵɵboundaryCreate`). The
    /// primary and `@error` views follow as `ConditionalBranchCreate` ops:
    /// upstream's `BoundaryErrorCreate` reifies to the same instruction, and the
    /// error views' context variables are bound at ingest.
    BoundaryCreate {
        xref: XrefId,
    },
    RepeaterCreate {
        xref: XrefId,
        item_view_xref: XrefId,
        empty_view_xref: Option<XrefId>,
        tag: Option<String>,
        const_index: Option<usize>,
        empty_tag: Option<String>,
        empty_const_index: Option<usize>,
        /// The track expression (upstream `RepeaterCreateOp.track`).
        track: OutputExpr,
        /// Ops of the track function, when it cannot be a plain expression (upstream
        /// `trackByOps`).
        track_by_ops: Option<OpArena<UpdateOp>>,
        /// The function passed as the `trackBy` argument, once known (upstream `trackByFn`).
        track_by_fn: Option<OutputExpr>,
        /// The names the template uses for the loop's `$index` and `$implicit` values.
        var_names: RepeaterVarNames,
        /// Whether the track function reads the component instance (upstream
        /// `usesComponentInstance`), in which case it cannot be an arrow function.
        uses_component_instance: bool,
        source_span: SourceSpan,
    },
    Pipe {
        xref: XrefId,
        slot: usize,
        name: String,
    },
    DomTemplate {
        xref: XrefId,
        slot: usize,
        fn_name: String,
        decls: usize,
        vars: usize,
        tag: Option<String>,
        const_index: Option<usize>,
        local_refs: Vec<(String, String)>,
        local_ref_index: Option<usize>,
        /// Whether this is an `ng-template`, a structural directive's template or the view of a
        /// block (upstream `TemplateOp.templateKind`).
        template_kind: TemplateKind,
        /// The namespace of the template's tag (upstream `TemplateOp.namespace`).
        namespace: Namespace,
        start_source_span: SourceSpan,
        whole_source_span: SourceSpan,
    },
    Defer {
        xref: XrefId,
        main_view_xref: XrefId,
        loading_view_xref: Option<XrefId>,
        placeholder_view_xref: Option<XrefId>,
        error_view_xref: Option<XrefId>,
        slot: usize,
        main_slot: usize,
        loading_slot: Option<usize>,
        placeholder_slot: Option<usize>,
        error_slot: Option<usize>,
        /// The block's own dependency function (upstream `ownResolverFn`), extracted into a
        /// shared constant by `resolve_defer_deps_fns`.
        own_resolver_fn: Option<OutputExpr>,
        /// The dependency function passed to `ɵɵdefer` (upstream `resolverFn`).
        resolver_fn: Option<OutputExpr>,
        loading_config_index: Option<usize>,
        placeholder_config_index: Option<usize>,
        enable_timer_scheduling: bool,
        flags: Option<u32>,
        loading_timing: Option<(Option<u64>, Option<u64>)>,
        placeholder_minimum: Option<u64>,
    },
    EnableIncrementalHydrationRuntime,
    DeferOnIdle {
        delay: Option<u64>,
    },
    DeferOnViewport {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
        options: Option<OutputExpr>,
    },
    DeferOnInteraction {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
    },
    DeferOnHover {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
    },
    DeferOnImmediate,
    DeferOnTimer {
        delay: u64,
    },
    /// A `never` trigger without a modifier. The parser only accepts `never` as a `hydrate`
    /// trigger, but upstream ingest creates the op for any modifier, and every one reifies to
    /// `ɵɵdeferHydrateNever` (`deferTriggerToR3TriggerInstructionsMap`).
    DeferOnNever,
    DeferPrefetchOnIdle {
        delay: Option<u64>,
    },
    DeferPrefetchOnViewport {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
        options: Option<OutputExpr>,
    },
    DeferPrefetchOnInteraction {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
    },
    DeferPrefetchOnHover {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
    },
    DeferPrefetchOnImmediate,
    DeferPrefetchOnTimer {
        delay: u64,
    },
    /// A `prefetch never` trigger (see [`CreateOp::DeferOnNever`]).
    DeferPrefetchOnNever,
    DeferHydrateOnIdle {
        delay: Option<u64>,
    },
    DeferHydrateOnViewport {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
        options: Option<OutputExpr>,
    },
    DeferHydrateOnInteraction {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
    },
    DeferHydrateOnHover {
        target_name: Option<String>,
        target_xref: Option<XrefId>,
        target_slot: Option<usize>,
        walk_step: Option<i32>,
    },
    DeferHydrateOnImmediate,
    DeferHydrateOnTimer {
        delay: u64,
    },
    DeferHydrateNever,
    AnimateEnter {
        target: XrefId,
        name: String,
        value: AnimationValue,
        source_span: SourceSpan,
    },
    AnimateLeave {
        target: XrefId,
        name: String,
        value: AnimationValue,
        source_span: SourceSpan,
    },
    AnimateEnterListener {
        target: XrefId,
        name: String,
        handler_name: String,
        handler_ops: OpArena<UpdateOp>,
        has_event_param: bool,
        source_span: SourceSpan,
    },
    AnimateLeaveListener {
        target: XrefId,
        name: String,
        handler_name: String,
        handler_ops: OpArena<UpdateOp>,
        has_event_param: bool,
        source_span: SourceSpan,
    },
    ForeignComponent {
        xref: XrefId,
        slot: usize,
        const_index: usize,
        /// The properties passed to the component (upstream `ForeignComponentOp.props`).
        props: Vec<crate::output::OutputLiteralMapEntry>,
        source_span: SourceSpan,
    },
    SourceLocation {
        template_path: String,
        locations: Vec<(SlotId, usize, usize, usize)>,
    },
    /// The start of an i18n block (`I18nStartOp`).
    I18nStart {
        xref: XrefId,
        /// The root i18n block this one belongs to; equal to `xref` for root blocks.
        root: XrefId,
        message: Arc<Message>,
        slot: usize,
        /// The index of the message in the consts array.
        const_index: usize,
        /// The index of this sub-block in the i18n message; `None` for root blocks.
        sub_template_index: Option<usize>,
        /// The i18n context generated for this block.
        context: Option<XrefId>,
        source_span: SourceSpan,
    },
    I18nEnd {
        xref: XrefId,
        source_span: SourceSpan,
    },
    /// An empty i18n block (`I18nOp`).
    I18n {
        xref: XrefId,
        root: XrefId,
        message: Arc<Message>,
        slot: usize,
        const_index: usize,
        sub_template_index: Option<usize>,
        source_span: SourceSpan,
    },
    I18nAttributes {
        xref: XrefId,
        target: XrefId,
        config_const_index: usize,
    },
    /// An i18n context used to generate a translated message (`I18nContextOp`).
    I18nContext {
        xref: XrefId,
        context_kind: I18nContextKind,
        /// The i18n block this context belongs to; `None` for i18n attribute contexts.
        i18n_block: Option<XrefId>,
        message: Arc<Message>,
        params: OrderedMap<Vec<I18nParamValue>>,
        postprocessing_params: OrderedMap<Vec<I18nParamValue>>,
    },
    /// An i18n message extracted for inclusion in the consts array (`I18nMessageOp`).
    I18nMessage(Box<I18nMessageData>),
    /// The start of an ICU expression (`IcuStartOp`).
    IcuStart {
        xref: XrefId,
        message: Arc<Message>,
        /// Placeholder used to reference this ICU in other i18n messages.
        message_placeholder: String,
        context: Option<XrefId>,
    },
    /// The end of an ICU expression (`IcuEndOp`).
    IcuEnd {
        xref: XrefId,
    },
    /// A placeholder in an ICU expression (`IcuPlaceholderOp`).
    IcuPlaceholder {
        xref: XrefId,
        name: String,
        /// Static strings combined with the expression placeholders to form the value.
        strings: Vec<String>,
        expression_placeholders: Vec<I18nParamValue>,
    },
    /// An attribute, binding name or i18n attribute of an element-like op that is collected into
    /// its consts (upstream `ExtractedAttributeOp`).
    ExtractedAttribute(Box<ExtractedAttribute>),
    Statement(OutputStmt),
    /// Declares a semantic variable (upstream `VariableOp` in a create list).
    Variable(VariableOp),
}

/// Upstream `ExtractedAttributeOp`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedAttribute {
    /// The `XrefId` of the template-like element the extracted attribute will belong to.
    pub target: XrefId,
    /// The kind of binding represented by this extracted attribute.
    pub binding_kind: BindingKind,
    /// The namespace of the attribute (or `None` if none).
    pub namespace: Option<String>,
    /// The name of the extracted attribute.
    pub name: String,
    /// The value expression of the extracted attribute.
    pub expression: Option<OutputExpr>,
    /// If this attribute has a corresponding i18n attribute (e.g. `i18n-foo="m:d"`), then this is
    /// the i18n context for it.
    pub i18n_context: Option<XrefId>,
    /// The security context of the binding.
    pub security_context: Vec<SecurityContext>,
    /// The trusted value function for this property.
    pub trusted_value_fn: Option<OutputExpr>,
    pub i18n_message: Option<Arc<Message>>,
}

impl ExtractedAttribute {
    /// Upstream `createExtractedAttributeOp`.
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        target: XrefId,
        binding_kind: BindingKind,
        namespace: Option<String>,
        name: impl Into<String>,
        expression: Option<OutputExpr>,
        i18n_context: Option<XrefId>,
        i18n_message: Option<Arc<Message>>,
        security_context: Vec<SecurityContext>,
    ) -> CreateOp {
        CreateOp::ExtractedAttribute(Box::new(Self {
            target,
            binding_kind,
            namespace,
            name: name.into(),
            expression,
            i18n_context,
            security_context,
            trusted_value_fn: None,
            i18n_message,
        }))
    }
}

/// The value of an `animate.enter` / `animate.leave` op: a static class string (upstream
/// `AnimationStringOp`) or a bound expression evaluated by a callback function (upstream
/// `AnimationOp` and its `handlerOps`).
#[derive(Debug, Clone, PartialEq)]
pub enum AnimationValue {
    String(OutputExpr),
    Handler {
        /// Name of the callback function, assigned by the naming phase.
        fn_name: Option<String>,
        handler_ops: OpArena<UpdateOp>,
    },
}

impl CreateOp {
    /// Creates an `I18nStart` op. `root` defaults to `xref` for root i18n blocks.
    pub fn i18n_start(xref: XrefId, message: Arc<Message>, root: Option<XrefId>) -> Self {
        Self::i18n_start_with_span(xref, message, root, SourceSpan::NONE)
    }

    pub fn i18n_start_with_span(
        xref: XrefId,
        message: Arc<Message>,
        root: Option<XrefId>,
        source_span: SourceSpan,
    ) -> Self {
        Self::I18nStart {
            xref,
            root: root.unwrap_or(xref),
            message,
            slot: 0,
            const_index: 0,
            sub_template_index: None,
            context: None,
            source_span,
        }
    }

    pub fn element_start(xref: XrefId, tag: impl Into<String>, const_index: Option<usize>) -> Self {
        Self::ElementStart {
            xref,
            tag: tag.into(),
            const_index,
            local_refs: Vec::new(),
            local_ref_index: None,
            non_bindable: false,
            namespace: Namespace::Html,
            start_source_span: SourceSpan::NONE,
            whole_source_span: SourceSpan::NONE,
        }
    }

    pub fn declare_let(xref: XrefId, declared_name: impl Into<String>) -> Self {
        Self::DeclareLet {
            xref,
            declared_name: declared_name.into(),
            source_span: SourceSpan::NONE,
        }
    }

    pub fn dom_template(xref: XrefId) -> Self {
        Self::DomTemplate {
            xref,
            slot: 0,
            fn_name: String::new(),
            decls: 0,
            vars: 0,
            tag: None,
            const_index: None,
            local_refs: Vec::new(),
            local_ref_index: None,
            template_kind: TemplateKind::Block,
            namespace: Namespace::Html,
            start_source_span: SourceSpan::NONE,
            whole_source_span: SourceSpan::NONE,
        }
    }

    pub fn defer(
        xref: XrefId,
        main_view_xref: XrefId,
        loading_view_xref: Option<XrefId>,
        placeholder_view_xref: Option<XrefId>,
        error_view_xref: Option<XrefId>,
    ) -> Self {
        Self::Defer {
            xref,
            main_view_xref,
            loading_view_xref,
            placeholder_view_xref,
            error_view_xref,
            slot: 0,
            main_slot: 0,
            loading_slot: None,
            placeholder_slot: None,
            error_slot: None,
            own_resolver_fn: None,
            resolver_fn: None,
            loading_config_index: None,
            placeholder_config_index: None,
            enable_timer_scheduling: false,
            flags: None,
            loading_timing: None,
            placeholder_minimum: None,
        }
    }

    pub fn element_end(xref: XrefId) -> Self {
        Self::ElementEnd {
            xref,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn text(xref: XrefId, initial_value: impl Into<String>) -> Self {
        Self::Text {
            xref,
            initial_value: initial_value.into(),
            icu_placeholder: None,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn listener(
        target: XrefId,
        name: impl Into<String>,
        handler_name: impl Into<String>,
        handler_ops: OpArena<UpdateOp>,
        has_event_param: bool,
    ) -> Self {
        Self::Listener {
            target,
            name: name.into(),
            handler_name: handler_name.into(),
            handler_ops,
            has_event_param,
            event_target: None,
            is_legacy_animation_listener: false,
            legacy_animation_phase: None,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn two_way_listener(
        target: XrefId,
        name: impl Into<String>,
        handler_name: impl Into<String>,
        handler_ops: OpArena<UpdateOp>,
        has_event_param: bool,
    ) -> Self {
        Self::TwoWayListener {
            target,
            name: name.into(),
            handler_name: handler_name.into(),
            handler_ops,
            has_event_param,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn statement(stmt: OutputStmt) -> Self {
        Self::Statement(stmt)
    }

    /// Upstream `isElementOrContainerOp`: whether the op represents the creation of an element
    /// or container.
    pub fn is_element_or_container_op(&self) -> bool {
        matches!(
            self,
            Self::Element { .. }
                | Self::ElementStart { .. }
                | Self::Container { .. }
                | Self::ContainerStart { .. }
                | Self::DomTemplate { .. }
                | Self::RepeaterCreate { .. }
                | Self::ConditionalCreate { .. }
                | Self::ConditionalBranchCreate { .. }
                | Self::BoundaryCreate { .. }
        )
    }

    pub fn kind(&self) -> OpKind {
        match self {
            Self::ElementStart { .. } => OpKind::ElementStart,
            Self::Element { .. } => OpKind::Element,
            Self::ElementEnd { .. } => OpKind::ElementEnd,
            Self::ContainerStart { .. } => OpKind::ContainerStart,
            Self::Container { .. } => OpKind::Container,
            Self::ContainerEnd { .. } => OpKind::ContainerEnd,
            Self::Text { .. } => OpKind::Text,
            Self::ProjectionDef { .. } => OpKind::ProjectionDef,
            Self::Projection { .. } => OpKind::Projection,
            Self::Listener { .. } => OpKind::Listener,
            Self::TwoWayListener { .. } => OpKind::TwoWayListener,
            Self::ConditionalCreate { .. } => OpKind::ConditionalCreate,
            Self::ConditionalBranchCreate { .. } => OpKind::ConditionalBranchCreate,
            Self::BoundaryCreate { .. } => OpKind::BoundaryCreate,
            Self::RepeaterCreate { .. } => OpKind::RepeaterCreate,
            Self::Pipe { .. } => OpKind::Pipe,
            Self::DomTemplate { .. } => OpKind::DomTemplate,
            Self::Defer { .. } => OpKind::Defer,
            Self::EnableIncrementalHydrationRuntime => OpKind::EnableIncrementalHydrationRuntime,
            Self::DeferOnIdle { .. } => OpKind::DeferOnIdle,
            Self::DeferOnViewport { .. } => OpKind::DeferOnViewport,
            Self::DeferOnInteraction { .. } => OpKind::DeferOnInteraction,
            Self::DeferOnHover { .. } => OpKind::DeferOnHover,
            Self::DeferOnImmediate => OpKind::DeferOnImmediate,
            Self::DeferOnTimer { .. } => OpKind::DeferOnTimer,
            Self::DeferOnNever => OpKind::DeferOnNever,
            Self::DeferPrefetchOnIdle { .. } => OpKind::DeferPrefetchOnIdle,
            Self::DeferPrefetchOnViewport { .. } => OpKind::DeferPrefetchOnViewport,
            Self::DeferPrefetchOnInteraction { .. } => OpKind::DeferPrefetchOnInteraction,
            Self::DeferPrefetchOnHover { .. } => OpKind::DeferPrefetchOnHover,
            Self::DeferPrefetchOnImmediate => OpKind::DeferPrefetchOnImmediate,
            Self::DeferPrefetchOnTimer { .. } => OpKind::DeferPrefetchOnTimer,
            Self::DeferPrefetchOnNever => OpKind::DeferPrefetchOnNever,
            Self::DeferHydrateOnIdle { .. } => OpKind::DeferHydrateOnIdle,
            Self::DeferHydrateOnViewport { .. } => OpKind::DeferHydrateOnViewport,
            Self::DeferHydrateOnInteraction { .. } => OpKind::DeferHydrateOnInteraction,
            Self::DeferHydrateOnHover { .. } => OpKind::DeferHydrateOnHover,
            Self::DeferHydrateOnImmediate => OpKind::DeferHydrateOnImmediate,
            Self::DeferHydrateOnTimer { .. } => OpKind::DeferHydrateOnTimer,
            Self::DeferHydrateNever => OpKind::DeferHydrateNever,
            Self::ControlCreate { .. } => OpKind::ControlCreate,
            Self::DisableBindings => OpKind::DisableBindings,
            Self::EnableBindings => OpKind::EnableBindings,
            Self::DeclareLet { .. } => OpKind::DeclareLet,
            Self::AnimateEnter { .. } => OpKind::AnimateEnter,
            Self::AnimateLeave { .. } => OpKind::AnimateLeave,
            Self::AnimateEnterListener { .. } => OpKind::AnimateEnterListener,
            Self::AnimateLeaveListener { .. } => OpKind::AnimateLeaveListener,
            Self::Namespace(_) => OpKind::Namespace,
            Self::ForeignComponent { .. } => OpKind::ForeignComponent,
            Self::SourceLocation { .. } => OpKind::SourceLocation,
            Self::I18nStart { .. } => OpKind::I18nStart,
            Self::I18nEnd { .. } => OpKind::I18nEnd,
            Self::I18n { .. } => OpKind::I18n,
            Self::I18nAttributes { .. } => OpKind::I18nAttributes,
            Self::I18nContext { .. } => OpKind::I18nContext,
            Self::I18nMessage(_) => OpKind::I18nMessage,
            Self::IcuStart { .. } => OpKind::IcuStart,
            Self::IcuEnd { .. } => OpKind::IcuEnd,
            Self::IcuPlaceholder { .. } => OpKind::IcuPlaceholder,
            Self::ExtractedAttribute(_) => OpKind::ExtractedAttribute,
            Self::Statement(_) => OpKind::Statement,
            Self::Variable(_) => OpKind::Variable,
        }
    }

    pub fn xref(&self) -> Option<XrefId> {
        match self {
            Self::ElementStart { xref, .. }
            | Self::Element { xref, .. }
            | Self::ElementEnd { xref, .. }
            | Self::ContainerStart { xref, .. }
            | Self::Container { xref, .. }
            | Self::ContainerEnd { xref, .. }
            | Self::Text { xref, .. }
            | Self::Projection { xref, .. }
            | Self::ConditionalCreate { xref, .. }
            | Self::ConditionalBranchCreate { xref, .. }
            | Self::BoundaryCreate { xref }
            | Self::RepeaterCreate { xref, .. }
            | Self::Pipe { xref, .. }
            | Self::DomTemplate { xref, .. }
            | Self::Defer { xref, .. }
            | Self::ControlCreate { target: xref, .. }
            | Self::ForeignComponent { xref, .. }
            | Self::I18nStart { xref, .. }
            | Self::I18nEnd { xref, .. }
            | Self::I18n { xref, .. }
            | Self::I18nAttributes { xref, .. }
            | Self::I18nContext { xref, .. }
            | Self::IcuStart { xref, .. }
            | Self::IcuEnd { xref }
            | Self::IcuPlaceholder { xref, .. }
            | Self::DeclareLet { xref, .. } => Some(*xref),
            Self::I18nMessage(data) => Some(data.xref),
            Self::Listener { target, .. }
            | Self::TwoWayListener { target, .. }
            | Self::AnimateEnter { target, .. }
            | Self::AnimateLeave { target, .. }
            | Self::AnimateEnterListener { target, .. }
            | Self::AnimateLeaveListener { target, .. } => Some(*target),
            Self::ProjectionDef { .. }
            | Self::DisableBindings
            | Self::EnableBindings
            | Self::EnableIncrementalHydrationRuntime
            | Self::DeferOnIdle { .. }
            | Self::DeferOnViewport { .. }
            | Self::DeferOnInteraction { .. }
            | Self::DeferOnHover { .. }
            | Self::DeferOnImmediate
            | Self::DeferOnTimer { .. }
            | Self::DeferPrefetchOnIdle { .. }
            | Self::DeferPrefetchOnViewport { .. }
            | Self::DeferPrefetchOnInteraction { .. }
            | Self::DeferPrefetchOnHover { .. }
            | Self::DeferPrefetchOnImmediate
            | Self::DeferPrefetchOnTimer { .. }
            | Self::DeferHydrateOnIdle { .. }
            | Self::DeferHydrateOnViewport { .. }
            | Self::DeferHydrateOnInteraction { .. }
            | Self::DeferHydrateOnHover { .. }
            | Self::DeferHydrateOnImmediate
            | Self::DeferHydrateOnTimer { .. }
            | Self::DeferOnNever
            | Self::DeferPrefetchOnNever
            | Self::DeferHydrateNever
            | Self::Namespace(_)
            | Self::SourceLocation { .. }
            | Self::ExtractedAttribute(_)
            | Self::Statement(_)
            | Self::Variable(_) => None,
        }
    }
}

impl From<OutputStmt> for CreateOp {
    fn from(stmt: OutputStmt) -> Self {
        Self::Statement(stmt)
    }
}

impl TryFrom<CreateOp> for OutputStmt {
    type Error = CreateOp;

    fn try_from(op: CreateOp) -> Result<Self, Self::Error> {
        match op {
            CreateOp::Statement(stmt) => Ok(stmt),
            other => Err(other),
        }
    }
}

/// Operations executed during the update (change detection) phase of a view.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum UpdateOp {
    /// A binding not yet transformed into a particular type of binding (upstream `BindingOp`).
    Binding(Box<BindingOp>),
    Property {
        target: XrefId,
        name: String,
        expression: OutputExpr,
        /// Whether this property is an animation trigger (upstream `PropertyOp.bindingKind`).
        binding_kind: BindingKind,
        /// The security contexts of the binding (upstream `securityContext`: the binding
        /// parser's single context for a template binding, every possible one for a host
        /// binding), from which `resolve_sanitizers` picks the sanitizer.
        security_context: Vec<SecurityContext>,
        sanitizer: Option<OutputExpr>,
        is_structural_template_attribute: bool,
        /// The kind of template targeted by the binding, or `None` if it targets an element.
        template_kind: Option<TemplateKind>,
        i18n_context: Option<XrefId>,
        i18n_message: Option<Arc<Message>>,
        source_span: SourceSpan,
    },
    DomProperty {
        target: XrefId,
        name: String,
        expression: OutputExpr,
        binding_kind: BindingKind,
        i18n_context: Option<XrefId>,
        security_context: Vec<SecurityContext>,
        sanitizer: Option<OutputExpr>,
        source_span: SourceSpan,
    },
    Attribute {
        target: XrefId,
        name: String,
        expression: OutputExpr,
        security_context: Vec<SecurityContext>,
        sanitizer: Option<OutputExpr>,
        namespace: Option<String>,
        /// Whether the binding is a text attribute (e.g. `some-attr="some-value"`).
        is_text_attribute: bool,
        is_structural_template_attribute: bool,
        template_kind: Option<TemplateKind>,
        i18n_context: Option<XrefId>,
        i18n_message: Option<Arc<Message>>,
        source_span: SourceSpan,
    },
    TwoWayProperty {
        target: XrefId,
        name: String,
        expression: OutputExpr,
        security_context: Vec<SecurityContext>,
        sanitizer: Option<OutputExpr>,
        is_structural_template_attribute: bool,
        template_kind: Option<TemplateKind>,
        i18n_context: Option<XrefId>,
        i18n_message: Option<Arc<Message>>,
        source_span: SourceSpan,
    },
    /// An `animate.enter` / `animate.leave` binding, turned into an animation create op by
    /// `convert_animations` (upstream `AnimationBindingOp`).
    AnimationBinding {
        target: XrefId,
        name: String,
        expression: OutputExpr,
        animation_binding_kind: AnimationBindingKind,
        source_span: SourceSpan,
    },
    Control {
        target: XrefId,
        source_span: SourceSpan,
    },
    InterpolateText {
        target: XrefId,
        strings: Vec<String>,
        expressions: Vec<OutputExpr>,
        /// i18n placeholder names for each expression, if the text is inside an i18n block.
        i18n_placeholders: Vec<String>,
        source_span: SourceSpan,
    },
    /// Selects the branch of an `@if` or `@switch` to render (upstream `ConditionalOp`).
    Conditional {
        /// The first branch's create op.
        target: XrefId,
        /// The `@switch` value tested against each case, if any.
        test: Option<OutputExpr>,
        /// The branches, in source order; consumed by `generate_conditional_expressions`.
        conditions: Vec<ConditionalCase>,
        /// The slot-selecting expression built by `generate_conditional_expressions`.
        processed: Option<OutputExpr>,
        /// The value of an aliased `@if` condition, passed as the branch's context.
        context_value: Option<OutputExpr>,
        source_span: SourceSpan,
    },
    /// Selects the view an `@boundary` renders (`ɵɵboundaryUpdate`).
    Boundary {
        /// The `BoundaryCreate` op.
        target: XrefId,
        /// The primary view.
        primary: XrefId,
        /// The `@error` branches, in source order.
        conditions: Vec<BoundaryErrorCondition>,
        /// The slot-selecting expression built by `generate_boundary_conditions`.
        processed_expr: Option<OutputExpr>,
    },
    Repeater {
        target: XrefId,
        collection: OutputExpr,
        source_span: SourceSpan,
    },
    StyleMap {
        target: XrefId,
        expression: OutputExpr,
        source_span: SourceSpan,
    },
    ClassMap {
        target: XrefId,
        expression: OutputExpr,
        source_span: SourceSpan,
    },
    StyleProp {
        target: XrefId,
        prop: String,
        expression: OutputExpr,
        unit: Option<String>,
        source_span: SourceSpan,
    },
    ClassProp {
        target: XrefId,
        class_name: String,
        expression: OutputExpr,
        source_span: SourceSpan,
    },
    DeferWhen {
        target: XrefId,
        expr: OutputExpr,
        source_span: SourceSpan,
    },
    DeferPrefetchWhen {
        target: XrefId,
        expr: OutputExpr,
        source_span: SourceSpan,
    },
    DeferHydrateWhen {
        target: XrefId,
        expr: OutputExpr,
        source_span: SourceSpan,
    },
    StoreLet {
        target: XrefId,
        declared_name: String,
        value: OutputExpr,
        source_span: SourceSpan,
    },
    Advance {
        delta: usize,
        source_span: SourceSpan,
    },
    /// An expression in an i18n message (`I18nExpressionOp`).
    I18nExpression {
        /// The i18n context this expression belongs to.
        context: XrefId,
        /// The xref of the op this expression depends on for slot context.
        target: XrefId,
        /// The i18n block (or i18n attributes op) this expression belongs to.
        i18n_owner: XrefId,
        expression: OutputExpr,
        /// The ICU placeholder op this expression contributes to, if any.
        icu_placeholder: Option<XrefId>,
        /// The i18n placeholder name associated with this expression, if any.
        i18n_placeholder: Option<String>,
        resolution_time: I18nParamResolutionTime,
        usage: I18nExpressionFor,
        /// For attribute usages, the name of the bound attribute.
        name: String,
        source_span: SourceSpan,
    },
    I18nApply {
        target: XrefId,
        source_span: SourceSpan,
    },
    Statement(OutputStmt),
    /// Declares a semantic variable (upstream `VariableOp` in an update list).
    Variable(VariableOp),
}

/// Upstream `BindingOp`: a binding of an element or template as ingested, before the
/// specialization phases turn it into a particular kind of binding op.
#[derive(Debug, Clone, PartialEq)]
pub struct BindingOp {
    /// Reference to the element on which the property is bound.
    pub target: XrefId,
    /// The kind of binding represented by this op.
    pub binding_kind: BindingKind,
    /// The name of this binding.
    pub name: String,
    /// Expression which is bound to the property.
    pub expression: OutputExpr,
    /// The unit of the bound value.
    pub unit: Option<String>,
    /// The security context of the binding.
    pub security_context: Vec<SecurityContext>,
    /// Whether the binding is a TextAttribute (e.g. `some-attr="some-value"`).
    pub is_text_attribute: bool,
    pub is_structural_template_attribute: bool,
    /// Whether this binding is on a structural template.
    pub template_kind: Option<TemplateKind>,
    pub i18n_context: Option<XrefId>,
    pub i18n_message: Option<Arc<Message>>,
    pub source_span: SourceSpan,
}

impl BindingOp {
    /// Upstream `createBindingOp`.
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        target: XrefId,
        kind: BindingKind,
        name: impl Into<String>,
        expression: OutputExpr,
        unit: Option<String>,
        security_context: Vec<SecurityContext>,
        is_text_attribute: bool,
        is_structural_template_attribute: bool,
        template_kind: Option<TemplateKind>,
        i18n_message: Option<Arc<Message>>,
    ) -> UpdateOp {
        Self::create_with_span(
            target,
            kind,
            name,
            expression,
            unit,
            security_context,
            is_text_attribute,
            is_structural_template_attribute,
            template_kind,
            i18n_message,
            SourceSpan::NONE,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_with_span(
        target: XrefId,
        kind: BindingKind,
        name: impl Into<String>,
        expression: OutputExpr,
        unit: Option<String>,
        security_context: Vec<SecurityContext>,
        is_text_attribute: bool,
        is_structural_template_attribute: bool,
        template_kind: Option<TemplateKind>,
        i18n_message: Option<Arc<Message>>,
        source_span: SourceSpan,
    ) -> UpdateOp {
        UpdateOp::Binding(Box::new(Self {
            target,
            binding_kind: kind,
            name: name.into(),
            expression,
            unit,
            security_context,
            is_text_attribute,
            is_structural_template_attribute,
            template_kind,
            i18n_context: None,
            i18n_message,
            source_span,
        }))
    }
}

impl UpdateOp {
    pub fn property(target: XrefId, name: impl Into<String>, expression: OutputExpr) -> Self {
        Self::Property {
            target,
            name: name.into(),
            expression,
            binding_kind: BindingKind::Property,
            security_context: Vec::new(),
            sanitizer: None,
            is_structural_template_attribute: false,
            template_kind: None,
            i18n_context: None,
            i18n_message: None,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn dom_property(
        target: XrefId,
        name: impl Into<String>,
        expression: OutputExpr,
        sanitizer: Option<OutputExpr>,
    ) -> Self {
        Self::DomProperty {
            target,
            name: name.into(),
            expression,
            binding_kind: BindingKind::Property,
            i18n_context: None,
            security_context: Vec::new(),
            sanitizer,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn attribute(
        target: XrefId,
        name: impl Into<String>,
        expression: OutputExpr,
        sanitizer: Option<OutputExpr>,
        namespace: Option<String>,
    ) -> Self {
        Self::Attribute {
            target,
            name: name.into(),
            expression,
            security_context: Vec::new(),
            sanitizer,
            namespace,
            is_text_attribute: false,
            is_structural_template_attribute: false,
            template_kind: None,
            i18n_context: None,
            i18n_message: None,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn two_way_property(
        target: XrefId,
        name: impl Into<String>,
        expression: OutputExpr,
    ) -> Self {
        Self::TwoWayProperty {
            target,
            name: name.into(),
            expression,
            security_context: Vec::new(),
            sanitizer: None,
            is_structural_template_attribute: false,
            template_kind: None,
            i18n_context: None,
            i18n_message: None,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn control(target: XrefId) -> Self {
        Self::Control {
            target,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn store_let(target: XrefId, declared_name: impl Into<String>, value: OutputExpr) -> Self {
        Self::StoreLet {
            target,
            declared_name: declared_name.into(),
            value,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn interpolate_text(
        target: XrefId,
        strings: Vec<String>,
        expressions: Vec<OutputExpr>,
    ) -> Self {
        Self::InterpolateText {
            target,
            strings,
            expressions,
            i18n_placeholders: Vec::new(),
            source_span: SourceSpan::NONE,
        }
    }

    pub fn advance(delta: usize) -> Self {
        Self::Advance {
            delta,
            source_span: SourceSpan::NONE,
        }
    }

    pub fn source_span(&self) -> SourceSpan {
        match self {
            Self::Binding(b) => b.source_span.clone(),
            Self::Property { source_span, .. }
            | Self::DomProperty { source_span, .. }
            | Self::Attribute { source_span, .. }
            | Self::TwoWayProperty { source_span, .. }
            | Self::AnimationBinding { source_span, .. }
            | Self::Control { source_span, .. }
            | Self::InterpolateText { source_span, .. }
            | Self::Conditional { source_span, .. }
            | Self::Repeater { source_span, .. }
            | Self::StyleMap { source_span, .. }
            | Self::ClassMap { source_span, .. }
            | Self::StyleProp { source_span, .. }
            | Self::ClassProp { source_span, .. }
            | Self::DeferWhen { source_span, .. }
            | Self::DeferPrefetchWhen { source_span, .. }
            | Self::DeferHydrateWhen { source_span, .. }
            | Self::StoreLet { source_span, .. }
            | Self::Advance { source_span, .. }
            | Self::I18nExpression { source_span, .. }
            | Self::I18nApply { source_span, .. } => source_span.clone(),
            Self::Boundary { .. } | Self::Statement(_) | Self::Variable(_) => SourceSpan::NONE,
        }
    }

    pub fn statement(stmt: OutputStmt) -> Self {
        Self::Statement(stmt)
    }

    pub fn kind(&self) -> OpKind {
        match self {
            Self::Binding(_) => OpKind::Binding,
            Self::AnimationBinding { .. } => OpKind::AnimationBinding,
            Self::Property { .. } => OpKind::Property,
            Self::DomProperty { .. } => OpKind::DomProperty,
            Self::Attribute { .. } => OpKind::Attribute,
            Self::TwoWayProperty { .. } => OpKind::TwoWayProperty,
            Self::Control { .. } => OpKind::Control,
            Self::InterpolateText { .. } => OpKind::InterpolateText,
            Self::Conditional { .. } => OpKind::Conditional,
            Self::Boundary { .. } => OpKind::Boundary,
            Self::Repeater { .. } => OpKind::Repeater,
            Self::StyleMap { .. } => OpKind::StyleMap,
            Self::ClassMap { .. } => OpKind::ClassMap,
            Self::StyleProp { .. } => OpKind::StyleProp,
            Self::ClassProp { .. } => OpKind::ClassProp,
            Self::DeferWhen { .. } => OpKind::DeferWhen,
            Self::DeferPrefetchWhen { .. } => OpKind::DeferPrefetchWhen,
            Self::DeferHydrateWhen { .. } => OpKind::DeferHydrateWhen,
            Self::StoreLet { .. } => OpKind::StoreLet,
            Self::Advance { .. } => OpKind::Advance,
            Self::I18nExpression { .. } => OpKind::I18nExpression,
            Self::I18nApply { .. } => OpKind::I18nApply,
            Self::Statement(_) => OpKind::Statement,
            Self::Variable(_) => OpKind::Variable,
        }
    }

    pub fn target(&self) -> Option<XrefId> {
        match self {
            Self::Property { target, .. }
            | Self::DomProperty { target, .. }
            | Self::Attribute { target, .. }
            | Self::TwoWayProperty { target, .. }
            | Self::Control { target, .. }
            | Self::InterpolateText { target, .. }
            | Self::Conditional { target, .. }
            | Self::Boundary { target, .. }
            | Self::Repeater { target, .. }
            | Self::StyleMap { target, .. }
            | Self::ClassMap { target, .. }
            | Self::StyleProp { target, .. }
            | Self::ClassProp { target, .. }
            | Self::DeferWhen { target, .. }
            | Self::DeferPrefetchWhen { target, .. }
            | Self::DeferHydrateWhen { target, .. }
            | Self::I18nExpression { target, .. }
            | Self::I18nApply { target, .. }
            | Self::StoreLet { target, .. }
            | Self::AnimationBinding { target, .. } => Some(*target),
            Self::Binding(binding) => Some(binding.target),
            Self::Advance { .. } | Self::Statement(_) | Self::Variable(_) => None,
        }
    }
}

impl From<OutputStmt> for UpdateOp {
    fn from(stmt: OutputStmt) -> Self {
        Self::Statement(stmt)
    }
}

impl TryFrom<UpdateOp> for OutputStmt {
    type Error = UpdateOp;

    fn try_from(op: UpdateOp) -> Result<Self, Self::Error> {
        match op {
            UpdateOp::Statement(stmt) => Ok(stmt),
            other => Err(other),
        }
    }
}
