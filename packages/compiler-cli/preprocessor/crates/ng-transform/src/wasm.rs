//! WebAssembly entry point for driving the Rust `ng-transform` compiler from Node.js tests
//! (`ngp_test_driver.ts`) over an in-memory `JsHostFs` filesystem.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use futures::channel::oneshot;
use futures::future::{AbortHandle, Abortable};
use futures::lock::Mutex as AsyncMutex;
use futures::task::LocalSpawnExt;
use ng_analyze::compiler::analyzer::{get_local_spawner, step_local_pool, try_step_local_pool};
use ng_analyze::host::AnalysisHost;
use ng_analyze::physical_fs::{HostFs, JsHostFs, NoopFs, PhysicalFs};
use ng_analyze::{AnalyzerOptions, BatchingHost, HostBatchResults, ModuleRef, NgDiagnostic};
use ng_typecheck::api::DiagnosticCategoryLabel;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use wasm_bindgen::prelude::*;

use crate::compiler_options::{
    validate_compilation_mode_options, verify_compiler_options, CompilationMode,
    ExtendedDiagnosticsOptions,
};
use crate::incremental::{
    ClassResourceInfo, EmitFilter, IncrementalCompileResult, IncrementalSession,
};
use crate::project::Project;
use crate::transform::TransformOptions;
use crate::typecheck::tcb::{build_type_checking_config, TypeCheckingOptions};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WasmCompileRequest {
    #[serde(default)]
    tsconfig_path: Option<String>,
    #[serde(default)]
    analyzer_options: AnalyzerOptions,
    #[serde(default)]
    entry_points: Option<Vec<ModuleRef>>,
    #[serde(default = "default_true")]
    optimize: bool,
    #[serde(default)]
    compilation_mode: Option<String>,
    #[serde(default)]
    root_dir: Option<String>,
    #[serde(default)]
    root_dirs: Option<Vec<String>>,
    #[serde(default)]
    wants_source_maps: bool,
    #[serde(default)]
    emit_declaration_only: bool,
    #[serde(default)]
    include_class_metadata: bool,
    #[serde(default)]
    enable_style_transform: bool,
    /// Selective async host capabilities for hybrid (`tsconfigPath` / `hostFs` + JS callbacks)
    /// mode. When omitted in pure `BatchingHost` mode, all operations route to JS.
    #[serde(default)]
    host_capabilities: Option<ng_analyze::HostCapabilities>,
    /// Raw compiler options object (passed to `verify_compiler_options` and
    /// `TypeCheckingOptions::from_angular_compiler_options`).
    #[serde(default)]
    raw_options: Value,
    #[serde(default)]
    transform_options: WasmTransformOptions,
    /// Optional per-field overrides applied on top of `build_type_checking_config`
    /// (used by `ngp_typecheck_testing.ts`).
    #[serde(default)]
    tcb_config_override: Option<WasmTcbConfigOverride>,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct WasmTransformOptions {
    #[serde(default)]
    legacy_optional_chaining: bool,
    #[serde(default)]
    is_closure_compiler_enabled: bool,
    #[serde(default)]
    external_runtime_styles: bool,
    #[serde(default)]
    only_explicit_defer_dependency_imports: bool,
    #[serde(default)]
    enable_template_source_locations: bool,
    #[serde(default)]
    only_publish_public_typings_for_ng_modules: bool,
    #[serde(default)]
    forbid_orphan_components: bool,
    #[serde(default)]
    support_jit_mode: Option<bool>,
    #[serde(default)]
    preserve_whitespaces: Option<bool>,
    #[serde(default)]
    support_test_bed: Option<bool>,
    #[serde(default)]
    enable_i18n_legacy_message_id_format: Option<bool>,
    #[serde(default)]
    i18n_use_external_ids: Option<bool>,
    #[serde(default, rename = "i18nNormalizeLineEndingsInICUs")]
    i18n_normalize_line_endings_in_icus: Option<bool>,
    #[serde(default)]
    i18n_preserve_whitespace_for_legacy_extraction: Option<bool>,
    #[serde(default)]
    enable_hmr: bool,
    #[serde(default)]
    compliance_mode: bool,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct WasmTcbConfigOverride {
    check_type_of_input_bindings: Option<bool>,
    honor_access_modifiers_for_input_bindings: Option<bool>,
    strict_null_input_bindings: Option<bool>,
    check_type_of_attributes: Option<bool>,
    check_type_of_dom_bindings: Option<bool>,
    check_type_of_output_events: Option<bool>,
    check_type_of_animation_events: Option<bool>,
    check_type_of_dom_events: Option<bool>,
    check_unclaimed_event_names: Option<bool>,
    check_type_of_dom_references: Option<bool>,
    check_type_of_non_dom_references: Option<bool>,
    enable_template_type_checker: Option<bool>,
    check_type_of_pipes: Option<bool>,
    apply_template_context_guards: Option<bool>,
    strict_safe_navigation_types: Option<bool>,
    check_template_bodies: Option<bool>,
    always_check_schema_in_template_bodies: Option<bool>,
    control_flow_preventing_content_projection: Option<Value>,
    unused_standalone_imports: Option<Value>,
    use_context_generic_type: Option<bool>,
    strict_literal_types: Option<bool>,
    use_inline_type_constructors: Option<bool>,
    allow_signals_in_two_way_bindings: Option<bool>,
    allow_dom_event_assertion: Option<bool>,
    check_control_flow_bodies: Option<bool>,
    check_unknown_elements: Option<bool>,
    check_type_of_ng_template_bindings: Option<bool>,
    type_check_host_bindings: Option<bool>,
    use_poisoned_data: Option<bool>,
    extended_diagnostics: Option<Value>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WasmCompileResponse {
    option_diagnostics: Vec<NgDiagnostic>,
    diagnostics_map: BTreeMap<String, Vec<NgDiagnostic>>,
    files: Vec<WasmCompiledFile>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    process_errors: Vec<WasmProcessError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    emit_filter: Option<EmitFilter>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WasmProcessError {
    file_path: String,
    message: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WasmCompiledFile {
    file_path: String,
    code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_map_json: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tcb_code: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    template_targets: Vec<WasmTemplateTarget>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    classes: Vec<ClassResourceInfo>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WasmTemplateTarget {
    type_check_id: String,
    class_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    template_url_resolved_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    template_url_span: Option<WasmSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    template: Option<String>,
    has_inline_template_content_span: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    template_span: Option<WasmSpan>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WasmSpan {
    start: u32,
    end: u32,
}

fn parse_category_label(v: &Value) -> Option<DiagnosticCategoryLabel> {
    crate::compiler_options::diagnostic_category_label(v)
}

struct OpenedWasmProject {
    project: Project,
    batching_host: Option<Arc<BatchingHost>>,
    option_diagnostics: Vec<NgDiagnostic>,
    wants_source_maps: bool,
    emit_declaration_only: bool,
    include_class_metadata: bool,
}

fn open_project_from_request(
    req: WasmCompileRequest,
    host_fs: Option<JsHostFs>,
) -> Result<OpenedWasmProject, String> {
    open_project_from_request_with_mode(req, host_fs, false)
}

fn open_project_from_request_with_mode(
    mut req: WasmCompileRequest,
    host_fs: Option<JsHostFs>,
    use_batching_host: bool,
) -> Result<OpenedWasmProject, String> {
    let compilation_mode = if req.emit_declaration_only {
        CompilationMode::Local
    } else {
        match req.compilation_mode.as_deref() {
            Some("partial") => CompilationMode::Partial,
            Some("local" | "experimental-local") => CompilationMode::Local,
            Some("full") => CompilationMode::Full,
            _ => {
                if req.optimize {
                    CompilationMode::Full
                } else {
                    CompilationMode::Local
                }
            }
        }
    };
    validate_compilation_mode_options(
        compilation_mode,
        req.transform_options.support_test_bed,
        req.transform_options.support_jit_mode,
        req.transform_options.forbid_orphan_components,
    )?;

    let option_diagnostics = verify_compiler_options(&req.raw_options);
    let mut type_checking = TypeCheckingOptions::from_angular_compiler_options(&req.raw_options);
    if type_checking.strict_context_generics.is_none() {
        type_checking.strict_context_generics = req
            .raw_options
            .get("useContextGenericType")
            .and_then(Value::as_bool);
    }

    let tcb_config_override = req.tcb_config_override.map(|ov| {
        let mut cfg = build_type_checking_config(&type_checking, false);
        if let Some(v) = ov.check_type_of_input_bindings {
            cfg.base.check_type_of_input_bindings = v;
        }
        if let Some(v) = ov.honor_access_modifiers_for_input_bindings {
            cfg.base.honor_access_modifiers_for_input_bindings = v;
        }
        if let Some(v) = ov.strict_null_input_bindings {
            cfg.base.strict_null_input_bindings = v;
        }
        if let Some(v) = ov.check_type_of_attributes {
            cfg.base.check_type_of_attributes = v;
        }
        if let Some(v) = ov.check_type_of_dom_bindings {
            cfg.base.check_type_of_dom_bindings = v;
        }
        if let Some(v) = ov.check_type_of_output_events {
            cfg.base.check_type_of_output_events = v;
        }
        if let Some(v) = ov.check_type_of_animation_events {
            cfg.base.check_type_of_animation_events = v;
        }
        if let Some(v) = ov.check_type_of_dom_events {
            cfg.base.check_type_of_dom_events = v;
        }
        if let Some(v) = ov.check_unclaimed_event_names {
            cfg.base.check_unclaimed_event_names = v;
        }
        if let Some(v) = ov.check_type_of_dom_references {
            cfg.base.check_type_of_dom_references = v;
        }
        if let Some(v) = ov.check_type_of_non_dom_references {
            cfg.base.check_type_of_non_dom_references = v;
        }
        if let Some(v) = ov.enable_template_type_checker {
            cfg.base.enable_template_type_checker = v;
        }
        if let Some(v) = ov.check_type_of_pipes {
            cfg.base.check_type_of_pipes = v;
        }
        if let Some(v) = ov.apply_template_context_guards {
            cfg.base.apply_template_context_guards = v;
        }
        if let Some(v) = ov.strict_safe_navigation_types {
            cfg.base.strict_safe_navigation_types = v;
        }
        if let Some(v) = ov.check_template_bodies {
            cfg.base.check_template_bodies = v;
        }
        if let Some(v) = ov.always_check_schema_in_template_bodies {
            cfg.base.always_check_schema_in_template_bodies = v;
        }
        if let Some(v) = ov
            .control_flow_preventing_content_projection
            .as_ref()
            .and_then(parse_category_label)
        {
            cfg.base.control_flow_preventing_content_projection = v;
        }
        if let Some(v) = ov
            .unused_standalone_imports
            .as_ref()
            .and_then(parse_category_label)
        {
            cfg.base.unused_standalone_imports = v;
        }
        if let Some(v) = ov.use_context_generic_type {
            cfg.base.use_context_generic_type = v;
        }
        if let Some(v) = ov.strict_literal_types {
            cfg.base.strict_literal_types = v;
        }
        if let Some(v) = ov.use_inline_type_constructors {
            cfg.base.use_inline_type_constructors = v;
        }
        if let Some(v) = ov.allow_signals_in_two_way_bindings {
            cfg.base.allow_signals_in_two_way_bindings = v;
        }
        if let Some(v) = ov.allow_dom_event_assertion {
            cfg.base.allow_dom_event_assertion = v;
        }
        if let Some(v) = ov.check_control_flow_bodies {
            cfg.base.check_control_flow_bodies = v;
        }
        if let Some(v) = ov.check_unknown_elements {
            cfg.base.check_unknown_elements = v;
        }
        if let Some(v) = ov.check_type_of_ng_template_bindings {
            cfg.base.check_type_of_ng_template_bindings = v;
        }
        if let Some(v) = ov.type_check_host_bindings {
            cfg.type_check_host_bindings = v;
        }
        if let Some(v) = ov.use_poisoned_data {
            cfg.use_poisoned_data = v;
        }
        if let Some(ext_val) = ov.extended_diagnostics {
            let wrapper = serde_json::json!({ "extendedDiagnostics": ext_val });
            cfg.extended_diagnostics =
                ExtendedDiagnosticsOptions::from_angular_compiler_options(&wrapper);
        }
        cfg
    });

    let transform_options = TransformOptions {
        compilation_mode,
        legacy_optional_chaining: req.transform_options.legacy_optional_chaining,
        external_runtime_styles: req.transform_options.external_runtime_styles,
        i18n_use_external_ids: req.transform_options.i18n_use_external_ids,
        enable_i18n_legacy_message_id_format: req
            .transform_options
            .enable_i18n_legacy_message_id_format
            .unwrap_or(true),
        i18n_normalize_line_endings_in_icus: req
            .transform_options
            .i18n_normalize_line_endings_in_icus
            .unwrap_or(false),
        i18n_preserve_significant_whitespace: req
            .transform_options
            .i18n_preserve_whitespace_for_legacy_extraction,
        enable_template_source_locations: req.transform_options.enable_template_source_locations,
        is_closure_compiler_enabled: req.transform_options.is_closure_compiler_enabled,
        emit_declaration_only: req.emit_declaration_only,
        only_publish_public_typings_for_ng_modules: req
            .transform_options
            .only_publish_public_typings_for_ng_modules,
        forbid_orphan_components: req.transform_options.forbid_orphan_components,
        support_test_bed: req.transform_options.support_test_bed,
        support_jit_mode: req.transform_options.support_jit_mode,
        preserve_whitespaces: req.transform_options.preserve_whitespaces,
        only_explicit_defer_dependency_imports: req
            .transform_options
            .only_explicit_defer_dependency_imports,
        node_modules_path_override: req.analyzer_options.node_modules_path_override.clone(),
        type_checking,
        enable_template_type_checker: false,
        root_dirs: req.root_dirs.clone(),
        option_diagnostics: Some(option_diagnostics.clone()),
        enable_hmr: req.transform_options.enable_hmr,
        compliance_mode: req.transform_options.compliance_mode,
        tcb_config_override,
        ..TransformOptions::default()
    };

    let root_dirs: Vec<PathBuf> = req
        .root_dirs
        .unwrap_or_default()
        .into_iter()
        .map(PathBuf::from)
        .collect();

    if req.analyzer_options.enable_hmr.is_none() && transform_options.enable_hmr {
        req.analyzer_options.enable_hmr = Some(true);
    }

    let (project, batching_host) = if use_batching_host {
        let is_hybrid = req.tsconfig_path.is_some()
            || host_fs.is_some()
            || req
                .host_capabilities
                .is_some_and(|c| !c.resolve || !c.load);
        if is_hybrid {
            let physical_fs: Arc<dyn PhysicalFs> = match host_fs {
                Some(host) => Arc::new(HostFs::new(host)),
                None => Arc::new(NoopFs),
            };
            let tsconfig_path = req
                .tsconfig_path
                .as_deref()
                .unwrap_or("/tsconfig.json");
            let mut caps = req.host_capabilities.unwrap_or(ng_analyze::HostCapabilities {
                resolve: false,
                resolve_resource: false,
                load: false,
                transform_style: req.enable_style_transform,
            });
            caps.transform_style |= req.enable_style_transform;
            let (project, batching_host) = Project::open_with_physical_fs_and_hybrid_host(
                Path::new(tsconfig_path),
                req.analyzer_options,
                req.entry_points,
                physical_fs,
                transform_options,
                req.optimize,
                req.root_dir.map(PathBuf::from),
                root_dirs,
                caps,
            )?;
            (project, Some(batching_host))
        } else {
            let (project, batching_host) = Project::open_with_batching_host(
                req.analyzer_options,
                req.entry_points,
                transform_options,
                req.optimize,
                req.root_dir.map(PathBuf::from),
                root_dirs,
                req.enable_style_transform
                    || req
                        .host_capabilities
                        .is_some_and(|c| c.transform_style),
            )?;
            (project, Some(batching_host))
        }
    } else {
        let physical_fs: Arc<dyn PhysicalFs> = match host_fs {
            Some(host) => Arc::new(HostFs::new(host)),
            None => Arc::new(NoopFs),
        };
        let tsconfig_path = req
            .tsconfig_path
            .as_deref()
            .unwrap_or("/tsconfig.json");
        let project = Project::open_with_physical_fs(
            Path::new(tsconfig_path),
            req.analyzer_options,
            physical_fs,
            transform_options,
            req.optimize,
            req.root_dir.map(PathBuf::from),
            root_dirs,
        )?;
        (project, None)
    };

    Ok(OpenedWasmProject {
        project,
        batching_host,
        option_diagnostics,
        wants_source_maps: req.wants_source_maps,
        emit_declaration_only: req.emit_declaration_only,
        include_class_metadata: req.include_class_metadata,
    })
}

/// Synchronously compiles the HMR update callback module for `class_name` in `file_path`
/// over an in-memory `JsHostFs`, returning `Ok(None)` when HMR is disabled or the class
/// cannot produce an update module.
#[wasm_bindgen]
pub fn emit_hmr_update_module_sync(
    request_json: &str,
    file_path: &str,
    class_name: &str,
    host_fs: Option<JsHostFs>,
) -> Result<Option<String>, String> {
    let req: WasmCompileRequest =
        serde_json::from_str(request_json).map_err(|e| format!("Invalid request JSON: {e}"))?;
    if !req.transform_options.enable_hmr {
        return Ok(None);
    }
    let opened = open_project_from_request(req, host_fs)?;
    opened
        .project
        .emit_hmr_update_module(Path::new(file_path), class_name)
}

fn build_compile_response(
    result: IncrementalCompileResult,
    include_emit_filter: bool,
) -> WasmCompileResponse {
    let files = result
        .files
        .into_iter()
        .map(|file| WasmCompiledFile {
            file_path: file.file_path,
            code: file.code,
            source_map_json: file.source_map_json,
            tcb_code: file.tcb_code,
            template_targets: file
                .template_targets
                .into_iter()
                .map(|t| WasmTemplateTarget {
                    type_check_id: t.type_check_id,
                    class_name: t.class_name,
                    template_url_resolved_path: t.template_url_resolved_path,
                    template_url_span: t
                        .template_url_span
                        .map(|(start, end)| WasmSpan { start, end }),
                    template: t.template,
                    has_inline_template_content_span: t.has_inline_template_content_span,
                    template_span: t.template_span.map(|(start, end)| WasmSpan { start, end }),
                })
                .collect(),
            classes: file.classes,
        })
        .collect();
    let process_errors = result
        .process_errors
        .into_iter()
        .map(|(file_path, message)| WasmProcessError { file_path, message })
        .collect();
    WasmCompileResponse {
        option_diagnostics: result.option_diagnostics,
        diagnostics_map: result.diagnostics_map,
        files,
        process_errors,
        emit_filter: include_emit_filter.then_some(result.emit_filter),
    }
}

fn serialize_compile_response(
    result: IncrementalCompileResult,
    include_emit_filter: bool,
) -> Result<String, String> {
    let response = build_compile_response(result, include_emit_filter);
    serde_json::to_string(&response).map_err(|e| format!("Failed to serialize response: {e}"))
}

/// Persistent incremental Rust `ng-transform` compiler session over an in-memory `JsHostFs`.
///
/// Mirrors `HybridCompiler`'s cross-build incremental lifecycle so `ngp_test_driver.ts` can
/// reuse the analyzer, delta-compile only dirty chunks, filter emitted files, and preserve
/// TypeScript `Program` structure across builds.
#[wasm_bindgen]
pub struct WasmCompilerSession {
    session: IncrementalSession,
}

#[wasm_bindgen]
impl WasmCompilerSession {
    #[wasm_bindgen(constructor)]
    pub fn new(
        request_json: &str,
        host_fs: Option<JsHostFs>,
    ) -> Result<WasmCompilerSession, String> {
        let req: WasmCompileRequest =
            serde_json::from_str(request_json).map_err(|e| format!("Invalid request JSON: {e}"))?;
        let OpenedWasmProject {
            project,
            option_diagnostics,
            wants_source_maps,
            emit_declaration_only,
            include_class_metadata,
            ..
        } = open_project_from_request(req, host_fs)?;
        Ok(Self {
            session: IncrementalSession::new(
                project,
                option_diagnostics,
                wants_source_maps,
                emit_declaration_only,
                include_class_metadata,
            ),
        })
    }

    pub fn update_file_content(&mut self, updates_json: &str) -> Result<String, String> {
        let updates: Vec<ng_analyze::FileUpdate> =
            serde_json::from_str(updates_json).map_err(|e| format!("Invalid updates JSON: {e}"))?;
        let invalidated = self.session.update_file_content(updates)?;
        serde_json::to_string(&invalidated)
            .map_err(|e| format!("Failed to serialize invalidated paths: {e}"))
    }

    pub fn invalidate_files(&mut self, updates_json: &str) -> Result<String, String> {
        let updates: Vec<ng_analyze::FileInvalidation> =
            serde_json::from_str(updates_json).map_err(|e| format!("Invalid updates JSON: {e}"))?;
        let invalidated = self.session.invalidate_files(updates)?;
        serde_json::to_string(&invalidated)
            .map_err(|e| format!("Failed to serialize invalidated paths: {e}"))
    }

    pub fn compile(&mut self) -> Result<String, String> {
        let result = self.session.compile()?;
        serialize_compile_response(result, true)
    }

    pub fn record_successful_emit(&mut self, emitted_files_json: &str) -> Result<(), String> {
        let emitted_files: Vec<String> = serde_json::from_str(emitted_files_json)
            .map_err(|e| format!("Invalid emitted files JSON: {e}"))?;
        self.session.record_successful_emit(emitted_files);
        Ok(())
    }

    pub fn emit_hmr_update_module(
        &self,
        file_path: &str,
        class_name: &str,
    ) -> Result<Option<String>, String> {
        self.session
            .emit_hmr_update_module(Path::new(file_path), class_name)
    }

    pub fn get_indexed_components(&self) -> Result<String, String> {
        let indexed = self.session.get_indexed_components()?;
        serde_json::to_string(&indexed)
            .map_err(|e| format!("Failed to serialize indexed components: {e}"))
    }
}

/// Synchronously runs the full Rust `ng-transform` compilation over an in-memory `JsHostFs`
/// and returns a JSON-serialized [`WasmCompileResponse`].
#[wasm_bindgen]
pub fn compile_project_sync(
    request_json: &str,
    host_fs: Option<JsHostFs>,
) -> Result<String, String> {
    let req: WasmCompileRequest =
        serde_json::from_str(request_json).map_err(|e| format!("Invalid request JSON: {e}"))?;
    let OpenedWasmProject {
        project,
        option_diagnostics,
        wants_source_maps,
        emit_declaration_only,
        include_class_metadata,
        ..
    } = open_project_from_request(req, host_fs)?;
    let mut session = IncrementalSession::new(
        project,
        option_diagnostics,
        wants_source_maps,
        emit_declaration_only,
        include_class_metadata,
    );
    let result = session.compile()?;
    serialize_compile_response(result, false)
}

/// Synchronously indexes every Angular component in the project over an in-memory `JsHostFs`
/// and returns a JSON-serialized `Vec<IndexedComponent>`.
#[wasm_bindgen]
pub fn get_indexed_components_sync(
    request_json: &str,
    host_fs: Option<JsHostFs>,
) -> Result<String, String> {
    let req: WasmCompileRequest =
        serde_json::from_str(request_json).map_err(|e| format!("Invalid request JSON: {e}"))?;
    let opened = open_project_from_request(req, host_fs)?;
    let indexed = opened.project.get_indexed_components()?;
    serde_json::to_string(&indexed)
        .map_err(|e| format!("Failed to serialize indexed components: {e}"))
}

#[derive(Serialize)]
#[serde(tag = "event")]
enum WasmCompilerEvent<'a> {
    #[serde(rename = "compileResult")]
    CompileResult {
        id: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        data: Option<&'a WasmCompileResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<&'a str>,
    },
    #[serde(rename = "hmrResult")]
    HmrResult {
        id: u32,
        data: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<&'a str>,
    },
    #[serde(rename = "hostRequests")]
    HostRequests {
        id: u32,
        resolve: &'a [ng_analyze::WireResolveRequest],
        #[serde(rename = "resolveResource")]
        resolve_resource: &'a [ng_analyze::WireResourceRequest],
        load: &'a [ng_analyze::WireLoadRequest],
        #[serde(rename = "transformStyle", skip_serializing_if = "<[_]>::is_empty")]
        transform_style: &'a [ng_analyze::StyleTransformRequest],
    },
}

type CompileReceiver = oneshot::Receiver<Result<WasmCompileResponse, String>>;
type HmrReceiver = oneshot::Receiver<Result<Option<String>, String>>;

/// Asynchronous, `BatchingHost`-capable Rust `ng-transform` compiler exposed to JavaScript
/// bundlers (Vite plugins, Angular CLI) over WebAssembly.
///
/// Mirrors `WasmAnalyzer`'s pump-loop protocol: start an operation (`compile` or
/// `emit_hmr_update_module`), repeatedly call `pump()` to receive `hostRequests` batches
/// (`resolve`, `resolveResource`, `load`, `transformStyle`), supply results with
/// `provide_host_results(batch_id, results_json)`, and collect the terminal `compileResult` or
/// `hmrResult` event.
#[wasm_bindgen]
pub struct WasmCompiler {
    session: Rc<AsyncMutex<IncrementalSession>>,
    batching_host: Option<Arc<BatchingHost>>,
    next_id: u32,
    compile_receivers: BTreeMap<u32, CompileReceiver>,
    hmr_receivers: BTreeMap<u32, HmrReceiver>,
    active_aborts: RefCell<BTreeMap<u32, AbortHandle>>,
}

impl WasmCompiler {
    fn abort_all_in_flight(&mut self) {
        let handles: Vec<AbortHandle> = std::mem::take(&mut *self.active_aborts.borrow_mut())
            .into_values()
            .collect();
        for handle in handles {
            handle.abort();
        }
        self.compile_receivers.clear();
        self.hmr_receivers.clear();
        if let Some(ref host) = self.batching_host {
            host.cancel_pending();
        }
        try_step_local_pool();
        if let Some(session) = self.session.try_lock() {
            session.project().analyzer().cancel_current_analysis();
        }
    }

    fn poll_next_compile_event(&mut self) -> Option<String> {
        let (id, outcome) = self
            .compile_receivers
            .iter_mut()
            .find_map(|(&id, rx)| match rx.try_recv() {
                Ok(None) => None,
                Ok(Some(res)) => Some((id, Some(res))),
                Err(_) => Some((id, None)),
            })?;
        self.compile_receivers.remove(&id);
        self.active_aborts.borrow_mut().remove(&id);
        let failed = |error: &str| {
            serde_json::to_string(&WasmCompilerEvent::CompileResult {
                id,
                data: None,
                error: Some(error),
            })
        };
        let event = match outcome {
            Some(Ok(ref data)) => serde_json::to_string(&WasmCompilerEvent::CompileResult {
                id,
                data: Some(data),
                error: None,
            })
            .or_else(|err| failed(&err.to_string())),
            Some(Err(ref err)) => failed(err),
            None => failed("Compile request cancelled"),
        };
        event.ok()
    }

    fn poll_next_hmr_event(&mut self) -> Option<String> {
        let (id, outcome) = self
            .hmr_receivers
            .iter_mut()
            .find_map(|(&id, rx)| match rx.try_recv() {
                Ok(None) => None,
                Ok(Some(res)) => Some((id, Some(res))),
                Err(_) => Some((id, None)),
            })?;
        self.hmr_receivers.remove(&id);
        self.active_aborts.borrow_mut().remove(&id);
        let failed = |error: &str| {
            serde_json::to_string(&WasmCompilerEvent::HmrResult {
                id,
                data: None,
                error: Some(error),
            })
        };
        let event = match outcome {
            Some(Ok(ref data)) => serde_json::to_string(&WasmCompilerEvent::HmrResult {
                id,
                data: data.as_deref(),
                error: None,
            })
            .or_else(|err| failed(&err.to_string())),
            Some(Err(ref err)) => failed(err),
            None => failed("HMR update request cancelled"),
        };
        event.ok()
    }
}

#[wasm_bindgen]
impl WasmCompiler {
    #[wasm_bindgen(constructor)]
    pub fn new(
        request_json: &str,
        host_fs: Option<JsHostFs>,
        use_batching_host: Option<bool>,
    ) -> Result<WasmCompiler, String> {
        let req: WasmCompileRequest =
            serde_json::from_str(request_json).map_err(|e| format!("Invalid request JSON: {e}"))?;
        let OpenedWasmProject {
            project,
            batching_host,
            option_diagnostics,
            wants_source_maps,
            emit_declaration_only,
            include_class_metadata,
        } = open_project_from_request_with_mode(req, host_fs, use_batching_host == Some(true))?;
        let session = IncrementalSession::new(
            project,
            option_diagnostics,
            wants_source_maps,
            emit_declaration_only,
            include_class_metadata,
        );
        Ok(Self {
            session: Rc::new(AsyncMutex::new(session)),
            batching_host,
            next_id: 1,
            compile_receivers: BTreeMap::new(),
            hmr_receivers: BTreeMap::new(),
            active_aborts: RefCell::new(BTreeMap::new()),
        })
    }

    /// Starts an asynchronous full or incremental (delta) compilation pass, returning its request
    /// id. Drive it to completion by calling `pump()` and fulfilling `hostRequests` waves via
    /// `provide_host_results`.
    pub fn compile(&mut self) -> Result<u32, String> {
        let id = self.next_id;
        self.next_id += 1;
        let (tx, rx) = oneshot::channel();
        let (abort_handle, abort_reg) = AbortHandle::new_pair();
        let session = Rc::clone(&self.session);
        let task = Abortable::new(
            async move {
                let mut guard = session.lock().await;
                let res = guard
                    .compile_async()
                    .await
                    .map(|compiled| build_compile_response(compiled, true));
                let _ = tx.send(res);
            },
            abort_reg,
        );
        get_local_spawner()
            .spawn_local(async move {
                let _ = task.await;
            })
            .map_err(|e| format!("Failed to spawn compile task: {e}"))?;
        self.compile_receivers.insert(id, rx);
        self.active_aborts.borrow_mut().insert(id, abort_handle);
        Ok(id)
    }

    /// Starts an asynchronous HMR update module compilation for `class_name` in `file_path`,
    /// returning its request id.
    pub fn emit_hmr_update_module(
        &mut self,
        file_path: String,
        class_name: String,
    ) -> Result<u32, String> {
        let id = self.next_id;
        self.next_id += 1;
        let (tx, rx) = oneshot::channel();
        let (abort_handle, abort_reg) = AbortHandle::new_pair();
        let session = Rc::clone(&self.session);
        let task = Abortable::new(
            async move {
                let guard = session.lock().await;
                let res = guard
                    .emit_hmr_update_module_async(&file_path, &class_name)
                    .await;
                let _ = tx.send(res);
            },
            abort_reg,
        );
        get_local_spawner()
            .spawn_local(async move {
                let _ = task.await;
            })
            .map_err(|e| format!("Failed to spawn HMR task: {e}"))?;
        self.hmr_receivers.insert(id, rx);
        self.active_aborts.borrow_mut().insert(id, abort_handle);
        Ok(id)
    }

    pub fn update_file_content(&mut self, updates_json: &str) -> Result<String, String> {
        let updates: Vec<ng_analyze::FileUpdate> =
            serde_json::from_str(updates_json).map_err(|e| format!("Invalid updates JSON: {e}"))?;
        self.abort_all_in_flight();
        let mut guard = self
            .session
            .try_lock()
            .ok_or_else(|| "Compiler session is busy with an active operation".to_string())?;
        let invalidated = guard.update_file_content(updates)?;
        serde_json::to_string(&invalidated)
            .map_err(|e| format!("Failed to serialize invalidated paths: {e}"))
    }

    pub fn invalidate_files(&mut self, updates_json: &str) -> Result<String, String> {
        let updates: Vec<ng_analyze::FileInvalidation> =
            serde_json::from_str(updates_json).map_err(|e| format!("Invalid updates JSON: {e}"))?;
        self.abort_all_in_flight();
        let mut guard = self
            .session
            .try_lock()
            .ok_or_else(|| "Compiler session is busy with an active operation".to_string())?;
        let invalidated = guard.invalidate_files(updates)?;
        serde_json::to_string(&invalidated)
            .map_err(|e| format!("Failed to serialize invalidated paths: {e}"))
    }

    pub fn set_entry_points(&mut self, entry_points_json: &str) -> Result<String, String> {
        let entry_points: Vec<ModuleRef> = serde_json::from_str(entry_points_json)
            .map_err(|e| format!("Invalid entry points JSON: {e}"))?;
        self.abort_all_in_flight();
        let mut guard = self
            .session
            .try_lock()
            .ok_or_else(|| "Compiler session is busy with an active operation".to_string())?;
        let invalidated = guard.set_entry_points(entry_points)?;
        serde_json::to_string(&invalidated)
            .map_err(|e| format!("Failed to serialize invalidated paths: {e}"))
    }

    pub fn clear_resolution_cache(&mut self) -> Result<String, String> {
        self.abort_all_in_flight();
        let mut guard = self
            .session
            .try_lock()
            .ok_or_else(|| "Compiler session is busy with an active operation".to_string())?;
        let invalidated = guard.clear_resolution_cache()?;
        serde_json::to_string(&invalidated)
            .map_err(|e| format!("Failed to serialize invalidated paths: {e}"))
    }

    pub fn record_successful_emit(&mut self, emitted_files_json: &str) -> Result<(), String> {
        let emitted_files: Vec<String> = serde_json::from_str(emitted_files_json)
            .map_err(|e| format!("Invalid emitted files JSON: {e}"))?;
        let mut guard = self
            .session
            .try_lock()
            .ok_or_else(|| "Compiler session is busy with an active operation".to_string())?;
        guard.record_successful_emit(emitted_files);
        Ok(())
    }

    pub fn get_ts_file_for_template(&self, template_ref: String) -> Result<Option<String>, String> {
        let guard = self
            .session
            .try_lock()
            .ok_or_else(|| "Compiler session is busy with an active operation".to_string())?;
        let parsed_ref = serde_json::from_str::<ModuleRef>(&template_ref)
            .unwrap_or(ModuleRef::Path(template_ref));
        let Some(usages) = guard.get_ts_file_for_template(parsed_ref) else {
            return Ok(None);
        };
        serde_json::to_string(&usages)
            .map(Some)
            .map_err(|e| format!("Failed to serialize template usages: {e}"))
    }

    pub fn provide_host_results(&self, batch_id: u32, results_json: &str) -> Result<(), String> {
        let Some(ref batch_host) = self.batching_host else {
            return Err(
                "provideHostResults requires a WasmCompiler configured with a host".to_string(),
            );
        };
        let results: HostBatchResults = serde_json::from_str(results_json)
            .map_err(|e| format!("Invalid host batch results JSON: {e}"))?;
        batch_host.provide_results(batch_id, results)
    }

    pub fn cancel(&mut self) {
        self.abort_all_in_flight();
    }

    pub fn pump(&mut self) -> Option<String> {
        step_local_pool();

        if let Some(event) = self.poll_next_compile_event() {
            return Some(event);
        }

        if let Some(event) = self.poll_next_hmr_event() {
            return Some(event);
        }

        let batch = self.batching_host.as_ref()?.take_pending_batch()?;
        serde_json::to_string(&WasmCompilerEvent::HostRequests {
            id: batch.id,
            resolve: &batch.resolve,
            resolve_resource: &batch.resolve_resource,
            load: &batch.load,
            transform_style: &batch.transform_style,
        })
        .ok()
    }
}
