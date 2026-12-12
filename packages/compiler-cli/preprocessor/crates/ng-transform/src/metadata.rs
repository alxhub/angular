//! `ɵsetClassMetadata` and `ɵsetClassDebugInfo`: ports of the TS pipeline's
//! `generateSetClassMetadata` and `generateSetClassDebugInfo` with the builders they use
//! (`buildDecoratorMetadataExpr`, `buildCtorParametersExpr`, `buildPropDecoratorsExpr`,
//! `inlineDecoratorResources`, `createStaticBlock`, `stripIife`) in `src/processor.ts` and
//! `src/compiler-utils.ts`, over upstream `compileComponentClassMetadata`/`compileClassMetadata`
//! (packages/compiler/src/render3/r3_class_metadata_compiler.ts) and `compileClassDebugInfo`
//! (packages/compiler/src/render3/r3_class_debug_info_compiler.ts).

use ng_analyze::{ClassMetadata, ConstructorParamMetadata, SpanMetadata};
use ng_template_pipeline::output::{
    stmt_to_js_single_quotes, BinaryOperator, FnParam, LeadingComment, OutputExpr,
    OutputLiteralMapEntry, OutputStmt, UnaryOperator,
};

use crate::defer::{dynamic_import_of, R3DeferPerComponentDependency};
use crate::import_manager::ImportManager;
use crate::module::{slice_guarded, slice_guarded_with};

/// The `@Component` resources `ɵsetClassMetadata` records inlined (`resourceOverride` of the TS
/// pipeline's `DecoratorMetadata`).
#[derive(Clone, Debug)]
pub struct ResourceOverride {
    pub inline_styles: Vec<String>,
    pub inline_template: Option<String>,
    pub strip_style_fields: bool,
}

/// One entry of `decoratorsToEmit` (the TS pipeline's `DecoratorMetadata`): a class decorator as
/// the analyzer reports it.
#[derive(Clone, Debug)]
pub struct DecoratorToEmit {
    /// The decorator's name as written (`Component`, `AngularComponent`, `core.Injectable`).
    pub decorator_name: String,
    pub args_span: Option<SpanMetadata>,
    pub preserved_decorator_properties: Option<Vec<SpanMetadata>>,
    pub resource_override: Option<ResourceOverride>,
}

/// Port of `inlineDecoratorResources`: rebuilds a `@Component({...})` argument object with its
/// external resources inlined, mirroring ngtsc's `transformDecoratorResources`. The preserved
/// properties are sliced verbatim; the regenerated `template` then `styles` are appended, as the
/// reference's `Map.delete`/`Map.set` orders them.
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/component/src/resources.ts
pub fn inline_decorator_resources(
    preserved_properties: &[SpanMetadata],
    resource_override: &ResourceOverride,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    guards: &[SpanMetadata],
    function_spans: Option<&[SpanMetadata]>,
) -> String {
    let mut props: Vec<String> = preserved_properties
        .iter()
        .map(|span| slice_guarded_with(source, span, guards, function_spans, signal_debug_names))
        .collect();
    if let Some(template) = &resource_override.inline_template {
        props.push(format!(
            "template: {}",
            ng_template_pipeline::output::expr_to_js(&OutputExpr::string(template))
        ));
    }
    if resource_override.strip_style_fields {
        let styles: Vec<String> = resource_override
            .inline_styles
            .iter()
            .filter(|style| !style.trim().is_empty())
            .map(|style| crate::ts_escape::json_stringify(style))
            .collect();
        if !styles.is_empty() {
            props.push(format!("styles: [{}]", styles.join(", ")));
        }
    }
    format!("{{\n  {}\n}}", props.join(",\n  "))
}

/// Port of `buildDecoratorMetadataExpr`: the `{ type: <Identifier>, args: [...] }` metadata of a
/// member or parameter decorator, its argument list sliced verbatim from the source (or the
/// analyzer's pre-rendered `argsString` when generic type arguments were stripped).
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/common/src/metadata.ts
pub fn build_decorator_metadata_expr(
    name: &str,
    args_span: Option<&SpanMetadata>,
    args_string: Option<&str>,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    guards: &[SpanMetadata],
) -> OutputExpr {
    let mut props = vec![OutputLiteralMapEntry::property(
        "type",
        OutputExpr::variable(name),
    )];
    let args_str = args_string
        .map(str::to_string)
        .or_else(|| args_span.map(|span| slice_guarded(source, span, guards, signal_debug_names)));
    if let Some(args_str) = args_str {
        // The raw (possibly multi-argument) source is one element, which prints as the array's
        // elements.
        props.push(OutputLiteralMapEntry::property(
            "args",
            OutputExpr::array(vec![OutputExpr::wrapped(args_str)]),
        ));
    }
    OutputExpr::LiteralMap(props)
}

/// Upstream `R3ClassMetadataCtorParameter`.
#[derive(Clone, Debug)]
pub struct R3ClassMetadataCtorParameter {
    pub type_expr: Option<OutputExpr>,
    pub decorators: Option<OutputExpr>,
    pub suppress_type_errors: bool,
}

/// Port of `buildCtorParametersExpr`: the structured constructor-parameter metadata, or `None`
/// when the class has no constructor.
pub fn build_ctor_parameters_expr(
    constructor_params: Option<&[ConstructorParamMetadata]>,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
) -> Option<Vec<R3ClassMetadataCtorParameter>> {
    let constructor_params = constructor_params?;
    Some(
        constructor_params
            .iter()
            .map(|param| {
                let type_name = if param.is_type_only {
                    None
                } else {
                    param.type_name.as_deref()
                };
                let decorators = (!param.decorators.is_empty()).then(|| {
                    OutputExpr::array(
                        param
                            .decorators
                            .iter()
                            .filter(|d| d.is_angular)
                            .map(|d| {
                                build_decorator_metadata_expr(
                                    &d.name,
                                    d.args_span.as_ref(),
                                    d.args_string.as_deref(),
                                    source,
                                    signal_debug_names,
                                    &[],
                                )
                            })
                            .collect(),
                    )
                });
                R3ClassMetadataCtorParameter {
                    type_expr: type_name.map(OutputExpr::variable),
                    decorators,
                    // A `@ts-ignore` only for a reference the analyzer could not resolve to a
                    // value declaration.
                    suppress_type_errors: type_name.is_some() && !param.is_value_verified,
                }
            })
            .collect(),
    )
}

/// Port of `buildJitCtorParametersExpr`: the `() => [...]` callback assigned to
/// `static ctorParameters` on `jit: true` classes, mirroring `ngtsc`'s
/// `createCtorParametersClassProperty` in `downlevel_decorators_transform.ts`: primitive/built-in
/// parameter types emit their boxed constructors (`String`, `Boolean`, `Number`, `Object`,
/// `Array`, `Function`), and untyped, undecorated parameters emit `null`.
/// https://github.com/angular/angular/blob/83622ee/packages/compiler-cli/src/ngtsc/transform/jit/src/downlevel_decorators_transform.ts#L108-L154
pub fn build_jit_ctor_parameters_expr(
    constructor_params: &[ConstructorParamMetadata],
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
) -> OutputExpr {
    let params = constructor_params
        .iter()
        .map(|param| {
            let ng_decorators: Vec<OutputExpr> = param
                .decorators
                .iter()
                .filter(|d| d.is_angular)
                .map(|d| {
                    build_decorator_metadata_expr(
                        &d.name,
                        d.args_span.as_ref(),
                        d.args_string.as_deref(),
                        source,
                        signal_debug_names,
                        &[],
                    )
                })
                .collect();

            if !param.has_type && ng_decorators.is_empty() {
                return OutputExpr::null();
            }

            let value_ref_type_name = if param.is_type_only {
                None
            } else {
                param.type_name.as_deref()
            };
            let resolved_type_name = value_ref_type_name.or(param.jit_type_name.as_deref());
            let leading_comments = if value_ref_type_name.is_some() && !param.is_value_verified {
                vec![LeadingComment::ts_ignore()]
            } else {
                Vec::new()
            };
            let mut entries = vec![OutputLiteralMapEntry::Property {
                key: "type".to_string(),
                quoted: false,
                value: resolved_type_name.map_or_else(OutputExpr::undefined, OutputExpr::variable),
                leading_comments,
            }];
            if !ng_decorators.is_empty() {
                entries.push(OutputLiteralMapEntry::property(
                    "decorators",
                    OutputExpr::array(ng_decorators),
                ));
            }
            OutputExpr::LiteralMap(entries)
        })
        .collect();

    OutputExpr::arrow_function(
        Vec::new(),
        OutputExpr::array(params),
        Some("any".to_string()),
    )
}

/// `o.importExpr(R3.<name>)`: an `@angular/core` symbol, through the file's alias for it.
pub(crate) fn core(imports: &mut ImportManager, name: &str) -> OutputExpr {
    let symbol = imports.core_symbol(name).to_string();
    OutputExpr::external(Some(imports.get_or_create_namespace("@angular/core")), symbol)
}

/// Port of `buildPropDecoratorsExpr`: the property-decorator map, or `None` when no member
/// carries a decorator. Members whose decorators are all non-Angular still appear, with an empty
/// array, except on a `jit: true` class (`is_jit`), whose map (`static propDecorators`) skips
/// string-literal-named members and members without an Angular decorator.
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/common/src/metadata.ts
pub fn build_prop_decorators_expr(
    class_meta: &ClassMetadata,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    class_name: &str,
    guards: &[SpanMetadata],
    is_jit: bool,
    imports: &mut ImportManager,
) -> Result<Option<OutputExpr>, String> {
    // Insertion-ordered `Map<string, {key, quoted, offset, decorators}>`, emitted ordered by
    // each member's source offset (the earliest seen), as ngtsc walks the class members.
    type PropEntry = (String, bool, u32, Vec<OutputExpr>);
    let mut prop_map: Vec<PropEntry> = Vec::new();
    fn get_or_create_entry<'a>(
        prop_map: &'a mut Vec<PropEntry>,
        key: &str,
        quoted: bool,
        offset: Option<u32>,
    ) -> &'a mut Vec<OutputExpr> {
        let offset = offset.unwrap_or(u32::MAX);
        let index = match prop_map.iter().position(|(k, ..)| k == key) {
            Some(index) => {
                prop_map[index].2 = prop_map[index].2.min(offset);
                index
            }
            None => {
                prop_map.push((key.to_string(), quoted, offset, Vec::new()));
                prop_map.len() - 1
            }
        };
        &mut prop_map[index].3
    }

    // 1. Decorator-based members from the AST.
    let member_decorators = class_meta.member_decorators.as_deref().unwrap_or_default();
    let mut seen_member_names: Option<Vec<&str>> =
        (!is_jit && member_decorators.len() > 1).then(Vec::new);
    let mut duplicate_names: Vec<&str> = Vec::new();
    for member in member_decorators {
        if is_jit && member.is_string_literal {
            continue;
        }
        if let Some(seen) = &mut seen_member_names {
            if seen.contains(&member.property_name.as_str()) {
                duplicate_names.push(&member.property_name);
                continue;
            }
            seen.push(&member.property_name);
        }
        let ng_decorators: Vec<OutputExpr> = member
            .decorators
            .iter()
            .filter(|d| d.is_angular)
            .map(|d| {
                build_decorator_metadata_expr(
                    &d.name,
                    d.args_span.as_ref(),
                    d.args_string.as_deref(),
                    source,
                    signal_debug_names,
                    guards,
                )
            })
            .collect();
        if is_jit && ng_decorators.is_empty() {
            continue;
        }
        let entry = get_or_create_entry(
            &mut prop_map,
            &member.property_name,
            member.is_string_literal,
            member
                .decorators
                .first()
                .and_then(|d| d.decorator_span.as_ref())
                .map(|span| span.start),
        );
        if is_jit {
            *entry = ng_decorators;
        } else {
            entry.extend(ng_decorators);
        }
    }

    if !duplicate_names.is_empty() {
        // This should theoretically never happen: the only way to have duplicate instance member
        // names is getter/setter pairs, and decorators cannot appear on both.
        return Err(format!(
            "Duplicate decorated properties found on class '{}': {}",
            class_name,
            duplicate_names.join(", ")
        ));
    }

    // 2. Signal inputs (including model() inputs).
    for input in class_meta.inputs.iter().filter(|i| i.is_signal) {
        let input_options = OutputExpr::map(vec![
            ("isSignal", OutputExpr::bool(true)),
            (
                "alias",
                OutputExpr::single_quote_string(input.alias.as_ref().unwrap_or(&input.name)),
            ),
            ("required", OutputExpr::bool(input.required)),
        ]);
        let decorator = OutputExpr::map(vec![
            ("type", core(imports, "Input")),
            ("args", OutputExpr::array(vec![input_options])),
        ]);
        get_or_create_entry(
            &mut prop_map,
            &input.name,
            input.is_literal,
            input
                .property_span
                .as_ref()
                .or(input.decorator_span.as_ref())
                .map(|span| span.start),
        )
        .push(decorator);
    }

    // 3. Signal outputs and model() outputs.
    for output in class_meta.outputs.iter().filter(|o| o.is_signal) {
        let decorator = OutputExpr::map(vec![
            ("type", core(imports, "Output")),
            (
                "args",
                OutputExpr::array(vec![OutputExpr::single_quote_string(
                    output.alias.as_ref().unwrap_or(&output.name),
                )]),
            ),
        ]);
        get_or_create_entry(
            &mut prop_map,
            &output.name,
            false,
            output
                .property_span
                .as_ref()
                .or(output.decorator_span.as_ref())
                .map(|span| span.start),
        )
        .push(decorator);
    }

    // 4. Signal queries and view queries.
    for query in class_meta
        .queries
        .iter()
        .chain(class_meta.view_queries.iter())
        .filter(|q| q.is_signal)
    {
        let query_identifier = match (query.is_view, query.first) {
            (true, true) => "ViewChild",
            (true, false) => "ViewChildren",
            (false, true) => "ContentChild",
            (false, false) => "ContentChildren",
        };
        let predicate_str = slice_span(source, &query.predicate_span);
        let mut predicate_expr = OutputExpr::wrapped(predicate_str);
        // AOT `ɵsetClassMetadata` (`memberMetadataFromSignalQuery`) wraps non-string locators in
        // `forwardRef`. JIT `static propDecorators` (`queryFunctionsTransforms`) passes the
        // predicate through unchanged, so only re-wrap when `ng-analyze` unwrapped a user-written
        // `forwardRef`. When the user already wrote `forwardRef(() => ...)`, preserve the local
        // `forwardRef` identifier to match ngtsc.
        if query.predicate_selectors.is_none() && (!is_jit || query.is_forward_ref) {
            let prefix_start = query
                .property_span
                .map_or(class_meta.span.start, |s| s.start) as usize;
            let prefix_end = query.predicate_span.start as usize;
            let prefix_before_predicate = source.get(prefix_start..prefix_end).unwrap_or("");
            let is_bare_forward_ref =
                query.is_forward_ref && has_bare_forward_ref_call(prefix_before_predicate);
            let forward_ref_fn = if is_bare_forward_ref {
                OutputExpr::variable("forwardRef")
            } else {
                core(imports, "forwardRef")
            };
            predicate_expr = OutputExpr::call(
                forward_ref_fn,
                vec![OutputExpr::arrow_function(Vec::new(), predicate_expr, None)],
            );
        }
        // ngtsc spreads the user's options object verbatim (`{...options, isSignal: true}`), so
        // explicit options such as `descendants: false` or `debugName` survive and a bare query
        // gets no extra keys.
        // TODO: `laterDeclarationReferences` only covers decorator arguments, so options naming
        // a later declaration are not guarded.
        let mut query_options: Vec<OutputLiteralMapEntry> = Vec::new();
        if let Some(options_span) = &query.options_span {
            // Type arguments are pre-stripped (`options_string`): they may name class type
            // parameters, which a static block cannot reference (TS2302).
            let options = query
                .options_string
                .clone()
                .unwrap_or_else(|| slice_span(source, options_span));
            query_options.push(OutputLiteralMapEntry::Spread(OutputExpr::wrapped(options)));
        }
        query_options.push(OutputLiteralMapEntry::property(
            "isSignal",
            OutputExpr::bool(true),
        ));
        let decorator = OutputExpr::map(vec![
            ("type", core(imports, query_identifier)),
            (
                "args",
                OutputExpr::array(vec![predicate_expr, OutputExpr::map(query_options)]),
            ),
        ]);
        get_or_create_entry(
            &mut prop_map,
            &query.property_name,
            false,
            Some(
                query
                    .property_span
                    .as_ref()
                    .map_or(query.predicate_span.start, |span| span.start),
            ),
        )
        .push(decorator);
    }

    if prop_map.is_empty() {
        return Ok(None);
    }
    // Stable: members at the same offset keep their insertion order, as `Array.prototype.sort`.
    prop_map.sort_by_key(|(_, _, offset, _)| *offset);
    Ok(Some(OutputExpr::LiteralMap(
        prop_map
            .into_iter()
            .map(|(key, quoted, _, decorators)| {
                let value = OutputExpr::array(decorators);
                if quoted {
                    OutputLiteralMapEntry::quoted_property(key, value)
                } else {
                    OutputLiteralMapEntry::property(key, value)
                }
            })
            .collect(),
    )))
}

fn slice_span(source: &str, span: &SpanMetadata) -> String {
    source[span.start as usize..span.end as usize].to_string()
}

/// Upstream `R3ClassMetadata`, with `ctorParameters` in its structured form.
pub struct R3ClassMetadata {
    pub type_expr: OutputExpr,
    pub decorators: OutputExpr,
    pub ctor_parameters: Option<Vec<R3ClassMetadataCtorParameter>>,
    pub prop_decorators: Option<OutputExpr>,
}

/// Upstream `devOnlyGuardedExpression` (packages/compiler/src/render3/util.ts).
pub(crate) fn dev_only_guarded_expression(expr: OutputExpr) -> OutputExpr {
    let guard = OutputExpr::external(None::<&str>, "ngDevMode");
    let guard_not_defined = OutputExpr::binary(
        BinaryOperator::Identical,
        OutputExpr::unary(UnaryOperator::Typeof, guard.clone()),
        OutputExpr::single_quote_string("undefined"),
    );
    let guard_undefined_or_true = OutputExpr::binary(BinaryOperator::Or, guard_not_defined, guard);
    OutputExpr::binary(BinaryOperator::And, guard_undefined_or_true, expr)
}

/// Upstream `compileClassMetadata`.
pub fn compile_class_metadata(
    metadata: R3ClassMetadata,
    imports: &mut ImportManager,
) -> OutputExpr {
    let fn_call = internal_compile_class_metadata(metadata, imports);
    OutputExpr::call(
        OutputExpr::arrow_function(
            Vec::new(),
            OutputExpr::Block(vec![OutputStmt::expression(OutputExpr::Parenthesized(
                Box::new(dev_only_guarded_expression(fn_call)),
            ))]),
            Some("any".to_string()),
        ),
        Vec::new(),
    )
}

/// Upstream `compileComponentClassMetadata`: `ɵsetClassMetadataAsync` when the component has
/// deferrable dependencies, de-duplicated by symbol name (a later dependency replaces an
/// earlier one of the same name, in the earlier one's position), else `compileClassMetadata`.
pub fn compile_component_class_metadata(
    metadata: R3ClassMetadata,
    dependencies: &[R3DeferPerComponentDependency],
    imports: &mut ImportManager,
) -> OutputExpr {
    if dependencies.is_empty() {
        // If there are no deferrable symbols - just generate a regular `setClassMetadata` call.
        return compile_class_metadata(metadata, imports);
    }

    let mut unique_deps: Vec<&R3DeferPerComponentDependency> = Vec::new();
    for dep in dependencies {
        match unique_deps
            .iter_mut()
            .find(|d| d.symbol_name == dep.symbol_name)
        {
            Some(existing) => *existing = dep,
            None => unique_deps.push(dep),
        }
    }
    let deduped_dependencies: Vec<R3DeferPerComponentDependency> =
        unique_deps.into_iter().cloned().collect();

    let wrapper_params = deduped_dependencies
        .iter()
        .map(|dep| FnParam::with_type(dep.symbol_name.clone(), "any"))
        .collect();
    let resolver = compile_component_metadata_async_resolver(&deduped_dependencies);
    internal_compile_set_class_metadata_async(metadata, wrapper_params, resolver, imports)
}

/// Upstream `internalCompileSetClassMetadataAsync`.
fn internal_compile_set_class_metadata_async(
    metadata: R3ClassMetadata,
    wrapper_params: Vec<FnParam>,
    dependency_resolver_fn: OutputExpr,
    imports: &mut ImportManager,
) -> OutputExpr {
    let type_expr = metadata.type_expr.clone();
    // Omit the wrapper since it'll be added around `setClassMetadataAsync` instead.
    let set_class_metadata_call = internal_compile_class_metadata(metadata, imports);
    let set_class_meta_wrapper = OutputExpr::arrow_function(
        wrapper_params,
        OutputExpr::Block(vec![OutputStmt::expression(set_class_metadata_call)]),
        Some("any".to_string()),
    );
    let set_class_meta_async = OutputExpr::call(
        core(imports, "ɵsetClassMetadataAsync"),
        vec![type_expr, dependency_resolver_fn, set_class_meta_wrapper],
    );
    OutputExpr::call(
        OutputExpr::arrow_function(
            Vec::new(),
            OutputExpr::Block(vec![OutputStmt::expression(OutputExpr::Parenthesized(
                Box::new(dev_only_guarded_expression(set_class_meta_async)),
            ))]),
            Some("any".to_string()),
        ),
        Vec::new(),
    )
}

/// Upstream `compileComponentMetadataAsyncResolver`: the function that loads the dependencies
/// for the entire component in `setClassMetadataAsync`.
pub fn compile_component_metadata_async_resolver(
    dependencies: &[R3DeferPerComponentDependency],
) -> OutputExpr {
    // e.g. `import('./cmp-a').then(...)`
    let dynamic_imports = dependencies
        .iter()
        .map(|dep| dynamic_import_of(&dep.import_path, &dep.symbol_name, dep.is_default_import))
        .collect();
    // e.g. `() => [ ... ];`
    OutputExpr::arrow_function(
        Vec::new(),
        OutputExpr::array(dynamic_imports),
        Some("any".to_string()),
    )
}

/// Upstream `internalCompileClassMetadata`.
fn internal_compile_class_metadata(
    metadata: R3ClassMetadata,
    imports: &mut ImportManager,
) -> OutputExpr {
    OutputExpr::call(
        core(imports, "ɵsetClassMetadata"),
        vec![
            metadata.type_expr,
            metadata.decorators,
            compile_ctor_parameters(metadata.ctor_parameters, true),
            metadata.prop_decorators.unwrap_or_else(OutputExpr::null),
        ],
    )
}

/// Upstream `compileCtorParameters`.
pub(crate) fn compile_ctor_parameters(
    ctor_parameters: Option<Vec<R3ClassMetadataCtorParameter>>,
    allow_suppressions: bool,
) -> OutputExpr {
    let Some(ctor_parameters) = ctor_parameters else {
        return OutputExpr::null();
    };
    let params = ctor_parameters
        .into_iter()
        .map(|param| {
            // `undefined` is always valid in a value position, so it never needs to be
            // suppressed. The comment goes directly on the `type` property, so it stays attached
            // to `type: ...` however the literal is split across lines.
            let leading_comments =
                if allow_suppressions && param.type_expr.is_some() && param.suppress_type_errors {
                    vec![LeadingComment::ts_ignore()]
                } else {
                    Vec::new()
                };
            let mut entries = vec![OutputLiteralMapEntry::Property {
                key: "type".to_string(),
                quoted: false,
                value: param.type_expr.unwrap_or_else(OutputExpr::undefined),
                leading_comments,
            }];
            if let Some(decorators) = param.decorators {
                entries.push(OutputLiteralMapEntry::property("decorators", decorators));
            }
            OutputExpr::LiteralMap(entries)
        })
        .collect();
    OutputExpr::arrow_function(
        Vec::new(),
        OutputExpr::array(params),
        Some("any".to_string()),
    )
}

/// Port of `stripIife` (`src/compiler-utils.ts`): the statements of an IIFE.
fn strip_iife(expr: OutputExpr) -> Vec<OutputStmt> {
    let OutputExpr::InvokeFunctionExpr { fn_expr, .. } = &expr else {
        return vec![expr.to_stmt()];
    };
    match &**fn_expr {
        OutputExpr::ArrowFunctionExpr { body, .. } => match &**body {
            OutputExpr::Block(stmts) => stmts.clone(),
            body => vec![body.clone().to_stmt()],
        },
        OutputExpr::FunctionExpr { body, .. } => body.clone(),
        _ => vec![expr.to_stmt()],
    }
}

/// Port of `createStaticBlock` (`src/processor.ts`): `statement` is printed already indented.
fn create_static_block(statement: &str) -> String {
    format!("  static {{\n{}\n  }}\n", statement)
}

/// Whether `prefix` contains a bare `forwardRef(` (or `forwardRef<...>(`, not a property access
/// like `core.forwardRef(` or part of another identifier) call, matching `src/processor.ts`'s
/// `/(?<![.\w$])forwardRef\s*(?:<[\s\S]*?>)?\s*\(/`.
fn has_bare_forward_ref_call(prefix: &str) -> bool {
    let bytes = prefix.as_bytes();
    let needle = b"forwardRef";
    let is_ident_or_dot = |b: u8| b == b'.' || b == b'_' || b == b'$' || b.is_ascii_alphanumeric();
    let mut i = 0;
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle && (i == 0 || !is_ident_or_dot(bytes[i - 1])) {
            let mut j = i + needle.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'<' {
                if let Some(gt) = bytes[j + 1..].iter().position(|&b| b == b'>') {
                    j += 1 + gt + 1;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                }
            }
            if j < bytes.len() && bytes[j] == b'(' {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Port of `getDecoratorSourceOffset` (`src/processor.ts`): returns the source offset of a class
/// decorator so `ɵsetClassMetadata` lists multiple decorators in source order.
fn get_decorator_source_offset(
    dec: &DecoratorToEmit,
    class_meta: &ClassMetadata,
    source: &str,
) -> u32 {
    if let Some(args_span) = &dec.args_span {
        return args_span.start;
    }
    let class_header_end = class_meta
        .name_span
        .map_or(class_meta.span.end, |s| s.start);
    let prefix = format!("@{}", dec.decorator_name);
    for r in &class_meta.removal_spans {
        if r.start >= class_header_end {
            continue;
        }
        let Some(slice) = source.get(r.start as usize..r.end as usize) else {
            continue;
        };
        let trimmed = slice.trim_start();
        let Some(after) = trimmed.strip_prefix(&prefix) else {
            continue;
        };
        if after.is_empty()
            || after.starts_with(|c: char| c.is_whitespace() || c == '(' || c == '<')
        {
            return r.start;
        }
    }
    0
}

/// Port of `generateSetClassMetadata` (`src/processor.ts`): the `ɵsetClassMetadata` call of a
/// class, as a static block in its body, or (`emit_outside_class`, `printSetClassMetadata`'s
/// trailing-statement form) as the statement to place after the class declaration.
#[allow(clippy::too_many_arguments)]
pub fn generate_set_class_metadata(
    class_name: &str,
    decorators: &[DecoratorToEmit],
    class_meta: &ClassMetadata,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    deferred_deps: &[R3DeferPerComponentDependency],
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
    emit_outside_class: bool,
) -> Result<String, String> {
    let metadata_expr = build_set_class_metadata(
        class_name,
        decorators,
        class_meta,
        source,
        signal_debug_names,
        deferred_deps,
        imports,
        is_closure_compiler_enabled,
        false,
    )?;
    Ok(print_set_class_metadata(metadata_expr, emit_outside_class))
}

/// Builds the structured [`R3ClassMetadata`] input shared by both full (`ɵsetClassMetadata`) and
/// partial (`ɵɵngDeclareClassMetadata`) class metadata compilers.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_class_metadata_input(
    class_name: &str,
    decorators: &[DecoratorToEmit],
    class_meta: &ClassMetadata,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
    compliance_mode: bool,
) -> Result<R3ClassMetadata, String> {
    let guards = if compliance_mode {
        &[][..]
    } else {
        &class_meta.later_declaration_references[..]
    };
    let function_spans = is_closure_compiler_enabled
        .then_some(class_meta.decorator_function_spans.as_deref())
        .flatten();
    let mut sorted_decorators: Vec<&DecoratorToEmit> = decorators.iter().collect();
    if sorted_decorators.len() > 1 {
        sorted_decorators.sort_by_key(|d| get_decorator_source_offset(d, class_meta, source));
    }
    let decorator_objs = sorted_decorators
        .into_iter()
        .map(|decorator| {
            let mut props = vec![OutputLiteralMapEntry::property(
                "type",
                OutputExpr::variable(decorator.decorator_name.clone()),
            )];
            if let Some(args_span) = &decorator.args_span {
                let mut args_str = match (
                    &decorator.resource_override,
                    &decorator.preserved_decorator_properties,
                ) {
                    (Some(resource_override), Some(preserved)) => inline_decorator_resources(
                        preserved,
                        resource_override,
                        source,
                        signal_debug_names,
                        guards,
                        function_spans,
                    ),
                    _ => slice_guarded_with(
                        source,
                        args_span,
                        guards,
                        function_spans,
                        signal_debug_names,
                    ),
                };
                if compliance_mode {
                    args_str = format_compliance_decorator_args(&args_str);
                }
                props.push(OutputLiteralMapEntry::property(
                    "args",
                    OutputExpr::array(vec![OutputExpr::wrapped(args_str)]),
                ));
            }
            OutputExpr::LiteralMap(props)
        })
        .collect();

    Ok(R3ClassMetadata {
        type_expr: OutputExpr::variable(class_name),
        decorators: OutputExpr::array(decorator_objs),
        ctor_parameters: build_ctor_parameters_expr(
            class_meta.constructor_params.as_deref(),
            source,
            signal_debug_names,
        ),
        prop_decorators: build_prop_decorators_expr(
            class_meta,
            source,
            signal_debug_names,
            class_name,
            guards,
            false,
            imports,
        )?,
    })
}

/// Port of `buildSetClassMetadata` (`src/processor.ts`): the `ɵsetClassMetadata` (or
/// `ɵsetClassMetadataAsync`) statement of a class, not yet printed.
#[allow(clippy::too_many_arguments)]
pub fn build_set_class_metadata(
    class_name: &str,
    decorators: &[DecoratorToEmit],
    class_meta: &ClassMetadata,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    deferred_deps: &[R3DeferPerComponentDependency],
    imports: &mut ImportManager,
    is_closure_compiler_enabled: bool,
    compliance_mode: bool,
) -> Result<OutputExpr, String> {
    let class_metadata = build_class_metadata_input(
        class_name,
        decorators,
        class_meta,
        source,
        signal_debug_names,
        imports,
        is_closure_compiler_enabled,
        compliance_mode,
    )?;
    Ok(compile_component_class_metadata(
        class_metadata,
        deferred_deps,
        imports,
    ))
}

/// Match Angular compliance test formatting for single-line decorator object literals:
/// `argsStr.replace(/^(\s*)\{([^\s])/, '$1{ $2').replace(/([^\s])\}(\s*)$/, '$1 }$2')`.
fn format_compliance_decorator_args(args_str: &str) -> String {
    let mut s = args_str.to_string();
    let leading_ws = s.len() - s.trim_start().len();
    if s[leading_ws..].starts_with('{') {
        let after_brace = leading_ws + 1;
        if let Some(ch) = s[after_brace..].chars().next() {
            if !ch.is_whitespace() {
                s.insert(after_brace, ' ');
            }
        }
    }
    let trimmed_end = s.trim_end().len();
    if trimmed_end > 0 && s[..trimmed_end].ends_with('}') {
        let before_brace = trimmed_end - 1;
        if let Some(ch) = s[..before_brace].chars().next_back() {
            if !ch.is_whitespace() {
                s.insert(before_brace, ' ');
            }
        }
    }
    s
}

/// Port of `printSetClassMetadata` (`src/processor.ts`): `metadata_expr` as a static block in
/// the class body, or (`emit_outside_class`) as the statement to place after the class.
pub fn print_set_class_metadata(metadata_expr: OutputExpr, emit_outside_class: bool) -> String {
    if emit_outside_class {
        let mut printer =
            ng_template_pipeline::output::OutputAstPrinter::new().with_single_quotes(true);
        printer.print_stmt(&metadata_expr.to_stmt());
        return printer.finish().trim_end().to_string();
    }
    // Indented by the printer (`printer.printStatement(stmt, 2)`) rather than line by line
    // afterwards, which would also re-indent the decorator arguments copied verbatim from the
    // source, e.g. the value of a multi-line `template` literal.
    let printed_stmt = strip_iife(metadata_expr)
        .iter()
        .map(|stmt| {
            let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
                .with_single_quotes(true)
                .with_indent_level(2);
            printer.print_stmt(stmt);
            printer.finish().trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    create_static_block(&printed_stmt)
}

/// Upstream `R3ClassDebugInfo`.
pub struct R3ClassDebugInfo {
    pub type_expr: OutputExpr,
    pub class_name: OutputExpr,
    pub file_path: Option<OutputExpr>,
    pub line_number: OutputExpr,
    pub forbid_orphan_rendering: bool,
}

/// Upstream `compileClassDebugInfo`.
pub fn compile_class_debug_info(
    debug_info: R3ClassDebugInfo,
    imports: &mut ImportManager,
) -> OutputExpr {
    let mut debug_info_object = vec![("className", debug_info.class_name)];
    // Include file path and line number only if the file relative path is calculated
    // successfully.
    if let Some(file_path) = debug_info.file_path {
        debug_info_object.push(("filePath", file_path));
        debug_info_object.push(("lineNumber", debug_info.line_number));
    }
    // Include forbidOrphanRendering only if it's set to true (to reduce generated code).
    if debug_info.forbid_orphan_rendering {
        debug_info_object.push(("forbidOrphanRendering", OutputExpr::bool(true)));
    }
    let fn_call = OutputExpr::call(
        core(imports, "ɵsetClassDebugInfo"),
        vec![debug_info.type_expr, OutputExpr::map(debug_info_object)],
    );
    let iife = OutputExpr::arrow_function(
        Vec::new(),
        OutputExpr::Block(vec![OutputStmt::expression(OutputExpr::Parenthesized(
            Box::new(dev_only_guarded_expression(fn_call)),
        ))]),
        Some("any".to_string()),
    );
    OutputExpr::call(iife, Vec::new())
}

/// Port of `generateSetClassDebugInfo` (`src/processor.ts`).
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/common/src/debug_info.ts
pub fn generate_set_class_debug_info(
    class_name: &str,
    relative_file_path: Option<&str>,
    content: &str,
    name_offset: usize,
    forbid_orphan_rendering: bool,
    imports: &mut ImportManager,
) -> String {
    let debug_info_expr = build_set_class_debug_info(
        class_name,
        relative_file_path,
        content,
        name_offset,
        forbid_orphan_rendering,
        imports,
    );
    stmt_to_js_single_quotes(&debug_info_expr.to_stmt())
        .trim_end()
        .to_string()
}

/// Port of `buildSetClassDebugInfo` (`src/processor.ts`): the `ɵsetClassDebugInfo(...)`
/// statement for a component, not yet printed.
pub fn build_set_class_debug_info(
    class_name: &str,
    relative_file_path: Option<&str>,
    content: &str,
    name_offset: usize,
    forbid_orphan_rendering: bool,
    imports: &mut ImportManager,
) -> OutputExpr {
    let debug_info = R3ClassDebugInfo {
        type_expr: OutputExpr::variable(class_name),
        class_name: OutputExpr::single_quote_string(class_name),
        file_path: relative_file_path.map(OutputExpr::single_quote_string),
        // 1-based line number of the class name, matching ngtsc's
        // `srcFile.getLineAndCharacterOfPosition(clazz.name.pos).line + 1`.
        line_number: OutputExpr::number(if relative_file_path.is_some() {
            line_number_at_offset(content, name_offset) as f64
        } else {
            0.0
        }),
        forbid_orphan_rendering,
    };
    compile_class_debug_info(debug_info, imports)
}

/// `lineNumberAtOffset` (`src/tcb_util.ts`).
fn line_number_at_offset(content: &str, offset: usize) -> usize {
    let offset = offset.min(content.len());
    content.as_bytes()[..offset]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}
