//! Adapter between `ng-analyze`'s data structures and `ng-transform`'s definition builders.
//!
//! Provides conversion functions to transform analysis models (`ClassData`, `DirectiveData`,
//! `ComponentData`, `PipeData`, `NgModuleData`, `InjectableData`, `AngularField`, etc.) into
//! the metadata representations required by definition builders (`component.rs`, `directive.rs`,
//! `factory.rs`, `host.rs`, `injectable.rs`, `module.rs`, `pipe.rs`, `metadata.rs`).

use ng_analyze::analyzer::{
    AngularField, ClassData, DirectiveData, InjectableData, PipeData, QueryPredicate, ServiceData,
    TransformData,
};
use ng_analyze::evaluator::{IncompleteDep, ResolvedValue};
use ng_analyze::HostDirectiveMetadata;
use ng_template_pipeline::output::ConstantPool;

use crate::component::{ComponentInputInfo, ComponentOutputInfo, QueryInfo, QueryType};
use crate::directive::DirectiveMetadata;
use crate::host::{HostDirectiveBinding, HostDirectiveInfo};
use crate::import_manager::ImportManager;
use crate::injectable::{DepInfo, InjectableMetadata};
use crate::module::NgModuleMetadata;
use crate::pipe::PipeMetadata;

/// Converts angular fields to component input infos.
pub fn convert_inputs(fields: &[AngularField]) -> Vec<ComponentInputInfo> {
    convert_inputs_with_source(fields, None, &[], &[])
}

/// Converts angular fields to component input infos, resolving transform spans using source text
/// when available. A non-signal input's transform function is sliced like `buildInputsMap`'s
/// `sliceSpan` (`sliceGuarded(s, span, guards)`): with the later-declaration `guards` and the
/// implicit signal `debugName` insertions inside it (upstream d9a271a73b).
pub fn convert_inputs_with_source(
    fields: &[AngularField],
    source_text: Option<&str>,
    guards: &[ng_analyze::SpanMetadata],
    signal_debug_names: &[crate::module::SourceInsertion],
) -> Vec<ComponentInputInfo> {
    let slice = |src: &str, span: &oxc_span::Span| {
        (span.end as usize <= src.len()).then(|| {
            crate::module::slice_guarded(
                src,
                &ng_analyze::SpanMetadata::from_byte_span(*span),
                guards,
                signal_debug_names,
            )
        })
    };
    fields
        .iter()
        .filter_map(|field| match field {
            AngularField::Input(inp) => {
                let (transform_fn, transform_type) = if let (false, Some(transform), Some(src)) =
                    (inp.is_signal, &inp.transform, source_text)
                {
                    match transform {
                        TransformData::Type {
                            type_span,
                            value_span,
                        } => {
                            let fn_str = slice(src, value_span).map(|s| s.trim().to_string());
                            let ty_str = src
                                .get(type_span.start as usize..type_span.end as usize)
                                .map(|s| s.trim().to_string());
                            (fn_str, ty_str)
                        }
                        TransformData::Expression(span) => {
                            let fn_str = slice(src, span).map(|s| s.trim().to_string());
                            let ty_str = fn_str
                                .as_ref()
                                .map(|f| format!("Parameters<typeof {}>[0]", f));
                            (fn_str, ty_str)
                        }
                    }
                } else {
                    (None, None)
                };

                Some(ComponentInputInfo {
                    class_prop: inp.name.clone(),
                    public_alias: inp.alias.clone().unwrap_or_else(|| inp.name.clone()),
                    required: inp.required,
                    is_signal: inp.is_signal,
                    transform_fn,
                    transform_type,
                })
            }
            _ => None,
        })
        .collect()
}

/// Converts angular fields to component output infos.
pub fn convert_outputs(fields: &[AngularField]) -> Vec<ComponentOutputInfo> {
    fields
        .iter()
        .filter_map(|field| match field {
            AngularField::Output(out) => Some(ComponentOutputInfo {
                class_prop: out.name.clone(),
                public_alias: out.alias.clone().unwrap_or_else(|| out.name.clone()),
                is_signal: out.is_signal,
            }),
            _ => None,
        })
        .collect()
}

/// Converts angular query fields to `(content_queries, view_queries)` without hoisting to a pool.
pub fn convert_queries(
    fields: &[AngularField],
    source_text: &str,
) -> (Vec<QueryInfo>, Vec<QueryInfo>) {
    convert_queries_impl(fields, source_text, None)
}

/// Converts angular query fields to `(content_queries, view_queries)`, hoisting string locators to `pool`.
pub fn convert_queries_with_pool(
    fields: &[AngularField],
    source_text: &str,
    pool: &mut ConstantPool,
) -> (Vec<QueryInfo>, Vec<QueryInfo>) {
    convert_queries_impl(fields, source_text, Some(pool))
}

/// Mirrors `ng_analyze::analyzer::queries::validate_decorator_query_predicate`, which
/// `prepare_members` uses to omit invalid decorator queries from the wire projection consumed by
/// TS `ngp`. Emitting an invalid predicate into `ɵɵcontentQuery`/`ɵɵviewQuery` causes `tsc` to
/// report a duplicate TS2345 on top of Angular's `VALUE_HAS_WRONG_TYPE` diagnostic.
pub(crate) fn has_invalid_decorator_predicate(predicate: &QueryPredicate) -> bool {
    fn contains_non_ambient_incomplete(value: &ResolvedValue) -> bool {
        match value {
            ResolvedValue::Incomplete(hole) => {
                !matches!(hole.dep, IncompleteDep::AmbientGlobal { .. })
            }
            ResolvedValue::Array(items) => items.iter().any(contains_non_ambient_incomplete),
            ResolvedValue::Map(map) => map.iter().any(|(_, v)| contains_non_ambient_incomplete(v)),
            ResolvedValue::EnumValue(ev) => contains_non_ambient_incomplete(&ev.resolved),
            ResolvedValue::KnownFn(kf) => kf.children().iter().any(contains_non_ambient_incomplete),
            ResolvedValue::Named { value, .. } => contains_non_ambient_incomplete(value),
            _ => false,
        }
    }

    let QueryPredicate::Evaluated(resolved) = predicate else {
        return false;
    };
    let value = resolved.raw();
    if contains_non_ambient_incomplete(value) {
        return false;
    }
    match value.unwrap_named() {
        ResolvedValue::Reference(_) | ResolvedValue::Dynamic(_) | ResolvedValue::String(_) => false,
        ResolvedValue::Incomplete(hole)
            if matches!(hole.dep, IncompleteDep::AmbientGlobal { .. }) =>
        {
            false
        }
        ResolvedValue::Array(items) => items
            .iter()
            .any(|item| !matches!(item.unwrap_named(), ResolvedValue::String(_))),
        _ => true,
    }
}

fn convert_queries_impl(
    fields: &[AngularField],
    source_text: &str,
    mut pool: Option<&mut ConstantPool>,
) -> (Vec<QueryInfo>, Vec<QueryInfo>) {
    let mut content_queries = Vec::new();
    let mut view_queries = Vec::new();

    // Process in ngtsc constant pool and query emission order (matching `class_data.rs`):
    // class member queries (`property_span.is_some()`) come before decorator `queries` metadata
    // (`property_span.is_none()`):
    // 1. Content member signal queries (in declaration order)
    // 2. Content member decorator @ContentChild queries (first == true)
    // 3. Content member decorator @ContentChildren queries (first == false)
    // 4. Content decorator `queries` metadata entries
    // 5. View member signal queries (in declaration order)
    // 6. View member decorator @ViewChild queries (first == true)
    // 7. View member decorator @ViewChildren queries (first == false)
    // 8. View decorator `queries` metadata entries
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
            if has_invalid_decorator_predicate(&q.predicate) {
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

            let query_type = if q.is_view {
                if q.first {
                    QueryType::ViewChild
                } else {
                    QueryType::ViewChildren
                }
            } else if q.first {
                QueryType::ContentChild
            } else {
                QueryType::ContentChildren
            };

            let is_string_locator = matches!(q.predicate, QueryPredicate::Literal(_))
                || q.predicate.selectors().is_some();

            let predicate_token = if let Some(selectors) = q.predicate.selectors() {
                if let Some(ref mut pool) = pool {
                    let split_selectors: Vec<String> = selectors
                        .iter()
                        .flat_map(|s| s.split(','))
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let arr_expr = ng_template_pipeline::output::OutputExpr::array(
                        split_selectors
                            .iter()
                            .map(|s| {
                                ng_template_pipeline::output::OutputExpr::single_quote_string(s)
                            })
                            .collect(),
                    );
                    let lit = pool.get_const_literal(arr_expr, true);
                    let var_expr = pool.resolve_const_literal(&lit);
                    var_expr.to_js()
                } else {
                    selectors.join(",")
                }
            } else {
                source_text
                    .get(q.predicate_span.start as usize..q.predicate_span.end as usize)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default()
            };

            let mut flags = 0u32;
            if q.descendants {
                flags |= 1;
            }
            if q.is_static {
                flags |= 2;
            }
            if q.emit_distinct_changes_only {
                flags |= 4;
            }

            let read = q.read_span.and_then(|span| {
                source_text
                    .get(span.start as usize..span.end as usize)
                    .map(|s| s.trim().to_string())
            });

            let info = QueryInfo {
                prop_name: q.property_name.clone(),
                query_type,
                is_signal: q.is_signal,
                predicate_token,
                is_string_locator,
                flags,
                read,
            };

            if q.is_view {
                view_queries.push(info);
            } else {
                content_queries.push(info);
            }
        }
    }

    (content_queries, view_queries)
}

/// Converts the wire projection's host directives to `HostDirectiveInfo`, as `buildHostDirectives`
/// (`src/compiler-utils.ts`) does: each directive is a [`ReferenceMetadata`] in the emitting file's
/// frame, written as its local binding or, when the file does not bind it, through a namespace
/// import (`refToExpression`).
///
/// [`ReferenceMetadata`]: ng_analyze::ReferenceMetadata
pub fn convert_host_directives(
    host_dirs: Option<&[HostDirectiveMetadata]>,
    imports: &mut ImportManager,
) -> Vec<HostDirectiveInfo> {
    let Some(host_dirs) = host_dirs else {
        return Vec::new();
    };

    host_dirs
        .iter()
        .map(|hd| {
            let directive = host_directive_name(&hd.directive, imports);
            if hd.inputs.is_none() && hd.outputs.is_none() {
                HostDirectiveInfo::Type {
                    directive,
                    is_forward_ref: hd.is_forward_ref,
                }
            } else {
                let inputs = hd
                    .inputs
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .map(|b| HostDirectiveBinding {
                        source_name: b.public_name.clone(),
                        alias: b.binding_name.clone(),
                    })
                    .collect();
                let outputs = hd
                    .outputs
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .map(|b| HostDirectiveBinding {
                        source_name: b.public_name.clone(),
                        alias: b.binding_name.clone(),
                    })
                    .collect();
                HostDirectiveInfo::Config {
                    directive,
                    is_forward_ref: hd.is_forward_ref,
                    inputs,
                    outputs,
                }
            }
        })
        .collect()
}

/// The text `refToExpression` prints for a host directive reference: its local binding, else
/// `<namespace>.<symbol>` through the file's namespace import of its module.
fn host_directive_name(r: &ng_analyze::ReferenceMetadata, imports: &mut ImportManager) -> String {
    if let Some(alias) = &r.local_alias {
        return alias.clone();
    }
    if let Some(import) = &r.consumer_import {
        let namespace = imports.get_or_create_namespace(&import.specifier);
        return format!("{namespace}.{}", import.symbol);
    }
    crate::module::ref_name(r).to_string()
}

/// Converts `ClassData` and `DirectiveData` into `DirectiveMetadata`. Fields the analyzer reads
/// through the partial evaluator (`exportAs`, `hostDirectives`) come from the wire projection
/// `wire_directive`, as the TS pipeline reads them.
#[allow(clippy::too_many_arguments)]
pub fn convert_directive(
    class_data: &ClassData,
    dir_data: &DirectiveData,
    wire_class: &ng_analyze::ClassMetadata,
    wire_directive: &ng_analyze::DirectiveMetadata,
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
    source_text: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    pool: &mut ConstantPool,
    legacy_optional_chaining: bool,
    diag_ctx: &mut crate::host_bindings::HostBindingDiagnosticsContext<'_>,
) -> Result<DirectiveMetadata, String> {
    let class_name = class_data.class_name.clone().unwrap_or_default();
    let decl_class_type = if let Some(type_params) = &class_data.type_parameters {
        if type_params.is_empty() {
            class_name.clone()
        } else {
            let any_params = type_params
                .iter()
                .map(|_| "any")
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}<{}>", class_name, any_params)
        }
    } else {
        class_name.clone()
    };

    let selector = dir_data.effective_selector();
    let standalone = dir_data.standalone;
    let inputs = convert_inputs_with_source(
        &dir_data.fields,
        Some(source_text),
        &wire_class.later_declaration_references,
        signal_debug_names,
    );
    let outputs = convert_outputs(&dir_data.fields);
    let (content_queries, view_queries) =
        convert_queries_with_pool(&dir_data.fields, source_text, pool);
    let host_fields = crate::host_bindings::format_host_binding_fields(
        &imports.get_or_create_namespace("@angular/core"),
        &crate::host_bindings::compile_directive_host_bindings(
            dir_data,
            &class_name,
            selector.as_deref().unwrap_or_default(),
            source_text,
            pool,
            legacy_optional_chaining,
            diag_ctx,
        )?,
    )?;
    let host_directives =
        convert_host_directives(wire_directive.host_directives.as_deref(), imports);
    // `rawSlice(s, directive.providersSpan, guards, closure ? decoratorFunctionSpans : undefined)`.
    let providers = dir_data.providers_span.map(|span| {
        crate::module::slice_guarded_with(
            source_text,
            &ng_analyze::SpanMetadata::from_byte_span(span),
            &wire_class.later_declaration_references,
            is_closure_compiler_enabled
                .then_some(wire_class.decorator_function_spans.as_deref())
                .flatten(),
            signal_debug_names,
        )
    });
    let export_as = wire_directive.export_as.clone().unwrap_or_default();
    let decorator_removal_span = class_data
        .decorator_removal_spans
        .first()
        .copied()
        .unwrap_or(class_data.span);
    let member_decorator_removal_spans = class_data
        .decorator_removal_spans
        .iter()
        .skip(1)
        .copied()
        .collect();
    let class_body_insert_pos = (class_data.span.end.saturating_sub(1)) as usize;
    let class_after_pos = class_data.span.end as usize;
    let name_start = class_data
        .name_span
        .map(|s| s.start)
        .unwrap_or(class_data.span.start) as usize;
    let line_number = source_text[..name_start]
        .bytes()
        .filter(|&b| b == b'\n')
        .count() as u32
        + 1;

    Ok(DirectiveMetadata {
        class_name,
        decl_class_type,
        selector,
        standalone,
        inputs,
        outputs,
        host_fields,
        host_directives,
        providers,
        uses_inheritance: class_data.uses_inheritance,
        export_as,
        decorator_removal_span,
        member_decorator_removal_spans,
        class_body_insert_pos,
        class_after_pos,
        line_number,
        legacy_optional_chaining,
        has_ng_on_changes: class_data.uses_on_changes,
        control_create: class_data.control_create.clone(),
        signals: false,
        content_queries,
        view_queries,
        signal_debug_name_edits: Vec::new(),
        module_import_path: None,
    })
}

/// Converts `ClassData` and `PipeData` into `PipeMetadata`. `name` and `pure` are evaluated
/// fields, read from the wire projection `wire_pipe` as the TS pipeline reads them
/// (`pipeName: pipe.name, pure: pipe.pure ?? true`).
pub fn convert_pipe(
    class_data: &ClassData,
    pipe_data: &PipeData,
    wire_pipe: &ng_analyze::PipeMetadata,
) -> PipeMetadata {
    let class_name = class_data.class_name.clone().unwrap_or_default();
    // `compilePipeFromMetadata`: a pipe without a `name` is registered under its class name.
    let pipe_name = wire_pipe.name.clone().unwrap_or_else(|| class_name.clone());
    let pure = wire_pipe.pure.unwrap_or(true);
    let standalone = pipe_data.standalone.unwrap_or(true);
    let type_params = class_data
        .type_parameters
        .as_ref()
        .map(|tps| tps.iter().map(|tp| tp.name.clone()).collect())
        .unwrap_or_default();
    let decorator_removal_span = class_data
        .decorator_removal_spans
        .first()
        .copied()
        .unwrap_or(class_data.span);
    let class_body_insert_pos = (class_data.span.end.saturating_sub(1)) as usize;
    let class_after_pos = class_data.span.end as usize;

    PipeMetadata {
        class_name,
        pipe_name,
        pure,
        standalone,
        type_params,
        decorator_removal_span,
        injectable_decorator_removal_span: None,
        member_decorator_removal_spans: Vec::new(),
        class_body_insert_pos,
        class_after_pos,
    }
}

/// Converts `ClassData` into `NgModuleMetadata`.
pub fn convert_ng_module(class_data: &ClassData, source_text: &str) -> NgModuleMetadata {
    let class_name = class_data.class_name.clone().unwrap_or_default();
    let decorator_removal_span = class_data
        .decorator_removal_spans
        .first()
        .copied()
        .unwrap_or(class_data.span);
    let class_body_insert_pos = (class_data.span.end.saturating_sub(1)) as usize;
    let class_after_pos = class_data.span.end as usize;
    let name_start = class_data
        .name_span
        .map(|s| s.start)
        .unwrap_or(class_data.span.start) as usize;
    let line_number = source_text[..name_start]
        .bytes()
        .filter(|&b| b == b'\n')
        .count() as u32
        + 1;

    NgModuleMetadata {
        class_name,
        decorator_removal_span,
        member_decorator_removal_spans: Vec::new(),
        class_body_insert_pos,
        class_after_pos,
        line_number,
        module_import_path: None,
    }
}

/// Converts `ClassData` and `InjectableData` into `InjectableMetadata`. Provider fields, `deps`
/// tokens and `useFactory` are sliced like `rawSlice(s, span, guards)`: with the later-declaration
/// `guards` and the implicit signal `debugName`s inside them (upstream d9a271a73b).
pub fn convert_injectable(
    class_data: &ClassData,
    inj_data: &InjectableData,
    source_text: &str,
    guards: &[ng_analyze::SpanMetadata],
    signal_debug_names: &[crate::module::SourceInsertion],
) -> InjectableMetadata {
    let raw_slice = |span: oxc_span::Span| {
        (span.end as usize <= source_text.len()).then(|| {
            crate::module::slice_guarded(
                source_text,
                &ng_analyze::SpanMetadata::from_byte_span(span),
                guards,
                signal_debug_names,
            )
        })
    };
    let class_name = class_data.class_name.clone().unwrap_or_default();
    let decl_class_type = if let Some(type_params) = &class_data.type_parameters {
        if type_params.is_empty() {
            class_name.clone()
        } else {
            let any_params = type_params
                .iter()
                .map(|_| "any")
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}<{}>", class_name, any_params)
        }
    } else {
        class_name.clone()
    };
    let is_service = false;
    let provided_in = inj_data
        .provided_in
        .as_ref()
        .and_then(|p| raw_slice(p.span).map(|s| s.trim().to_string()));
    let is_provided_in_forward_ref = inj_data
        .provided_in
        .as_ref()
        .is_some_and(|p| p.is_forward_ref);
    let field_text = |field: Option<&ng_analyze::analyzer::class_data::ProviderFieldData>| {
        field.and_then(|p| raw_slice(p.span).map(|s| s.trim().to_string()))
    };
    // Like ngtsc's `extractInjectableMetadata`, only one provider field is honoured, in the
    // order `useValue`, `useExisting`, `useClass`, `useFactory`.
    // https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/src/injectable.ts#L328-L338
    let use_value = field_text(inj_data.use_value.as_ref());
    let use_existing = field_text(inj_data.use_existing.as_ref()).filter(|_| use_value.is_none());
    let overridden = use_value.is_some() || use_existing.is_some();
    let use_class = field_text(inj_data.use_class.as_ref()).filter(|_| !overridden);
    let use_factory = field_text(inj_data.use_factory.as_ref()).filter(|_| !overridden);
    let deps = inj_data.deps.as_ref().map(|deps| {
        deps.iter()
            .map(|d| {
                let token = d
                    .token_span
                    .and_then(|s| raw_slice(s).map(|val| val.trim().to_string()))
                    .unwrap_or_default();
                let mut flags = 0u32;
                if d.host {
                    flags |= 1;
                }
                if d.self_qualifier {
                    flags |= 2;
                }
                if d.skip_self {
                    flags |= 4;
                }
                if d.optional {
                    flags |= 8;
                }
                DepInfo { token, flags }
            })
            .collect()
    });
    let decorator_removal_span = class_data
        .decorator_removal_spans
        .first()
        .copied()
        .unwrap_or(class_data.span);
    let class_body_insert_pos = (class_data.span.end.saturating_sub(1)) as usize;
    let class_after_pos = class_data.span.end as usize;
    let name_start = class_data
        .name_span
        .map(|s| s.start)
        .unwrap_or(class_data.span.start) as usize;
    let line_number = source_text[..name_start]
        .bytes()
        .filter(|&b| b == b'\n')
        .count() as u32
        + 1;

    InjectableMetadata {
        class_name,
        decl_class_type,
        is_service,
        provided_in,
        use_class,
        use_factory,
        use_value,
        use_existing,
        deps,
        auto_provided: None,
        is_provided_in_forward_ref,
        decorator_removal_span,
        member_decorator_removal_spans: Vec::new(),
        class_body_insert_pos,
        class_after_pos,
        line_number,
    }
}

/// Converts `ClassData` and `ServiceData` into `InjectableMetadata`. `factory` is sliced like
/// `rawSlice(s, service.factory.span, guards)`.
pub fn convert_service(
    class_data: &ClassData,
    srv_data: &ServiceData,
    source_text: &str,
    guards: &[ng_analyze::SpanMetadata],
    signal_debug_names: &[crate::module::SourceInsertion],
) -> InjectableMetadata {
    let class_name = class_data.class_name.clone().unwrap_or_default();
    let decl_class_type = if let Some(type_params) = &class_data.type_parameters {
        if type_params.is_empty() {
            class_name.clone()
        } else {
            let any_params = type_params
                .iter()
                .map(|_| "any")
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}<{}>", class_name, any_params)
        }
    } else {
        class_name.clone()
    };
    let is_service = true;
    let auto_provided = srv_data.auto_provided;
    let use_factory = srv_data.factory.as_ref().and_then(|f| {
        (f.span.end as usize <= source_text.len()).then(|| {
            crate::module::slice_guarded(
                source_text,
                &ng_analyze::SpanMetadata::from_byte_span(f.span),
                guards,
                signal_debug_names,
            )
            .trim()
            .to_string()
        })
    });
    let decorator_removal_span = class_data
        .decorator_removal_spans
        .first()
        .copied()
        .unwrap_or(class_data.span);
    let class_body_insert_pos = (class_data.span.end.saturating_sub(1)) as usize;
    let class_after_pos = class_data.span.end as usize;
    let name_start = class_data
        .name_span
        .map(|s| s.start)
        .unwrap_or(class_data.span.start) as usize;
    let line_number = source_text[..name_start]
        .bytes()
        .filter(|&b| b == b'\n')
        .count() as u32
        + 1;

    InjectableMetadata {
        class_name,
        decl_class_type,
        is_service,
        provided_in: None,
        use_class: None,
        use_factory,
        use_value: None,
        use_existing: None,
        deps: None,
        auto_provided,
        is_provided_in_forward_ref: false,
        decorator_removal_span,
        member_decorator_removal_spans: Vec::new(),
        class_body_insert_pos,
        class_after_pos,
        line_number,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ng_analyze::analyzer::{AngularField, InputData, OutputData, QueryData, QueryPredicate};
    use oxc_span::Span;

    #[test]
    fn test_convert_inputs() {
        let fields = vec![
            AngularField::Input(InputData {
                name: "title".to_string(),
                alias: Some("headerTitle".to_string()),
                required: true,
                is_signal: false,
                decorator_span: None,
                property_span: None,
                transform: None,
                is_restricted: false,
                is_literal: false,
            }),
            AngularField::Input(InputData {
                name: "count".to_string(),
                alias: None,
                required: false,
                is_signal: true,
                decorator_span: None,
                property_span: None,
                transform: None,
                is_restricted: false,
                is_literal: false,
            }),
        ];

        let inputs = convert_inputs(&fields);
        assert_eq!(inputs.len(), 2);
        assert_eq!(inputs[0].class_prop, "title");
        assert_eq!(inputs[0].public_alias, "headerTitle");
        assert!(inputs[0].required);
        assert!(!inputs[0].is_signal);

        assert_eq!(inputs[1].class_prop, "count");
        assert_eq!(inputs[1].public_alias, "count");
        assert!(!inputs[1].required);
        assert!(inputs[1].is_signal);
    }

    #[test]
    fn test_convert_outputs() {
        let fields = vec![
            AngularField::Output(OutputData {
                name: "clicked".to_string(),
                alias: Some("btnClick".to_string()),
                decorator_span: None,
                property_span: None,
                is_signal: false,
            }),
            AngularField::Output(OutputData {
                name: "changed".to_string(),
                alias: None,
                decorator_span: None,
                property_span: None,
                is_signal: true,
            }),
        ];

        let outputs = convert_outputs(&fields);
        assert_eq!(outputs.len(), 2);
        assert_eq!(outputs[0].class_prop, "clicked");
        assert_eq!(outputs[0].public_alias, "btnClick");
        assert!(!outputs[0].is_signal);

        assert_eq!(outputs[1].class_prop, "changed");
        assert_eq!(outputs[1].public_alias, "changed");
        assert!(outputs[1].is_signal);
    }

    #[test]
    fn test_convert_queries() {
        let source_text = "const x = 1; MyComp header";
        let fields = vec![
            AngularField::Query(QueryData {
                property_name: "header".to_string(),
                first: true,
                predicate_span: Span::new(20, 26),
                predicate: QueryPredicate::Literal("header".to_string()),
                is_forward_ref: false,
                descendants: true,
                emit_distinct_changes_only: true,
                read_span: None,
                options_span: None,
                options_string: None,
                is_static: false,
                is_signal: true,
                decorator_span: None,
                is_view: true,
                property_span: None,
            }),
            AngularField::Query(QueryData {
                property_name: "items".to_string(),
                first: false,
                predicate_span: Span::new(13, 19),
                predicate: QueryPredicate::Expression,
                is_forward_ref: false,
                descendants: false,
                emit_distinct_changes_only: false,
                read_span: None,
                options_span: None,
                options_string: None,
                is_static: true,
                is_signal: false,
                decorator_span: None,
                is_view: false,
                property_span: None,
            }),
        ];

        let (content, view) = convert_queries(&fields, source_text);
        assert_eq!(view.len(), 1);
        assert_eq!(view[0].prop_name, "header");
        assert_eq!(view[0].query_type, QueryType::ViewChild);
        assert!(view[0].is_signal);
        assert!(view[0].is_string_locator);
        assert_eq!(view[0].predicate_token, "header");
        assert_eq!(view[0].flags, 5); // descendants (1) | emit_distinct (4)

        assert_eq!(content.len(), 1);
        assert_eq!(content[0].prop_name, "items");
        assert_eq!(content[0].query_type, QueryType::ContentChildren);
        assert!(!content[0].is_signal);
        assert!(!content[0].is_string_locator);
        assert_eq!(content[0].predicate_token, "MyComp");
        assert_eq!(content[0].flags, 2); // static (2)
    }

    fn local_ref(name: &str) -> ng_analyze::ReferenceMetadata {
        ng_analyze::ReferenceMetadata {
            local_alias: Some(name.to_string()),
            ..imported_ref(name, "./unused")
        }
    }

    fn imported_ref(name: &str, specifier: &str) -> ng_analyze::ReferenceMetadata {
        ng_analyze::ReferenceMetadata {
            consumer_import: Some(ng_analyze::ImportableRef {
                specifier: specifier.to_string(),
                symbol: name.to_string(),
            }),
            typecheck_import: None,
            local_alias: None,
            invalid_reason: None,
        }
    }

    #[test]
    fn test_convert_host_directives() {
        let host_dirs = vec![
            HostDirectiveMetadata {
                directive: local_ref("DirectDir"),
                inputs: None,
                outputs: None,
                is_forward_ref: false,
            },
            HostDirectiveMetadata {
                directive: local_ref("ConfigDir"),
                inputs: Some(vec![ng_analyze::HostDirectiveBinding {
                    public_name: "color".to_string(),
                    binding_name: "btnColor".to_string(),
                }]),
                outputs: None,
                is_forward_ref: true,
            },
            HostDirectiveMetadata {
                directive: imported_ref("RemoteDir", "./remote"),
                inputs: None,
                outputs: Some(Vec::new()),
                is_forward_ref: false,
            },
        ];

        let mut imports = ImportManager::new();
        let result = convert_host_directives(Some(&host_dirs), &mut imports);
        assert_eq!(result.len(), 3);
        match &result[0] {
            HostDirectiveInfo::Type {
                directive,
                is_forward_ref,
            } => {
                assert_eq!(directive, "DirectDir");
                assert!(!is_forward_ref);
            }
            _ => panic!("Expected Type variant"),
        }
        match &result[1] {
            HostDirectiveInfo::Config {
                directive,
                is_forward_ref,
                inputs,
                outputs,
            } => {
                assert_eq!(directive, "ConfigDir");
                assert!(is_forward_ref);
                assert_eq!(inputs.len(), 1);
                assert_eq!(inputs[0].source_name, "color");
                assert_eq!(inputs[0].alias, "btnColor");
                assert!(outputs.is_empty());
            }
            _ => panic!("Expected Config variant"),
        }
        // Not bound in the emitting file: written through a namespace import of its module, and
        // a present-but-empty mapping keeps the object form (`{}` is truthy upstream).
        match &result[2] {
            HostDirectiveInfo::Config {
                directive,
                inputs,
                outputs,
                ..
            } => {
                assert_eq!(directive, "i1.RemoteDir");
                assert!(inputs.is_empty() && outputs.is_empty());
            }
            _ => panic!("Expected Config variant"),
        }
    }
}
