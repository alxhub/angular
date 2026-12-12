//! Type check block generation for a file (the TS pipeline's `src/tcb.ts`), with the parts of
//! `src/processor.ts` and `src/compiler-utils.ts` that collect its targets (`buildTcbTargets`,
//! `metadataToDeclaration`, `buildPipeRegistry`).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use ng_analyze::utils::Utf8ToUtf16;
use ng_analyze::{
    ClassMetadata, ComponentMetadata, DeclarationMetadata, DirectiveMetadata, HostBindingMetadata,
    HostListenerMetadata, HostPropertyMetadata, ReferenceMetadata, TypeParameterMetadata,
    TypeRefMetadata,
};
use ng_template_parser::core::SchemaMetadata;
use ng_template_parser::expression_parser::ast::AbsoluteSourceSpan;
use ng_template_parser::r3_ast::Node;
use ng_template_parser::render3::util::is_unsafe_object_key;
use ng_typecheck::api::{
    DiagnosticCategoryLabel, TcbDirectiveMetadata, TcbEnvironment, TcbInputMapping,
    TcbPipeMetadata, TcbReferenceKey, TcbReferenceMetadata, TcbSpanFile, TcbSpanOffsets,
    TcbTypeParameter, TypeCheckingConfig, TypeCtorMetadata,
};
use ng_typecheck::ops::codegen::TcbExpr;
use ng_typecheck::type_check_block::generate_type_check_block;

use crate::compiler_options::ExtendedDiagnosticsOptions;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::dom_schema_checker::RegistryDomSchemaChecker;
use crate::typecheck::extended_diagnostics::{run_extended_diagnostics, ALL_DIAGNOSTIC_FACTORIES};
use crate::typecheck::oob::OutOfBandDiagnosticRecorderImpl;
use crate::typecheck::tcb_adapter::{adapt_tcb_input, AdaptedTcbInput, TypeParamRefs};
use crate::typecheck::tcb_util::{
    class_requires_inline_declaration, requires_inline_type_check_block,
};
use crate::typecheck::template_semantics::get_template_semantics_diagnostics;

/// `R3Identifiers.UnwrapDirectiveSignalInputs`.
const UNWRAP_DIRECTIVE_SIGNAL_INPUTS: (&str, &str) =
    ("@angular/core", "ɵUnwrapDirectiveSignalInputs");
/// `R3Identifiers.InputSignalBrandWriteType`.
const INPUT_SIGNAL_BRAND_WRITE_TYPE: (&str, &str) =
    ("@angular/core", "ɵINPUT_SIGNAL_BRAND_WRITE_TYPE");

/// A component or directive to generate a type check block for (`TcbTargetInput`).
pub struct TcbTargetInput<'t> {
    pub class_meta: &'t ClassMetadata,
    pub class_name: String,
    pub template_nodes: &'t [Node],
    /// The text `template_nodes` were parsed from when it is not the class's file: a
    /// `templateUrl` file, or the string an inline template evaluated to. `None` for a template
    /// literal lexed in place in the class's file, whose spans are offsets into that file.
    pub template_source: Option<&'t str>,
    pub declarations: &'t [DeclarationMetadata],
    pub own_declaration: DeclarationMetadata,
    pub host_properties: &'t [HostPropertyMetadata],
    pub host_bindings: &'t [HostBindingMetadata],
    pub host_listeners: &'t [HostListenerMetadata],
    pub is_standalone: bool,
    pub preserve_whitespaces: Option<bool>,
    pub schemas: Vec<SchemaMetadata>,
    pub type_parameters: Option<&'t [TypeParameterMetadata]>,
    pub pipe_registry: Option<IndexMap<String, PipeMeta>>,
    pub enable_selectorless: bool,
    pub selectorless_enabled: bool,
    pub foreign_imports: Option<&'t [ng_analyze::ForeignImportMetadata]>,
}

/// A pipe a template can use (`PipeMeta`).
#[derive(Debug, Clone)]
pub struct PipeMeta {
    pub name: String,
    pub class_name: String,
    pub import_path: Option<String>,
    pub file_path: Option<String>,
    pub is_exported: bool,
    pub has_non_exported_bounds: bool,
    pub is_explicitly_deferred: bool,
    pub deferred_blocks: Option<Vec<String>>,
}

/// `NgpTypeCheckingConfig`: upstream's `TypeCheckingConfig`, whether host bindings are
/// type-checked, and the extended template diagnostics' configuration.
#[derive(Debug, Clone)]
pub struct NgpTypeCheckingConfig {
    pub base: TypeCheckingConfig,
    pub type_check_host_bindings: bool,
    /// Whether a component whose analysis failed (`ComponentMetadata.isPoisoned`) is still
    /// type-checked (`TypeCheckingConfig.usePoisonedData`).
    pub use_poisoned_data: bool,
    /// The `extendedDiagnostics` compiler option.
    pub extended_diagnostics: Option<ExtendedDiagnosticsOptions>,
    /// Whether the template semantics and extended template checks are skipped, as `NgCompiler`
    /// skips them when the compiler options have diagnostics (`HybridCompiler` sets it).
    pub disabled_extended_diagnostics: bool,
}

/// The compiler options [`build_type_checking_config`] reads (`NgpCompilerOptions`).
#[derive(Debug, Clone, Default)]
pub struct TypeCheckingOptions {
    pub strict_templates: Option<bool>,
    pub annotate_for_closure_compiler: bool,
    pub control_flow_preventing_content_projection: Option<DiagnosticCategoryLabel>,
    pub unused_standalone_imports: Option<DiagnosticCategoryLabel>,
    pub extended_diagnostics_default_category: Option<DiagnosticCategoryLabel>,
    /// `extendedDiagnostics`.
    pub extended_diagnostics: Option<ExtendedDiagnosticsOptions>,
    pub strict_input_types: Option<bool>,
    pub strict_input_access_modifiers: Option<bool>,
    pub strict_null_input_types: Option<bool>,
    pub strict_output_event_types: Option<bool>,
    pub strict_dom_event_types: Option<bool>,
    pub strict_safe_navigation_types: Option<bool>,
    pub strict_dom_local_ref_types: Option<bool>,
    pub strict_attribute_types: Option<bool>,
    pub strict_context_generics: Option<bool>,
    pub strict_literal_types: Option<bool>,
    pub strict_unclaimed_event_names: Option<bool>,
    pub strict_unknown_elements: Option<bool>,
    pub strict_ng_template_types: Option<bool>,
    pub type_check_host_bindings: Option<bool>,
    /// `_enableTemplateTypeChecker`.
    pub enable_template_type_checker: Option<bool>,
    /// `_compilePoisonedComponents`.
    pub compile_poisoned_components: Option<bool>,
    /// `_angularCoreVersion`.
    pub angular_core_version: Option<String>,
}

/// Mirrors `coreVersionSupportsFeature` in `ngtsc/core/src/feature_detection.ts`
/// (`semver.satisfies(coreVersion, minVersion, {includePrerelease: true})`).
fn core_version_supports_feature(
    core_version: &str,
    min_version: (u64, u64, u64),
    allow_prerelease_at_min: bool,
) -> bool {
    if core_version == "0.0.0-PLACEHOLDER" {
        return true;
    }
    let trimmed = core_version.trim();
    let trimmed = trimmed.strip_prefix('v').unwrap_or(trimmed);
    let (without_build, build) = match trimmed.split_once('+') {
        Some((v, b)) => (v, Some(b)),
        None => (trimmed, None),
    };
    if let Some(b) = build {
        if !is_valid_semver_identifiers(b) {
            return false;
        }
    }
    let (core_part, prerelease) = match without_build.split_once('-') {
        Some((v, p)) => (v, Some(p)),
        None => (without_build, None),
    };
    if let Some(p) = prerelease {
        if !is_valid_semver_identifiers(p) {
            return false;
        }
    }
    let mut parts = core_part.split('.');
    let (Some(maj_s), Some(min_s), Some(pat_s), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let (Some(major), Some(minor), Some(patch)) = (
        parse_semver_num(maj_s),
        parse_semver_num(min_s),
        parse_semver_num(pat_s),
    ) else {
        return false;
    };
    match (major, minor, patch).cmp(&min_version) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => allow_prerelease_at_min || prerelease.is_none(),
    }
}

fn parse_semver_num(s: &str) -> Option<u64> {
    if s.is_empty() || (s.len() > 1 && s.starts_with('0')) || !s.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    s.parse().ok()
}

fn is_valid_semver_identifiers(s: &str) -> bool {
    !s.is_empty()
        && s.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

/// `buildTypeCheckingConfig`.
pub fn build_type_checking_config(
    options: &TypeCheckingOptions,
    enable_template_type_checker: bool,
) -> NgpTypeCheckingConfig {
    let enable_template_type_checker =
        enable_template_type_checker || options.enable_template_type_checker == Some(true);
    let strict_templates = options.strict_templates != Some(false);
    let category = |check: Option<DiagnosticCategoryLabel>| {
        check
            .or(options.extended_diagnostics_default_category)
            .unwrap_or(DiagnosticCategoryLabel::Warning)
    };
    let allow_signals_in_two_way_bindings = options
        .angular_core_version
        .as_deref()
        .is_none_or(|v| core_version_supports_feature(v, (17, 2, 0), true));
    let allow_dom_event_assertion = options
        .angular_core_version
        .as_deref()
        .is_none_or(|v| core_version_supports_feature(v, (20, 2, 0), false));

    let mut config = if strict_templates {
        TypeCheckingConfig {
            apply_template_context_guards: true,
            check_template_bodies: true,
            always_check_schema_in_template_bodies: true,
            check_type_of_input_bindings: true,
            honor_access_modifiers_for_input_bindings: false,
            check_control_flow_bodies: true,
            strict_null_input_bindings: true,
            check_type_of_attributes: true,
            check_type_of_dom_bindings: false,
            check_type_of_output_events: true,
            check_type_of_animation_events: true,
            check_type_of_dom_events: true,
            check_type_of_dom_references: true,
            check_type_of_non_dom_references: true,
            check_type_of_pipes: true,
            strict_safe_navigation_types: true,
            use_context_generic_type: true,
            strict_literal_types: true,
            enable_template_type_checker,
            use_inline_type_constructors: false,
            control_flow_preventing_content_projection: category(
                options.control_flow_preventing_content_projection,
            ),
            unused_standalone_imports: category(options.unused_standalone_imports),
            allow_signals_in_two_way_bindings,
            allow_dom_event_assertion,
            check_unclaimed_event_names: false,
            check_unknown_elements: false,
            check_type_of_ng_template_bindings: false,
        }
    } else {
        TypeCheckingConfig {
            apply_template_context_guards: false,
            check_template_bodies: false,
            check_control_flow_bodies: false,
            always_check_schema_in_template_bodies: options.annotate_for_closure_compiler,
            check_type_of_input_bindings: false,
            strict_null_input_bindings: false,
            honor_access_modifiers_for_input_bindings: false,
            check_type_of_attributes: false,
            check_type_of_dom_bindings: false,
            check_type_of_output_events: false,
            check_type_of_animation_events: false,
            check_type_of_dom_events: false,
            check_type_of_dom_references: false,
            check_type_of_non_dom_references: false,
            check_type_of_pipes: false,
            strict_safe_navigation_types: false,
            use_context_generic_type: false,
            strict_literal_types: false,
            enable_template_type_checker,
            use_inline_type_constructors: false,
            control_flow_preventing_content_projection: category(
                options.control_flow_preventing_content_projection,
            ),
            unused_standalone_imports: category(options.unused_standalone_imports),
            allow_signals_in_two_way_bindings,
            allow_dom_event_assertion,
            check_unclaimed_event_names: false,
            check_unknown_elements: false,
            check_type_of_ng_template_bindings: false,
        }
    };

    if let Some(strict_input_types) = options.strict_input_types {
        config.check_type_of_input_bindings = strict_input_types;
        config.apply_template_context_guards = strict_input_types;
    }
    if let Some(value) = options.strict_input_access_modifiers {
        config.honor_access_modifiers_for_input_bindings = value;
    }
    if let Some(value) = options.strict_null_input_types {
        config.strict_null_input_bindings = value;
    }
    if let Some(value) = options.strict_output_event_types {
        config.check_type_of_output_events = value;
        config.check_type_of_animation_events = value;
    }
    if let Some(value) = options.strict_dom_event_types {
        config.check_type_of_dom_events = value;
    }
    if let Some(value) = options.strict_safe_navigation_types {
        config.strict_safe_navigation_types = value;
    }
    if let Some(value) = options.strict_dom_local_ref_types {
        config.check_type_of_dom_references = value;
    }
    if let Some(value) = options.strict_attribute_types {
        config.check_type_of_attributes = value;
    }
    if let Some(value) = options.strict_context_generics {
        config.use_context_generic_type = value;
    }
    if let Some(value) = options.strict_literal_types {
        config.strict_literal_types = value;
    }
    if let Some(value) = options.strict_unclaimed_event_names {
        config.check_unclaimed_event_names = value;
    }
    if let Some(value) = options.strict_unknown_elements {
        config.check_unknown_elements = value;
    }
    if let Some(value) = options.strict_ng_template_types {
        config.check_type_of_ng_template_bindings = value;
    }

    NgpTypeCheckingConfig {
        base: config,
        type_check_host_bindings: options.type_check_host_bindings.unwrap_or(true),
        use_poisoned_data: enable_template_type_checker
            || options.compile_poisoned_components == Some(true),
        extended_diagnostics: options.extended_diagnostics.clone(),
        disabled_extended_diagnostics: false,
    }
}

fn print_statements(expressions: &[TcbExpr]) -> String {
    let mut result = String::new();
    for expr in expressions {
        result.push_str(&expr.print());
        result.push_str(";\n");
    }
    result
}

/// `TcbImportManager`: the namespace imports of a type-checking file, in insertion order.
#[derive(Debug, Default)]
pub struct TcbImportManager {
    imports: RefCell<IndexMap<String, String>>,
    /// `namespaceAliasConflicts`: names an alias must avoid (`allocateNamespaceAlias`).
    namespace_alias_conflicts: HashSet<String>,
}

impl TcbImportManager {
    pub fn new(namespace_alias_conflicts: HashSet<String>) -> Self {
        Self {
            imports: RefCell::default(),
            namespace_alias_conflicts,
        }
    }

    pub fn add_import(&self, module_specifier: &str) -> String {
        let mut imports = self.imports.borrow_mut();
        if let Some(alias) = imports.get(module_specifier) {
            return alias.clone();
        }
        let alias = crate::import_manager::allocate_namespace_alias(
            imports.len(),
            &self.namespace_alias_conflicts,
        );
        imports.insert(module_specifier.to_string(), alias.clone());
        alias
    }

    pub fn generate_import_statements(&self) -> String {
        let mut result = String::new();
        for (module_specifier, alias) in self.imports.borrow().iter() {
            result.push_str(&format!("import * as {alias} from '{module_specifier}';\n"));
        }
        result
    }
}

/// ngp's `ExtendedTcbTypeParameter`: a type parameter with the type references its
/// representation names.
#[derive(Debug, Clone)]
pub struct ExtendedTcbTypeParameter {
    pub param: TcbTypeParameter,
    pub type_refs: Option<Vec<TypeRefMetadata>>,
}

/// Replaces `representation[start..end]` with `qualified` when the span lies within it
/// (`start <= representation.length && end <= representation.length`).
fn splice(representation: &mut String, start: usize, end: usize, qualified: &str) {
    if start <= representation.len()
        && end <= representation.len()
        && start <= end
        && representation.is_char_boundary(start)
        && representation.is_char_boundary(end)
    {
        representation.replace_range(start..end, qualified);
    }
}

/// `qualifyTypeParameters`.
pub fn qualify_type_parameters(
    params: Option<&[ExtendedTcbTypeParameter]>,
    env: &dyn TcbEnvironment,
    default_module_specifier: Option<&str>,
) -> Option<Vec<ExtendedTcbTypeParameter>> {
    let params = params?;
    if params.is_empty() {
        return Some(Vec::new());
    }

    Some(
        params
            .iter()
            .map(|param| {
                let Some(type_refs) = param.type_refs.as_ref().filter(|refs| !refs.is_empty())
                else {
                    return param.clone();
                };

                // Sort descending by start offset so replacing back-to-front preserves earlier
                // offsets
                let mut sorted_refs: Vec<&TypeRefMetadata> = type_refs.iter().collect();
                sorted_refs.sort_by_key(|r| std::cmp::Reverse(r.span.map_or(0, |s| s.start)));

                let mut representation = param.param.representation.clone();
                let mut representation_with_default =
                    param.param.representation_with_default.clone();

                for r in sorted_refs {
                    let module = Some(r.module_specifier.as_str())
                        .filter(|m| !m.is_empty())
                        .or(default_module_specifier);
                    let (Some(module), Some(span)) = (module.filter(|m| !m.is_empty()), r.span)
                    else {
                        continue;
                    };

                    let qualified = env.reference_external_symbol(module, &r.symbol).print();
                    let (start, end) = (span.start as usize, span.end as usize);

                    splice(&mut representation, start, end, &qualified);
                    splice(&mut representation_with_default, start, end, &qualified);
                }

                ExtendedTcbTypeParameter {
                    param: TcbTypeParameter {
                        name: param.param.name.clone(),
                        representation,
                        representation_with_default,
                    },
                    type_refs: param.type_refs.clone(),
                }
            })
            .collect(),
    )
}

fn generate_generic_args(type_parameters: Option<&[ExtendedTcbTypeParameter]>) -> String {
    match type_parameters {
        Some(params) if !params.is_empty() => format!(
            "<{}>",
            params
                .iter()
                .map(|p| p.param.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        _ => String::new(),
    }
}

fn type_parameters_with_default_types(params: Option<&[ExtendedTcbTypeParameter]>) -> String {
    match params {
        Some(params) if !params.is_empty() => format!(
            "<{}>",
            params
                .iter()
                .map(|p| p.param.representation_with_default.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        _ => String::new(),
    }
}

fn construct_type_ctor_parameter(
    env: &dyn TcbEnvironment,
    meta: &TypeCtorMetadata,
    type_ref: &str,
    type_ref_with_generics: &str,
) -> String {
    let mut init_type: Option<String> = None;

    let mut plain_keys: Vec<String> = Vec::new();
    let mut coerced_keys: Vec<String> = Vec::new();
    let mut signal_input_keys: Vec<String> = Vec::new();

    for TcbInputMapping {
        class_property_name,
        transform_type,
        is_signal,
        ..
    } in &meta.fields_inputs
    {
        if *is_signal {
            signal_input_keys.push(TcbExpr::quote_and_escape(class_property_name));
        } else if !meta.coerced_input_fields.contains(class_property_name) {
            plain_keys.push(TcbExpr::quote_and_escape(class_property_name));
        } else {
            let prop_name = format!("ngAcceptInputType_{class_property_name}");
            let is_unsafe = is_unsafe_object_key(class_property_name);
            let access = if is_unsafe {
                format!("[{}]", TcbExpr::quote_and_escape(&prop_name))
            } else {
                format!(".{prop_name}")
            };
            let coercion_type = match transform_type {
                Some(transform_type) => transform_type.clone(),
                None => format!("typeof {type_ref}{access}"),
            };

            coerced_keys.push(format!(
                "{}: {}",
                if is_unsafe {
                    TcbExpr::quote_and_escape(class_property_name)
                } else {
                    class_property_name.clone()
                },
                coercion_type
            ));
        }
    }

    if !plain_keys.is_empty() {
        init_type = Some(format!(
            "Pick<{}, {}>",
            type_ref_with_generics,
            plain_keys.join(" | ")
        ));
    }
    if !coerced_keys.is_empty() {
        let mut coerced_literal = String::from("{\n");
        for key in &coerced_keys {
            coerced_literal.push_str(key);
            coerced_literal.push_str(";\n");
        }
        coerced_literal.push('}');
        init_type = Some(match init_type {
            Some(init_type) => format!("{init_type} & {coerced_literal}"),
            None => coerced_literal,
        });
    }
    if !signal_input_keys.is_empty() {
        let key_type_union = signal_input_keys.join(" | ");

        let unwrap_ref = env.reference_external_symbol(
            UNWRAP_DIRECTIVE_SIGNAL_INPUTS.0,
            UNWRAP_DIRECTIVE_SIGNAL_INPUTS.1,
        );
        let unwrap_expr = format!(
            "{}<{}, {}>",
            unwrap_ref.print(),
            type_ref_with_generics,
            key_type_union
        );
        init_type = Some(match init_type {
            Some(init_type) => format!("{init_type} & {unwrap_expr}"),
            None => unwrap_expr,
        });
    }

    format!("init: {}", init_type.unwrap_or_else(|| "{}".to_string()))
}

/// `generateTypeCtorDeclarationFn`.
pub fn generate_type_ctor_declaration_fn(
    env: &dyn TcbEnvironment,
    meta: &TypeCtorMetadata,
    node_type_ref: &TcbExpr,
    type_params: Option<&[ExtendedTcbTypeParameter]>,
) -> TcbExpr {
    let type_args = generate_generic_args(type_params);
    let type_ref_with_generics = format!("{}{}", node_type_ref.print(), type_args);
    let init_param =
        construct_type_ctor_parameter(env, meta, &node_type_ref.print(), &type_ref_with_generics);
    let type_parameters = type_parameters_with_default_types(type_params);

    let source = if meta.body {
        let fn_type = format!("{type_parameters}({init_param}) => {type_ref_with_generics}");
        format!("const {}: {} = null!", meta.fn_name, fn_type)
    } else {
        format!(
            "declare function {}{}({}): {}",
            meta.fn_name, type_parameters, init_param, type_ref_with_generics
        )
    };

    TcbExpr::new(source)
}

/// `TcbEnvironmentImpl`.
pub struct TcbEnvironmentImpl<'m> {
    config: TypeCheckingConfig,
    import_manager: &'m TcbImportManager,
    is_inline: bool,
    next_pipe_inst: Cell<usize>,
    next_type_ctor: Cell<usize>,
    type_ctors: RefCell<HashMap<TcbReferenceKey, String>>,
    type_ctor_statements: RefCell<Vec<TcbExpr>>,
    pipe_insts: RefCell<HashMap<TcbReferenceKey, String>>,
    pipe_inst_statements: RefCell<Vec<TcbExpr>>,
    /// The type references of directives' type parameters (ngp keeps them on the
    /// `ExtendedTcbTypeParameter`s of the directive metadata).
    type_param_refs: RefCell<TypeParamRefs>,
}

impl<'m> TcbEnvironmentImpl<'m> {
    pub fn new(
        config: TypeCheckingConfig,
        import_manager: &'m TcbImportManager,
        is_inline: bool,
    ) -> Self {
        Self {
            config,
            import_manager,
            is_inline,
            next_pipe_inst: Cell::new(1),
            next_type_ctor: Cell::new(1),
            type_ctors: RefCell::new(HashMap::new()),
            type_ctor_statements: RefCell::new(Vec::new()),
            pipe_insts: RefCell::new(HashMap::new()),
            pipe_inst_statements: RefCell::new(Vec::new()),
            type_param_refs: RefCell::new(TypeParamRefs::new()),
        }
    }

    /// Records the type references of the type parameters of a target's directives.
    pub fn register_type_param_refs(&self, refs: &TypeParamRefs) {
        let mut type_param_refs = self.type_param_refs.borrow_mut();
        for (key, refs) in refs {
            type_param_refs.insert(key.clone(), refs.clone());
        }
    }

    /// `getFileLevelStatements`.
    pub fn get_file_level_statements(&self) -> Vec<TcbExpr> {
        let mut statements = self.pipe_inst_statements.borrow().clone();
        statements.extend(self.type_ctor_statements.borrow().iter().cloned());
        statements
    }

    fn extended_type_parameters(
        &self,
        dir: &TcbDirectiveMetadata,
    ) -> Option<Vec<ExtendedTcbTypeParameter>> {
        let params = dir.type_parameters.as_ref()?;
        let refs = self.type_param_refs.borrow();
        let refs = refs.get(&dir.r#ref.key);
        Some(
            params
                .iter()
                .enumerate()
                .map(|(i, param)| ExtendedTcbTypeParameter {
                    param: param.clone(),
                    type_refs: refs.and_then(|refs| refs.get(i).cloned().flatten()),
                })
                .collect(),
        )
    }
}

/// Sentinel prefix identifying an import-generation error returned from
/// `TcbEnvironmentImpl::reference_tcb_value`, mirrored from `ImportGenerationError` in `src/tcb.ts`.
const IMPORT_GENERATION_ERROR_PREFIX: &str = "\0import-generation-error:";

impl TcbEnvironment for TcbEnvironmentImpl<'_> {
    fn config(&self) -> &TypeCheckingConfig {
        &self.config
    }

    fn reference_tcb_value(&self, r#ref: &TcbReferenceMetadata) -> Result<TcbExpr, String> {
        if r#ref.unexported_diagnostic.is_some() || r#ref.is_local || r#ref.module_name.is_none() {
            if let Some(diagnostic) = &r#ref.unexported_diagnostic {
                return Err(format!(
                    "{IMPORT_GENERATION_ERROR_PREFIX}Unable to import symbol {}. {}",
                    r#ref.name, diagnostic
                ));
            }
            return Ok(TcbExpr::new(r#ref.name.clone()));
        }
        let module_name = r#ref.module_name.as_deref().expect("checked above");
        Ok(self.reference_external_symbol(module_name, &r#ref.name))
    }

    fn reference_external_symbol(&self, module_name: &str, name: &str) -> TcbExpr {
        let alias = self.import_manager.add_import(module_name);
        TcbExpr::new(format!("{alias}.{name}"))
    }

    fn type_ctor_for(&self, dir: &TcbDirectiveMetadata) -> Result<TcbExpr, String> {
        if let Some(type_ctor) = self.type_ctors.borrow().get(&dir.r#ref.key) {
            return Ok(TcbExpr::new(type_ctor.clone()));
        }

        if dir.requires_inline_type_ctor {
            let type_ctor_expr = format!(
                "{}.ngTypeCtor",
                self.reference_tcb_value(&dir.r#ref)?.print()
            );
            self.type_ctors
                .borrow_mut()
                .insert(dir.r#ref.key.clone(), type_ctor_expr.clone());
            return Ok(TcbExpr::new(type_ctor_expr));
        }

        let id = self.next_type_ctor.get();
        self.next_type_ctor.set(id + 1);
        let fn_name = format!("_ctor{id}");
        let node_type_ref = self.reference_tcb_value(&dir.r#ref)?;
        let meta = TypeCtorMetadata {
            fn_name: fn_name.clone(),
            body: true,
            fields_inputs: dir.inputs.clone(),
            coerced_input_fields: dir.coerced_input_fields.clone(),
        };

        let extended = self.extended_type_parameters(dir);
        let type_params =
            qualify_type_parameters(extended.as_deref(), self, dir.r#ref.module_name.as_deref());
        let type_ctor =
            generate_type_ctor_declaration_fn(self, &meta, &node_type_ref, type_params.as_deref());
        self.type_ctor_statements.borrow_mut().push(type_ctor);
        self.type_ctors
            .borrow_mut()
            .insert(dir.r#ref.key.clone(), fn_name.clone());
        Ok(TcbExpr::new(fn_name))
    }

    fn pipe_inst(&self, pipe: &TcbPipeMetadata) -> Result<TcbExpr, String> {
        if let Some(pipe_inst) = self.pipe_insts.borrow().get(&pipe.r#ref.key) {
            return Ok(TcbExpr::new(pipe_inst.clone()));
        }

        let pipe_type = self.reference_tcb_value(&pipe.r#ref)?;
        let id = self.next_pipe_inst.get();
        self.next_pipe_inst.set(id + 1);
        let pipe_inst_id = format!("_pipe{id}");
        self.pipe_insts
            .borrow_mut()
            .insert(pipe.r#ref.key.clone(), pipe_inst_id.clone());
        self.pipe_inst_statements
            .borrow_mut()
            .push(TcbExpr::new(format!(
                "var {} = null! as {}",
                pipe_inst_id,
                pipe_type.print()
            )));
        Ok(TcbExpr::new(pipe_inst_id))
    }

    fn get_prelude_statements(&self) -> Vec<TcbExpr> {
        if self.is_inline {
            return self.get_file_level_statements();
        }
        Vec::new()
    }
}

/// A target with its adapted inputs (`PreparedTcbTarget`).
pub struct PreparedTcbTarget<'p, 't> {
    pub comp: &'p TcbTargetInput<'t>,
    pub type_check_id: String,
    pub adapted: AdaptedTcbInput,
}

/// `PreparedTcbData`.
pub struct PreparedTcbData<'p, 't> {
    pub targets: Vec<PreparedTcbTarget<'p, 't>>,
    pub requires_inline: bool,
}

/// `prepareTcbTargets`.
pub fn prepare_tcb_targets<'p, 't>(
    file_path: &str,
    tcb_targets: &'p [TcbTargetInput<'t>],
    content: &str,
    config: &NgpTypeCheckingConfig,
    classes: &[ClassMetadata],
) -> Option<PreparedTcbData<'p, 't>> {
    if tcb_targets.is_empty() {
        return None;
    }

    let mut local_classes: HashMap<String, &ClassMetadata> = HashMap::new();
    for cls in classes {
        if let Some(class_name) = &cls.class_name {
            local_classes.insert(class_name.clone(), cls);
        }
    }

    let mut requires_inline = tcb_targets
        .iter()
        .any(|target| class_requires_inline_declaration(target.class_meta));

    let mut targets: Vec<PreparedTcbTarget<'p, 't>> = Vec::new();

    for (i, comp) in tcb_targets.iter().enumerate() {
        let type_check_id = format!("tcb{}", i + 1);
        let adapted = adapt_tcb_input(
            comp,
            &type_check_id,
            file_path,
            config,
            requires_inline,
            Some(content),
        );

        if !requires_inline {
            let binder = adapted.binder();
            let bound_target = binder.bind(adapted.target(comp.template_nodes));
            if requires_inline_type_check_block(comp, &bound_target, &local_classes) {
                requires_inline = true;
            }
        }
        targets.push(PreparedTcbTarget {
            comp,
            type_check_id,
            adapted,
        });
    }

    if requires_inline {
        for target in &mut targets {
            target.adapted = adapt_tcb_input(
                target.comp,
                &target.type_check_id,
                file_path,
                config,
                true,
                Some(content),
            );
        }
    }

    Some(PreparedTcbData {
        targets,
        requires_inline,
    })
}

/// `TcbResult`: the type-checking code of a file.
#[derive(Debug, Clone)]
pub struct TcbResult {
    pub code: String,
    pub imports: String,
    /// The type check block of each target, keyed by the class's start offset.
    pub tcb_map: HashMap<u32, String>,
    /// Where the template spans of each type check block point, by type check id in the order the
    /// blocks were generated, for the blocks whose template spans don't index into the
    /// component's source file.
    pub template_sources: Vec<(String, TcbTemplateSource)>,
    pub diagnostics: Vec<Diagnostic>,
    pub is_inline: bool,
}

/// A UTF-16 span of the component's source file, as `TcbTemplateSource` records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TcbSourceSpan {
    pub start: usize,
    pub end: usize,
}

/// `TcbTemplateSource` (`src/tcb.ts`): which file the span comments (`/*start,end*/`) of a type
/// check block's template bindings index into, if not the component's source file, mirroring
/// ngtsc's template source mappings. Exactly one of these is set:
///
/// - `template_file`: an external template (`external`); spans index into that file, as resolved
///   by the analyzer.
/// - `template_expression`: an inline template whose `template:` value is an expression rather
///   than a string literal (`indirect`). Spans index into the resolved template string, which is
///   not any one file, so a diagnostic is reported at this span (the `template:` expression) of the
///   component's source file instead.
///
/// The type check blocks of a string-literal inline template (`direct`), or of no template, have
/// none: their spans index into the component's source file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TcbTemplateSource {
    pub class_name: Option<String>,
    pub template_file: Option<String>,
    pub template_url_expression: Option<TcbSourceSpan>,
    pub template_expression: Option<TcbSourceSpan>,
}

impl TcbTemplateSource {
    /// `JSON.stringify` of the TS pipeline's object: its fields in insertion order, the absent ones
    /// left out.
    fn to_json(&self) -> String {
        let string = |s: &str| serde_json::to_string(s).expect("strings serialize");
        let span =
            |span: &TcbSourceSpan| format!(r#"{{"start":{},"end":{}}}"#, span.start, span.end);
        let mut fields = Vec::new();
        if let Some(class_name) = &self.class_name {
            fields.push(format!(r#""className":{}"#, string(class_name)));
        }
        if let Some(template_file) = &self.template_file {
            fields.push(format!(r#""templateFile":{}"#, string(template_file)));
        }
        if let Some(expression) = &self.template_url_expression {
            fields.push(format!(r#""templateUrlExpression":{}"#, span(expression)));
        }
        if let Some(expression) = &self.template_expression {
            fields.push(format!(r#""templateExpression":{}"#, span(expression)));
        }
        format!("{{{}}}", fields.join(","))
    }
}

/// Prefix of the block comment appended to a generated `.ngtypecheck.ts` file, followed by the
/// JSON of `TcbResult.template_sources` (`TCB_TEMPLATE_SOURCES_COMMENT_PREFIX`, `src/tcb.ts`). It
/// lets tools that only see the type-check file (google3's `ng_vfs_plugin`, which reads it back
/// with `readTcbTemplateSources`) map TCB diagnostics back to template locations. It is omitted if
/// there are no template sources.
pub const TCB_TEMPLATE_SOURCES_COMMENT_PREFIX: &str = "ngp-tcb-template-sources:";

/// `getTcbTemplateSource` (`src/tcb.ts`), with the component's spans converted to UTF-16 offsets
/// by `class_offsets`.
fn get_tcb_template_source(
    class_meta: &ClassMetadata,
    class_offsets: &Utf16SpanOffsets<'_>,
) -> Option<TcbTemplateSource> {
    let component = class_meta.component.as_ref()?;
    let span = |span: &ng_analyze::SpanMetadata| TcbSourceSpan {
        start: class_offsets.tcb_offset(TcbSpanFile::Class, span.start as usize),
        end: class_offsets.tcb_offset(TcbSpanFile::Class, span.end as usize),
    };
    // Same classification as the processor's `templateDiagnosticLocation`.
    if let Some(template_url) = &component.template_url {
        return Some(TcbTemplateSource {
            class_name: component.class_name.clone(),
            template_file: Some(template_url.resolved_path.clone()),
            template_url_expression: component.template_url_span.as_ref().map(span),
            template_expression: None,
        });
    }
    if component.template_content_span.is_some() {
        return None;
    }
    let expression_span = component.template_span.as_ref()?;
    Some(TcbTemplateSource {
        class_name: component.class_name.clone(),
        template_file: None,
        template_url_expression: None,
        template_expression: Some(span(expression_span)),
    })
}

/// `serializeTcbTemplateSources` (`src/tcb.ts`).
fn serialize_tcb_template_sources(template_sources: &[(String, TcbTemplateSource)]) -> String {
    if template_sources.is_empty() {
        return String::new();
    }
    let json = format!(
        "{{{}}}",
        template_sources
            .iter()
            .map(|(id, source)| format!(
                "{}:{}",
                serde_json::to_string(id).expect("strings serialize"),
                source.to_json()
            ))
            .collect::<Vec<_>>()
            .join(",")
    );
    // `*/` would terminate the comment; `\/` is an equivalent JSON escape of `/`.
    let json = json.replace("*/", "*\\/");
    format!("\n/*{TCB_TEMPLATE_SOURCES_COMMENT_PREFIX}{json}*/\n")
}

/// The UTF-16 offsets ngp's type check blocks record (see [`TcbSpanOffsets`]): ngp parses
/// templates and host bindings from JavaScript strings, so their spans count UTF-16 code units,
/// while the template parser's spans here are UTF-8 byte offsets.
struct Utf16SpanOffsets<'c> {
    /// The text the template was parsed from.
    template: &'c Utf8ToUtf16,
    /// The class's file, which its host bindings are parsed from.
    class: &'c Utf8ToUtf16,
}

impl Utf16SpanOffsets<'_> {
    fn converter(&self, file: TcbSpanFile) -> &Utf8ToUtf16 {
        match file {
            TcbSpanFile::Template => self.template,
            TcbSpanFile::Class => self.class,
        }
    }
}

impl TcbSpanOffsets for Utf16SpanOffsets<'_> {
    fn tcb_offset(&self, file: TcbSpanFile, offset: usize) -> usize {
        // An all-ASCII text has no converter: its byte offsets are its UTF-16 offsets.
        let Some(mut converter) = self.converter(file).converter() else {
            return offset;
        };
        let mut offset = u32::try_from(offset).expect("source offsets fit in u32");
        converter.convert_offset(&mut offset);
        offset as usize
    }
}

/// `generateTcbCode`.
///
/// `content` is the text of the file the targets are declared in. ngp's spans are UTF-16
/// offsets as they come; here each target's spans, and the diagnostics reported on them, are
/// converted from the UTF-8 byte offsets the template parser reports, against the text they
/// point into (see [`Utf16SpanOffsets`]).
pub fn generate_tcb_code(
    file_path: &str,
    prepared_data: &PreparedTcbData<'_, '_>,
    config: &NgpTypeCheckingConfig,
    content: &str,
    namespace_alias_conflicts: Option<&[String]>,
) -> Option<TcbResult> {
    let PreparedTcbData {
        targets,
        requires_inline,
    } = prepared_data;
    if targets.is_empty() {
        return None;
    }

    let class_offsets = Utf8ToUtf16::new(content);
    // The converters of the templates not lexed in place in `content`, by type check id.
    let template_offsets: HashMap<&str, Utf8ToUtf16> = targets
        .iter()
        .filter_map(|target| {
            let source = target.comp.template_source?;
            Some((target.type_check_id.as_str(), Utf8ToUtf16::new(source)))
        })
        .collect();
    let span_offsets = |type_check_id: &str| Utf16SpanOffsets {
        template: template_offsets
            .get(type_check_id)
            .unwrap_or(&class_offsets),
        class: &class_offsets,
    };

    // Inline TCBs share file scope with the copied source content, so generated imports must avoid
    // any alias-shaped bindings in the file (`AnalysisResult.namespaceAliasConflicts`).
    let import_manager = TcbImportManager::new(match namespace_alias_conflicts {
        Some(conflicts) if *requires_inline => conflicts.iter().cloned().collect(),
        _ => HashSet::new(),
    });
    let oob_recorder = OutOfBandDiagnosticRecorderImpl::new();
    let dom_schema_checker = RegistryDomSchemaChecker::new();
    let mut semantics_diagnostics: Vec<Diagnostic> = Vec::new();
    let mut extended_diagnostics: Vec<Diagnostic> = Vec::new();

    let mut code = String::new();
    let mut function_strings = String::new();
    let mut tcb_map: HashMap<u32, String> = HashMap::new();
    let mut template_sources: Vec<(String, TcbTemplateSource)> = Vec::new();

    let shared_env = (!requires_inline)
        .then(|| TcbEnvironmentImpl::new(config.base.clone(), &import_manager, false));

    for target in targets {
        let PreparedTcbTarget {
            comp,
            type_check_id,
            adapted,
        } = target;
        let inline_env;
        let env = match &shared_env {
            Some(env) => env,
            None => {
                inline_env = TcbEnvironmentImpl::new(config.base.clone(), &import_manager, true);
                &inline_env
            }
        };
        env.register_type_param_refs(&adapted.type_param_refs);

        let target_type_params: Option<Vec<ExtendedTcbTypeParameter>> =
            adapted.target_meta.type_parameters.as_ref().map(|params| {
                params
                    .iter()
                    .enumerate()
                    .map(|(i, param)| ExtendedTcbTypeParameter {
                        param: param.clone(),
                        type_refs: comp
                            .type_parameters
                            .and_then(|tp| tp.get(i))
                            .and_then(|tp| tp.type_refs.clone()),
                    })
                    .collect()
            });
        let target_type_params = match &target_type_params {
            Some(params) => qualify_type_parameters(
                Some(params),
                env,
                adapted.target_meta.r#ref.module_name.as_deref(),
            ),
            None => None,
        };
        let mut qualified_target_meta = adapted.target_meta.clone();
        if let Some(params) = target_type_params {
            qualified_target_meta.type_parameters =
                Some(params.into_iter().map(|p| p.param).collect());
        }

        let binder = adapted.binder();
        let bound_target = binder.bind(adapted.target(comp.template_nodes));
        let target_span_offsets = span_offsets(type_check_id);
        let tcb_meta = adapted.tcb_meta(&bound_target, &target_span_offsets);
        let tcb_string = match generate_type_check_block(
            env,
            &qualified_target_meta,
            &format!("_{type_check_id}"),
            &tcb_meta,
            &dom_schema_checker,
            &oob_recorder,
        ) {
            Ok(tcb_string) => tcb_string,
            Err(e) => {
                if let Some(message) = e.0.strip_prefix(IMPORT_GENERATION_ERROR_PREFIX) {
                    let span = comp.class_meta.name_span.unwrap_or(comp.class_meta.span);
                    oob_recorder.error_with_code(
                        type_check_id,
                        message,
                        AbsoluteSourceSpan::new(span.start as usize, span.end as usize),
                        ng_analyze::ErrorCode::IMPORT_GENERATION_FAILURE.code(),
                    );
                } else {
                    oob_recorder.error(
                        type_check_id,
                        &format!("Error generating TCB for {}: {}", comp.class_name, e),
                        AbsoluteSourceSpan::new(
                            comp.class_meta.span.start as usize,
                            comp.class_meta.span.end as usize,
                        ),
                    );
                }
                continue;
            }
        };

        if !config.disabled_extended_diagnostics {
            semantics_diagnostics.extend(get_template_semantics_diagnostics(
                type_check_id,
                comp.template_nodes,
                &bound_target,
            ));
            extended_diagnostics.extend(run_extended_diagnostics(
                type_check_id,
                comp,
                &bound_target,
                file_path,
                config.extended_diagnostics.as_ref(),
                &ALL_DIAGNOSTIC_FACTORIES,
                config.base.check_template_bodies,
                config.base.unused_standalone_imports,
            ));
        }

        function_strings.push_str(&tcb_string);
        function_strings.push_str("\n\n");
        tcb_map.insert(comp.class_meta.span.start, tcb_string);
        let class_span_offsets = Utf16SpanOffsets {
            template: &class_offsets,
            class: &class_offsets,
        };
        if let Some(template_source) = get_tcb_template_source(comp.class_meta, &class_span_offsets)
        {
            template_sources.push((type_check_id.clone(), template_source));
        }
    }

    match &shared_env {
        Some(shared_env) => {
            let prelude_statements = shared_env.get_file_level_statements();
            let prelude_str = print_statements(&prelude_statements);
            code.push_str(&prelude_str);
            code.push('\n');
            code.push_str(&function_strings);

            // Mirrors ngtsc's `ensureTypeCheckFilePreparationImports`: signal input checking adds
            // an `@angular/core` import on demand, which would change the TypeScript import graph
            // (and so defeat complete program reuse) the first time a signal input appears.
            // Seeded after the TCBs are generated so it never shifts the aliases they already use.
            import_manager.add_import(INPUT_SIGNAL_BRAND_WRITE_TYPE.0);
        }
        None => code.push_str(&function_strings),
    }

    let imports_str = import_manager.generate_import_statements();

    let mut diagnostics = dom_schema_checker.diagnostics();
    diagnostics.extend(oob_recorder.diagnostics());
    diagnostics.extend(semantics_diagnostics);
    diagnostics.extend(extended_diagnostics);
    for diagnostic in &mut diagnostics {
        let offsets = span_offsets(&diagnostic.type_check_id);
        diagnostic.start = offsets.tcb_offset(diagnostic.file, diagnostic.start);
        diagnostic.end = offsets.tcb_offset(diagnostic.file, diagnostic.end);
        for related in &mut diagnostic.related_information {
            related.start = offsets.tcb_offset(related.file, related.start);
            related.end = offsets.tcb_offset(related.file, related.end);
        }
    }
    Some(TcbResult {
        code,
        imports: imports_str,
        tcb_map,
        template_sources,
        diagnostics,
        is_inline: *requires_inline,
    })
}

/// `combineTcbContent`.
pub fn combine_tcb_content(
    tcb_result: &TcbResult,
    file_path: &str,
    source_content: &str,
    classes: &[ClassMetadata],
) -> String {
    let generated_comment = format!("/**\n * TCB for {file_path}\n * @generated\n */\n\n");
    let imports_str = &tcb_result.imports;
    let separator = if imports_str.is_empty() { "" } else { "\n" };
    let tcb_header = format!("{generated_comment}{imports_str}{separator}");
    let tcb_footer = serialize_tcb_template_sources(&tcb_result.template_sources);

    if !tcb_result.is_inline {
        return format!("{}{}{}", tcb_header, tcb_result.code, tcb_footer);
    }

    // `MagicString.appendLeft(classMeta.span.end, '\n\n' + tcbCode)` for each class.
    let mut insertions: Vec<(usize, String)> = Vec::new();
    for class_meta in classes {
        if let Some(tcb_code) = tcb_result.tcb_map.get(&class_meta.span.start) {
            insertions.push((class_meta.span.end as usize, format!("\n\n{tcb_code}")));
        }
    }
    insertions.sort_by_key(|(position, _)| *position);
    let mut out = tcb_header;
    let mut cursor = 0;
    for (position, text) in insertions {
        let position = position.min(source_content.len());
        out.push_str(&source_content[cursor.min(position)..position]);
        out.push_str(&text);
        cursor = cursor.max(position);
    }
    out.push_str(&source_content[cursor.min(source_content.len())..]);
    out.push_str(&tcb_footer);
    out
}

/// The metadata `metadataToDeclaration` reads (`nga.ComponentMetadata | nga.DirectiveMetadata`).
#[derive(Clone, Copy)]
pub enum DeclarationSourceMetadata<'m> {
    Component(&'m ComponentMetadata),
    Directive(&'m DirectiveMetadata),
}

/// `metadataToDeclaration` (`src/compiler-utils.ts`): the declaration of a component or
/// directive, as its own template scope sees it.
pub fn metadata_to_declaration(
    meta: DeclarationSourceMetadata<'_>,
    class_meta: &ClassMetadata,
    declaration_type: &str,
    ng_content_selectors: Option<&[String]>,
) -> DeclarationMetadata {
    let (selector, standalone, export_as, host_directives, resolved_host_directives) = match meta {
        DeclarationSourceMetadata::Component(c) => (
            &c.selector,
            c.standalone,
            &c.export_as,
            &c.host_directives,
            &c.resolved_host_directives,
        ),
        DeclarationSourceMetadata::Directive(d) => (
            &d.selector,
            d.standalone,
            &d.export_as,
            &d.host_directives,
            &d.resolved_host_directives,
        ),
    };
    // `'isStructural' in meta`.
    let is_structural = match meta {
        DeclarationSourceMetadata::Component(_) => false,
        DeclarationSourceMetadata::Directive(d) => d.is_structural,
    };
    let class_name = class_meta.class_name.clone().unwrap_or_default();
    DeclarationMetadata {
        name: class_name.clone(),
        name_span: class_meta.name_span.unwrap_or_default(),
        declaration_type: declaration_type.to_string(),
        // The analyzer has already applied ngtsc's default selector (`ng-component`) to a
        // component without one, so this matches the `DeclarationMetadata` other components see.
        selector: selector.clone().filter(|s| !s.is_empty()),
        pipe_name: None,
        is_standalone: Some(standalone),
        export_as: export_as.clone(),
        file_id: 0,
        file_path: None,
        r#ref: class_meta.r#ref.clone().unwrap_or(ReferenceMetadata {
            consumer_import: None,
            typecheck_import: None,
            local_alias: Some(class_name),
            invalid_reason: None,
        }),
        ref_in_declaring_module: None,
        host_directives: host_directives.clone(),
        resolved_host_directives: resolved_host_directives.clone(),
        fields: Some(class_meta.fields.clone()),
        flattened_fields: class_meta.flattened_fields.clone(),
        ng_content_selectors: ng_content_selectors.map(<[String]>::to_vec),
        type_parameters: class_meta.type_parameters.clone(),
        has_ng_template_context_guard: class_meta.has_ng_template_context_guard,
        ng_template_guards: class_meta.ng_template_guards.clone(),
        animation_trigger_names: None,
        has_ng_field_directive: class_meta.has_ng_field_directive,
        public_methods: class_meta.public_methods.clone(),
        is_forward_ref: false,
        is_structural,
        cycle_prone: None,
        cycle_path: None,
        is_exported: class_meta.is_exported,
        has_non_exported_bounds: class_meta.has_non_exported_bounds,
        is_explicitly_deferred: false,
        deferred_blocks: None,
    }
}

/// `buildPipeRegistry` (`src/compiler-utils.ts`).
pub fn build_pipe_registry(declarations: &[DeclarationMetadata]) -> IndexMap<String, PipeMeta> {
    let mut registry = IndexMap::new();
    for decl in declarations {
        let Some(pipe_name) = decl.pipe_name.as_ref().filter(|n| !n.is_empty()) else {
            continue;
        };
        if decl.declaration_type != "pipe" {
            continue;
        }
        registry.insert(
            pipe_name.clone(),
            PipeMeta {
                name: pipe_name.clone(),
                class_name: decl.name.clone(),
                import_path: decl
                    .r#ref
                    .typecheck_import
                    .as_ref()
                    .map(|i| i.specifier.clone()),
                file_path: decl.file_path.clone(),
                is_exported: decl.is_exported,
                has_non_exported_bounds: decl.has_non_exported_bounds,
                is_explicitly_deferred: decl.is_explicitly_deferred,
                deferred_blocks: decl.deferred_blocks.clone(),
            },
        );
    }
    registry
}

/// The `schemas` of a component as `SchemaMetadata` (`buildTcbTargets`' `parsedSchemas`).
pub fn parse_schemas(component: &ComponentMetadata) -> Vec<SchemaMetadata> {
    let mut parsed_schemas = Vec::new();
    for schema in component.schemas.iter().flatten() {
        if schema == "CUSTOM_ELEMENTS_SCHEMA" {
            parsed_schemas.push(ng_template_parser::core::CUSTOM_ELEMENTS_SCHEMA);
        } else if schema == "NO_ERRORS_SCHEMA" {
            parsed_schemas.push(ng_template_parser::core::NO_ERRORS_SCHEMA);
        }
    }
    parsed_schemas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_offsets_count_utf16_code_units_of_each_file() {
        // `é` is 2 bytes and 1 code unit, `😊` 4 bytes and 2 code units.
        let template = Utf8ToUtf16::new("<p>é {{ a }}</p>");
        let class = Utf8ToUtf16::new("// 😊\nclass A {}");
        let offsets = Utf16SpanOffsets {
            template: &template,
            class: &class,
        };
        // `{{` is at byte 6 of the template, code unit 5.
        assert_eq!(offsets.tcb_offset(TcbSpanFile::Template, 6), 5);
        // `class` is at byte 8 of the class's file, code unit 6.
        assert_eq!(offsets.tcb_offset(TcbSpanFile::Class, 8), 6);
        // Offsets before the first non-ASCII character are unchanged.
        assert_eq!(offsets.tcb_offset(TcbSpanFile::Template, 3), 3);
    }

    #[test]
    fn span_offsets_of_ascii_text_are_byte_offsets() {
        let ascii = Utf8ToUtf16::new("<p>{{ a }}</p>");
        let offsets = Utf16SpanOffsets {
            template: &ascii,
            class: &ascii,
        };
        assert_eq!(offsets.tcb_offset(TcbSpanFile::Template, 7), 7);
        assert_eq!(offsets.tcb_offset(TcbSpanFile::Class, 7), 7);
    }

    #[test]
    fn gates_type_checking_flags_on_angular_core_version() {
        let config_for = |version: Option<&str>| {
            build_type_checking_config(
                &TypeCheckingOptions {
                    angular_core_version: version.map(str::to_string),
                    ..Default::default()
                },
                false,
            )
            .base
        };

        let unset = config_for(None);
        assert!(unset.allow_signals_in_two_way_bindings);
        assert!(unset.allow_dom_event_assertion);

        let placeholder = config_for(Some("0.0.0-PLACEHOLDER"));
        assert!(placeholder.allow_signals_in_two_way_bindings);
        assert!(placeholder.allow_dom_event_assertion);

        let v16 = config_for(Some("16.50.60"));
        assert!(!v16.allow_signals_in_two_way_bindings);
        assert!(!v16.allow_dom_event_assertion);

        let v17_2_pre = config_for(Some("17.2.0-next.0"));
        assert!(v17_2_pre.allow_signals_in_two_way_bindings);
        assert!(!v17_2_pre.allow_dom_event_assertion);

        let v19 = config_for(Some("19.0.0"));
        assert!(v19.allow_signals_in_two_way_bindings);
        assert!(!v19.allow_dom_event_assertion);

        let v20_2_pre = config_for(Some("20.2.0-next.0"));
        assert!(v20_2_pre.allow_signals_in_two_way_bindings);
        assert!(!v20_2_pre.allow_dom_event_assertion);

        let v20_2 = config_for(Some("20.2.0"));
        assert!(v20_2.allow_signals_in_two_way_bindings);
        assert!(v20_2.allow_dom_event_assertion);
    }
}

#[cfg(test)]
mod tcb_import_manager_tests {
    use super::*;

    /// Upstream ast_printer_spec "TcbImportManager avoids namespaceAliasConflicts when allocating
    /// aliases" (d3dedf53e4).
    #[test]
    fn avoids_namespace_alias_conflicts_when_allocating_aliases() {
        let imports = TcbImportManager::new(
            ["i0", "i0_1", "i1"]
                .iter()
                .map(|name| name.to_string())
                .collect(),
        );
        assert_eq!(imports.add_import("./a"), "i0_2");
        assert_eq!(imports.add_import("./b"), "i1_1");
        assert_eq!(imports.add_import("./c"), "i2");
        assert_eq!(imports.add_import("./a"), "i0_2");
        assert_eq!(
            imports.generate_import_statements(),
            "import * as i0_2 from './a';\nimport * as i1_1 from './b';\nimport * as i2 from './c';\n"
        );
    }
}
