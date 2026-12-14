// Security policy: `unsafe` is disallowed by default. AI agents and contributors
// MUST NOT introduce new `unsafe` usage without receiving explicit human approval.
#![forbid(unsafe_code)]

pub mod compilation;
pub mod conversion;
pub mod dom_security_schema;
pub mod emit;
pub mod ingest;
pub mod ingest_host;
pub mod ir;
pub mod output;
pub mod phases;
pub mod util;

pub use compilation::*;
pub use emit::*;
pub use ingest::*;
pub use ir::*;
pub use output::*;
pub use phases::*;

/// The result of compiling an Angular component template.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateCompilationResult {
    /// Compiled template function expression (e.g. `AppComponent_Template`).
    pub template_fn: OutputExpr,
    /// Number of declaration slots consumed by the template.
    pub decls: usize,
    /// Number of variable slots consumed by the template.
    pub vars: usize,
    /// Component-level constant expressions (e.g. `consts` array).
    pub consts: Vec<OutputExpr>,
    /// Additional embedded view functions (e.g. `MyApp_Conditional_2_Template`).
    pub embedded_views: Vec<OutputExpr>,
    /// Expression for ngContentSelectors (e.g. `_c1` or `_c0`), if component has content projection.
    pub ng_content_selectors: Option<OutputExpr>,
    /// Raw string selectors (e.g. `["title", "*"]`), if component has content projection.
    pub ng_content_selectors_raw: Option<Vec<String>>,
    /// Statements initializing consts closure (e.g. i18n messages), if non-empty.
    pub consts_initializers: Vec<OutputStmt>,
}

/// The result of compiling a directive's or component's host bindings.
#[derive(Debug, Clone, PartialEq)]
pub struct HostBindingCompilationResult {
    /// The `hostAttrs` array, when the host has static attributes.
    pub host_attrs: Option<OutputExpr>,
    /// The `hostVars` count.
    pub host_vars: usize,
    /// The `hostBindings` function, when there is anything to bind.
    pub host_bindings_fn: Option<OutputExpr>,
}

/// Compiles host bindings through the template pipeline as a host binding job (upstream
/// `createHostBindingsFunction`: the binding parser's `createBoundHostProperties` and
/// `createDirectiveHostEventAsts`, `ingestHostBinding`, `transform(job, CompilationJobKind.Host)`
/// and `emitHostBindingFunction`). Shared constants (pure functions) go into `pool`.
///
/// The errors the binding parser reports are those `verifyHostBindings` reports for the class
/// beforehand; ngtsc does not compile a class with such errors, so they fail the compilation.
pub fn compile_host_bindings(
    meta: &ingest_host::R3HostMetadata,
    type_source_span: &ng_template_parser::parse_util::ParseSourceSpan,
    selector: &str,
    name: &str,
    pool: &mut ConstantPool,
    legacy_optional_chaining: bool,
) -> Result<HostBindingCompilationResult, String> {
    let mut binding_parser = ng_template_parser::make_binding_parser(false);
    let input = ingest_host::create_host_binding_input(
        meta,
        type_source_span,
        &mut binding_parser,
        selector,
        name,
    );
    if !binding_parser.errors.is_empty() {
        return Err(binding_parser
            .errors
            .iter()
            .map(|error| error.msg.clone())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let mut job = ComponentCompilationJob::new(input.component_name.clone(), pool.clone());
    job.legacy_optional_chaining = legacy_optional_chaining;
    ingest_host::ingest_host_binding(&input, &mut binding_parser, &mut job)?;
    if !binding_parser.errors.is_empty() {
        return Err(binding_parser
            .errors
            .iter()
            .map(|error| error.msg.clone())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    phases::run_phases(&mut job);
    if !job.errors.is_empty() {
        return Err(job.errors.join("\n"));
    }
    *pool = job.pool.clone();
    Ok(HostBindingCompilationResult {
        host_attrs: job.host_attrs.clone(),
        host_vars: job.root.vars,
        host_bindings_fn: emit::emit_host_binding_function(&job),
    })
}

/// Compiles parsed Render3 AST template nodes into an Output AST template function.
pub fn compile_component_template(
    component_name: &str,
    template_nodes: &[ng_template_parser::r3_ast::Node],
    pool: &mut ConstantPool,
) -> Result<TemplateCompilationResult, String> {
    compile_component_template_with_suffix(component_name, template_nodes, pool, "Template")
}

/// Compiles parsed Render3 AST template nodes into an Output AST template function with a custom function suffix.
pub fn compile_component_template_with_suffix(
    component_name: &str,
    template_nodes: &[ng_template_parser::r3_ast::Node],
    pool: &mut ConstantPool,
    fn_suffix: &str,
) -> Result<TemplateCompilationResult, String> {
    compile_component_template_full(component_name, template_nodes, pool, fn_suffix, false, true)
}

/// Upstream `compileComponentFromMetadata`'s handling of `meta.defer`: under per-component emit,
/// the component-wide dependency function is declared in the constant pool as
/// `<Component>_DeferFn` before the template is ingested, and every `@defer` block references it.
fn set_defer_meta(job: &mut ComponentCompilationJob, defer_meta: DeferMetadata) {
    if let DeferMetadata::PerComponent {
        dependencies_fn: Some(dependencies_fn),
    } = &defer_meta
    {
        let fn_name = format!("{}_DeferFn", job.component_name);
        job.pool.statements.push(output::OutputStmt::declare_const(
            fn_name.clone(),
            dependencies_fn.clone(),
            None,
        ));
        job.all_deferrable_deps_fn = Some(OutputExpr::variable(fn_name));
    }
    job.defer_meta = defer_meta;
}

/// Compiles parsed Render3 AST template nodes into an Output AST template function with options.
pub fn compile_component_template_full(
    component_name: &str,
    template_nodes: &[ng_template_parser::r3_ast::Node],
    pool: &mut ConstantPool,
    fn_suffix: &str,
    legacy_optional_chaining: bool,
    has_directive_dependencies: bool,
) -> Result<TemplateCompilationResult, String> {
    compile_component_template_full_with_defer_deps(
        component_name,
        template_nodes,
        pool,
        fn_suffix,
        legacy_optional_chaining,
        has_directive_dependencies,
        DeferMetadata::default(),
        None,
    )
}

/// Compiles parsed Render3 AST template nodes with defer block dependencies.
#[allow(clippy::too_many_arguments)]
pub fn compile_component_template_full_with_defer_deps(
    component_name: &str,
    template_nodes: &[ng_template_parser::r3_ast::Node],
    pool: &mut ConstantPool,
    fn_suffix: &str,
    legacy_optional_chaining: bool,
    has_directive_dependencies: bool,
    defer_meta: DeferMetadata,
    template_path: Option<&str>,
) -> Result<TemplateCompilationResult, String> {
    compile_component_template_full_with_defer_deps_and_i18n(
        component_name,
        template_nodes,
        pool,
        fn_suffix,
        legacy_optional_chaining,
        has_directive_dependencies,
        defer_meta,
        template_path,
        true,
        false,
        false,
        None,
    )
}

/// Compiles parsed Render3 AST template nodes with defer block dependencies and i18n options.
#[allow(clippy::too_many_arguments)]
pub fn compile_component_template_full_with_defer_deps_and_i18n(
    component_name: &str,
    template_nodes: &[ng_template_parser::r3_ast::Node],
    pool: &mut ConstantPool,
    fn_suffix: &str,
    legacy_optional_chaining: bool,
    has_directive_dependencies: bool,
    defer_meta: DeferMetadata,
    template_path: Option<&str>,
    i18n_use_external_ids: bool,
    preserve_whitespaces: bool,
    enable_i18n_legacy_message_id_format: bool,
    debug_locations: Option<DebugLocationSource>,
) -> Result<TemplateCompilationResult, String> {
    let mut job = ComponentCompilationJob::new(component_name, pool.clone());
    job.fn_suffix = fn_suffix.to_string();
    job.legacy_optional_chaining = legacy_optional_chaining;
    job.has_directive_dependencies = has_directive_dependencies;
    set_defer_meta(&mut job, defer_meta);
    job.template_path = template_path.map(|s| s.to_string());
    job.i18n_use_external_ids = i18n_use_external_ids;
    job.preserve_whitespaces = preserve_whitespaces;
    job.enable_i18n_legacy_message_id_format = enable_i18n_legacy_message_id_format;
    job.debug_locations = debug_locations;

    ingest::ingest_component(template_nodes, &mut job);
    phases::run_phases(&mut job);
    if !job.errors.is_empty() {
        return Err(job.errors.join("\n"));
    }

    *pool = job.pool.clone();
    let (template_fn, embedded_views) = emit::emit_all_template_fns(&job);

    Ok(TemplateCompilationResult {
        template_fn,
        decls: job.root.decls,
        vars: job.root.vars,
        consts: job.consts,
        embedded_views,
        ng_content_selectors: job.ng_content_selectors,
        ng_content_selectors_raw: job.ng_content_selectors_raw,
        consts_initializers: job.consts_initializers,
    })
}

/// Compiles parsed Render3 AST template nodes with defer block dependencies and foreign components.
#[allow(clippy::too_many_arguments)]
pub fn compile_component_template_full_with_foreign(
    component_name: &str,
    template_nodes: &[ng_template_parser::r3_ast::Node],
    pool: &mut ConstantPool,
    fn_suffix: &str,
    legacy_optional_chaining: bool,
    has_directive_dependencies: bool,
    defer_meta: DeferMetadata,
    foreign_component_names: Vec<String>,
    foreign_consts: Vec<OutputExpr>,
    template_path: Option<&str>,
    debug_locations: Option<DebugLocationSource>,
) -> Result<TemplateCompilationResult, String> {
    let mut job = ComponentCompilationJob::new(component_name, pool.clone());
    job.fn_suffix = fn_suffix.to_string();
    job.legacy_optional_chaining = legacy_optional_chaining;
    job.has_directive_dependencies = has_directive_dependencies;
    set_defer_meta(&mut job, defer_meta);
    // `ComponentCompilationJob`'s constructor builds the foreign registry; a component's const is
    // only added when an element ingests it (`ingestForeignComponent`).
    for (name, component) in foreign_component_names.iter().zip(foreign_consts) {
        match job.foreign_components.iter_mut().find(|(n, _)| n == name) {
            Some(entry) => entry.1 = component,
            None => job.foreign_components.push((name.clone(), component)),
        }
    }
    job.foreign_component_names = foreign_component_names;
    job.template_path = template_path.map(|s| s.to_string());
    job.debug_locations = debug_locations;

    ingest::ingest_component(template_nodes, &mut job);
    phases::run_phases(&mut job);
    if !job.errors.is_empty() {
        return Err(job.errors.join("\n"));
    }

    *pool = job.pool.clone();
    let (template_fn, embedded_views) = emit::emit_all_template_fns(&job);

    Ok(TemplateCompilationResult {
        template_fn,
        decls: job.root.decls,
        vars: job.root.vars,
        consts: job.consts,
        embedded_views,
        ng_content_selectors: job.ng_content_selectors,
        ng_content_selectors_raw: job.ng_content_selectors_raw,
        consts_initializers: job.consts_initializers,
    })
}
