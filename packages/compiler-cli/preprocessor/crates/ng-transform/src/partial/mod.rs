//! Partial compilation (`compilationMode: "partial"`): ports of upstream
//! `packages/compiler/src/render3/partial/*` (`factory.ts`, `pipe.ts`, `injectable.ts`,
//! `service.ts`, `ng_module.ts`, `injector.ts`, `directive.ts`, `component.ts`,
//! `class_metadata.ts`, `util.ts`), producing `ɵɵngDeclare*` calls for the Angular linker.

use ng_analyze::analyzer::{AngularField, InjectableData, ProviderFieldData, ServiceData};
use ng_analyze::{ClassMetadata, ControlCreateMetadata, SpanMetadata};
use ng_template_parser::r3_ast::{
    DeferredBlock, DeferredBlockError, DeferredBlockLoading, DeferredBlockPlaceholder,
    ForLoopBlock, ForLoopBlockEmpty, IfBlock, IfBlockBranch, Node, SwitchBlock, SwitchBlockCase,
    SwitchBlockCaseGroup, Visitor,
};
use ng_template_pipeline::output::{
    expr_to_js_single_quotes, FnParam, OutputAstPrinter, OutputExpr, OutputLiteralMapEntry,
    PrintedMapping, SourceSpan,
};
use ng_template_pipeline::DeferMetadata;

use crate::component::{ComponentInputInfo, ComponentOutputInfo};
use crate::component_dependencies::{DeclarationListEmitMode, PartialTemplateDependency};
use crate::defer::R3DeferPerComponentDependency;
use crate::factory::{
    create_factory_type, FactoryTarget, R3CompiledFactory, R3ConstructorFactoryMetadata,
    R3DependencyMetadata, R3FactoryDeps,
};
use crate::host::HostDirectiveInfo;
use crate::host_bindings::PartialHostMetadata;
use crate::import_manager::ImportManager;
use crate::metadata::{
    build_class_metadata_input, compile_component_metadata_async_resolver, compile_ctor_parameters,
    DecoratorToEmit,
};
use crate::module::{
    create_ng_module_type, create_static_field, ref_to_expression, refs_to_array, slice_guarded,
    R3CompiledDefinition, R3NgModuleMetadata, R3NgModuleMetadataKind, SourceInsertion,
};

const PLACEHOLDER_VERSION: &str = "0.0.0-PLACEHOLDER";
const FACTORY_MIN_VERSION: &str = "12.0.0";
const PIPE_MIN_VERSION: &str = "14.0.0";
const INJECTABLE_MIN_VERSION: &str = "12.0.0";
const SERVICE_MIN_VERSION: &str = "22.0.0";
const NG_MODULE_MIN_VERSION: &str = "14.0.0";
const INJECTOR_MIN_VERSION: &str = "12.0.0";
const CLASS_METADATA_MIN_VERSION: &str = "12.0.0";
const CLASS_METADATA_ASYNC_MIN_VERSION: &str = "18.0.0";

fn core_ns(imports: &mut ImportManager) -> OutputExpr {
    OutputExpr::variable(imports.get_or_create_namespace("@angular/core"))
}

fn core_expr(imports: &mut ImportManager, name: &str) -> OutputExpr {
    OutputExpr::external(Some(imports.get_or_create_namespace("@angular/core")), name)
}

/// Upstream `generateForwardRef`: `i0.forwardRef((): any => expr)`.
fn generate_forward_ref(expr: OutputExpr, imports: &mut ImportManager) -> OutputExpr {
    OutputExpr::call(
        core_expr(imports, "forwardRef"),
        vec![OutputExpr::arrow_function(
            Vec::new(),
            expr,
            Some("any".to_string()),
        )],
    )
}

/// Upstream `isUnsafeObjectKey`: `/[-.]/`.
fn is_unsafe_object_key(key: &str) -> bool {
    key.contains('-') || key.contains('.')
}

/// Mirrors `DefinitionMap.set`: replaces an existing property in place or appends a new unquoted
/// property.
fn set_map_entry(entries: &mut Vec<OutputLiteralMapEntry>, key: &str, value: OutputExpr) {
    for entry in entries.iter_mut() {
        if let OutputLiteralMapEntry::Property {
            key: existing_key,
            value: existing_val,
            ..
        } = entry
        {
            if existing_key == key {
                *existing_val = value;
                return;
            }
        }
    }
    entries.push(OutputLiteralMapEntry::property(key, value));
}

/// Upstream `compileDependencies` (`partial/util.ts`).
fn compile_dependencies(deps: &R3FactoryDeps) -> OutputExpr {
    match deps {
        R3FactoryDeps::Invalid => OutputExpr::single_quote_string("invalid"),
        R3FactoryDeps::Inherited => OutputExpr::null(),
        R3FactoryDeps::Valid(list) => {
            OutputExpr::array(list.iter().map(compile_dependency).collect())
        }
    }
}

/// Upstream `compileDependency` (`partial/util.ts`).
fn compile_dependency(dep: &R3DependencyMetadata) -> OutputExpr {
    let mut entries = Vec::new();
    if let Some(token) = &dep.token {
        entries.push(OutputLiteralMapEntry::property("token", token.clone()));
    }
    if dep.attribute_name_type.is_some() {
        entries.push(OutputLiteralMapEntry::property(
            "attribute",
            OutputExpr::bool(true),
        ));
    }
    if dep.host {
        entries.push(OutputLiteralMapEntry::property(
            "host",
            OutputExpr::bool(true),
        ));
    }
    if dep.optional {
        entries.push(OutputLiteralMapEntry::property(
            "optional",
            OutputExpr::bool(true),
        ));
    }
    if dep.self_ {
        entries.push(OutputLiteralMapEntry::property(
            "self",
            OutputExpr::bool(true),
        ));
    }
    if dep.skip_self {
        entries.push(OutputLiteralMapEntry::property(
            "skipSelf",
            OutputExpr::bool(true),
        ));
    }
    OutputExpr::LiteralMap(entries)
}

fn factory_target_name(target: FactoryTarget) -> &'static str {
    match target {
        FactoryTarget::Directive => "Directive",
        FactoryTarget::Component => "Component",
        FactoryTarget::Injectable => "Injectable",
        FactoryTarget::Pipe => "Pipe",
        FactoryTarget::NgModule => "NgModule",
        FactoryTarget::Service => "Service",
    }
}

/// Upstream `compileDeclareFactoryFunction` (`partial/factory.ts`).
pub fn compile_declare_factory_function(
    meta: &R3ConstructorFactoryMetadata<'_>,
    imports: &mut ImportManager,
) -> R3CompiledFactory {
    let entries = vec![
        OutputLiteralMapEntry::property(
            "minVersion",
            OutputExpr::single_quote_string(FACTORY_MIN_VERSION),
        ),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("ngImport", core_ns(imports)),
        OutputLiteralMapEntry::property("type", meta.type_expr.clone()),
        OutputLiteralMapEntry::property("deps", compile_dependencies(meta.deps)),
        OutputLiteralMapEntry::property(
            "target",
            core_expr(imports, "ɵɵFactoryTarget").prop(factory_target_name(meta.target)),
        ),
    ];
    let expression = OutputExpr::call(
        core_expr(imports, "ɵɵngDeclareFactory"),
        vec![OutputExpr::LiteralMap(entries)],
    );
    let type_text = create_factory_type(meta, imports);
    R3CompiledFactory {
        expression,
        pure: false,
        type_text,
    }
}

/// Upstream `compileDeclarePipeFromMetadata` (`partial/pipe.ts`), formatted as `static ɵpipe`.
#[allow(clippy::too_many_arguments)]
pub fn format_declare_pipe_member(
    class_name: &str,
    decl_class_type: &str,
    pipe_name: &str,
    declared_name: Option<&str>,
    pure: bool,
    standalone: bool,
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
) -> String {
    let mut entries = vec![
        OutputLiteralMapEntry::property(
            "minVersion",
            OutputExpr::single_quote_string(PIPE_MIN_VERSION),
        ),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("ngImport", core_ns(imports)),
        OutputLiteralMapEntry::property("type", OutputExpr::variable(class_name)),
        OutputLiteralMapEntry::property("isStandalone", OutputExpr::bool(standalone)),
        OutputLiteralMapEntry::property("name", OutputExpr::single_quote_string(pipe_name)),
    ];
    if !pure {
        entries.push(OutputLiteralMapEntry::property(
            "pure",
            OutputExpr::bool(false),
        ));
    }
    let expr = OutputExpr::call(
        core_expr(imports, "ɵɵngDeclarePipe"),
        vec![OutputExpr::LiteralMap(entries)],
    );
    let core = imports.get_or_create_namespace("@angular/core");
    let decl_type = crate::pipe::compile_pipe_declaration_type(
        &core,
        decl_class_type,
        declared_name,
        standalone,
    );
    create_static_field(
        "ɵpipe",
        &expr_to_js_single_quotes(&expr),
        Some(&decl_type),
        false,
        is_closure_compiler_enabled,
    )
}

fn slice_provider_field(
    field: &ProviderFieldData,
    source_text: &str,
    guards: &[SpanMetadata],
    signal_debug_names: &[SourceInsertion],
) -> Option<String> {
    (field.span.end as usize <= source_text.len()).then(|| {
        slice_guarded(
            source_text,
            &SpanMetadata::from_byte_span(field.span),
            guards,
            signal_debug_names,
        )
        .trim()
        .to_string()
    })
}

/// Upstream `compileDeclareInjectableFromMetadata` (`partial/injectable.ts`), formatted as
/// `static ɵprov`.
#[allow(clippy::too_many_arguments)]
pub fn format_declare_injectable_member(
    class_name: &str,
    inj_data: &InjectableData,
    source_text: &str,
    guards: &[SpanMetadata],
    signal_debug_names: &[SourceInsertion],
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
) -> String {
    let mut entries = vec![
        OutputLiteralMapEntry::property(
            "minVersion",
            OutputExpr::single_quote_string(INJECTABLE_MIN_VERSION),
        ),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("ngImport", core_ns(imports)),
        OutputLiteralMapEntry::property("type", OutputExpr::variable(class_name)),
    ];

    let wrap_provider_field = |field: &ProviderFieldData, imports: &mut ImportManager| {
        let text = slice_provider_field(field, source_text, guards, signal_debug_names)?;
        let expr = OutputExpr::wrapped(text);
        Some(if field.is_forward_ref {
            generate_forward_ref(expr, imports)
        } else {
            expr
        })
    };

    if let Some(provided_in) = &inj_data.provided_in {
        if let Some(text) =
            slice_provider_field(provided_in, source_text, guards, signal_debug_names)
        {
            if text != "null" {
                let expr = OutputExpr::wrapped(text);
                let val = if provided_in.is_forward_ref {
                    generate_forward_ref(expr, imports)
                } else {
                    expr
                };
                entries.push(OutputLiteralMapEntry::property("providedIn", val));
            }
        }
    }

    // Strict precedence order mirroring `ngtsc` and `processor.ts`:
    // `useValue` -> `useExisting` -> `useClass` -> `useFactory`.
    let has_use_class_or_factory = if let Some(field) = &inj_data.use_value {
        if let Some(expr) = wrap_provider_field(field, imports) {
            entries.push(OutputLiteralMapEntry::property("useValue", expr));
        }
        false
    } else if let Some(field) = &inj_data.use_existing {
        if let Some(expr) = wrap_provider_field(field, imports) {
            entries.push(OutputLiteralMapEntry::property("useExisting", expr));
        }
        false
    } else if let Some(field) = &inj_data.use_class {
        if let Some(expr) = wrap_provider_field(field, imports) {
            entries.push(OutputLiteralMapEntry::property("useClass", expr));
        }
        true
    } else if let Some(field) = &inj_data.use_factory {
        if let Some(text) = slice_provider_field(field, source_text, guards, signal_debug_names) {
            entries.push(OutputLiteralMapEntry::property(
                "useFactory",
                OutputExpr::wrapped(text),
            ));
        }
        true
    } else {
        false
    };

    if has_use_class_or_factory {
        if let Some(deps) = &inj_data.deps {
            let compiled_deps: Vec<OutputExpr> = deps
                .iter()
                .map(|d| {
                    let token = d.token_span.and_then(|span| {
                        (span.end as usize <= source_text.len()).then(|| {
                            OutputExpr::wrapped(
                                slice_guarded(
                                    source_text,
                                    &SpanMetadata::from_byte_span(span),
                                    guards,
                                    signal_debug_names,
                                )
                                .trim()
                                .to_string(),
                            )
                        })
                    });
                    compile_dependency(&R3DependencyMetadata {
                        token,
                        attribute_name_type: None,
                        host: d.host,
                        optional: d.optional,
                        self_: d.self_qualifier,
                        skip_self: d.skip_self,
                    })
                })
                .collect();
            entries.push(OutputLiteralMapEntry::property(
                "deps",
                OutputExpr::array(compiled_deps),
            ));
        }
    }

    let expr = OutputExpr::call(
        core_expr(imports, "ɵɵngDeclareInjectable"),
        vec![OutputExpr::LiteralMap(entries)],
    );
    let core = imports.get_or_create_namespace("@angular/core");
    let prov_type = format!("{core}.ɵɵInjectableDeclaration<any>");
    create_static_field(
        "ɵprov",
        &expr_to_js_single_quotes(&expr),
        Some(&prov_type),
        false,
        is_closure_compiler_enabled,
    )
}

/// Upstream `compileDeclareServiceFromMetadata` (`partial/service.ts`), formatted as `static ɵprov`.
#[allow(clippy::too_many_arguments)]
pub fn format_declare_service_member(
    class_name: &str,
    srv_data: &ServiceData,
    source_text: &str,
    guards: &[SpanMetadata],
    signal_debug_names: &[SourceInsertion],
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
) -> String {
    let mut entries = vec![
        OutputLiteralMapEntry::property(
            "minVersion",
            OutputExpr::single_quote_string(SERVICE_MIN_VERSION),
        ),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("ngImport", core_ns(imports)),
        OutputLiteralMapEntry::property("type", OutputExpr::variable(class_name)),
    ];

    if srv_data.auto_provided == Some(false) {
        entries.push(OutputLiteralMapEntry::property(
            "autoProvided",
            OutputExpr::bool(false),
        ));
    }

    if let Some(factory) = &srv_data.factory {
        if let Some(text) = slice_provider_field(factory, source_text, guards, signal_debug_names) {
            entries.push(OutputLiteralMapEntry::property(
                "factory",
                OutputExpr::wrapped(text),
            ));
        }
    }

    let expr = OutputExpr::call(
        core_expr(imports, "ɵɵngDeclareService"),
        vec![OutputExpr::LiteralMap(entries)],
    );
    let core = imports.get_or_create_namespace("@angular/core");
    let prov_type = format!("{core}.ɵɵInjectableDeclaration<any>");
    create_static_field(
        "ɵprov",
        &expr_to_js_single_quotes(&expr),
        Some(&prov_type),
        false,
        is_closure_compiler_enabled,
    )
}

/// Upstream `compileDeclareNgModuleFromMetadata` (`partial/ng_module.ts`).
pub fn compile_declare_ng_module(
    meta: &R3NgModuleMetadata,
    imports_manager: &mut ImportManager,
) -> R3CompiledDefinition {
    let mut entries = vec![
        OutputLiteralMapEntry::property(
            "minVersion",
            OutputExpr::single_quote_string(NG_MODULE_MIN_VERSION),
        ),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("ngImport", core_ns(imports_manager)),
        OutputLiteralMapEntry::property("type", meta.type_expr.clone()),
    ];

    if let R3NgModuleMetadataKind::Global {
        bootstrap,
        declarations,
        imports,
        exports,
        contains_forward_decls,
        ..
    } = &meta.kind
    {
        if !bootstrap.is_empty() {
            entries.push(OutputLiteralMapEntry::property(
                "bootstrap",
                refs_to_array(bootstrap, *contains_forward_decls),
            ));
        }
        if !declarations.is_empty() {
            entries.push(OutputLiteralMapEntry::property(
                "declarations",
                refs_to_array(declarations, *contains_forward_decls),
            ));
        }
        if !imports.is_empty() {
            entries.push(OutputLiteralMapEntry::property(
                "imports",
                refs_to_array(imports, *contains_forward_decls),
            ));
        }
        if !exports.is_empty() {
            entries.push(OutputLiteralMapEntry::property(
                "exports",
                refs_to_array(exports, *contains_forward_decls),
            ));
        }
    }

    if !meta.schemas.is_empty() {
        entries.push(OutputLiteralMapEntry::property(
            "schemas",
            OutputExpr::array(meta.schemas.clone()),
        ));
    }

    if let Some(id) = &meta.id {
        entries.push(OutputLiteralMapEntry::property("id", id.clone()));
    }

    let expression = OutputExpr::call(
        core_expr(imports_manager, "ɵɵngDeclareNgModule"),
        vec![OutputExpr::LiteralMap(entries)],
    );
    let type_text = create_ng_module_type(meta, imports_manager);
    R3CompiledDefinition {
        expression,
        type_text,
        statements: Vec::new(),
    }
}

/// Upstream `compileDeclareInjectorFromMetadata` (`partial/injector.ts`).
pub fn compile_declare_injector(
    type_expr: &OutputExpr,
    providers: Option<OutputExpr>,
    imports: Vec<OutputExpr>,
    imports_manager: &mut ImportManager,
) -> R3CompiledDefinition {
    let mut entries = vec![
        OutputLiteralMapEntry::property(
            "minVersion",
            OutputExpr::single_quote_string(INJECTOR_MIN_VERSION),
        ),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("ngImport", core_ns(imports_manager)),
        OutputLiteralMapEntry::property("type", type_expr.clone()),
    ];
    if let Some(providers) = providers {
        entries.push(OutputLiteralMapEntry::property("providers", providers));
    }
    if !imports.is_empty() {
        entries.push(OutputLiteralMapEntry::property(
            "imports",
            OutputExpr::array(imports),
        ));
    }
    let expression = OutputExpr::call(
        core_expr(imports_manager, "ɵɵngDeclareInjector"),
        vec![OutputExpr::LiteralMap(entries)],
    );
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

/// Predicate of a query in partial compilation (`string[] | MaybeForwardRefExpression`).
#[derive(Clone, Debug)]
pub enum PartialQueryPredicate {
    Selectors(Vec<String>),
    Expression { text: String, is_forward_ref: bool },
}

/// Extracted query metadata for partial compilation (`R3QueryMetadata`), keeping selectors inline
/// (without `ConstantPool` hoisting) and preserving `is_forward_ref`.
#[derive(Clone, Debug)]
pub struct PartialQueryMeta {
    pub property_name: String,
    pub first: bool,
    pub predicate: PartialQueryPredicate,
    pub descendants: bool,
    pub emit_distinct_changes_only: bool,
    pub read: Option<String>,
    pub is_static: bool,
    pub is_signal: bool,
}

/// Extracts `(content_queries, view_queries)` for partial compilation in ngtsc's 8-group order,
/// omitting invalid decorator predicates and without touching a `ConstantPool`.
pub fn extract_partial_queries(
    fields: &[AngularField],
    source_text: &str,
) -> (Vec<PartialQueryMeta>, Vec<PartialQueryMeta>) {
    let mut content_queries = Vec::new();
    let mut view_queries = Vec::new();

    for &(want_view, want_group) in &[
        (false, 0u8),
        (false, 1),
        (false, 2),
        (false, 3),
        (true, 0),
        (true, 1),
        (true, 2),
        (true, 3),
    ] {
        for field in fields {
            let AngularField::Query(q) = field else {
                continue;
            };
            if crate::adapter::has_invalid_decorator_predicate(&q.predicate) {
                continue;
            }
            if q.is_view != want_view {
                continue;
            }
            let group = if q.property_span.is_none() {
                3u8
            } else if q.is_signal {
                0
            } else if q.first {
                1
            } else {
                2
            };
            if group != want_group {
                continue;
            }

            let predicate = if let Some(selectors) = q.predicate.selectors() {
                PartialQueryPredicate::Selectors(selectors)
            } else {
                let text = source_text
                    .get(q.predicate_span.start as usize..q.predicate_span.end as usize)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                PartialQueryPredicate::Expression {
                    text,
                    is_forward_ref: q.is_forward_ref,
                }
            };

            let read = q.read_span.and_then(|span| {
                source_text
                    .get(span.start as usize..span.end as usize)
                    .map(|s| s.trim().to_string())
            });

            let meta = PartialQueryMeta {
                property_name: q.property_name.clone(),
                first: q.first,
                predicate,
                descendants: q.descendants,
                emit_distinct_changes_only: q.emit_distinct_changes_only,
                read,
                is_static: q.is_static,
                is_signal: q.is_signal,
            };

            if q.is_view {
                view_queries.push(meta);
            } else {
                content_queries.push(meta);
            }
        }
    }

    (content_queries, view_queries)
}

/// Formats the content-queries type parameter of `ɵɵDirectiveDeclaration` / `ɵɵComponentDeclaration`
/// from [`PartialQueryMeta`], matching `crate::component::format_queries_type`.
pub fn format_partial_queries_type(content_queries: &[PartialQueryMeta]) -> String {
    if content_queries.is_empty() {
        return "never".to_string();
    }
    let mut names: Vec<String> = content_queries
        .iter()
        .filter(|q| q.is_signal)
        .map(|q| crate::abstract_emitter::escape_identifier(&q.property_name, true, false))
        .collect();
    names.extend(
        content_queries
            .iter()
            .filter(|q| !q.is_signal)
            .map(|q| crate::abstract_emitter::escape_identifier(&q.property_name, true, false)),
    );
    format!("[{}]", names.join(", "))
}

/// Inputs shared by `ɵɵngDeclareDirective` and `ɵɵngDeclareComponent`.
pub struct PartialDirectiveInput<'a> {
    pub class_name: &'a str,
    pub decl_class_type: &'a str,
    pub selector: Option<&'a str>,
    pub standalone: bool,
    pub inputs: &'a [ComponentInputInfo],
    pub outputs: &'a [ComponentOutputInfo],
    pub host: &'a PartialHostMetadata,
    pub providers: Option<&'a str>,
    pub content_queries: &'a [PartialQueryMeta],
    pub view_queries: &'a [PartialQueryMeta],
    pub export_as: &'a [String],
    pub uses_inheritance: bool,
    pub uses_on_changes: bool,
    pub control_create: Option<&'a ControlCreateMetadata>,
    pub host_directives: &'a [HostDirectiveInfo],
    pub signals: bool,
}

/// Upstream `getMinimumVersionForPartialOutput` (`partial/directive.ts`).
fn directive_min_version(meta: &PartialDirectiveInput<'_>) -> &'static str {
    let mut min_version = "14.0.0";

    if meta.inputs.iter().any(|i| i.transform_fn.is_some()) {
        min_version = "16.1.0";
    }
    if needs_new_input_partial_output(meta.inputs) {
        min_version = "17.1.0";
    }
    if meta.content_queries.iter().any(|q| q.is_signal)
        || meta.view_queries.iter().any(|q| q.is_signal)
    {
        min_version = "17.2.0";
    }
    min_version
}

fn needs_new_input_partial_output(inputs: &[ComponentInputInfo]) -> bool {
    inputs.iter().any(|i| i.is_signal)
}

fn compile_inputs_partial(inputs: &[ComponentInputInfo]) -> Option<OutputExpr> {
    if inputs.is_empty() {
        return None;
    }
    let use_new_format = needs_new_input_partial_output(inputs);
    let entries = inputs
        .iter()
        .map(|inp| {
            let value = if use_new_format {
                OutputExpr::LiteralMap(vec![
                    OutputLiteralMapEntry::property(
                        "classPropertyName",
                        OutputExpr::single_quote_string(&inp.class_prop),
                    ),
                    OutputLiteralMapEntry::property(
                        "publicName",
                        OutputExpr::single_quote_string(&inp.public_alias),
                    ),
                    OutputLiteralMapEntry::property("isSignal", OutputExpr::bool(inp.is_signal)),
                    OutputLiteralMapEntry::property("isRequired", OutputExpr::bool(inp.required)),
                    OutputLiteralMapEntry::property(
                        "transformFunction",
                        inp.transform_fn
                            .as_ref()
                            .map_or_else(OutputExpr::null, OutputExpr::wrapped),
                    ),
                ])
            } else {
                let different_name = inp.public_alias != inp.class_prop;
                if different_name || inp.transform_fn.is_some() {
                    let mut values = vec![
                        OutputExpr::single_quote_string(&inp.public_alias),
                        OutputExpr::single_quote_string(&inp.class_prop),
                    ];
                    if let Some(tf) = &inp.transform_fn {
                        values.push(OutputExpr::wrapped(tf));
                    }
                    OutputExpr::array(values)
                } else {
                    OutputExpr::single_quote_string(&inp.public_alias)
                }
            };
            OutputLiteralMapEntry::Property {
                key: inp.class_prop.clone(),
                quoted: is_unsafe_object_key(&inp.class_prop),
                value,
                leading_comments: Vec::new(),
            }
        })
        .collect();
    Some(OutputExpr::LiteralMap(entries))
}

fn compile_outputs_partial(outputs: &[ComponentOutputInfo]) -> Option<OutputExpr> {
    if outputs.is_empty() {
        return None;
    }
    let entries = outputs
        .iter()
        .map(|out| OutputLiteralMapEntry::Property {
            key: out.class_prop.clone(),
            quoted: is_unsafe_object_key(&out.class_prop),
            value: OutputExpr::single_quote_string(&out.public_alias),
            leading_comments: Vec::new(),
        })
        .collect();
    Some(OutputExpr::LiteralMap(entries))
}

fn compile_host_metadata(host: &PartialHostMetadata) -> Option<OutputExpr> {
    if host.is_empty() {
        return None;
    }
    let mut entries = Vec::new();
    if !host.attributes.is_empty() {
        let attrs = host
            .attributes
            .iter()
            .map(|(k, v)| OutputLiteralMapEntry::quoted_property(k.clone(), v.clone()))
            .collect();
        entries.push(OutputLiteralMapEntry::property(
            "attributes",
            OutputExpr::LiteralMap(attrs),
        ));
    }
    if !host.listeners.is_empty() {
        let listeners = host
            .listeners
            .iter()
            .map(|(k, v)| {
                OutputLiteralMapEntry::quoted_property(
                    k.clone(),
                    OutputExpr::single_quote_string(v),
                )
            })
            .collect();
        entries.push(OutputLiteralMapEntry::property(
            "listeners",
            OutputExpr::LiteralMap(listeners),
        ));
    }
    if !host.properties.is_empty() {
        let props = host
            .properties
            .iter()
            .map(|(k, v)| {
                OutputLiteralMapEntry::quoted_property(
                    k.clone(),
                    OutputExpr::single_quote_string(v),
                )
            })
            .collect();
        entries.push(OutputLiteralMapEntry::property(
            "properties",
            OutputExpr::LiteralMap(props),
        ));
    }
    if let Some(style) = &host.style_attribute {
        if !style.is_empty() {
            entries.push(OutputLiteralMapEntry::property(
                "styleAttribute",
                OutputExpr::single_quote_string(style),
            ));
        }
    }
    if let Some(class) = &host.class_attribute {
        if !class.is_empty() {
            entries.push(OutputLiteralMapEntry::property(
                "classAttribute",
                OutputExpr::single_quote_string(class),
            ));
        }
    }
    (!entries.is_empty()).then_some(OutputExpr::LiteralMap(entries))
}

fn compile_query(query: &PartialQueryMeta, imports: &mut ImportManager) -> OutputExpr {
    let mut entries = vec![OutputLiteralMapEntry::property(
        "propertyName",
        OutputExpr::single_quote_string(&query.property_name),
    )];
    if query.first {
        entries.push(OutputLiteralMapEntry::property(
            "first",
            OutputExpr::bool(true),
        ));
    }
    let predicate_expr = match &query.predicate {
        PartialQueryPredicate::Selectors(sels) => {
            OutputExpr::array(sels.iter().map(OutputExpr::single_quote_string).collect())
        }
        PartialQueryPredicate::Expression {
            text,
            is_forward_ref,
        } => {
            let expr = OutputExpr::wrapped(text);
            if *is_forward_ref {
                generate_forward_ref(expr, imports)
            } else {
                expr
            }
        }
    };
    entries.push(OutputLiteralMapEntry::property("predicate", predicate_expr));
    if !query.emit_distinct_changes_only {
        entries.push(OutputLiteralMapEntry::property(
            "emitDistinctChangesOnly",
            OutputExpr::bool(false),
        ));
    }
    if query.descendants {
        entries.push(OutputLiteralMapEntry::property(
            "descendants",
            OutputExpr::bool(true),
        ));
    }
    if let Some(read) = &query.read {
        entries.push(OutputLiteralMapEntry::property(
            "read",
            OutputExpr::wrapped(read),
        ));
    }
    if query.is_static {
        entries.push(OutputLiteralMapEntry::property(
            "static",
            OutputExpr::bool(true),
        ));
    }
    if query.is_signal {
        entries.push(OutputLiteralMapEntry::property(
            "isSignal",
            OutputExpr::bool(true),
        ));
    }
    OutputExpr::LiteralMap(entries)
}

fn compile_host_directives(
    host_directives: &[HostDirectiveInfo],
    imports: &mut ImportManager,
) -> OutputExpr {
    let items = host_directives
        .iter()
        .map(|hd| {
            let dir_expr = OutputExpr::wrapped(hd.directive());
            let dir_value = if hd.is_forward_ref() {
                generate_forward_ref(dir_expr, imports)
            } else {
                dir_expr
            };
            let mut keys = vec![OutputLiteralMapEntry::property("directive", dir_value)];
            if let HostDirectiveInfo::Config {
                inputs, outputs, ..
            } = hd
            {
                if !inputs.is_empty() {
                    let arr = inputs
                        .iter()
                        .flat_map(|b| {
                            [
                                OutputExpr::single_quote_string(&b.source_name),
                                OutputExpr::single_quote_string(&b.alias),
                            ]
                        })
                        .collect();
                    keys.push(OutputLiteralMapEntry::property(
                        "inputs",
                        OutputExpr::array(arr),
                    ));
                }
                if !outputs.is_empty() {
                    let arr = outputs
                        .iter()
                        .flat_map(|b| {
                            [
                                OutputExpr::single_quote_string(&b.source_name),
                                OutputExpr::single_quote_string(&b.alias),
                            ]
                        })
                        .collect();
                    keys.push(OutputLiteralMapEntry::property(
                        "outputs",
                        OutputExpr::array(arr),
                    ));
                }
            }
            OutputExpr::LiteralMap(keys)
        })
        .collect();
    OutputExpr::array(items)
}

/// Upstream `createDirectiveDefinitionMap` (`partial/directive.ts`).
fn create_directive_definition_map(
    meta: &PartialDirectiveInput<'_>,
    imports: &mut ImportManager,
) -> Vec<OutputLiteralMapEntry> {
    let min_version = directive_min_version(meta);
    let mut entries = vec![
        OutputLiteralMapEntry::property("minVersion", OutputExpr::single_quote_string(min_version)),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("type", OutputExpr::variable(meta.class_name)),
        OutputLiteralMapEntry::property("isStandalone", OutputExpr::bool(meta.standalone)),
    ];

    if let Some(selector) = meta.selector.filter(|s| !s.is_empty()) {
        entries.push(OutputLiteralMapEntry::property(
            "selector",
            OutputExpr::single_quote_string(selector),
        ));
    }

    if let Some(inputs) = compile_inputs_partial(meta.inputs) {
        entries.push(OutputLiteralMapEntry::property("inputs", inputs));
    }

    if let Some(outputs) = compile_outputs_partial(meta.outputs) {
        entries.push(OutputLiteralMapEntry::property("outputs", outputs));
    }

    if let Some(host) = compile_host_metadata(meta.host) {
        entries.push(OutputLiteralMapEntry::property("host", host));
    }

    if let Some(providers) = meta.providers {
        entries.push(OutputLiteralMapEntry::property(
            "providers",
            OutputExpr::wrapped(providers),
        ));
    }

    if !meta.content_queries.is_empty() {
        let queries = meta
            .content_queries
            .iter()
            .map(|q| compile_query(q, imports))
            .collect();
        entries.push(OutputLiteralMapEntry::property(
            "queries",
            OutputExpr::array(queries),
        ));
    }

    if !meta.view_queries.is_empty() {
        let view_queries = meta
            .view_queries
            .iter()
            .map(|q| compile_query(q, imports))
            .collect();
        entries.push(OutputLiteralMapEntry::property(
            "viewQueries",
            OutputExpr::array(view_queries),
        ));
    }

    if !meta.export_as.is_empty() {
        let export_as = meta
            .export_as
            .iter()
            .map(OutputExpr::single_quote_string)
            .collect();
        entries.push(OutputLiteralMapEntry::property(
            "exportAs",
            OutputExpr::array(export_as),
        ));
    }

    if meta.uses_inheritance {
        entries.push(OutputLiteralMapEntry::property(
            "usesInheritance",
            OutputExpr::bool(true),
        ));
    }

    if meta.uses_on_changes {
        entries.push(OutputLiteralMapEntry::property(
            "usesOnChanges",
            OutputExpr::bool(true),
        ));
    }

    if let Some(control) = meta.control_create {
        let pass_through = match &control.pass_through_input {
            Some(name) => OutputExpr::single_quote_string(name),
            None => OutputExpr::null(),
        };
        entries.push(OutputLiteralMapEntry::property(
            "controlCreate",
            OutputExpr::LiteralMap(vec![OutputLiteralMapEntry::property(
                "passThroughInput",
                pass_through,
            )]),
        ));
    }

    if !meta.host_directives.is_empty() {
        entries.push(OutputLiteralMapEntry::property(
            "hostDirectives",
            compile_host_directives(meta.host_directives, imports),
        ));
    }

    entries.push(OutputLiteralMapEntry::property(
        "ngImport",
        core_ns(imports),
    ));
    entries
}

/// Upstream `compileDeclareDirectiveFromMetadata` (`partial/directive.ts`), formatted as
/// `static ɵdir`.
pub fn format_declare_directive_member(
    meta: &PartialDirectiveInput<'_>,
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
) -> String {
    let entries = create_directive_definition_map(meta, imports);
    let expr = OutputExpr::call(
        core_expr(imports, "ɵɵngDeclareDirective"),
        vec![OutputExpr::LiteralMap(entries)],
    );
    let core = imports.get_or_create_namespace("@angular/core");
    let queries_type = format_partial_queries_type(meta.content_queries);
    let decl_type = crate::directive::compile_directive_declaration_type(
        &core,
        meta.decl_class_type,
        meta.selector.filter(|s| !s.is_empty()),
        meta.export_as,
        meta.standalone,
        meta.inputs,
        meta.outputs,
        &queries_type,
        meta.host_directives,
        meta.signals,
    );
    create_static_field(
        "ɵdir",
        &expr_to_js_single_quotes(&expr),
        Some(&decl_type),
        false,
        is_closure_compiler_enabled,
    )
}

/// Upstream `compileUsedDependenciesMetadata` (`partial/component.ts`).
pub fn compile_used_dependencies_metadata(
    declarations: &[PartialTemplateDependency],
    emit_mode: DeclarationListEmitMode,
    imports: &mut ImportManager,
) -> Option<OutputExpr> {
    if declarations.is_empty() {
        return None;
    }
    let wrap_forward_ref = emit_mode != DeclarationListEmitMode::Direct;
    let items = declarations
        .iter()
        .map(|decl| match decl {
            PartialTemplateDependency::Directive {
                r#ref,
                selector,
                inputs,
                outputs,
                export_as,
                is_component,
            } => {
                let raw_type = ref_to_expression(r#ref, imports);
                let type_expr = if wrap_forward_ref {
                    generate_forward_ref(raw_type, imports)
                } else {
                    raw_type
                };
                let mut entries = vec![
                    OutputLiteralMapEntry::property(
                        "kind",
                        OutputExpr::single_quote_string(if *is_component {
                            "component"
                        } else {
                            "directive"
                        }),
                    ),
                    OutputLiteralMapEntry::property("type", type_expr),
                    OutputLiteralMapEntry::property(
                        "selector",
                        OutputExpr::single_quote_string(selector),
                    ),
                ];
                if !inputs.is_empty() {
                    entries.push(OutputLiteralMapEntry::property(
                        "inputs",
                        OutputExpr::array(
                            inputs.iter().map(OutputExpr::single_quote_string).collect(),
                        ),
                    ));
                }
                if !outputs.is_empty() {
                    entries.push(OutputLiteralMapEntry::property(
                        "outputs",
                        OutputExpr::array(
                            outputs
                                .iter()
                                .map(OutputExpr::single_quote_string)
                                .collect(),
                        ),
                    ));
                }
                if !export_as.is_empty() {
                    entries.push(OutputLiteralMapEntry::property(
                        "exportAs",
                        OutputExpr::array(
                            export_as
                                .iter()
                                .map(OutputExpr::single_quote_string)
                                .collect(),
                        ),
                    ));
                }
                OutputExpr::LiteralMap(entries)
            }
            PartialTemplateDependency::Pipe { r#ref, name } => {
                let raw_type = ref_to_expression(r#ref, imports);
                let type_expr = if wrap_forward_ref {
                    generate_forward_ref(raw_type, imports)
                } else {
                    raw_type
                };
                OutputExpr::LiteralMap(vec![
                    OutputLiteralMapEntry::property(
                        "kind",
                        OutputExpr::single_quote_string("pipe"),
                    ),
                    OutputLiteralMapEntry::property("type", type_expr),
                    OutputLiteralMapEntry::property("name", OutputExpr::single_quote_string(name)),
                ])
            }
            PartialTemplateDependency::NgModule { r#ref } => {
                let raw_type = ref_to_expression(r#ref, imports);
                let type_expr = if wrap_forward_ref {
                    generate_forward_ref(raw_type, imports)
                } else {
                    raw_type
                };
                OutputExpr::LiteralMap(vec![
                    OutputLiteralMapEntry::property(
                        "kind",
                        OutputExpr::single_quote_string("ngmodule"),
                    ),
                    OutputLiteralMapEntry::property("type", type_expr),
                ])
            }
        })
        .collect();
    Some(OutputExpr::array(items))
}

/// Upstream `BlockPresenceVisitor` (`partial/component.ts`).
struct BlockPresenceVisitor {
    has_blocks: bool,
}

impl Visitor for BlockPresenceVisitor {
    fn visit_deferred_block(&mut self, _block: &DeferredBlock) {
        self.has_blocks = true;
    }

    fn visit_deferred_block_placeholder(&mut self, _block: &DeferredBlockPlaceholder) {
        self.has_blocks = true;
    }

    fn visit_deferred_block_loading(&mut self, _block: &DeferredBlockLoading) {
        self.has_blocks = true;
    }

    fn visit_deferred_block_error(&mut self, _block: &DeferredBlockError) {
        self.has_blocks = true;
    }

    fn visit_if_block(&mut self, _block: &IfBlock) {
        self.has_blocks = true;
    }

    fn visit_if_block_branch(&mut self, _block: &IfBlockBranch) {
        self.has_blocks = true;
    }

    fn visit_for_loop_block(&mut self, _block: &ForLoopBlock) {
        self.has_blocks = true;
    }

    fn visit_for_loop_block_empty(&mut self, _block: &ForLoopBlockEmpty) {
        self.has_blocks = true;
    }

    fn visit_switch_block(&mut self, _block: &SwitchBlock) {
        self.has_blocks = true;
    }

    fn visit_switch_block_case(&mut self, _block: &SwitchBlockCase) {
        self.has_blocks = true;
    }

    fn visit_switch_block_case_group(&mut self, _block: &SwitchBlockCaseGroup) {
        self.has_blocks = true;
    }
}

fn template_has_blocks(nodes: &[Node]) -> bool {
    let mut visitor = BlockPresenceVisitor { has_blocks: false };
    visitor.visit_all(nodes);
    visitor.has_blocks
}

/// Inputs for `ɵɵngDeclareComponent`.
pub struct PartialComponentInput<'a> {
    pub directive: PartialDirectiveInput<'a>,
    pub selector: &'a str,
    pub template_nodes: &'a [Node],
    pub template_content: &'a str,
    pub is_inline: bool,
    /// Verbatim source slice of a direct inline template literal (string or template literal),
    /// matching `DeclareComponentTemplateInfo.inlineTemplateLiteralExpression`.
    pub inline_template_literal_expr: Option<&'a str>,
    /// Optional source span for the emitted `template` property value (original `.ts` literal
    /// span for direct inline templates, or full external `templateUrl` file span).
    pub template_source_span: SourceSpan,
    pub ng_content_selectors: &'a [String],
    pub styles: &'a [String],
    pub dependencies: Option<OutputExpr>,
    pub view_providers: Option<&'a str>,
    pub animations: Option<&'a str>,
    /// Numeric `ChangeDetectionStrategy` (`0` = OnPush, `1` = Eager/Default).
    pub change_detection: Option<u32>,
    /// Numeric `ViewEncapsulation` (`0` = Emulated, `2` = None, `3` = ShadowDom, `4` =
    /// ExperimentalIsolatedShadowDom).
    pub encapsulation: u32,
    pub preserve_whitespaces: bool,
    pub defer_meta: &'a DeferMetadata,
}

/// Upstream `compileDeclareComponentFromMetadata` (`partial/component.ts`), formatted as
/// `static ɵcmp`.
pub fn format_declare_component_member(
    meta: PartialComponentInput<'_>,
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
) -> Result<(String, Vec<PrintedMapping>), String> {
    let mut entries = create_directive_definition_map(&meta.directive, imports);

    let template_expr = match meta.inline_template_literal_expr {
        Some(raw_literal) => OutputExpr::wrapped(raw_literal),
        None => OutputExpr::single_quote_string(meta.template_content),
    }
    .with_span(meta.template_source_span);
    entries.push(OutputLiteralMapEntry::property("template", template_expr));

    if meta.is_inline {
        entries.push(OutputLiteralMapEntry::property(
            "isInline",
            OutputExpr::bool(true),
        ));
    }

    if template_has_blocks(meta.template_nodes) {
        set_map_entry(
            &mut entries,
            "minVersion",
            OutputExpr::single_quote_string("17.0.0"),
        );
    }

    if !meta.styles.is_empty() {
        let styles = meta
            .styles
            .iter()
            .map(OutputExpr::single_quote_string)
            .collect();
        entries.push(OutputLiteralMapEntry::property(
            "styles",
            OutputExpr::array(styles),
        ));
    }

    if let Some(dependencies) = meta.dependencies {
        entries.push(OutputLiteralMapEntry::property(
            "dependencies",
            dependencies,
        ));
    }

    if let Some(view_providers) = meta.view_providers {
        entries.push(OutputLiteralMapEntry::property(
            "viewProviders",
            OutputExpr::wrapped(view_providers),
        ));
    }

    if let Some(animations) = meta.animations {
        entries.push(OutputLiteralMapEntry::property(
            "animations",
            OutputExpr::wrapped(animations),
        ));
    }

    if let Some(cd) = meta.change_detection {
        let member = match cd {
            0 => "OnPush",
            1 => "Eager",
            other => {
                return Err(format!(
                    "Unsupported ChangeDetectionStrategy value {other} in partial compilation"
                ));
            }
        };
        entries.push(OutputLiteralMapEntry::property(
            "changeDetection",
            core_expr(imports, "ChangeDetectionStrategy").prop(member),
        ));
    }

    if meta.encapsulation != 0 {
        let member = match meta.encapsulation {
            2 => "None",
            3 => "ShadowDom",
            4 => "ExperimentalIsolatedShadowDom",
            other => {
                return Err(format!(
                    "Unsupported ViewEncapsulation value {other} in partial compilation"
                ));
            }
        };
        entries.push(OutputLiteralMapEntry::property(
            "encapsulation",
            core_expr(imports, "ViewEncapsulation").prop(member),
        ));
    }

    if meta.preserve_whitespaces {
        entries.push(OutputLiteralMapEntry::property(
            "preserveWhitespaces",
            OutputExpr::bool(true),
        ));
    }

    match meta.defer_meta {
        DeferMetadata::PerBlock { blocks } => {
            let mut resolvers = Vec::with_capacity(blocks.len());
            let mut has_resolvers = false;
            for (_, deps) in blocks {
                match deps {
                    None => resolvers.push(OutputExpr::null()),
                    Some(expr) => {
                        resolvers.push(expr.clone());
                        has_resolvers = true;
                    }
                }
            }
            if has_resolvers {
                entries.push(OutputLiteralMapEntry::property(
                    "deferBlockDependencies",
                    OutputExpr::array(resolvers),
                ));
            }
        }
        DeferMetadata::PerComponent { .. } => {
            return Err("Unsupported defer function emit mode in partial compilation".to_string());
        }
    }

    let expr = OutputExpr::call(
        core_expr(imports, "ɵɵngDeclareComponent"),
        vec![OutputExpr::LiteralMap(entries)],
    );
    let core = imports.get_or_create_namespace("@angular/core");
    let queries_type = format_partial_queries_type(meta.directive.content_queries);
    let ng_content_selectors =
        (!meta.ng_content_selectors.is_empty()).then_some(meta.ng_content_selectors);
    let cmp_type = crate::component::compile_component_declaration_type(
        &core,
        meta.directive.decl_class_type,
        meta.selector,
        meta.directive.export_as,
        meta.directive.standalone,
        meta.directive.inputs,
        meta.directive.outputs,
        &queries_type,
        ng_content_selectors,
        meta.directive.host_directives,
        meta.directive.signals,
    );
    let mut printer = OutputAstPrinter::new().with_single_quotes(true);
    printer.print_expr(&expr);
    let printed = printer.finish_with_mappings();
    let static_field = create_static_field(
        "ɵcmp",
        &printed.text,
        Some(&cmp_type),
        false,
        is_closure_compiler_enabled,
    );
    let mappings = if !printed.mappings.is_empty() {
        if let Some(def_offset) = static_field.find(&printed.text) {
            printed
                .mappings
                .into_iter()
                .map(|mut m| {
                    m.offset += def_offset;
                    m
                })
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    Ok((static_field, mappings))
}

/// Upstream `compileComponentDeclareClassMetadata` / `compileDeclareClassMetadata`
/// (`partial/class_metadata.ts`), preserving `@ts-ignore` suppressions in `ctorParameters` for
/// downstream TypeScript compilation (matching `processor.ts`).
#[allow(clippy::too_many_arguments)]
pub fn build_declare_class_metadata(
    class_name: &str,
    decorators: &[DecoratorToEmit],
    class_meta: &ClassMetadata,
    source: &str,
    signal_debug_names: &[SourceInsertion],
    deferred_deps: &[R3DeferPerComponentDependency],
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
    compliance_mode: bool,
) -> Result<OutputExpr, String> {
    let metadata = build_class_metadata_input(
        class_name,
        decorators,
        class_meta,
        source,
        signal_debug_names,
        imports,
        is_closure_compiler_enabled,
        compliance_mode,
    )?;

    if deferred_deps.is_empty() {
        let mut entries = vec![
            OutputLiteralMapEntry::property(
                "minVersion",
                OutputExpr::single_quote_string(CLASS_METADATA_MIN_VERSION),
            ),
            OutputLiteralMapEntry::property(
                "version",
                OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
            ),
            OutputLiteralMapEntry::property("ngImport", core_ns(imports)),
            OutputLiteralMapEntry::property("type", metadata.type_expr),
            OutputLiteralMapEntry::property("decorators", metadata.decorators),
        ];
        if metadata.ctor_parameters.is_some() {
            entries.push(OutputLiteralMapEntry::property(
                "ctorParameters",
                compile_ctor_parameters(metadata.ctor_parameters, true),
            ));
        }
        if let Some(prop_decorators) = metadata.prop_decorators {
            entries.push(OutputLiteralMapEntry::property(
                "propDecorators",
                prop_decorators,
            ));
        }
        return Ok(OutputExpr::call(
            core_expr(imports, "ɵɵngDeclareClassMetadata"),
            vec![OutputExpr::LiteralMap(entries)],
        ));
    }

    let callback_return_entries = vec![
        OutputLiteralMapEntry::property("decorators", metadata.decorators),
        OutputLiteralMapEntry::property(
            "ctorParameters",
            compile_ctor_parameters(metadata.ctor_parameters, true),
        ),
        OutputLiteralMapEntry::property(
            "propDecorators",
            metadata.prop_decorators.unwrap_or_else(OutputExpr::null),
        ),
    ];
    let resolve_metadata = OutputExpr::arrow_function(
        deferred_deps
            .iter()
            .map(|dep| FnParam::with_type(dep.symbol_name.clone(), "any"))
            .collect(),
        OutputExpr::LiteralMap(callback_return_entries),
        Some("any".to_string()),
    );
    let entries = vec![
        OutputLiteralMapEntry::property(
            "minVersion",
            OutputExpr::single_quote_string(CLASS_METADATA_ASYNC_MIN_VERSION),
        ),
        OutputLiteralMapEntry::property(
            "version",
            OutputExpr::single_quote_string(PLACEHOLDER_VERSION),
        ),
        OutputLiteralMapEntry::property("ngImport", core_ns(imports)),
        OutputLiteralMapEntry::property("type", metadata.type_expr),
        OutputLiteralMapEntry::property(
            "resolveDeferredDeps",
            compile_component_metadata_async_resolver(deferred_deps),
        ),
        OutputLiteralMapEntry::property("resolveMetadata", resolve_metadata),
    ];
    Ok(OutputExpr::call(
        core_expr(imports, "ɵɵngDeclareClassMetadataAsync"),
        vec![OutputExpr::LiteralMap(entries)],
    ))
}

#[cfg(test)]
mod tests;
