//! Template compilation jobs and compilation units.

use std::collections::{BTreeMap, HashMap};

use crate::ir::{
    transform_expressions_in_op_list, visit_expressions_in_op_list, CreateOp, ExpressionTransform,
    ExpressionVisitor, IrOp, OpArena, UpdateOp, VisitorContextFlag, XrefId,
};
use crate::output::{ConstantPool, IrArrowFunction, OutputExpr, OutputStmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ViewKind {
    #[default]
    Root,
    Conditional,
    Case,
    For,
    ForEmpty,
    Defer,
    DeferLoading,
    DeferPlaceholder,
    DeferError,
    /// Primary content of an `@boundary` block.
    BoundaryPrimary,
    /// An `@error` block of an `@boundary`.
    BoundaryError,
    ProjectionFallback,
    Template,
}

/// Compilation unit representing an individual template or embedded view function.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewCompilationUnit {
    /// Cross-reference ID identifying this view.
    pub xref: XrefId,
    /// Parent view's xref ID, or `None` if this is the root view.
    pub parent: Option<XrefId>,
    /// Kind of view (root, conditional branch, repeater, etc.)
    pub view_kind: ViewKind,
    /// HTML tag name associated with this view (e.g. "ng-template"), if any.
    pub tag_name: Option<String>,
    /// Declaration slot in parent view assigned to this embedded view, if any.
    pub parent_slot: Option<usize>,
    /// Creation mode IR operations for this view.
    pub create: OpArena<CreateOp>,
    /// Update mode IR operations for this view.
    pub update: OpArena<UpdateOp>,
    /// Number of declaration slots consumed by this view.
    pub decls: usize,
    /// Number of variable slots consumed by this view.
    pub vars: usize,
    /// Name of the generated JavaScript template function, if assigned.
    pub fn_name: Option<String>,
    /// Assigned declaration slot indices keyed by XrefId.
    pub slots: HashMap<XrefId, usize>,
    /// Map of declared variables available within this view to the property on the context
    /// object which they alias (upstream `ViewCompilationUnit.contextVariables`, an insertion
    /// ordered map).
    pub context_variables: Vec<(String, ContextVariableValue)>,
    /// Aliases available within this view: variables whose expression is inlined at every
    /// location they are used (upstream `ViewCompilationUnit.aliases`).
    pub aliases: Vec<crate::ir::SemanticVariableId>,
}

impl ViewCompilationUnit {
    pub fn new(xref: XrefId, parent: Option<XrefId>, view_kind: ViewKind) -> Self {
        Self {
            xref,
            parent,
            view_kind,
            tag_name: None,
            parent_slot: None,
            create: OpArena::new(),
            update: OpArena::new(),
            decls: 0,
            vars: 0,
            fn_name: None,
            slots: HashMap::new(),
            context_variables: Vec::new(),
            aliases: Vec::new(),
        }
    }

    /// Retrieve the slot index assigned to the given `XrefId`, if any.
    pub fn slot(&self, xref: XrefId) -> Option<usize> {
        self.slots.get(&xref).copied()
    }

    /// The arrow functions extracted in this unit, in the order they were generated (upstream
    /// `CompilationUnit.functions`).
    pub fn functions(&self) -> Vec<&IrArrowFunction> {
        let mut functions = Vec::new();
        for op in self.create.iter() {
            op.visit_expressions(
                &mut |expr, _| {
                    if let OutputExpr::IrArrowFunction(func) = expr {
                        functions.push(&**func);
                    }
                },
                VisitorContextFlag::NONE,
            );
        }
        for op in self.update.iter() {
            op.visit_expressions(
                &mut |expr, _| {
                    if let OutputExpr::IrArrowFunction(func) = expr {
                        functions.push(&**func);
                    }
                },
                VisitorContextFlag::NONE,
            );
        }
        functions.sort_by_key(|func| func.index);
        functions.dedup_by_key(|func| func.index);
        functions
    }

    /// Applies `f` to each extracted arrow function of this unit, in the order they were
    /// generated (upstream `for (const expr of unit.functions)`).
    pub fn for_each_function_mut(&mut self, mut f: impl FnMut(&mut IrArrowFunction)) {
        let mut indices: Vec<usize> = self.functions().iter().map(|func| func.index).collect();
        indices.dedup();
        for index in indices {
            let mut updated_ops: Option<OpArena<UpdateOp>> = None;
            let mut apply = |expr: OutputExpr, _flags: VisitorContextFlag| -> OutputExpr {
                let OutputExpr::IrArrowFunction(mut func) = expr else {
                    return expr;
                };
                if func.index == index {
                    if let Some(synced) = &updated_ops {
                        func.ops = synced.clone();
                    } else {
                        f(&mut func);
                        updated_ops = Some(func.ops.clone());
                    }
                }
                OutputExpr::IrArrowFunction(func)
            };
            self.create.for_each_mut(|_, op| {
                op.transform_expressions(&mut apply, VisitorContextFlag::NONE)
            });
            self.update.for_each_mut(|_, op| {
                op.transform_expressions(&mut apply, VisitorContextFlag::NONE)
            });
        }
    }

    /// Transforms the expressions of every op of this unit, visiting ops in the order of upstream
    /// `CompilationUnit.ops()`: the ops of the unit's functions, then each create op followed by
    /// its handler or `track` ops, then the update ops. As upstream, nested ops are visited both
    /// on their own and as part of the op that contains them.
    pub fn transform_ops(
        &mut self,
        transform: &mut ExpressionTransform<'_>,
        flags: VisitorContextFlag,
    ) {
        self.for_each_function_mut(|func| {
            transform_expressions_in_op_list(&mut func.ops, transform, flags)
        });
        self.create.for_each_mut(|_, op| {
            op.transform_expressions(transform, flags);
            if let Some(nested) = op.nested_ops_mut() {
                transform_expressions_in_op_list(nested, transform, flags);
            }
        });
        transform_expressions_in_op_list(&mut self.update, transform, flags);
    }

    /// Visits the expressions of every op of this unit, in the order of [`Self::transform_ops`].
    pub fn visit_ops<'e>(
        &'e self,
        visitor: &mut ExpressionVisitor<'_, 'e>,
        flags: VisitorContextFlag,
    ) {
        for func in self.functions() {
            visit_expressions_in_op_list(&func.ops, visitor, flags);
        }
        for op in self.create.iter() {
            op.visit_expressions(visitor, flags);
            if let Some(nested) = op.nested_ops() {
                visit_expressions_in_op_list(nested, visitor, flags);
            }
        }
        visit_expressions_in_op_list(&self.update, visitor, flags);
    }

    /// Sets a context variable, keeping the position of an existing entry (upstream
    /// `Map.prototype.set`).
    pub fn set_context_variable(&mut self, name: impl Into<String>, value: ContextVariableValue) {
        let name = name.into();
        if let Some(entry) = self.context_variables.iter_mut().find(|(n, _)| *n == name) {
            entry.1 = value;
        } else {
            self.context_variables.push((name, value));
        }
    }
}

/// The value a context variable reads from its view's context (upstream `string | number`
/// values of `contextVariables`, with `CTX_REF` for the context itself).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextVariableValue {
    /// The context object itself (upstream `ir.CTX_REF`).
    CtxRef,
    /// A property of the context object.
    Property(String),
    /// An element of the context array (for render-prop blocks of foreign components).
    Index(usize),
}

/// The kind of compilation a job performs (upstream `CompilationJobKind`), which selects the
/// phases run against it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompilationJobKind {
    /// A component template (upstream `ComponentCompilationJob`).
    #[default]
    Tmpl,
    /// The host bindings of a directive or component (upstream `HostBindingCompilationJob`).
    /// Such a job has only its root unit, which stands for the host element.
    Host,
}

/// Upstream `R3ComponentDeferMetadata`: how the dependencies of a component's `@defer` blocks are
/// emitted.
#[derive(Debug, Clone, PartialEq)]
pub enum DeferMetadata {
    /// `DeferBlockDepsEmitMode.PerBlock`: each block's dependency function (upstream's `blocks`
    /// map). Blocks are identified by their source span, as upstream identifies them by object.
    PerBlock {
        blocks: Vec<(oxc_span::Span, Option<OutputExpr>)>,
    },
    /// `DeferBlockDepsEmitMode.PerComponent`: one function loading every deferrable dependency.
    PerComponent { dependencies_fn: Option<OutputExpr> },
}

/// The key a `@defer` block has in [`DeferMetadata::PerBlock`]: the offsets of its source span.
/// Upstream keys its `blocks` map by the `t.DeferredBlock` object itself; every block of a
/// template has its own source span.
pub fn defer_block_key(block: &ng_template_parser::r3_ast::DeferredBlock) -> oxc_span::Span {
    oxc_span::Span::new(
        block.source_span.start.offset as u32,
        block.source_span.end.offset as u32,
    )
}

impl Default for DeferMetadata {
    fn default() -> Self {
        Self::PerBlock { blocks: Vec::new() }
    }
}

/// Compilation-in-progress for an entire Angular component template, or (with
/// [`CompilationJobKind::Host`]) for the host bindings of a directive or component.
#[derive(Debug, Clone)]
pub struct ComponentCompilationJob {
    /// Which kind of compilation this job performs.
    pub kind: CompilationJobKind,
    /// Name of the component class being compiled (e.g. `AppComponent`).
    pub component_name: String,
    /// Constant pool shared across templates.
    pub pool: ConstantPool,
    /// Function name suffix (default: `"Template"`).
    pub fn_suffix: String,
    /// The root view compilation unit representing the main template.
    pub root: ViewCompilationUnit,
    /// Embedded views (e.g. `ng-template`, structural directives) keyed by xref ID.
    pub views: BTreeMap<XrefId, ViewCompilationUnit>,
    /// Component-level constant expressions (e.g. consts array).
    pub consts: Vec<OutputExpr>,
    /// Expression for ngContentSelectors (e.g. `_c1` or `_c0`), if component has content projection.
    pub ng_content_selectors: Option<OutputExpr>,
    /// Raw string selectors (e.g. `["title", "*"]`), if component has content projection.
    pub ng_content_selectors_raw: Option<Vec<String>>,
    /// Whether legacy optional chaining is enabled.
    pub legacy_optional_chaining: bool,
    /// Whether this component has directive dependencies (if false, compiled in DomOnly mode).
    pub has_directive_dependencies: bool,
    /// How the dependencies of `@defer` blocks are emitted (upstream `deferMeta`).
    pub defer_meta: DeferMetadata,
    /// The component-wide dependency function, under `DeferMetadata::PerComponent` (upstream
    /// `allDeferrableDepsFn`).
    pub all_deferrable_deps_fn: Option<OutputExpr>,
    /// Content projection selectors in template AST depth-first traversal order.
    pub content_selectors: Vec<String>,
    /// Foreign component names (e.g. `["FancyButton"]`).
    pub foreign_component_names: Vec<String>,
    /// The foreign component registry (upstream's `foreignMatcher` over `foreignImports`): each
    /// name with the component expression added as a const when an element of that name is
    /// ingested. A later entry with the same name replaces an earlier one.
    pub foreign_components: Vec<(String, OutputExpr)>,
    /// Where the template's text lives, when template source locations are enabled
    /// (upstream's `enableDebugLocations` together with a non-null `relativeTemplatePath`).
    pub debug_locations: Option<DebugLocationSource>,
    /// Template source path (`relativeContextFilePath`), used by i18n.
    pub template_path: Option<String>,
    /// Byte offset in the template's file of each element's start tag, per element XrefId
    /// (the `startSourceSpan.start` of upstream's element ops).
    pub source_locations: HashMap<XrefId, usize>,
    /// Statements initializing consts closure (e.g. i18n messages), if non-empty.
    pub consts_initializers: Vec<OutputStmt>,
    /// i18n placeholders (the `i18nPlaceholder` of Angular's ops) of elements, projections and
    /// views located inside i18n blocks, keyed by the element/projection xref or the view xref.
    pub i18n_placeholders: HashMap<XrefId, crate::ir::I18nPlaceholderRef>,
    /// Whether to use external message IDs in closure variable names.
    pub i18n_use_external_ids: bool,
    /// Whether to emit legacy SHA-1 message IDs in `$localize` strings.
    pub enable_i18n_legacy_message_id_format: bool,
    /// Whether whitespace preservation is enabled.
    pub preserve_whitespaces: bool,
    /// Host jobs only: the serialized `hostAttrs` array (upstream `job.root.attributes`), set
    /// when constants are collected.
    pub host_attrs: Option<OutputExpr>,
    /// The semantic variables declared by the job's variable ops.
    pub variables: crate::ir::SemanticVariables,
    /// Allocator of the job's cross-reference ids (upstream `CompilationJob.nextXrefId`). A
    /// separate field, so that phases can allocate ids while units are borrowed.
    pub xref_ids: XrefIdAllocator,
    /// Fatal compilation errors collected during ingest or transformation phases (mirrors
    /// upstream `throw new Error(...)` without trapping WASM via `panic!`).
    pub errors: Vec<String>,
}

/// Allocates the unique `XrefId`s of a compilation job.
#[derive(Debug, Clone)]
pub struct XrefIdAllocator {
    next: u32,
}

impl XrefIdAllocator {
    /// Generate a new unique `XrefId` (upstream `CompilationJob.allocateXrefId`).
    pub fn allocate(&mut self) -> XrefId {
        let id = XrefId(self.next);
        self.next += 1;
        id
    }
}

/// The file a template's text lives in, for `ɵɵattachSourceLocations`. The template's parse spans
/// are offsets into that file (an inline template is lexed in place in the component's `.ts`
/// file, an external one in its own resource); this records what is needed to turn an offset
/// into an upstream `ParseLocation`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugLocationSource {
    /// Project-relative path of the file (upstream `relativeTemplatePath`).
    pub relative_template_path: String,
    /// The full text of that file.
    pub file_text: String,
}

impl DebugLocationSource {
    /// The `(offset, line, column)` of a byte offset in the template's file, as an upstream
    /// `ParseLocation`: zero-based, in UTF-16 code units, with lines split on `\n`.
    pub fn location(&self, file_offset: usize) -> Option<(usize, usize, usize)> {
        let prefix = self.file_text.get(..file_offset)?;
        let line_start = prefix.rfind('\n').map_or(0, |i| i + 1);
        let offset = prefix.encode_utf16().count();
        let line = prefix.bytes().filter(|&b| b == b'\n').count();
        let column = prefix[line_start..].encode_utf16().count();
        Some((offset, line, column))
    }
}

impl ComponentCompilationJob {
    pub fn new(component_name: impl Into<String>, pool: ConstantPool) -> Self {
        let root_xref = XrefId(0);
        let root = ViewCompilationUnit::new(root_xref, None, ViewKind::Root);
        Self {
            kind: CompilationJobKind::Tmpl,
            component_name: component_name.into(),
            pool,
            fn_suffix: "Template".to_string(),
            root,
            views: BTreeMap::new(),
            consts: Vec::new(),
            ng_content_selectors: None,
            ng_content_selectors_raw: None,
            legacy_optional_chaining: false,
            has_directive_dependencies: false,
            defer_meta: DeferMetadata::default(),
            all_deferrable_deps_fn: None,
            content_selectors: Vec::new(),
            foreign_component_names: Vec::new(),
            foreign_components: Vec::new(),
            debug_locations: None,
            template_path: None,
            source_locations: HashMap::new(),
            consts_initializers: Vec::new(),
            i18n_placeholders: HashMap::new(),
            i18n_use_external_ids: true,
            enable_i18n_legacy_message_id_format: false,
            preserve_whitespaces: false,
            host_attrs: None,
            variables: crate::ir::SemanticVariables::new(),
            xref_ids: XrefIdAllocator { next: 1 },
            errors: Vec::new(),
        }
    }

    /// Allocates a new unique `XrefId` within this job.
    pub fn allocate_xref_id(&mut self) -> XrefId {
        self.xref_ids.allocate()
    }

    /// Allocates a slot in the specified view compilation unit.
    pub fn allocate_slot(&mut self, unit_xref: XrefId) -> usize {
        let unit = self.get_view_mut(unit_xref).unwrap();
        let slot = unit.decls;
        unit.decls += 1;
        slot
    }

    /// Allocates an embedded view compilation unit with the given parent and kind.
    /// Returns the new view's `XrefId`.
    pub fn allocate_view(&mut self, parent: Option<XrefId>, view_kind: ViewKind) -> XrefId {
        let xref = self.allocate_xref_id();
        let view = ViewCompilationUnit::new(xref, parent, view_kind);
        self.views.insert(xref, view);
        xref
    }

    /// Retrieve a reference to a view by its `XrefId`.
    pub fn get_view(&self, xref: XrefId) -> Option<&ViewCompilationUnit> {
        if self.root.xref == xref {
            Some(&self.root)
        } else {
            self.views.get(&xref)
        }
    }

    /// Retrieve a mutable reference to a view by its `XrefId`.
    pub fn get_view_mut(&mut self, xref: XrefId) -> Option<&mut ViewCompilationUnit> {
        if self.root.xref == xref {
            Some(&mut self.root)
        } else {
            self.views.get_mut(&xref)
        }
    }

    /// Add a constant expression to the job's `consts` list, deduplicating equivalent expressions.
    /// Returns the index of the constant.
    pub fn add_const(&mut self, expr: OutputExpr) -> usize {
        for (i, existing) in self.consts.iter().enumerate() {
            if existing == &expr {
                return i;
            }
        }
        let idx = self.consts.len();
        self.consts.push(expr);
        idx
    }

    /// Iterates over all view compilation units in this job (root followed by embedded views).
    pub fn units(&self) -> impl Iterator<Item = &ViewCompilationUnit> {
        std::iter::once(&self.root).chain(self.views.values())
    }

    /// Iterates mutably over all view compilation units in this job.
    pub fn units_mut(&mut self) -> impl Iterator<Item = &mut ViewCompilationUnit> {
        std::iter::once(&mut self.root).chain(self.views.values_mut())
    }
}

/// An ongoing template compilation job.
#[derive(Debug, Clone)]
pub enum CompilationJob {
    Component(ComponentCompilationJob),
}

impl CompilationJob {
    pub fn new_component(component_name: impl Into<String>, pool: ConstantPool) -> Self {
        Self::Component(ComponentCompilationJob::new(component_name, pool))
    }

    pub fn component(&self) -> &ComponentCompilationJob {
        match self {
            Self::Component(job) => job,
        }
    }

    pub fn component_mut(&mut self) -> &mut ComponentCompilationJob {
        match self {
            Self::Component(job) => job,
        }
    }
}

impl From<ComponentCompilationJob> for CompilationJob {
    fn from(job: ComponentCompilationJob) -> Self {
        Self::Component(job)
    }
}

impl std::ops::Deref for CompilationJob {
    type Target = ComponentCompilationJob;

    fn deref(&self) -> &Self::Target {
        self.component()
    }
}

impl std::ops::DerefMut for CompilationJob {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.component_mut()
    }
}
