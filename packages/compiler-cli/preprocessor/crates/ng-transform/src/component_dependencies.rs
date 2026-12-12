//! A component's template dependencies and `@defer` dependency functions: a port of the
//! component branch of the TS pipeline's `processFile` (`src/processor.ts`), from the template
//! binding (`R3TargetBinder`) through `computeComponentDependencyMetadata`, over the wire
//! `ComponentMetadata` the analyzer projects for it.

use std::collections::HashSet;

use ng_analyze::{ClassMetadata, ComponentMetadata, DeclarationMetadata, ReferenceMetadata};
use ng_template_parser::r3_ast::{DeferredBlock, Node};
use ng_template_pipeline::output::OutputExpr;
use ng_template_pipeline::DeferMetadata;

use crate::defer::{
    compile_defer_resolver_function, deferred_dep_key, deferred_import_of, ImportsByBinding,
    R3DeferPerBlockDependency, R3DeferPerComponentDependency, R3DeferResolverFunctionMetadata,
};
use ng_template_parser::render3::view::t2_api::BoundTarget;

use crate::directive_meta::{bind_template, selector_binder, MinimalDirectiveMeta};
use crate::import_manager::ImportManager;
use crate::module::ref_to_expression;

/// Local bindings the components of a file reach only from inside a `@defer` block, and those
/// any component still needs eagerly: `processFile`'s `deferredOnlyNames`, `eagerlyBoundNames`,
/// `eagerlyReferencedNames`, and `eagerDependencyNames`, accumulated across every class and
/// reconciled once the loop ends (see [`DeferredImportState::finish`] and
/// `remove_deferred_imports`).
#[derive(Default)]
pub struct DeferredImportState {
    pub deferred_only_names: HashSet<String>,
    pub eagerly_bound_names: HashSet<String>,
    /// The subset of `eagerly_bound_names` that the *source* references eagerly, as opposed to
    /// names this compiler merely decided to emit as an eager dependency.
    pub eagerly_referenced_names: HashSet<String>,
    /// Locals a component names in `imports: [...]` without deferring them itself. Kept apart
    /// from `eagerly_bound_names` and folded in only after the loop: it is a fact about the
    /// file, and letting one class's entry steer a later class's per-component decisions would
    /// make the output depend on declaration order.
    pub eager_dependency_names: HashSet<String>,
}

impl DeferredImportState {
    /// The fold `processFile` runs after its class loop.
    pub fn finish(&mut self) {
        for local in std::mem::take(&mut self.eager_dependency_names) {
            self.deferred_only_names.remove(&local);
            self.eagerly_referenced_names.insert(local.clone());
            self.eagerly_bound_names.insert(local);
        }
    }
}

/// The `declarationType` of a `DeclarationMetadata`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeclarationType {
    Component,
    Directive,
    Pipe,
    NgModule,
    Other,
}

impl DeclarationType {
    fn of(declaration_type: &str) -> Self {
        match declaration_type {
            "component" => Self::Component,
            "directive" => Self::Directive,
            "pipe" => Self::Pipe,
            "ngmodule" => Self::NgModule,
            _ => Self::Other,
        }
    }
}

/// The fields of a `DeclarationMetadata` the component branch reads. The component's own
/// declaration (`metadataToDeclaration`) has no wire `DeclarationMetadata`, so declarations are
/// read into this view; they are compared by index, as the TS pipeline compares them by identity.
#[derive(Clone, Debug)]
struct Declaration {
    name: String,
    r#ref: ReferenceMetadata,
    declaration_type: DeclarationType,
    selector: Option<String>,
    pipe_name: Option<String>,
    export_as: Option<Vec<String>>,
    inputs: Vec<String>,
    outputs: Vec<String>,
    is_forward_ref: bool,
    cycle_prone: bool,
    is_explicitly_deferred: bool,
}

fn push_unique(list: &mut Vec<String>, value: String) {
    if !list.contains(&value) {
        list.push(value);
    }
}

impl Declaration {
    fn from_wire(decl: &DeclarationMetadata) -> Self {
        let mut inputs = Vec::new();
        let mut outputs = Vec::new();
        for f in decl.fields.iter().flatten() {
            if f.kind == "input" {
                if let Some(inp) = &f.input {
                    let public_name = inp
                        .alias
                        .as_deref()
                        .filter(|a| !a.is_empty())
                        .unwrap_or(&inp.name);
                    push_unique(&mut inputs, public_name.to_string());
                }
            } else if f.kind == "output" {
                if let Some(out) = &f.output {
                    let public_name = out
                        .alias
                        .as_deref()
                        .filter(|a| !a.is_empty())
                        .unwrap_or(&out.name);
                    push_unique(&mut outputs, public_name.to_string());
                }
            }
        }
        Self {
            name: decl.name.clone(),
            r#ref: decl.r#ref.clone(),
            declaration_type: DeclarationType::of(&decl.declaration_type),
            selector: decl.selector.clone(),
            pipe_name: decl.pipe_name.clone(),
            export_as: decl.export_as.clone(),
            inputs,
            outputs,
            is_forward_ref: decl.is_forward_ref,
            cycle_prone: decl.cycle_prone.unwrap_or(false),
            is_explicitly_deferred: decl.is_explicitly_deferred,
        }
    }

    /// `metadataToDeclaration(component, classMeta, 'component', ...)`.
    fn for_component(component: &ComponentMetadata, class: &ClassMetadata, name: &str) -> Self {
        let mut inputs = Vec::new();
        for inp in &class.inputs {
            let public_name = inp
                .alias
                .as_deref()
                .filter(|a| !a.is_empty())
                .unwrap_or(&inp.name);
            push_unique(&mut inputs, public_name.to_string());
        }
        let mut outputs = Vec::new();
        for out in &class.outputs {
            let public_name = out
                .alias
                .as_deref()
                .filter(|a| !a.is_empty())
                .unwrap_or(&out.name);
            push_unique(&mut outputs, public_name.to_string());
        }
        Self {
            name: name.to_string(),
            r#ref: class.r#ref.clone().unwrap_or(ReferenceMetadata {
                consumer_import: None,
                typecheck_import: None,
                local_alias: Some(name.to_string()),
                invalid_reason: None,
            }),
            declaration_type: DeclarationType::Component,
            selector: component.selector.clone().filter(|s| !s.is_empty()),
            pipe_name: None,
            export_as: component.export_as.clone(),
            inputs,
            outputs,
            is_forward_ref: false,
            cycle_prone: false,
            is_explicitly_deferred: false,
        }
    }

    fn is_pipe(&self) -> bool {
        self.declaration_type == DeclarationType::Pipe
    }
}

/// Partial-mode template dependency entry (`R3TemplateDependencyMetadata`).
#[derive(Clone, Debug)]
pub enum PartialTemplateDependency {
    Directive {
        r#ref: ReferenceMetadata,
        selector: String,
        inputs: Vec<String>,
        outputs: Vec<String>,
        export_as: Vec<String>,
        is_component: bool,
    },
    Pipe {
        r#ref: ReferenceMetadata,
        name: String,
    },
    NgModule {
        r#ref: ReferenceMetadata,
    },
}

/// Upstream `DeclarationListEmitMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationListEmitMode {
    Direct,
    Closure,
    RuntimeResolved,
}

/// What the component branch computes for the component definition.
pub struct ComponentDependencies {
    /// The `dependencies` field of the full definition, if any.
    pub dependencies: Option<OutputExpr>,
    /// The `dependencies` field of the partial `ɵɵngDeclareComponent` definition, if any.
    pub partial_dependencies: Option<OutputExpr>,
    /// `R3ComponentMetadata.hasDirectiveDependencies`.
    pub has_directive_dependencies: bool,
    /// `R3ComponentMetadata.defer`.
    pub defer_meta: DeferMetadata,
    /// The deferrable dependencies `ɵsetClassMetadataAsync` loads (`perComponentDeferredDeps`).
    pub per_component_deferred_deps: Vec<R3DeferPerComponentDependency>,
}

/// The inputs of [`resolve_component_dependencies`].
pub struct ComponentDependencyContext<'a> {
    pub component: &'a ComponentMetadata,
    pub class: &'a ClassMetadata,
    pub class_name: &'a str,
    pub template_nodes: &'a [Node],
    /// The source text the metadata's spans point into.
    pub source_text: &'a str,
    /// The implicit signal `debugName` insertions `sliceGuarded` splices in
    /// (`signalDebugNameInsertionsBySource`).
    pub signal_debug_names: &'a [crate::module::SourceInsertion],
    /// The guards `sliceGuarded` inserts (`classMeta.laterDeclarationReferences`).
    pub guards: &'a [ng_analyze::SpanMetadata],
    /// `!ctx.optimize || !!ctx.emitDeclarationOnly`: the TS pipeline's `isLocalCompilation`.
    pub is_local_compilation: bool,
    /// `compilationMode === 'partial'`.
    pub is_partial: bool,
    /// `emitDeclarationOnly` with `_experimentalAllowEmitDeclarationOnly`: omits local-compilation
    /// side-effect imports (`processor.ts:1218`).
    pub emit_declaration_only: bool,
    /// Whether an NgModule in this compilation sets this component's scope remotely
    /// (`ctx.remoteScopedClasses`).
    pub is_remote_scoped: bool,
    /// `ctx.onlyExplicitDeferDependencyImports`.
    pub only_explicit_defer_dependency_imports: bool,
    /// `tcbConfig.usePoisonedData`: whether a poisoned component keeps its scope.
    pub use_poisoned_data: bool,
    /// `ctx.enableHmr`: every dependency in scope is kept, and none is deferred.
    pub enable_hmr: bool,
    /// All local bindings explicitly listed in `@Component.deferredImports` across standalone
    /// components in this file (`fileExplicitlyDeferredNames`).
    pub file_explicitly_deferred_names: &'a HashSet<String>,
}

/// The names a `deferredImports` entry contributes to a block's allow-list: the local alias of
/// an unresolved ref, or its typecheck symbol, plus the names of the resolved declarations.
// TODO(parity): as in the TS pipeline, this allow-list is matched by class name, so two
// same-named classes where only one is listed both pass the filter.
fn allowed_names<'r>(
    refs: impl IntoIterator<Item = &'r ReferenceMetadata>,
    resolved: impl IntoIterator<Item = &'r DeclarationMetadata>,
) -> HashSet<String> {
    let mut names: HashSet<String> = refs
        .into_iter()
        .filter_map(|r| {
            r.local_alias
                .clone()
                .filter(|alias| !alias.is_empty())
                .or_else(|| r.typecheck_import.as_ref().map(|i| i.symbol.clone()))
        })
        .collect();
    names.extend(resolved.into_iter().map(|d| d.name.clone()));
    names
}

/// The allow-list of the deferred dependencies of `block`: `None` when the component has no
/// `deferredImports` field and every dependency used only in a block may be deferred.
fn block_allowed_names(
    component: &ComponentMetadata,
    block: &DeferredBlock,
) -> Option<HashSet<String>> {
    if let Some(by_block) = &component.deferred_imports_by_block {
        let refs = block
            .defined_name
            .as_ref()
            .and_then(|name| by_block.get(name));
        let Some(refs) = refs else {
            return Some(HashSet::new());
        };
        let resolved = block.defined_name.as_ref().and_then(|name| {
            component
                .resolved_deferred_declarations_by_block
                .as_ref()
                .and_then(|m| m.get(name))
        });
        return Some(allowed_names(refs, resolved.into_iter().flatten()));
    }
    let refs = component.deferred_imports.as_ref()?;
    Some(allowed_names(
        refs,
        component.resolved_deferred_declarations.iter().flatten(),
    ))
}

/// Port of the component branch of `processFile` from "Filter declarations to only those used in
/// template" up to the `R3ComponentMetadata` fields it feeds: the template's dependencies, the
/// `@defer` dependency functions, `hasDirectiveDependencies`, and `computeComponentDependency
/// Metadata`'s emit mode.
pub fn resolve_component_dependencies(
    ctx: &ComponentDependencyContext<'_>,
    imports_by_binding: &ImportsByBinding<'_>,
    state: &mut DeferredImportState,
    imports: &mut ImportManager,
    sink: &mut crate::diagnostics::DiagnosticSink<'_>,
) -> ComponentDependencies {
    let component = ctx.component;
    let standalone = component.standalone;
    let is_local_compilation = ctx.is_local_compilation;

    // A component whose analysis failed compiles without its scope (`skipPoisonedScope`).
    let skip_poisoned_scope = component.is_poisoned && !ctx.use_poisoned_data;

    // 2. Filter declarations to only those used in template (optimize mode)
    let mut declarations: Vec<Declaration> = if skip_poisoned_scope {
        Vec::new()
    } else {
        component
            .resolved_declarations
            .iter()
            .flatten()
            .map(Declaration::from_wire)
            .collect()
    };

    let raw_imports = component.raw_imports_span.as_ref().map(|span| {
        crate::module::slice_guarded(ctx.source_text, span, ctx.guards, ctx.signal_debug_names)
    });
    let imports_factory = component.imports_factory_span.as_ref().map(|span| {
        crate::module::slice_guarded(ctx.source_text, span, ctx.guards, ctx.signal_debug_names)
    });
    // Calculated BEFORE adding the self-reference, so a self-reference alone doesn't trigger
    // "resolved mode" and wipe out rawImports.
    let has_unresolved_imports = !skip_poisoned_scope && raw_imports.is_some();

    // Evaluated before self-deduplication and template usage filtering, mirroring ngtsc's
    // `standaloneImportMayBeForwardDeclared`.
    let standalone_import_may_be_forward_declared =
        standalone && !skip_poisoned_scope && declarations.iter().any(|d| d.is_forward_ref);

    if standalone && !skip_poisoned_scope {
        declarations.retain(|d| {
            !(d.name == ctx.class_name
                && d.r#ref.local_alias.as_deref() == Some(ctx.class_name)
                && d.r#ref.consumer_import.is_none())
        });
        declarations.insert(
            0,
            Declaration::for_component(component, ctx.class, ctx.class_name),
        );
    }
    // `filteredDeclarations`, as indices into `declarations`.
    let mut filtered: Vec<usize> = (0..declarations.len()).collect();

    // Bind the template to find the used directives, pipes and defer blocks. Declarations are
    // tracked by identity: the binder returns the `MinimalDirectiveMeta`s registered with the
    // matcher, each of which records the index of its declaration.
    let metas: Vec<MinimalDirectiveMeta> = declarations
        .iter()
        .enumerate()
        .filter_map(|(index, decl)| {
            // A declaration without a selector is left out of the matcher, as ngtsc leaves out
            // a directive whose selector is `null`.
            let selector = decl.selector.as_deref().filter(|s| !s.is_empty())?;
            Some(MinimalDirectiveMeta::new(
                index,
                &decl.name,
                selector,
                decl.declaration_type == DeclarationType::Component,
                decl.export_as.as_deref(),
                &decl.r#ref,
                // `ref.key` only tells host directives apart, and none are registered here.
                None,
            ))
        })
        .collect();
    // Foreign components are matched as well, like ngtsc's resolve phase does.
    // https://github.com/angular/angular/blob/e3ac727/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L1926-L1929
    let binder = selector_binder(
        &metas,
        crate::directive_meta::create_foreign_component_matcher(
            ctx.component.foreign_imports.as_deref(),
        ),
    );
    let bound = bind_template(&binder, ctx.template_nodes);

    // Pipe name -> declaration, last one wins, in the order the names first appear (a `Map`).
    let mut pipe_name_to_decl: Vec<(String, usize)> = Vec::new();
    for (index, decl) in declarations.iter().enumerate() {
        let Some(pipe_name) = decl.pipe_name.as_ref().filter(|_| decl.is_pipe()) else {
            continue;
        };
        match pipe_name_to_decl.iter_mut().find(|(n, _)| n == pipe_name) {
            Some(entry) => entry.1 = index,
            None => pipe_name_to_decl.push((pipe_name.clone(), index)),
        }
    }
    let pipe_decl = |name: &str| {
        pipe_name_to_decl
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, index)| *index)
    };

    let mut used_directive_decls: HashSet<usize> = bound
        .get_used_directives()
        .into_iter()
        .map(|meta| meta.declaration)
        .collect();
    let mut used_pipes: HashSet<String> = bound.get_used_pipes().into_iter().collect();
    let mut eagerly_used_directive_decls: HashSet<usize> = bound
        .get_eagerly_used_directives()
        .into_iter()
        .map(|meta| meta.declaration)
        .collect();
    let mut eagerly_used_pipes: HashSet<String> =
        bound.get_eagerly_used_pipes().into_iter().collect();

    // In HMR every dependency in scope is preserved and eager, because the dependency list has to
    // stay consistent with the initially-generated code no matter what the template looks like
    // after an edit. `@Component.deferredImports` are not in that list: they stay scoped to their
    // `@defer` block, just not deferrable (see `can_defer_deps`).
    if ctx.enable_hmr {
        for &index in &filtered {
            let decl = &declarations[index];
            if decl.name == ctx.class_name
                && decl.r#ref.local_alias.as_deref() == Some(ctx.class_name)
                && decl.r#ref.consumer_import.is_none()
                && decl.declaration_type == DeclarationType::Component
            {
                continue;
            }
            if decl.is_explicitly_deferred {
                continue;
            }
            if decl.declaration_type == DeclarationType::Pipe {
                if let Some(pipe_name) = decl.pipe_name.as_ref().filter(|name| !name.is_empty()) {
                    used_pipes.insert(pipe_name.clone());
                    eagerly_used_pipes.insert(pipe_name.clone());
                }
            } else {
                used_directive_decls.insert(index);
                eagerly_used_directive_decls.insert(index);
            }
        }
    }

    // Match ngtsc's `componentDependenciesToDeclarations` ordering (directives & NgModules in
    // scope order first, then pipes from the pipe map) before iterating for deferred symbol
    // tracking and per-block `@defer` resolvers.
    let mut used_declarations: Vec<usize> = filtered
        .iter()
        .copied()
        .filter(|&index| {
            let d = &declarations[index];
            d.declaration_type == DeclarationType::NgModule
                || (d.declaration_type != DeclarationType::Pipe
                    && used_directive_decls.contains(&index))
        })
        .collect();
    used_declarations.extend(
        pipe_name_to_decl
            .iter()
            .filter(|(name, _)| used_pipes.contains(name))
            .map(|(_, index)| *index),
    );

    let has_block_specific_imports = component.deferred_imports_by_block.is_some();
    let has_deferred_imports_field =
        has_block_specific_imports || component.deferred_imports.is_some();

    // Validate named defer blocks against `deferredImports` (NG11100/NG11101/NG11102).
    let defer_blocks = bound.get_defer_blocks();
    for block in &defer_blocks {
        use crate::diagnostics::ErrorCode;
        // The TS pipeline reports these in the component's file at the block's source span.
        let span = Some(oxc_span::Span::new(
            block.source_span.start.offset as u32,
            block.source_span.end.offset as u32,
        ));
        match &block.defined_name {
            None if has_block_specific_imports => sink.report(
                ErrorCode::DeferBlockMissingNameParameter,
                "@defer block must specify a 'name' parameter (e.g. '@defer (name blockName)') when 'deferredImports' is defined.",
                span,
            ),
            Some(block_name)
                if has_block_specific_imports
                    && !component
                        .deferred_imports_by_block
                        .as_ref()
                        .is_some_and(|blocks| blocks.contains_key(block_name)) =>
            {
                sink.report(
                    ErrorCode::DeferBlockUnknownNameParameter,
                    format!("The 'name' parameter references block '{block_name}' which is missing from '@Component.deferredImports'."),
                    span,
                )
            }
            Some(_) if !has_block_specific_imports => sink.report(
                ErrorCode::DeferBlockInvalidNameParameter,
                "The 'name' parameter can only be used when '@Component.deferredImports' is defined.",
                span,
            ),
            _ => {}
        }
    }

    // Track declarations that are actually deferred across all defer blocks
    let mut all_deferred_decls: HashSet<usize> = HashSet::new();
    if has_deferred_imports_field {
        for block in &defer_blocks {
            let allowed = block_allowed_names(component, block);
            let is_allowed = |decl: &Declaration| {
                allowed
                    .as_ref()
                    .is_none_or(|names| names.contains(&decl.name))
            };
            let block_bound = bind_template(&binder, &block.children);
            for decl in block_bound
                .get_eagerly_used_directives()
                .into_iter()
                .map(|meta| meta.declaration)
            {
                if eagerly_used_directive_decls.contains(&decl) {
                    continue;
                }
                if is_allowed(&declarations[decl]) {
                    all_deferred_decls.insert(decl);
                }
            }
            for pipe_name in block_bound.get_eagerly_used_pipes() {
                if eagerly_used_pipes.contains(&pipe_name) {
                    continue;
                }
                if let Some(decl) = pipe_decl(&pipe_name) {
                    if is_allowed(&declarations[decl]) {
                        all_deferred_decls.insert(decl);
                    }
                }
            }
        }
    }

    // Filter to only eager declarations (exclude deferred-only)
    filtered = used_declarations
        .iter()
        .copied()
        .filter(|&index| {
            let d = &declarations[index];
            if d.declaration_type == DeclarationType::NgModule {
                // Keep NgModules eager!
                return true;
            }
            // If explicit deferredImports is used, anything not deferred in any defer block
            // remains eager (commit 443104adb4)
            if has_deferred_imports_field && !all_deferred_decls.contains(&index) {
                return true;
            }
            if d.is_pipe() {
                return d
                    .pipe_name
                    .as_ref()
                    .is_some_and(|name| eagerly_used_pipes.contains(name));
            }
            eagerly_used_directive_decls.contains(&index)
        })
        .collect();

    if is_local_compilation {
        if let Some(extra_imports) = &component.local_compilation_extra_imports {
            if !ctx.emit_declaration_only {
                for spec in extra_imports {
                    imports.add_side_effect_import(spec);
                }

                let has_cycle =
                    ctx.is_remote_scoped || filtered.iter().any(|&i| declarations[i].cycle_prone);
                if !has_cycle {
                    for &index in &filtered {
                        if let Some(import) = &declarations[index].r#ref.consumer_import {
                            imports.add_side_effect_import(&import.specifier);
                        }
                    }
                }
            }

            // Extra imports are populated only for an NgModule-declared component, which never
            // lists dependencies in local compilation, standalone or not.
            filtered.clear();
            used_declarations.clear();
            pipe_name_to_decl.clear();
        }
    }

    // Local bindings this component reaches only from inside a `@defer` block. Needed before the
    // blocks are compiled: a dependency is emitted as a dynamic `import()` only if its static
    // import can actually go away, and that is decided per import declaration.
    let mut deferred_here: HashSet<String> = HashSet::new();
    if is_local_compilation && standalone && has_deferred_imports_field {
        // Scoped to this component rather than read off the file-level set: a symbol another
        // component imports eagerly still blocks removal of the declaration, but it must not
        // change what this component emits.
        let mut imported_here: HashSet<&str> = HashSet::new();
        for r in component.imports.iter().flatten() {
            if let Some(local) = &r.local_alias {
                imported_here.insert(local);
                state
                    .eager_dependency_names
                    .insert(crate::module::root_binding_name(local).to_string());
            }
        }
        for r in component.deferred_imports.iter().flatten() {
            let Some(local) = &r.local_alias else {
                continue;
            };
            if !imported_here.contains(local.as_str()) {
                deferred_here.insert(local.clone());
            }
        }
    } else {
        for &index in &used_declarations {
            let decl = &declarations[index];
            let Some(local) = &decl.r#ref.local_alias else {
                continue;
            };
            if filtered.contains(&index) {
                let root = crate::module::root_binding_name(local).to_string();
                state.eagerly_bound_names.insert(root.clone());
                // An explicitly deferred declaration only ends up here because the compiler fell
                // back to an eager dependency (used outside any `@defer` block, or in one whose
                // allow-list excludes it). The source still references it solely from
                // `deferredImports`, which ngtsc's tracker excuses, so this is not an eager
                // reference for NG8014 purposes.
                if !decl.is_explicitly_deferred {
                    state.eagerly_referenced_names.insert(root);
                }
                continue;
            }
            if ctx.only_explicit_defer_dependency_imports && !decl.is_explicitly_deferred {
                continue;
            }
            deferred_here.insert(local.clone());
        }
        // ngtsc's `DeferredSymbolTracker.markAsDeferrableCandidate` excuses the one identifier
        // it was handed, so only the component that actually defers a dependency gets its
        // `imports` entry forgiven.
        for r in component.imports.iter().flatten() {
            let Some(local) = &r.local_alias else {
                continue;
            };
            if !deferred_here.contains(local) {
                state
                    .eager_dependency_names
                    .insert(crate::module::root_binding_name(local).to_string());
            }
        }
    }
    state
        .deferred_only_names
        .extend(deferred_here.iter().cloned());

    // Whether `ref` may be reached through a dynamic import instead of its static one (ngtsc's
    // `DeferredSymbolTracker.canDefer`): every binding of its import declaration must be
    // deferred by this component, or type-only.
    let is_ref_deferrable = |r: &ReferenceMetadata| -> bool {
        let Some(local) = &r.local_alias else {
            return false;
        };
        if r.typecheck_import.is_none() || !deferred_here.contains(local) {
            return false;
        }
        let Some(owner) = imports_by_binding.get(local) else {
            return false;
        };
        owner.bindings.iter().all(|b| {
            b.is_type
                || ((deferred_here.contains(&b.local)
                    || ctx.file_explicitly_deferred_names.contains(&b.local))
                    && !b.value_referenced)
        })
    };
    // `canDeferDeps`: HMR keeps every dependency eager.
    let can_defer_deps = !ctx.enable_hmr;
    let deferrable_import_of = |r: &ReferenceMetadata| {
        if can_defer_deps && is_ref_deferrable(r) {
            deferred_import_of(r, imports_by_binding)
        } else {
            None
        }
    };

    let mut per_component_deferred_deps: Vec<R3DeferPerComponentDependency> = Vec::new();
    let mut seen_deferred_deps: HashSet<(String, String)> = HashSet::new();
    // A dependency without a dynamic import keeps its static import (`markNotDeferrable`, which
    // leaves the bookkeeping alone when nothing can be deferred).
    let keep_eager = |state: &mut DeferredImportState, r: &ReferenceMetadata| {
        if !can_defer_deps {
            return;
        }
        if let Some(local) = &r.local_alias {
            state
                .eagerly_bound_names
                .insert(crate::module::root_binding_name(local).to_string());
            state.deferred_only_names.remove(local);
        }
    };

    if is_local_compilation && standalone && has_deferred_imports_field {
        for r in component.deferred_imports.iter().flatten() {
            let Some(imported) = deferrable_import_of(r) else {
                keep_eager(state, r);
                continue;
            };
            if seen_deferred_deps.insert(deferred_dep_key(
                &imported.import_path,
                &imported.symbol_name,
            )) {
                per_component_deferred_deps.push(imported);
            }
        }
    }

    // 3. Build declarations from filtered declarations: directives and NgModules first (in scope
    // order), then all pipes, as ngtsc's `componentDependenciesToDeclarations`.
    let ordered_declarations: Vec<usize> = filtered
        .iter()
        .copied()
        .filter(|&i| !declarations[i].is_pipe())
        .chain(
            pipe_name_to_decl
                .iter()
                .map(|(_, index)| *index)
                .filter(|index| filtered.contains(index) && declarations[*index].is_pipe()),
        )
        .collect();
    let mut template_dependencies: Vec<&ReferenceMetadata> = Vec::new();
    let mut partial_template_dependencies: Vec<PartialTemplateDependency> = Vec::new();
    if !has_unresolved_imports || ctx.is_partial {
        for &i in &ordered_declarations {
            let decl = &declarations[i];
            if decl.r#ref.local_alias.is_none() && decl.r#ref.consumer_import.is_none() {
                let reason = decl.r#ref.invalid_reason.as_deref().map_or_else(
                    || {
                        format!(
                            "The symbol {} is not exported from its declaring module.",
                            decl.name
                        )
                    },
                    str::to_string,
                );
                let span = ctx.class.name_span.unwrap_or(ctx.class.span);
                sink.report(
                    crate::diagnostics::ErrorCode::ImportGenerationFailure,
                    format!("Unable to import symbol {}. {reason}", decl.name),
                    Some(oxc_span::Span::new(span.start, span.end)),
                );
                continue;
            }
            if ctx.is_partial {
                let dep = match decl.declaration_type {
                    DeclarationType::NgModule => PartialTemplateDependency::NgModule {
                        r#ref: decl.r#ref.clone(),
                    },
                    DeclarationType::Pipe => PartialTemplateDependency::Pipe {
                        r#ref: decl.r#ref.clone(),
                        name: decl.pipe_name.clone().unwrap_or_default(),
                    },
                    _ => PartialTemplateDependency::Directive {
                        r#ref: decl.r#ref.clone(),
                        selector: decl.selector.clone().unwrap_or_default(),
                        inputs: decl.inputs.clone(),
                        outputs: decl.outputs.clone(),
                        export_as: decl.export_as.clone().unwrap_or_default(),
                        is_component: decl.declaration_type == DeclarationType::Component,
                    },
                };
                partial_template_dependencies.push(dep);
            } else {
                template_dependencies.push(&decl.r#ref);
            }
        }
    }

    // Whether the `dependencies` list is emitted directly or wrapped in a closure, mirroring
    // the reference compiler's naming and conditions.
    // https://github.com/angular/angular/blob/83622ee/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L2040
    let has_forward_ref = standalone_import_may_be_forward_declared
        || filtered.iter().any(|&i| {
            let d = &declarations[i];
            if d.name == ctx.class_name
                && d.r#ref.local_alias.as_deref() == Some(ctx.class_name)
                && d.r#ref.consumer_import.is_none()
            {
                return false;
            }
            d.is_forward_ref
        });

    // Whether the template uses any directive/component (pipes don't count). With unresolved
    // runtime imports, assume it does: they may contain matching directives.
    let template_uses_directives = has_unresolved_imports || !used_directive_decls.is_empty();

    // https://github.com/angular/angular/blob/c1829f6/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L1308-L1311
    let local_runtime_resolved = is_local_compilation && (!standalone || imports_factory.is_some());

    let dep_meta = compute_component_dependency_metadata(
        is_local_compilation,
        ctx.is_partial,
        local_runtime_resolved,
        ctx.is_remote_scoped,
        has_unresolved_imports,
        has_forward_ref,
        standalone,
        template_dependencies,
        raw_imports,
        imports_factory,
    );
    // `compileComponentFromMetadata`'s `dependencies`. The definition is printed (resolving its
    // namespace imports) before the constant pool the `@defer` dependency functions below are
    // hoisted to, and only what is printed claims a namespace.
    let (dependencies, partial_dependencies) = if ctx.is_partial {
        let partial_deps = if ctx.is_remote_scoped {
            None
        } else {
            crate::partial::compile_used_dependencies_metadata(
                &partial_template_dependencies,
                dep_meta.declaration_list_emit_mode,
                imports,
            )
        };
        (None, partial_deps)
    } else {
        (
            compile_dependencies_field(ctx.class_name, dep_meta, imports),
            None,
        )
    };

    let mut defer_blocks_map: Vec<(oxc_span::Span, Option<OutputExpr>)> = Vec::new();
    for block in &defer_blocks {
        if is_local_compilation && standalone && has_block_specific_imports {
            let block_refs = block
                .defined_name
                .as_ref()
                .and_then(|name| component.deferred_imports_by_block.as_ref()?.get(name))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let mut dependencies = Vec::new();
            for r in block_refs {
                let imported = deferrable_import_of(r);
                dependencies.push(R3DeferPerBlockDependency {
                    type_reference: crate::module::ref_to_deferred_expression(r),
                    // Read only when deferrable: `compileDeferResolverFunction` emits the
                    // `typeReference` for the rest.
                    symbol_name: imported
                        .as_ref()
                        .map(|i| i.symbol_name.clone())
                        .or_else(|| r.local_alias.clone())
                        .unwrap_or_default(),
                    is_deferrable: imported.is_some(),
                    import_path: imported.as_ref().map(|i| i.import_path.clone()),
                    is_default_import: imported.as_ref().is_some_and(|i| i.is_default_import),
                });
            }
            defer_blocks_map.push((
                ng_template_pipeline::defer_block_key(block),
                (!dependencies.is_empty()).then(|| {
                    compile_defer_resolver_function(R3DeferResolverFunctionMetadata::PerBlock(
                        &dependencies,
                    ))
                }),
            ));
            continue;
        }

        let allowed = block_allowed_names(component, block);
        let is_allowed = |decl: &Declaration| {
            allowed
                .as_ref()
                .is_none_or(|names| names.contains(&decl.name))
        };
        let block_bound = bind_template(&binder, &block.children);
        let block_used_directive_decls: HashSet<usize> = block_bound
            .get_eagerly_used_directives()
            .into_iter()
            .map(|meta| meta.declaration)
            .collect();
        let block_used_pipes: HashSet<String> =
            block_bound.get_eagerly_used_pipes().into_iter().collect();
        let mut dependencies: Vec<R3DeferPerBlockDependency> = Vec::new();

        // Iterate `used_declarations` (scope-ordered directives/NgModules followed by pipes) rather
        // than `block_bound.get_eagerly_used_directives()` (template encounter order) so the
        // per-block resolver function matches ngtsc's `componentDependenciesToDeclarations` order.
        let ordered_used: Vec<usize> = used_declarations
            .iter()
            .copied()
            .filter(|&i| !declarations[i].is_pipe())
            .chain(
                pipe_name_to_decl
                    .iter()
                    .map(|(_, index)| *index)
                    .filter(|index| {
                        used_declarations.contains(index) && declarations[*index].is_pipe()
                    }),
            )
            .collect();
        for index in ordered_used {
            let decl = &declarations[index];
            if decl.declaration_type == DeclarationType::NgModule {
                continue;
            }
            let is_used_in_block = if decl.is_pipe() {
                decl.pipe_name
                    .as_deref()
                    .is_some_and(|name| block_used_pipes.contains(name))
            } else {
                block_used_directive_decls.contains(&index)
            };
            if !is_used_in_block || !is_allowed(decl) {
                continue;
            }
            let imported = deferrable_import_of(&decl.r#ref);
            if imported.is_none() {
                keep_eager(state, &decl.r#ref);
            }
            dependencies.push(R3DeferPerBlockDependency {
                type_reference: crate::module::ref_to_deferred_expression(&decl.r#ref),
                symbol_name: imported
                    .as_ref()
                    .map_or_else(|| decl.name.clone(), |i| i.symbol_name.clone()),
                is_deferrable: imported.is_some(),
                import_path: imported.as_ref().map(|i| i.import_path.clone()),
                is_default_import: imported.as_ref().is_some_and(|i| i.is_default_import),
            });
        }

        // Aggregate this block's deferrable deps for the component-wide async metadata loader,
        // de-duplicating since the same dependency may appear in multiple blocks.
        for dep in &dependencies {
            let Some(import_path) = dep.import_path.as_ref().filter(|_| dep.is_deferrable) else {
                continue;
            };
            if !seen_deferred_deps.insert(deferred_dep_key(import_path, &dep.symbol_name)) {
                continue;
            }
            per_component_deferred_deps.push(R3DeferPerComponentDependency {
                symbol_name: dep.symbol_name.clone(),
                import_path: import_path.clone(),
                is_default_import: dep.is_default_import,
            });
        }

        defer_blocks_map.push((
            ng_template_pipeline::defer_block_key(block),
            (!dependencies.is_empty()).then(|| {
                compile_defer_resolver_function(R3DeferResolverFunctionMetadata::PerBlock(
                    &dependencies,
                ))
            }),
        ));
    }

    let defer_meta = if is_local_compilation && standalone && !has_block_specific_imports {
        DeferMetadata::PerComponent {
            dependencies_fn: (!per_component_deferred_deps.is_empty()).then(|| {
                compile_defer_resolver_function(R3DeferResolverFunctionMetadata::PerComponent(
                    &per_component_deferred_deps,
                ))
            }),
        }
    } else {
        DeferMetadata::PerBlock {
            blocks: defer_blocks_map,
        }
    };

    ComponentDependencies {
        dependencies,
        partial_dependencies,
        // In local compilation mode the compiler cannot inspect a component's dependencies, so
        // ngtsc assumes it always has directive dependencies and never takes the DOM-only fast
        // path. In global compilation a standalone component only carries dependencies when its
        // template actually uses a directive/component.
        // https://github.com/angular/angular/blob/e3ac727dfc/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L1380-L1393
        has_directive_dependencies: is_local_compilation || !standalone || template_uses_directives,
        defer_meta,
        per_component_deferred_deps,
    }
}

/// `ComponentDependencyMetadata` (`src/processor.ts`).
struct ComponentDependencyMetadata<'r> {
    declarations: Vec<&'r ReferenceMetadata>,
    declaration_list_emit_mode: DeclarationListEmitMode,
    raw_imports: Option<String>,
}

/// Port of `computeComponentDependencyMetadata` (`src/processor.ts`).
#[allow(clippy::too_many_arguments)]
fn compute_component_dependency_metadata(
    is_local_compilation: bool,
    is_partial: bool,
    local_runtime_resolved: bool,
    is_remote_scoped: bool,
    has_unresolved_imports: bool,
    has_forward_ref: bool,
    standalone: bool,
    declarations: Vec<&ReferenceMetadata>,
    raw_imports_string: Option<String>,
    imports_factory_string: Option<String>,
) -> ComponentDependencyMetadata<'_> {
    if is_local_compilation {
        return ComponentDependencyMetadata {
            declarations: Vec::new(),
            declaration_list_emit_mode: if local_runtime_resolved {
                DeclarationListEmitMode::RuntimeResolved
            } else {
                DeclarationListEmitMode::Direct
            },
            raw_imports: imports_factory_string.filter(|_| local_runtime_resolved),
        };
    }

    let raw_imports = raw_imports_string
        .clone()
        .filter(|_| has_unresolved_imports);

    if is_remote_scoped {
        // The scope is set from the NgModule's file instead, so the definition carries no
        // `dependencies` at all.
        // https://github.com/angular/angular/blob/c1829f6/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L1266-L1269
        return ComponentDependencyMetadata {
            declarations: Vec::new(),
            declaration_list_emit_mode: DeclarationListEmitMode::Direct,
            raw_imports,
        };
    }

    if !has_unresolved_imports || is_partial {
        return ComponentDependencyMetadata {
            declarations,
            declaration_list_emit_mode: if has_forward_ref {
                DeclarationListEmitMode::Closure
            } else {
                DeclarationListEmitMode::Direct
            },
            raw_imports: None,
        };
    }

    ComponentDependencyMetadata {
        declarations,
        declaration_list_emit_mode: if raw_imports_string.is_some() || !standalone {
            DeclarationListEmitMode::RuntimeResolved
        } else {
            DeclarationListEmitMode::Direct
        },
        raw_imports,
    }
}

/// The `dependencies` entry of upstream's `compileComponentFromMetadata`, with
/// `compileDeclarationList`.
fn compile_dependencies_field(
    class_name: &str,
    meta: ComponentDependencyMetadata<'_>,
    imports: &mut ImportManager,
) -> Option<OutputExpr> {
    let mut declaration_list = || {
        OutputExpr::array(
            meta.declarations
                .iter()
                .map(|r| ref_to_expression(r, imports))
                .collect(),
        )
    };
    match meta.declaration_list_emit_mode {
        DeclarationListEmitMode::RuntimeResolved => {
            let mut args = vec![OutputExpr::variable(class_name)];
            if let Some(raw_imports) = meta.raw_imports {
                args.push(OutputExpr::wrapped(raw_imports));
            }
            Some(OutputExpr::call(
                crate::metadata::core(imports, "ɵɵgetComponentDepsFactory"),
                args,
            ))
        }
        _ if meta.declarations.is_empty() => None,
        // directives: [MyDir],
        DeclarationListEmitMode::Direct => Some(declaration_list()),
        // directives: function () { return [MyDir]; }
        DeclarationListEmitMode::Closure => Some(OutputExpr::arrow_function(
            Vec::new(),
            declaration_list(),
            Some("any".to_string()),
        )),
    }
}
