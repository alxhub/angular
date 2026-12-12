//! NgModule definition and declaration compilers.

use oxc_span::Span;

use ng_analyze::{
    ClassMetadata, IsolatedTypeElementKind, IsolatedTypeTupleMetadata,
    NgModuleMetadata as WireNgModule, ReferenceMetadata, SpanMetadata,
};
use ng_template_pipeline::output::{
    expr_to_js_single_quotes, stmt_to_js_single_quotes, BinaryOperator, OutputExpr, OutputStmt,
    UnaryOperator,
};

use crate::import_manager::ImportManager;

/// Extracted metadata about an NgModule class required for transformation.
#[derive(Debug, Clone)]
pub struct NgModuleMetadata {
    pub class_name: String,
    pub decorator_removal_span: Span,
    pub member_decorator_removal_spans: Vec<Span>,
    pub class_body_insert_pos: usize,
    pub class_after_pos: usize,
    pub line_number: u32,
    pub module_import_path: Option<String>,
}

// ============================================================================================
// `ɵmod` / `ɵinj` / scope statements: a port of the TS pipeline's `compileNgModuleDef`
// (`src/processor.ts`) over upstream's `compileNgModule`
// (packages/compiler/src/render3/r3_module_compiler.ts) and `compileInjector`
// (packages/compiler/src/render3/r3_injector_compiler.ts).
// ============================================================================================

/// `// @ts-ignore` line `sliceGuarded` puts before each later-declared identifier.
const FORWARD_REFERENCE_GUARD: &str = "// @ts-ignore\n";

/// Port of `sliceGuarded` (`src/processor.ts`): slice `span` from the source with a
/// `// @ts-ignore` line right before each identifier in `guards`
/// (`ClassMetadata.laterDeclarationReferences`) that falls inside it.
pub fn slice_guarded(
    source: &str,
    span: &SpanMetadata,
    guards: &[SpanMetadata],
    signal_debug_names: &[SourceInsertion],
) -> String {
    slice_guarded_with(source, span, guards, None, signal_debug_names)
}

/// Text recorded as inserted into the source at `position`: an implicit signal `debugName`
/// (`SourceInsertion` in `src/processor.ts`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceInsertion {
    pub position: u32,
    pub text: String,
}

/// `sliceGuarded` with its `functionSpans`: under Closure, ngtsc parenthesizes each function
/// expression strictly inside the sliced expression (`ClassMetadata.decoratorFunctionSpans`).
/// The implicit signal `debugName` insertions recorded for the file
/// (`signalDebugNameInsertionsBySource`) that fall inside the span are spliced in too, as ngtsc's
/// `signalMetadataTransform` runs after the decorator expressions are re-emitted (upstream
/// d9a271a73b).
pub fn slice_guarded_with(
    source: &str,
    span: &SpanMetadata,
    guards: &[SpanMetadata],
    function_spans: Option<&[SpanMetadata]>,
    signal_debug_names: &[SourceInsertion],
) -> String {
    let mut insertions: Vec<(u32, &str)> = Vec::new();
    // Function parentheses go first so that, at a shared position, the `(` precedes a guard.
    for function_span in function_spans.unwrap_or_default() {
        if function_span.start >= span.start
            && function_span.end <= span.end
            && !(function_span.start == span.start && function_span.end == span.end)
        {
            insertions.push((function_span.start, "("));
            insertions.push((function_span.end, ")"));
        }
    }
    for insertion in signal_debug_names {
        if insertion.position >= span.start && insertion.position < span.end {
            insertions.push((insertion.position, &insertion.text));
        }
    }
    let mut seen_guards = std::collections::HashSet::new();
    for guard in guards {
        if guard.start >= span.start && guard.start < span.end && seen_guards.insert(guard.start) {
            insertions.push((guard.start, FORWARD_REFERENCE_GUARD));
        }
    }
    // Stable, as `Array.prototype.sort`: equal positions keep their insertion order.
    insertions.sort_by_key(|(position, _)| *position);
    let mut result = String::new();
    let mut cursor = span.start as usize;
    for (position, text) in insertions {
        result.push_str(&source[cursor..position as usize]);
        result.push_str(text);
        cursor = position as usize;
    }
    result.push_str(&source[cursor..span.end as usize]);
    result
}

/// Port of `refName` (`src/processor.ts`): the identifier a reference resolves to in the file
/// being emitted.
pub fn ref_name(r: &ReferenceMetadata) -> &str {
    r.local_alias
        .as_deref()
        .or(r.consumer_import.as_ref().map(|i| i.symbol.as_str()))
        .or(r.typecheck_import.as_ref().map(|i| i.symbol.as_str()))
        .expect("ReferenceMetadata has neither a local binding nor an import path")
}

/// Name of the binding at the root of a possibly dotted reference: `ns` for `ns.Foo`, and `Foo`
/// for `Foo`.
pub fn root_binding_name(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

/// Prefix marking an `OutputExpr::ExternalExpr` whose `module` still holds a raw module specifier
/// rather than an allocated `i<N>` namespace alias. Used for expressions hoisted into the shared
/// `ConstantPool` (such as `@defer` resolver functions) so their namespace aliases are allocated
/// when the pool is printed — after all classes in the file — matching `processor.ts#L2127`.
pub(crate) const UNRESOLVED_MODULE_PREFIX: &str = "\0spec:";

/// Like [`ref_to_expression`], but leaves an imported reference's module specifier unresolved
/// (prefixed with [`UNRESOLVED_MODULE_PREFIX`]) so `ImportManager` allocates its namespace alias
/// only when the enclosing `ConstantPool` statement is emitted.
pub(crate) fn ref_to_deferred_expression(r: &ReferenceMetadata) -> OutputExpr {
    if let Some(alias) = &r.local_alias {
        let mut parts = alias.split('.');
        let head = parts.next().unwrap_or(alias.as_str());
        return parts.fold(OutputExpr::variable(head.to_string()), |expr, prop| {
            expr.prop(prop.to_string())
        });
    }
    if let Some(import) = &r.consumer_import {
        return OutputExpr::external(
            Some(format!("{UNRESOLVED_MODULE_PREFIX}{}", import.specifier)),
            import.symbol.clone(),
        );
    }
    OutputExpr::variable(ref_name(r).to_string())
}

/// Port of `refToExpression` (`src/processor.ts`). The namespace of an imported reference is
/// resolved through `imports` here, where the TS printer resolves it while printing, so callers
/// build expressions in the order the TS pipeline prints them.
pub fn ref_to_expression(r: &ReferenceMetadata, imports: &mut ImportManager) -> OutputExpr {
    // A binding in this file wins: reusing it avoids a redundant import, and for a `forwardRef`
    // cycle it is the only form that works.
    if let Some(alias) = &r.local_alias {
        let mut parts = alias.split('.');
        let head = parts.next().unwrap_or(alias.as_str());
        return parts.fold(OutputExpr::variable(head.to_string()), |expr, prop| {
            expr.prop(prop.to_string())
        });
    }
    if let Some(import) = &r.consumer_import {
        let namespace = imports.get_or_create_namespace(&import.specifier);
        return OutputExpr::external(Some(namespace), import.symbol.clone());
    }
    OutputExpr::variable(ref_name(r).to_string())
}

/// Port of `refToTypeExpression` (`src/compiler-utils.ts`): converts a `ReferenceMetadata` to an
/// expression suitable for `.d.ts` type parameter emission (such as `ɵɵNgModuleDeclaration` type
/// arguments). When a symbol was imported under a local alias or resolved behind a re-exported
/// `const` alias, emits an external module reference (`i<N>.Foo`) so the generated `.d.ts`
/// references the exported symbol rather than an unexported local alias.
pub fn ref_to_type_expression(r: &ReferenceMetadata, imports: &mut ImportManager) -> OutputExpr {
    if let (Some(typecheck_import), Some(local_alias)) = (&r.typecheck_import, &r.local_alias) {
        if local_alias != &typecheck_import.symbol {
            let namespace = imports.get_or_create_namespace(&typecheck_import.specifier);
            return OutputExpr::external(Some(namespace), typecheck_import.symbol.clone());
        }
    }
    ref_to_expression(r, imports)
}

/// `R3Reference`: a value expression paired with its `.d.ts` type expression.
#[derive(Clone, Debug)]
pub struct R3Reference {
    pub value: OutputExpr,
    pub type_expr: OutputExpr,
}

/// `R3SelectorScopeMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R3SelectorScopeMode {
    Inline,
    SideEffect,
    Omit,
}

/// `R3NgModuleMetadata`.
// Mirrors upstream's `R3NgModuleMetadata` union; a value lives for a single compile call, so
// the variants' size difference does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
pub enum R3NgModuleMetadataKind {
    Global {
        bootstrap: Vec<R3Reference>,
        declarations: Vec<R3Reference>,
        public_declaration_types: Option<Vec<OutputExpr>>,
        imports: Vec<R3Reference>,
        include_import_types: bool,
        exports: Vec<R3Reference>,
        contains_forward_decls: bool,
    },
    Local {
        bootstrap_expression: Option<OutputExpr>,
        declarations_expression: Option<OutputExpr>,
        imports_expression: Option<OutputExpr>,
        exports_expression: Option<OutputExpr>,
    },
    Isolated {
        imports_expression: Option<OutputExpr>,
        exports_expression: Option<OutputExpr>,
    },
}

#[derive(Clone, Debug)]
pub struct R3NgModuleMetadata {
    pub kind: R3NgModuleMetadataKind,
    pub type_expr: OutputExpr,
    pub selector_scope_mode: R3SelectorScopeMode,
    pub schemas: Vec<OutputExpr>,
    pub id: Option<OutputExpr>,
}

/// A compiled definition: the `R3CompiledExpression` of upstream, with the type already
/// printed.
pub struct R3CompiledDefinition {
    pub expression: OutputExpr,
    pub type_text: String,
    pub statements: Vec<OutputStmt>,
}

fn core(imports: &mut ImportManager, name: &str) -> OutputExpr {
    let symbol = imports.core_symbol(name).to_string();
    OutputExpr::external(Some(imports.get_or_create_namespace("@angular/core")), symbol)
}

/// `DefinitionMap.toLiteralMap()`.
fn literal_map(entries: Vec<(&str, OutputExpr)>) -> OutputExpr {
    OutputExpr::map(entries)
}

/// `refsToArray` (packages/compiler/src/render3/util.ts).
pub(crate) fn refs_to_array(refs: &[R3Reference], should_forward_declare: bool) -> OutputExpr {
    let values = OutputExpr::array(refs.iter().map(|r| r.value.clone()).collect());
    if should_forward_declare {
        OutputExpr::arrow_function(Vec::new(), values, Some("any".to_string()))
    } else {
        values
    }
}

/// `jitOnlyGuardedExpression` (packages/compiler/src/render3/util.ts).
fn jit_only_guarded_expression(expr: OutputExpr) -> OutputExpr {
    let guard = OutputExpr::external(None::<&str>, "ngJitMode");
    let guard_not_defined = OutputExpr::binary(
        BinaryOperator::Identical,
        OutputExpr::unary(UnaryOperator::Typeof, guard.clone()),
        OutputExpr::single_quote_string("undefined"),
    );
    let guard_undefined_or_true = OutputExpr::binary(BinaryOperator::Or, guard_not_defined, guard);
    OutputExpr::binary(BinaryOperator::And, guard_undefined_or_true, expr)
}

/// `compileNgModule`.
pub fn compile_ng_module(
    meta: &R3NgModuleMetadata,
    imports_manager: &mut ImportManager,
) -> R3CompiledDefinition {
    let mut statements = Vec::new();
    let mut definition_map = vec![("type", meta.type_expr.clone())];

    // Assign bootstrap definition. In local compilation mode the bootstrap field is assigned
    // using the runtime `ɵɵsetNgModuleScope`.
    if let R3NgModuleMetadataKind::Global {
        bootstrap,
        contains_forward_decls,
        ..
    } = &meta.kind
    {
        if !bootstrap.is_empty() {
            definition_map.push((
                "bootstrap",
                refs_to_array(bootstrap, *contains_forward_decls),
            ));
        }
    }

    match meta.selector_scope_mode {
        R3SelectorScopeMode::Inline => {
            if let R3NgModuleMetadataKind::Global {
                declarations,
                imports,
                exports,
                contains_forward_decls,
                ..
            } = &meta.kind
            {
                if !declarations.is_empty() {
                    definition_map.push((
                        "declarations",
                        refs_to_array(declarations, *contains_forward_decls),
                    ));
                }
                if !imports.is_empty() {
                    definition_map
                        .push(("imports", refs_to_array(imports, *contains_forward_decls)));
                }
                if !exports.is_empty() {
                    definition_map
                        .push(("exports", refs_to_array(exports, *contains_forward_decls)));
                }
            }
        }
        R3SelectorScopeMode::SideEffect => {
            if let Some(call) = generate_set_ng_module_scope_call(meta, imports_manager) {
                statements.push(call);
            }
        }
        R3SelectorScopeMode::Omit => {}
    }

    if !meta.schemas.is_empty() {
        definition_map.push(("schemas", OutputExpr::array(meta.schemas.clone())));
    }

    if let Some(id) = &meta.id {
        definition_map.push(("id", id.clone()));
        // Register this NgModule by its id, as per the semantics of NgModule ids.
        statements.push(OutputStmt::ExpressionStmt(OutputExpr::call(
            core(imports_manager, "ɵɵregisterNgModuleType"),
            vec![meta.type_expr.clone(), id.clone()],
        )));
    }

    let expression = OutputExpr::call(
        core(imports_manager, "ɵɵdefineNgModule"),
        vec![literal_map(definition_map)],
    );
    let type_text = create_ng_module_type(meta, imports_manager);
    R3CompiledDefinition {
        expression,
        type_text,
        statements,
    }
}

/// `tupleTypeOf` / `tupleOfTypes`: `[typeof A, typeof B]`, or `never` for none.
fn tuple_type_of_refs(refs: &[R3Reference]) -> String {
    if refs.is_empty() {
        return "never".to_string();
    }
    expr_to_js_single_quotes(&OutputExpr::array(
        refs.iter()
            .map(|r| OutputExpr::unary(UnaryOperator::Typeof, r.type_expr.clone()))
            .collect(),
    ))
}

fn tuple_type_of(exprs: &[OutputExpr]) -> String {
    if exprs.is_empty() {
        return "never".to_string();
    }
    expr_to_js_single_quotes(&OutputExpr::array(
        exprs
            .iter()
            .map(|e| OutputExpr::unary(UnaryOperator::Typeof, e.clone()))
            .collect(),
    ))
}

/// `createNgModuleType`, printed.
pub(crate) fn create_ng_module_type(
    meta: &R3NgModuleMetadata,
    imports_manager: &mut ImportManager,
) -> String {
    let type_text = expr_to_js_single_quotes(&meta.type_expr);
    let core = imports_manager.get_or_create_namespace("@angular/core");
    match &meta.kind {
        R3NgModuleMetadataKind::Local { .. } => type_text,
        R3NgModuleMetadataKind::Isolated {
            imports_expression,
            exports_expression,
        } => {
            let as_type = |e: &Option<OutputExpr>| {
                e.as_ref()
                    .map(expr_to_js_single_quotes)
                    .unwrap_or_else(|| "never".to_string())
            };
            format!(
                "{}.ɵɵNgModuleDeclaration<{}, never, {}, {}>",
                core,
                type_text,
                as_type(imports_expression),
                as_type(exports_expression)
            )
        }
        R3NgModuleMetadataKind::Global {
            declarations,
            public_declaration_types,
            imports,
            include_import_types,
            exports,
            ..
        } => format!(
            "{}.ɵɵNgModuleDeclaration<{}, {}, {}, {}>",
            core,
            type_text,
            match public_declaration_types {
                None => tuple_type_of_refs(declarations),
                Some(types) => tuple_type_of(types),
            },
            if *include_import_types {
                tuple_type_of_refs(imports)
            } else {
                "never".to_string()
            },
            tuple_type_of_refs(exports)
        ),
    }
}

/// `generateSetNgModuleScopeCall`.
fn generate_set_ng_module_scope_call(
    meta: &R3NgModuleMetadata,
    imports_manager: &mut ImportManager,
) -> Option<OutputStmt> {
    let mut scope_map: Vec<(&str, OutputExpr)> = Vec::new();
    match &meta.kind {
        R3NgModuleMetadataKind::Global {
            declarations,
            imports,
            exports,
            contains_forward_decls,
            ..
        } => {
            if !declarations.is_empty() {
                scope_map.push((
                    "declarations",
                    refs_to_array(declarations, *contains_forward_decls),
                ));
            }
            if !imports.is_empty() {
                scope_map.push(("imports", refs_to_array(imports, *contains_forward_decls)));
            }
            if !exports.is_empty() {
                scope_map.push(("exports", refs_to_array(exports, *contains_forward_decls)));
            }
        }
        R3NgModuleMetadataKind::Local {
            bootstrap_expression,
            declarations_expression,
            imports_expression,
            exports_expression,
        } => {
            if let Some(e) = declarations_expression {
                scope_map.push(("declarations", e.clone()));
            }
            if let Some(e) = imports_expression {
                scope_map.push(("imports", e.clone()));
            }
            if let Some(e) = exports_expression {
                scope_map.push(("exports", e.clone()));
            }
            if let Some(e) = bootstrap_expression {
                scope_map.push(("bootstrap", e.clone()));
            }
        }
        R3NgModuleMetadataKind::Isolated { .. } => {}
    }

    if scope_map.is_empty() {
        return None;
    }

    // setNgModuleScope(...)
    let fn_call = OutputExpr::call(
        core(imports_manager, "ɵɵsetNgModuleScope"),
        vec![meta.type_expr.clone(), literal_map(scope_map)],
    );
    // (ngJitMode guard) && setNgModuleScope(...)
    let guarded_call = jit_only_guarded_expression(fn_call);
    // function() { (ngJitMode guard) && setNgModuleScope(...); }
    let iife = OutputExpr::fn_expr_with_return_type(
        None,
        Vec::new(),
        vec![OutputStmt::ExpressionStmt(guarded_call)],
        Some("any".to_string()),
    );
    // (function() { (ngJitMode guard) && setNgModuleScope(...); })()
    Some(OutputStmt::ExpressionStmt(OutputExpr::call(
        iife,
        Vec::new(),
    )))
}

/// `compileInjector`.
pub fn compile_injector(
    type_expr: &OutputExpr,
    providers: Option<OutputExpr>,
    imports: Vec<OutputExpr>,
    imports_manager: &mut ImportManager,
) -> R3CompiledDefinition {
    let mut definition_map = Vec::new();
    if let Some(providers) = providers {
        definition_map.push(("providers", providers));
    }
    if !imports.is_empty() {
        definition_map.push(("imports", OutputExpr::array(imports)));
    }
    let expression = OutputExpr::call(
        core(imports_manager, "ɵɵdefineInjector"),
        vec![literal_map(definition_map)],
    );
    // `createInjectorType`.
    let type_text = format!(
        "{}.ɵɵInjectorDeclaration<{}>",
        imports_manager.get_or_create_namespace("@angular/core"),
        expr_to_js_single_quotes(type_expr)
    );
    R3CompiledDefinition {
        expression,
        type_text,
        statements: Vec::new(),
    }
}

/// The project options `compileNgModuleDef` reads off the compiler context.
#[derive(Clone, Copy, Debug, Default)]
pub struct NgModuleCompileOptions {
    /// `ctx.optimize`: the optimized (full) pipeline rather than local compilation.
    pub optimize: bool,
    /// `emitDeclarationOnly` with `_experimentalAllowEmitDeclarationOnly`.
    pub emit_declaration_only: bool,
    /// `onlyPublishPublicTypingsForNgModules`.
    pub only_publish_public_typings_for_ng_modules: bool,
    /// `templateParseOptions.linkerJitMode`.
    pub linker_jit_mode: bool,
    /// `supportJitMode`; only an explicit `Some(false)` omits `ɵɵsetNgModuleScope`.
    pub support_jit_mode: Option<bool>,
    /// `ctx.isClosureCompilerEnabled`, for `createStaticField`.
    pub is_closure_compiler_enabled: bool,
    /// `compilationMode === 'partial'`.
    pub is_partial: bool,
}

/// A remotely scoped component whose `ɵɵsetComponentScope` this module emits.
pub struct ScopeTarget {
    pub component: ReferenceMetadata,
    pub directive_refs: Vec<ReferenceMetadata>,
    pub pipe_refs: Vec<ReferenceMetadata>,
}

/// What `compileNgModuleDef` returns, with the static fields printed as class members.
pub struct CompiledNgModule {
    pub compiled_mod: String,
    pub compiled_inj: String,
    /// The side-effect statements emitted after the class, after `ɵsetClassMetadata`.
    pub statements: String,
}

/// `createStaticField` (`src/processor.ts`): a static definition field (`ɵfac`, `ɵcmp`, `ɵdir`,
/// `ɵpipe`, `ɵprov`, `ɵmod`, `ɵinj`) as a class member. Every definition field goes through here,
/// so they are annotated alike:
///
/// - Under Closure the field is tagged `@nocollapse`, which tsickle would have added had the class
///   decorators not been stripped. Without it Closure collapses `X.ɵcmp` and the runtime cannot
///   find the definition.
/// - A `pure` initializer (an `InvokeFunctionExpr` upstream marks pure, such as
///   `ɵɵdefineComponent(...)`) carries the pure annotation ngtsc's translator writes in front of the
///   call (`PureAnnotation`): `@pureOrBreakMyCode` for Closure, else `@__PURE__`.
///   <https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/translator/src/typescript_ast_factory.ts#L28-L37>
pub fn create_static_field(
    name: &str,
    value: &str,
    type_text: Option<&str>,
    pure: bool,
    is_closure_compiler_enabled: bool,
) -> String {
    let type_suffix = type_text.map(|t| format!(": {}", t)).unwrap_or_default();
    let nocollapse = if is_closure_compiler_enabled {
        "/** @nocollapse */\n  "
    } else {
        ""
    };
    const TS_IGNORE: &str = "// @ts-ignore";
    // `// @ts-ignore` only covers the line directly below it, so the initializer has to start on
    // the `static <name> =` line. Breaking after `=` would leave the guard covering the
    // declaration instead of the value it was emitted for. ngtsc emits this on one line too.
    //
    // TODO: the guard still reaches only the initializer's first line. `hostBindings` and
    // `template` print as multi-line functions, so anything emitted after one of them falls
    // outside it (see `tests/emit_suppressions.test.ts`).
    if !pure {
        return format!("  {nocollapse}{TS_IGNORE}\n  static {name}{type_suffix} = {value};\n");
    }
    let pure_comment = if is_closure_compiler_enabled {
        "/** @pureOrBreakMyCode */"
    } else {
        "/*@__PURE__*/"
    };
    // ngtsc attaches the pure annotation as a synthetic comment during its own emit, so it always
    // lands right in front of the call. This output is compiled by a downstream `tsc`, whose
    // emitter drops a comment sitting between `=` and the initializer whenever it rewrites the
    // property (stripping the type annotation, or downleveling the static field to
    // `Class.ɵcmp = ...`), but preserves it as leading trivia of an initializer that starts on its
    // own line. The initializer line gets its own `// @ts-ignore`, since the one above `static` no
    // longer reaches it.
    format!(
        "  {nocollapse}{TS_IGNORE}\n  static {name}{type_suffix} =\n    {TS_IGNORE}\n    {pure_comment} {value};\n"
    )
}

/// Port of `compileNgModuleDef` (`src/processor.ts`) minus the factory, which the caller
/// compiles first.
#[allow(clippy::too_many_arguments)]
pub fn compile_ng_module_def(
    class_name: &str,
    ng_module: &WireNgModule,
    options: NgModuleCompileOptions,
    classes: &[ClassMetadata],
    class_meta: &ClassMetadata,
    content: &str,
    signal_debug_names: &[SourceInsertion],
    scope_targets: &mut [ScopeTarget],
    imports_manager: &mut ImportManager,
    sink: &mut crate::diagnostics::DiagnosticSink<'_>,
) -> CompiledNgModule {
    let NgModuleCompileOptions {
        optimize,
        emit_declaration_only,
        only_publish_public_typings_for_ng_modules,
        linker_jit_mode,
        support_jit_mode,
        is_closure_compiler_enabled,
        is_partial,
    } = options;

    // LOCAL compilation mode emits NgModule imports/exports/declarations/bootstrap VERBATIM, as
    // `WrappedNodeExpr` of the raw AST node — no resolution/filtering/flattening — matching ngtsc
    // (ɵɵsetNgModuleScope metadata: handler.ts#L566-L603; ɵinj.imports: handler.ts#L670-L688).
    let guards = &class_meta.later_declaration_references;
    let raw_expr_from_span = |span: &Option<SpanMetadata>| -> Option<OutputExpr> {
        span.as_ref()
            .map(|s| OutputExpr::wrapped(slice_guarded(content, s, guards, signal_debug_names)))
    };
    // `providers` alone is sliced with the Closure parenthesization.
    let function_spans = is_closure_compiler_enabled
        .then_some(class_meta.decorator_function_spans.as_deref())
        .flatten();
    let raw_exprs_from_spans = |spans: &Option<Vec<SpanMetadata>>| -> Option<Vec<OutputExpr>> {
        spans.as_ref().map(|spans| {
            spans
                .iter()
                .map(|s| OutputExpr::wrapped(slice_guarded(content, s, guards, signal_debug_names)))
                .collect()
        })
    };

    let type_expr = OutputExpr::variable(class_name.to_string());
    let id = raw_expr_from_span(&ng_module.id_span);

    // Detect if any dependencies are forward references (handler.ts#L546).
    let mut contains_forward_decls = false;
    if optimize && !emit_declaration_only {
        let all_refs = [
            &ng_module.declarations,
            &ng_module.imports,
            &ng_module.exports,
            &ng_module.bootstrap,
        ];
        contains_forward_decls = all_refs
            .iter()
            .flat_map(|refs| refs.iter().flatten())
            .any(|r| {
                let name = r
                    .local_alias
                    .as_deref()
                    .or(r.consumer_import.as_ref().map(|i| i.symbol.as_str()))
                    .or(r.typecheck_import.as_ref().map(|i| i.symbol.as_str()));
                name.is_some_and(|name| {
                    classes.iter().any(|c| {
                        c.class_name.as_deref() == Some(name)
                            && c.span.start > class_meta.span.start
                    })
                })
            });
    }

    let has_wire_imports = ng_module.imports.is_some();
    let has_wire_exports = ng_module.exports.is_some();
    let has_wire_declarations = ng_module.declarations.is_some();
    let has_wire_bootstrap = ng_module.bootstrap.is_some();

    let kind_and_mode = if emit_declaration_only {
        // Isolated imports are kept even under `onlyPublishPublicTypingsForNgModules`
        // (upstream 5d929e57e4: the TS pipeline always passes them).
        let imports_expression = build_isolated_type_tuple_expr(
            &ng_module.isolated_imports,
            content,
            imports_manager,
            sink,
        );
        let exports_expression = build_isolated_type_tuple_expr(
            &ng_module.isolated_exports,
            content,
            imports_manager,
            sink,
        );
        (
            R3NgModuleMetadataKind::Isolated {
                imports_expression,
                exports_expression,
            },
            R3SelectorScopeMode::Omit,
        )
    } else if is_partial
        || (optimize
            && (has_wire_imports || ng_module.imports_span.is_none())
            && (has_wire_exports || ng_module.exports_span.is_none())
            && (has_wire_declarations || ng_module.declarations_span.is_none())
            && (has_wire_bootstrap || ng_module.bootstrap_span.is_none()))
    {
        let selector_scope_mode = if linker_jit_mode {
            R3SelectorScopeMode::Inline
        } else if support_jit_mode == Some(false) {
            R3SelectorScopeMode::Omit
        } else {
            R3SelectorScopeMode::SideEffect
        };
        let inline_values = is_partial || selector_scope_mode == R3SelectorScopeMode::Inline;
        let emit_scope_values = selector_scope_mode == R3SelectorScopeMode::SideEffect;

        let map_exprs =
            |refs: &Option<Vec<ReferenceMetadata>>, im: &mut ImportManager| -> Vec<OutputExpr> {
                refs.iter()
                    .flatten()
                    .map(|r| ref_to_expression(r, im))
                    .collect()
            };
        let map_type_exprs =
            |refs: &Option<Vec<ReferenceMetadata>>, im: &mut ImportManager| -> Vec<OutputExpr> {
                refs.iter()
                    .flatten()
                    .map(|r| ref_to_type_expression(r, im))
                    .collect()
            };
        let zip_refs = |values: Vec<OutputExpr>, types: Vec<OutputExpr>| -> Vec<R3Reference> {
            if values.is_empty() {
                types
                    .into_iter()
                    .map(|type_expr| R3Reference {
                        value: OutputExpr::Empty,
                        type_expr,
                    })
                    .collect()
            } else if types.is_empty() {
                values
                    .into_iter()
                    .map(|value| R3Reference {
                        type_expr: value.clone(),
                        value,
                    })
                    .collect()
            } else {
                values
                    .into_iter()
                    .zip(types)
                    .map(|(value, type_expr)| R3Reference { value, type_expr })
                    .collect()
            }
        };

        // Resolve namespaces in the exact order `processor.ts` prints them:
        // 1. `ɵmod` expression (`bootstrap`, plus `declarations`/`imports`/`exports` when inline/partial)
        let bootstrap_vals = map_exprs(&ng_module.bootstrap, imports_manager);
        let (mut decl_vals, mut import_vals, mut export_vals) = if inline_values {
            (
                map_exprs(&ng_module.declarations, imports_manager),
                map_exprs(&ng_module.imports, imports_manager),
                map_exprs(&ng_module.exports, imports_manager),
            )
        } else {
            (Vec::new(), Vec::new(), Vec::new())
        };

        // 2. `ɵmod` type annotation (`public_declarations` or `declarations`, `imports` if
        //    included, `exports`). `onlyPublishPublicTypingsForNgModules` narrows the `ɵmod` type
        //    to the declarations the module exports, and drops its imports (handler.ts#L583-L592).
        let (decl_types, public_declaration_types) = if only_publish_public_typings_for_ng_modules {
            (
                Vec::new(),
                Some(map_type_exprs(
                    &ng_module.public_declarations,
                    imports_manager,
                )),
            )
        } else {
            (map_type_exprs(&ng_module.declarations, imports_manager), None)
        };
        let import_types = if !only_publish_public_typings_for_ng_modules {
            map_type_exprs(&ng_module.imports, imports_manager)
        } else {
            Vec::new()
        };
        let export_types = map_type_exprs(&ng_module.exports, imports_manager);

        // 3. `ɵɵsetNgModuleScope` side-effect statement (`declarations`, `imports`, `exports`)
        if !inline_values && emit_scope_values {
            decl_vals = map_exprs(&ng_module.declarations, imports_manager);
            import_vals = map_exprs(&ng_module.imports, imports_manager);
            export_vals = map_exprs(&ng_module.exports, imports_manager);
        }

        let bootstrap = zip_refs(bootstrap_vals, Vec::new());
        let declarations = zip_refs(decl_vals, decl_types);
        let imports = zip_refs(import_vals, import_types);
        let exports = zip_refs(export_vals, export_types);

        (
            R3NgModuleMetadataKind::Global {
                bootstrap,
                declarations,
                public_declaration_types,
                imports,
                include_import_types: !only_publish_public_typings_for_ng_modules,
                exports,
                contains_forward_decls,
            },
            selector_scope_mode,
        )
    } else {
        // Verbatim raw expressions (ngtsc local mode). Fall back to reconstructing from resolved
        // references only when the raw span is unavailable (e.g. .d.ts).
        let map_to_var_arr = |refs: &Option<Vec<ReferenceMetadata>>, im: &mut ImportManager| {
            refs.as_ref().map(|refs| {
                OutputExpr::array(refs.iter().map(|r| ref_to_expression(r, im)).collect())
            })
        };
        let bootstrap_expression = raw_expr_from_span(&ng_module.bootstrap_span)
            .or_else(|| map_to_var_arr(&ng_module.bootstrap, imports_manager));
        let declarations_expression = raw_expr_from_span(&ng_module.declarations_span)
            .or_else(|| map_to_var_arr(&ng_module.declarations, imports_manager));
        let imports_expression = raw_expr_from_span(&ng_module.imports_span)
            .or_else(|| map_to_var_arr(&ng_module.imports, imports_manager));
        let exports_expression = raw_expr_from_span(&ng_module.exports_span)
            .or_else(|| map_to_var_arr(&ng_module.exports, imports_manager));
        (
            R3NgModuleMetadataKind::Local {
                bootstrap_expression,
                declarations_expression,
                imports_expression,
                exports_expression,
            },
            R3SelectorScopeMode::SideEffect,
        )
    };

    let ng_module_meta = R3NgModuleMetadata {
        kind: kind_and_mode.0,
        type_expr: type_expr.clone(),
        selector_scope_mode: kind_and_mode.1,
        schemas: Vec::new(),
        id,
    };
    let compile_result = if is_partial {
        crate::partial::compile_declare_ng_module(&ng_module_meta, imports_manager)
    } else {
        compile_ng_module(&ng_module_meta, imports_manager)
    };
    let compiled_mod = create_static_field(
        "ɵmod",
        &expr_to_js_single_quotes(&compile_result.expression),
        Some(&compile_result.type_text),
        !is_partial,
        is_closure_compiler_enabled,
    );

    let mut all_statements = compile_result.statements;
    if optimize && !emit_declaration_only && !is_partial {
        // Emit `ɵɵsetComponentScope` statements in the order the components appear in the NgModule's
        // `declarations` array, matching ngtsc's `scopeRegistry.getRemoteScope(decl.node)` loop
        // (processor.ts#L3399-L3402).
        let ng_module_decls = ng_module.declarations.as_deref().unwrap_or(&[]);
        scope_targets.sort_by_key(|target| {
            let name = ref_name(&target.component);
            ng_module_decls
                .iter()
                .position(|d| ref_name(d) == name)
                .unwrap_or(usize::MAX)
        });
        // Wrapped in a closure only when some declaration or import came from a `forwardRef`-like
        // resolver, and never for an empty list (handler.ts#L1032-L1040).
        let may_require_cycle_protection = ng_module.remote_scopes_may_require_cycle_protection;
        for target in scope_targets.iter() {
            let component = ref_to_expression(&target.component, imports_manager);
            let mut scope_array = |refs: &[ReferenceMetadata]| {
                let valid_refs: Vec<&ReferenceMetadata> = refs
                    .iter()
                    .filter(|r| r.local_alias.is_some() || r.consumer_import.is_some())
                    .collect();
                let array = OutputExpr::array(
                    valid_refs
                        .iter()
                        .map(|r| ref_to_expression(r, imports_manager))
                        .collect(),
                );
                if may_require_cycle_protection && !valid_refs.is_empty() {
                    // `o.fn([], [new o.ReturnStatement(array)])`: no return type.
                    OutputExpr::fn_expr_with_return_type(
                        None,
                        Vec::new(),
                        vec![OutputStmt::return_stmt(Some(array))],
                        None,
                    )
                } else {
                    array
                }
            };
            let directives = scope_array(&target.directive_refs);
            let pipes = scope_array(&target.pipe_refs);
            // Emitted unguarded: remote scoping is how a cyclic component gets its directives at
            // all, so gating it on `ngDevMode` would leave the scope unset in production builds.
            all_statements.push(OutputStmt::ExpressionStmt(OutputExpr::call(
                core(imports_manager, "ɵɵsetComponentScope"),
                vec![component, directives, pipes],
            )));
        }
    }
    let statements = all_statements
        .iter()
        .map(stmt_to_js_single_quotes)
        .collect::<Vec<_>>()
        .join("\n");

    // ɵinj.imports:
    // - LOCAL mode: the raw `imports` array elements followed by the raw `exports` array
    //   elements, each emitted verbatim (handler.ts#L670-L688).
    // - OPTIMIZE mode: the resolved+filtered `injectorImports` with `ModuleWithProviders` and
    //   unfiltered elements spliced back in verbatim (see `build_injector_imports`).
    let injector_imports = if emit_declaration_only {
        Vec::new()
    } else {
        let has_unresolved_imports = !has_wire_imports && ng_module.imports_span.is_some();
        let has_unresolved_exports = !has_wire_exports && ng_module.exports_span.is_some();
        let raw = (!optimize || has_unresolved_imports || has_unresolved_exports)
            .then(|| {
                let raw_import_els = raw_exprs_from_spans(&ng_module.local_imports_element_spans);
                let raw_export_els = raw_exprs_from_spans(&ng_module.local_exports_element_spans);
                (raw_import_els.is_some() || raw_export_els.is_some()).then(|| {
                    raw_import_els
                        .into_iter()
                        .flatten()
                        .chain(raw_export_els.into_iter().flatten())
                        .collect::<Vec<_>>()
                })
            })
            .flatten();
        match raw {
            Some(raw) => raw,
            None => build_injector_imports(
                ng_module,
                content,
                signal_debug_names,
                guards,
                imports_manager,
            ),
        }
    };
    let providers_expr = ng_module.providers_span.as_ref().map(|span| {
        OutputExpr::wrapped(slice_guarded_with(
            content,
            span,
            guards,
            function_spans,
            signal_debug_names,
        ))
    });
    let injector_result = if is_partial {
        crate::partial::compile_declare_injector(
            &type_expr,
            providers_expr,
            injector_imports,
            imports_manager,
        )
    } else {
        compile_injector(
            &type_expr,
            providers_expr,
            injector_imports,
            imports_manager,
        )
    };
    let compiled_inj = create_static_field(
        "ɵinj",
        &expr_to_js_single_quotes(&injector_result.expression),
        Some(&injector_result.type_text),
        !is_partial,
        is_closure_compiler_enabled,
    );

    CompiledNgModule {
        compiled_mod,
        compiled_inj,
        statements,
    }
}

/// `buildIsolatedTypeTupleExpr` (`src/processor.ts`): the `emitDeclarationOnly` type tuple of
/// an `imports`/`exports` value.
fn build_isolated_type_tuple_expr(
    tuple: &Option<IsolatedTypeTupleMetadata>,
    content: &str,
    imports_manager: &mut ImportManager,
    sink: &mut crate::diagnostics::DiagnosticSink<'_>,
) -> Option<OutputExpr> {
    let tuple = tuple.as_ref()?;
    let element_exprs: Vec<OutputExpr> = tuple
        .elements
        .iter()
        .map(|el| build_isolated_type_element_expr(el, content, imports_manager, sink))
        .collect();
    if tuple.is_array_literal {
        Some(OutputExpr::array(element_exprs))
    } else {
        element_exprs.into_iter().next()
    }
}

fn build_isolated_type_element_expr(
    el: &ng_analyze::IsolatedTypeElementMetadata,
    content: &str,
    imports_manager: &mut ImportManager,
    sink: &mut crate::diagnostics::DiagnosticSink<'_>,
) -> OutputExpr {
    let typeof_expr = |e: OutputExpr| OutputExpr::unary(UnaryOperator::Typeof, e);
    match el.kind {
        IsolatedTypeElementKind::Typeof => {
            if let Some(first) = el.references.as_ref().and_then(|r| r.first()) {
                typeof_expr(ref_to_type_expression(first, imports_manager))
            } else if let Some(span) = &el.span {
                typeof_expr(OutputExpr::wrapped(
                    &content[span.start as usize..span.end as usize],
                ))
            } else {
                OutputExpr::wrapped("never")
            }
        }
        IsolatedTypeElementKind::CallReturnType => {
            let callee_text = el
                .span
                .as_ref()
                .map(|s| &content[s.start as usize..s.end as usize])
                .unwrap_or("never");
            OutputExpr::wrapped(format!("ReturnType<typeof {}>", callee_text))
        }
        IsolatedTypeElementKind::ReferenceTuple => {
            if let Some(elements) = el.elements.as_ref().filter(|e| !e.is_empty()) {
                OutputExpr::array(
                    elements
                        .iter()
                        .map(|child| {
                            build_isolated_type_element_expr(child, content, imports_manager, sink)
                        })
                        .collect(),
                )
            } else {
                OutputExpr::array(
                    el.references
                        .iter()
                        .flatten()
                        .map(|r| typeof_expr(ref_to_type_expression(r, imports_manager)))
                        .collect(),
                )
            }
        }
        IsolatedTypeElementKind::Never => {
            sink.report(
                crate::diagnostics::ErrorCode::LocalCompilationUnsupportedExpression,
                "In experimental declaration-only emission mode, this expression is not supported in NgModule imports/exports as it cannot be referenced with 'typeof'. Use a direct reference or a supported call.",
                el.span.map(|s| oxc_span::Span::new(s.start, s.end)),
            );
            OutputExpr::wrapped("never")
        }
    }
}

/// Port of `buildInjectorImports` (`src/processor.ts`): the OPTIMIZE-mode `ɵinj.imports` list,
/// resolved references with the `injectorImportRawSpans` elements spliced in verbatim.
fn build_injector_imports(
    ng_module: &WireNgModule,
    content: &str,
    signal_debug_names: &[SourceInsertion],
    guards: &[SpanMetadata],
    imports_manager: &mut ImportManager,
) -> Vec<OutputExpr> {
    let refs: Vec<&ReferenceMetadata> = match &ng_module.injector_imports {
        Some(injector_imports) => injector_imports.iter().collect(),
        None => ng_module
            .imports
            .iter()
            .flatten()
            .chain(ng_module.exports.iter().flatten())
            .collect(),
    };
    let mut import_exprs: Vec<OutputExpr> = refs
        .into_iter()
        .map(|r| ref_to_expression(r, imports_manager))
        .collect();

    // Raw indices were computed against `injectorImports`; if that failed to lower and the
    // fallback above was used, they are meaningless — skip splicing.
    if let (Some(raws), Some(_)) = (
        &ng_module.injector_import_raw_spans,
        &ng_module.injector_imports,
    ) {
        let mut raws: Vec<_> = raws.iter().collect();
        raws.sort_by_key(|r| r.index);
        for raw in raws {
            let index = raw.index as usize;
            assert!(
                index <= import_exprs.len(),
                "ɵinj.imports raw index {} exceeds resolved import count {}; flattened-count model desynced from wire references",
                index,
                import_exprs.len()
            );
            import_exprs.insert(
                index,
                OutputExpr::wrapped(slice_guarded(
                    content,
                    &raw.span,
                    guards,
                    signal_debug_names,
                )),
            );
        }
    }
    import_exprs
}
