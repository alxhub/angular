//! Compiling a whole project from its tsconfig on the file system, as the TS pipeline's CLI
//! (`main.ts` and `run` in `ngp.ts`) does: one analyzer over every file the tsconfig lists,
//! whose compilation chunks are prepared and compiled one after another.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ng_analyze::fs::OverlayFileSystem;
use serde_json::{Map, Value};

use crate::compiler_options::{
    resolve_compilation_mode, validate_compilation_mode_options, verify_compiler_options,
    CompilationMode, ExtendedDiagnosticsOptions,
};
use crate::remote_scoping::ChunkContext;
use crate::transform::{FileCompiler, TransformOptions, TransformOutput};
use crate::typecheck::tcb::TypeCheckingOptions;

/// The settings `main.ts` reads from a tsconfig.
#[derive(Debug, Clone, Default)]
pub struct ProjectConfig {
    /// The `HybridCompiler` options derived from the tsconfig.
    pub options: TransformOptions,
    /// `angularCompilerOptions.workspaceName || bazelOptions.workspaceName`, handed to the
    /// analyzer.
    pub workspace_name: Option<String>,
    /// `angularCompilerOptions.rootDirs || bazelOptions.rootDirs`, handed to the analyzer, with
    /// `compilerOptions.rootDirs` made absolute as TypeScript resolves them.
    pub root_dirs: Option<Vec<String>>,
    /// The options of the xi18n operation (message extraction).
    pub xi18n: crate::xi18n::Xi18nOptions,
    /// The only TS/JS sources the analyzer may read, when set (the analyzer's `allowed_sources`):
    /// the inputs a Blaze action's sandbox exposes (`bazelOptions.allowedInputs`, which google3's
    /// `tsc_wrapped` host enforces). Not read from the tsconfig by default.
    pub allowed_sources: Option<Vec<String>>,
    /// Whether symlink paths are kept rather than resolved to their targets (`preserveSymlinks`).
    /// For a Bazel tsconfig (`bazelOptions`/`bazelOpts`), defaults to `true`, matching google3's
    /// `tsc_wrapped` (`realpath(s) => s`) and `ngp_tsc` (`preserveSymlinks: true`) in an execroot
    /// of symlinks.
    pub preserve_symlinks: Option<bool>,
    /// Optional in-memory file overrides passed to `ng_analyze::AnalyzerOptions::virtual_files`.
    pub virtual_files: Option<std::collections::HashMap<String, String>>,
}

/// The resolver `extends` entries are resolved with: the analyzer's
/// (`load_and_resolve_tsconfig`), over the file system.
type ExtendsResolver = oxc_resolver::ResolverGeneric<OverlayFileSystem>;

/// A tsconfig's `compilerOptions` and `angularCompilerOptions`, merged over those of the configs
/// it `extends`.
#[derive(Default)]
struct ConfigOptions {
    compiler: Map<String, Value>,
    angular: Map<String, Value>,
}

/// The compiler options of a tsconfig as `readConfiguration` (`@angular/compiler-cli`) reads
/// them, before it merges `angularCompilerOptions` over `compilerOptions`.
fn read_configuration(
    tsconfig_path: &Path,
    fs: &OverlayFileSystem,
    resolver: &ExtendsResolver,
    seen: &mut Vec<PathBuf>,
) -> Result<ConfigOptions, String> {
    if seen.iter().any(|p| p == tsconfig_path) {
        return Err(format!(
            "Circularity detected while resolving configuration: {}",
            tsconfig_path.display()
        ));
    }
    seen.push(tsconfig_path.to_path_buf());
    let raw = read_json(tsconfig_path, fs)?;
    let base_dir = tsconfig_path.parent().unwrap_or(Path::new("."));

    let mut options = ConfigOptions::default();
    let extends = match raw.get("extends") {
        Some(Value::String(path)) => vec![path.clone()],
        Some(Value::Array(paths)) => paths
            .iter()
            .filter_map(|p| p.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    };
    for extended in extends {
        // Resolved as the analyzer resolves the same `extends` entry, so a config named by
        // package (`@tsconfig/strictest`) is followed by both.
        let extended_path = ng_analyze::tsconfig_resolution::resolve_tsconfig_extends(
            base_dir, &extended, fs, resolver,
        );
        let parent = read_configuration(&extended_path, fs, resolver, seen)?;
        options.compiler.extend(parent.compiler);
        options.angular.extend(parent.angular);
    }

    if let Some(Value::Object(own)) = raw.get("compilerOptions") {
        for (key, value) in own {
            // TypeScript resolves path-valued options against the config declaring them.
            let value = match (key.as_str(), value) {
                ("rootDirs", _) => absolute_paths(value, base_dir),
                ("outDir", Value::String(dir)) => {
                    Value::String(base_dir.join(dir).to_string_lossy().into_owned())
                }
                _ => value.clone(),
            };
            options.compiler.insert(key.clone(), value);
        }
    }
    if let Some(Value::Object(own)) = raw.get("angularCompilerOptions") {
        options.angular.extend(own.clone());
    }
    Ok(options)
}

fn absolute_paths(value: &Value, base_dir: &Path) -> Value {
    let Value::Array(paths) = value else {
        return value.clone();
    };
    Value::Array(
        paths
            .iter()
            .map(|p| match p.as_str() {
                Some(p) => Value::String(base_dir.join(p).to_string_lossy().into_owned()),
                None => p.clone(),
            })
            .collect(),
    )
}

/// Reads a JSON file that may hold comments, as `stripJsonComments` and TypeScript's config
/// parser accept them.
fn read_json(path: &Path, fs: &OverlayFileSystem) -> Result<Value, String> {
    let mut content = oxc_resolver::FileSystem::read_to_string(fs, path)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    json_strip_comments::strip(&mut content)
        .map_err(|e| format!("Cannot parse {}: {e}", path.display()))?;
    serde_json::from_str(&content).map_err(|e| format!("Cannot parse {}: {e}", path.display()))
}

impl TypeCheckingOptions {
    /// The options `buildTypeCheckingConfig` reads from the Angular compiler options.
    pub fn from_angular_compiler_options(ng: &Value) -> Self {
        let flag = |key: &str| ng.get(key).and_then(Value::as_bool);
        let category =
            |v: Option<&Value>| v.and_then(crate::compiler_options::diagnostic_category_label);
        let extended = ng.get("extendedDiagnostics");
        let checks = extended.and_then(|e| e.get("checks"));
        TypeCheckingOptions {
            strict_templates: flag("strictTemplates"),
            annotate_for_closure_compiler: flag("annotateForClosureCompiler") == Some(true),
            control_flow_preventing_content_projection: category(
                checks.and_then(|c| c.get("controlFlowPreventingContentProjection")),
            ),
            // The top-level `unusedStandaloneImports` option takes precedence over the check's.
            unused_standalone_imports: category(ng.get("unusedStandaloneImports"))
                .or_else(|| category(checks.and_then(|c| c.get("unusedStandaloneImports")))),
            extended_diagnostics_default_category: category(
                extended.and_then(|e| e.get("defaultCategory")),
            ),
            extended_diagnostics: ExtendedDiagnosticsOptions::from_angular_compiler_options(ng),
            strict_input_types: flag("strictInputTypes"),
            strict_input_access_modifiers: flag("strictInputAccessModifiers"),
            strict_null_input_types: flag("strictNullInputTypes"),
            strict_output_event_types: flag("strictOutputEventTypes"),
            strict_dom_event_types: flag("strictDomEventTypes"),
            strict_safe_navigation_types: flag("strictSafeNavigationTypes"),
            strict_dom_local_ref_types: flag("strictDomLocalRefTypes"),
            strict_attribute_types: flag("strictAttributeTypes"),
            strict_context_generics: flag("strictContextGenerics"),
            strict_literal_types: flag("strictLiteralTypes"),
            strict_unclaimed_event_names: flag("strictUnclaimedEventNames"),
            strict_unknown_elements: flag("strictUnknownElements"),
            strict_ng_template_types: flag("strictNgTemplateTypes"),
            enable_template_type_checker: flag("_enableTemplateTypeChecker"),
            compile_poisoned_components: flag("_compilePoisonedComponents"),
            type_check_host_bindings: flag("typeCheckHostBindings"),
            angular_core_version: ng
                .get("_angularCoreVersion")
                .and_then(Value::as_str)
                .map(str::to_string),
        }
    }
}

impl ProjectConfig {
    /// The settings `main.ts` derives from the tsconfig at `tsconfig_path`: the compiler options
    /// `readConfiguration` returns, and the raw file's `bazelOptions`.
    pub fn read(tsconfig_path: &Path, enable_template_type_checker: bool) -> Result<Self, String> {
        Self::read_with_virtual_files(tsconfig_path, enable_template_type_checker, None)
    }

    /// Like [`Self::read`], overlaying `virtual_files` when reading `tsconfig_path` and any
    /// `extends` targets, and storing them in [`Self::virtual_files`] for [`Project::open`].
    pub fn read_with_virtual_files(
        tsconfig_path: &Path,
        enable_template_type_checker: bool,
        virtual_files: Option<std::collections::HashMap<String, String>>,
    ) -> Result<Self, String> {
        let fs = if let Some(ref vfs) = virtual_files {
            let overlay = OverlayFileSystem::new_with_overlay();
            for (path, content) in vfs {
                overlay.upsert_file(PathBuf::from(path), content.clone());
            }
            overlay
        } else {
            OverlayFileSystem::new()
        };
        let resolver = ExtendsResolver::new_with_file_system(
            fs.clone(),
            oxc_resolver::ResolveOptions::default(),
        );
        let ConfigOptions { compiler, angular } =
            read_configuration(tsconfig_path, &fs, &resolver, &mut Vec::new())?;
        // `main.ts` reads `bazelOptions` (or `bazelOpts`) from the raw file, and ignores a file
        // it cannot parse. A google3 `ts_library` tsconfig carries `angularCompilerOptions` inside
        // `bazelOptions`; top-level `angularCompilerOptions` overrides it, and both override
        // `compilerOptions`.
        let raw = read_json(tsconfig_path, &fs).unwrap_or_default();
        let bazel_entry = raw.get("bazelOptions").or_else(|| raw.get("bazelOpts"));
        let has_bazel_options = bazel_entry.is_some();
        let bazel = bazel_entry.cloned().unwrap_or_default();
        let mut merged = compiler;
        if let Some(Value::Object(bazel_angular)) = bazel.get("angularCompilerOptions") {
            merged.extend(bazel_angular.clone());
        }
        merged.extend(angular);
        let ng = Value::Object(merged);
        let flag = |v: &Value, key: &str| v.get(key).and_then(Value::as_bool);
        let string = |v: &Value, key: &str| {
            v.get(key)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        let strings = |v: &Value, key: &str| {
            v.get(key).and_then(Value::as_array).map(|items| {
                items
                    .iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
        };

        let compilation_mode = resolve_compilation_mode(&ng, None);
        let options = TransformOptions {
            compilation_mode,
            legacy_optional_chaining: flag(&ng, "legacyOptionalChaining").unwrap_or(false),
            is_closure_compiler_enabled: flag(&ng, "annotateForClosureCompiler") == Some(true)
                || flag(&bazel, "annotateForClosureCompiler") == Some(true)
                || flag(&bazel, "tsickle") == Some(true),
            only_explicit_defer_dependency_imports: flag(&ng, "onlyExplicitDeferDependencyImports")
                .unwrap_or(false),
            enable_template_source_locations: flag(&ng, "enableTemplateSourceLocations")
                .unwrap_or(false),
            emit_declaration_only: flag(&ng, "emitDeclarationOnly") == Some(true)
                && flag(&ng, "_experimentalAllowEmitDeclarationOnly") == Some(true),
            only_publish_public_typings_for_ng_modules: flag(
                &ng,
                "onlyPublishPublicTypingsForNgModules",
            ) == Some(true),
            forbid_orphan_components: flag(&ng, "forbidOrphanComponents") == Some(true),
            support_jit_mode: Some(flag(&ng, "supportJitMode") != Some(false)),
            preserve_whitespaces: flag(&ng, "preserveWhitespaces"),
            support_test_bed: flag(&ng, "supportTestBed"),
            // `HybridCompiler`'s template parse options: on unless set to `false`.
            enable_i18n_legacy_message_id_format: flag(&ng, "enableI18nLegacyMessageIdFormat")
                != Some(false),
            i18n_use_external_ids: flag(&ng, "i18nUseExternalIds"),
            i18n_normalize_line_endings_in_icus: flag(&ng, "i18nNormalizeLineEndingsInICUs")
                == Some(true),
            i18n_preserve_significant_whitespace: flag(
                &ng,
                "i18nPreserveWhitespaceForLegacyExtraction",
            ),
            type_checking: TypeCheckingOptions::from_angular_compiler_options(&ng),
            enable_template_type_checker,
            // `verifyCompilerOptions(angularCompilerOptions ?? {})`.
            option_diagnostics: Some(verify_compiler_options(&ng)),
            // `main.ts` hands `HybridCompiler` `_enableHmr`, which it enables on `true` only.
            enable_hmr: flag(&ng, "_enableHmr") == Some(true),
            // ngtsc's `externalRuntimeStyles` (`NgCompiler`: `options['externalRuntimeStyles'] ??
            // false`).
            external_runtime_styles: flag(&ng, "externalRuntimeStyles") == Some(true),
            // `main.ts` leaves the template parser's `enableSelectorless` and the analyzer's
            // `nodeModulesPathOverride` unset.
            ..TransformOptions::default()
        };
        validate_compilation_mode_options(
            options.compilation_mode,
            options.support_test_bed,
            options.support_jit_mode,
            options.forbid_orphan_components,
        )?;
        let xi18n = crate::xi18n::Xi18nOptions::from_compiler_options(&ng);
        let preserve_symlinks =
            flag(&ng, "preserveSymlinks").or_else(|| has_bazel_options.then_some(true));
        Ok(ProjectConfig {
            options,
            workspace_name: string(&ng, "workspaceName")
                .or_else(|| string(&bazel, "workspaceName")),
            root_dirs: strings(&ng, "rootDirs").or_else(|| strings(&bazel, "rootDirs")),
            xi18n,
            allowed_sources: strings(&bazel, "ngpAllowedSources"),
            preserve_symlinks,
            virtual_files,
        })
    }
}

/// A project compiled from its tsconfig on the file system (`HybridCompiler` over the analyzer
/// `main.ts` creates), or driven by a bundler [`ng_analyze::BatchingHost`].
pub struct Project {
    analyzer: ng_analyze::Analyzer,
    options: TransformOptions,
    optimize: bool,
    root_dir: Option<PathBuf>,
    /// The configured root directories, absolute (`HybridCompiler.rootDirs`).
    root_dirs: Vec<PathBuf>,
    /// The tsconfig the project was opened from, absolute (or synthetic root when host-backed).
    tsconfig_path: PathBuf,
    /// Shared cache of `<ng-content>` selectors parsed from source-file component dependencies.
    dep_selectors_cache: crate::dependency_templates::DependencySelectorsCache,
}

impl Project {
    /// Opens the project of `tsconfig_path`, analyzed in optimized mode or in local mode as
    /// `optimize` says, with `root_dir` as the root project-relative paths are computed against.
    pub fn open(
        tsconfig_path: &Path,
        config: ProjectConfig,
        optimize: bool,
        root_dir: &Path,
    ) -> Result<Self, String> {
        // `HybridCompiler` requires absolute root directories; `compilerOptions.rootDirs` were
        // made absolute against their tsconfig when read, and others resolve against the root.
        let root_dirs = config
            .root_dirs
            .iter()
            .flatten()
            .map(|dir| root_dir.join(dir))
            .collect();
        let default_host =
            config
                .preserve_symlinks
                .map(|preserve_symlinks| ng_analyze::DefaultHostConfig {
                    preserve_symlinks: Some(preserve_symlinks),
                    ..Default::default()
                });
        let optimize = if config.options.emit_declaration_only {
            false
        } else if config.options.compilation_mode == CompilationMode::Partial {
            true
        } else {
            optimize
        };
        let analyzer = ng_analyze::Analyzer::new_core(ng_analyze::AnalyzerOptions {
            tsconfig_path: Some(tsconfig_path.to_string_lossy().into_owned()),
            optimize: Some(optimize),
            virtual_files: config.virtual_files,
            node_modules_path_override: config.options.node_modules_path_override.clone(),
            allowed_sources: config.allowed_sources,
            workspace_name: config.workspace_name,
            root_dirs: config.root_dirs,
            enable_hmr: Some(config.options.enable_hmr),
            default_host,
            ..Default::default()
        })?;
        Ok(Project {
            analyzer,
            options: config.options,
            optimize,
            root_dir: Some(root_dir.to_path_buf()),
            root_dirs,
            tsconfig_path: std::path::absolute(tsconfig_path)
                .unwrap_or_else(|_| tsconfig_path.to_path_buf()),
            dep_selectors_cache: crate::dependency_templates::DependencySelectorsCache::new(),
        })
    }

    /// Opens a project backed by an explicit [`ng_analyze::physical_fs::PhysicalFs`] and
    /// pre-built analyzer/transform options (used by the WASM test driver).
    pub fn open_with_physical_fs(
        tsconfig_path: &Path,
        analyzer_options: ng_analyze::AnalyzerOptions,
        physical_fs: Arc<dyn ng_analyze::physical_fs::PhysicalFs>,
        transform_options: TransformOptions,
        optimize: bool,
        root_dir: Option<PathBuf>,
        root_dirs: Vec<PathBuf>,
    ) -> Result<Self, String> {
        let analyzer = ng_analyze::Analyzer::new_core_with_physical_fs_and_entry_refs(
            analyzer_options,
            None,
            physical_fs,
        )?;
        Ok(Project {
            analyzer,
            options: transform_options,
            optimize,
            root_dir,
            root_dirs,
            tsconfig_path: ng_analyze::fs::normalize_path_structural(tsconfig_path).into_owned(),
            dep_selectors_cache: crate::dependency_templates::DependencySelectorsCache::new(),
        })
    }

    /// Opens a project backed by [`ng_analyze::HybridFsHost`]: `tsconfig.json` discovery,
    /// `oxc_resolver` (including `.d.ts` resolution), and `physical_fs` handle every operation
    /// not opted into `caps`, while opted-in callbacks (such as `transform_style`) suspend across
    /// batched pump waves via [`ng_analyze::BatchingHost`].
    pub fn open_with_physical_fs_and_hybrid_host(
        tsconfig_path: &Path,
        analyzer_options: ng_analyze::AnalyzerOptions,
        entry_refs: Option<Vec<ng_analyze::ModuleRef>>,
        physical_fs: Arc<dyn ng_analyze::physical_fs::PhysicalFs>,
        transform_options: TransformOptions,
        optimize: bool,
        root_dir: Option<PathBuf>,
        root_dirs: Vec<PathBuf>,
        caps: ng_analyze::HostCapabilities,
    ) -> Result<(Self, Arc<ng_analyze::BatchingHost>), String> {
        let (analyzer, batching_host) =
            ng_analyze::Analyzer::new_core_with_physical_fs_and_hybrid_host(
                analyzer_options,
                entry_refs,
                physical_fs,
                caps,
            )?;
        let project = Project {
            analyzer,
            options: transform_options,
            optimize,
            root_dir,
            root_dirs,
            tsconfig_path: ng_analyze::fs::normalize_path_structural(tsconfig_path).into_owned(),
            dep_selectors_cache: crate::dependency_templates::DependencySelectorsCache::new(),
        };
        Ok((project, batching_host))
    }

    /// Opens a project backed by an asynchronous [`ng_analyze::BatchingHost`] so external bundlers
    /// (Vite plugins, Angular CLI) can supply module resolutions, file/resource loads, and inline
    /// stylesheet transforms across batched pump waves without direct filesystem access in Rust.
    pub fn open_with_batching_host(
        analyzer_options: ng_analyze::AnalyzerOptions,
        entry_refs: Option<Vec<ng_analyze::ModuleRef>>,
        transform_options: TransformOptions,
        optimize: bool,
        root_dir: Option<PathBuf>,
        root_dirs: Vec<PathBuf>,
        enable_style_transform: bool,
    ) -> Result<(Self, Arc<ng_analyze::BatchingHost>), String> {
        let (analyzer, batching_host) =
            ng_analyze::Analyzer::new_core_with_batching_host_and_entry_refs(
                analyzer_options,
                entry_refs,
            )?;
        batching_host.set_style_transform_enabled(enable_style_transform);
        let tsconfig_path = root_dir
            .as_deref()
            .unwrap_or_else(|| Path::new("/"))
            .join("tsconfig.json");
        let project = Project {
            analyzer,
            options: transform_options,
            optimize,
            root_dir,
            root_dirs,
            tsconfig_path,
            dep_selectors_cache: crate::dependency_templates::DependencySelectorsCache::new(),
        };
        Ok((project, batching_host))
    }

    fn compiler(&self) -> FileCompiler<'_> {
        FileCompiler {
            analyzer: &self.analyzer,
            options: &self.options,
            optimize: self.optimize,
            root_dir: self.root_dir.as_deref(),
            root_dirs: &self.root_dirs,
            dep_selectors_cache: Some(&self.dep_selectors_cache),
        }
    }

    /// The tsconfig the project was opened from, absolute.
    pub fn tsconfig_path(&self) -> &Path {
        &self.tsconfig_path
    }

    /// The analyzer the project is compiled with.
    pub fn analyzer(&self) -> &ng_analyze::Analyzer {
        &self.analyzer
    }

    /// The [`ng_analyze::BatchingHost`] backing this project, when opened with
    /// [`Self::open_with_batching_host`].
    pub fn batching_host(&self) -> Option<&Arc<ng_analyze::BatchingHost>> {
        self.analyzer.batching_host()
    }

    /// The options the project's files are compiled with.
    pub fn options(&self) -> &TransformOptions {
        &self.options
    }

    /// `HybridCompiler.optionDiagnostics`: the compiler option diagnostics, which the diagnostics
    /// file records apart from the files' diagnostics.
    pub fn option_diagnostics(&self) -> Vec<ng_analyze::NgDiagnostic> {
        crate::transform::option_diagnostics(&self.options)
    }

    /// Whether the project's files get type-checking files (`emitsTcb` in `ngp.ts`).
    pub fn emits_tcb(&self) -> bool {
        self.optimize && !self.options.emit_declaration_only
    }

    /// The compilation chunks of the analysis (`compiler.analyzeOptimized()` when optimizing and
    /// not emitting declarations only, else `compiler.analyze()`).
    pub fn chunks(&self) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.compiler().analyze_chunks()
    }

    /// Asynchronous counterpart to [`Self::chunks`], compatible with `BatchingHost`.
    pub async fn chunks_async(&self) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.compiler().analyze_chunks_async().await
    }

    /// The delta compilation chunks since the previous analysis pass
    /// (`compiler.analyzeOptimizedDelta()` when optimizing and not emitting declarations only,
    /// else `compiler.analyzeDelta()`).
    pub fn delta_chunks(&self) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.compiler().analyze_delta_chunks()
    }

    /// Asynchronous counterpart to [`Self::delta_chunks`], compatible with `BatchingHost`.
    pub async fn delta_chunks_async(&self) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.compiler().analyze_delta_chunks_async().await
    }

    /// Clears the host's resolution cache after file-system structure edits.
    pub fn clear_resolver_cache(&self) {
        self.analyzer.engine().host().clear_cache();
    }

    /// Drops cached `<ng-content>` selectors for `file_id` after an incremental update.
    pub fn invalidate_dep_selectors_for_file(&self, file_id: ng_analyze::FileId) {
        self.dep_selectors_cache.invalidate_file(file_id);
    }

    /// Drops all cached `<ng-content>` selectors.
    pub fn clear_dep_selectors_cache(&self) {
        self.dep_selectors_cache.clear();
    }

    /// `HybridCompiler.prepareChunk`.
    pub fn prepare_chunk(&self, chunk: &ng_analyze::CompilationChunk) -> ChunkContext {
        self.compiler().prepare_chunk(chunk)
    }

    /// Asynchronous counterpart to [`Self::prepare_chunk`], compatible with `BatchingHost`.
    pub async fn prepare_chunk_async(&self, chunk: &ng_analyze::CompilationChunk) -> ChunkContext {
        self.compiler().prepare_chunk_async(chunk).await
    }

    /// Reads a file through the analyzer's file system (synchronous hosts).
    pub fn read_file(&self, path: &Path) -> Result<String, String> {
        oxc_resolver::FileSystem::read_to_string(self.analyzer.fs(), path)
            .map_err(|e| format!("Cannot read {}: {e}", path.display()))
    }

    /// Reads a module file asynchronously through the configured [`ng_analyze::AnalysisHost`].
    pub async fn read_file_async(&self, file_path: &str) -> Result<String, String> {
        self.analyzer.read_module_source_async(file_path).await
    }

    /// `HybridCompiler.processFile`: compiles the file at `path` of the chunk `chunk_context`
    /// was prepared for.
    pub fn compile_file(
        &self,
        path: &Path,
        source_text: &str,
        chunk_context: &ChunkContext,
    ) -> Result<TransformOutput, String> {
        self.compiler()
            .compile(path, &path.to_string_lossy(), source_text, chunk_context)
    }

    /// Asynchronous counterpart to [`Self::compile_file`], compatible with `BatchingHost`.
    pub async fn compile_file_async(
        &self,
        path: &Path,
        source_text: &str,
        chunk_context: &ChunkContext,
    ) -> Result<TransformOutput, String> {
        self.compiler()
            .compile_async(path, &path.to_string_lossy(), source_text, chunk_context)
            .await
    }

    /// `HybridCompiler.getIndexedComponents`: indexes every component in the project, returning
    /// its template identifiers, directive/pipe targets, URL metadata, and input/output mappings.
    pub fn get_indexed_components(&self) -> Result<Vec<crate::indexing::IndexedComponent>, String> {
        crate::indexing::index_project(&self.compiler())
    }

    /// Parses and binds the templates and host elements for a single TypeScript file, for use by
    /// the language service.
    pub fn inspect_file_for_ls(
        &self,
        file_path: &Path,
    ) -> Result<Option<crate::indexing::FileTemplateInspection>, String> {
        crate::indexing::inspect_file_for_ls(&self.compiler(), file_path)
    }

    /// `HybridCompiler.emitHmrUpdateModule`: compiles the HMR update callback module for
    /// `class_name` in `file_path`, or returns `Ok(None)` when HMR is disabled, the file cannot
    /// be read, or the class cannot produce an update module.
    pub fn emit_hmr_update_module(
        &self,
        file_path: &Path,
        class_name: &str,
    ) -> Result<Option<String>, String> {
        if !self.options.enable_hmr {
            return Ok(None);
        }
        let Ok(source_text) = self.read_file(file_path) else {
            return Ok(None);
        };
        self.compiler().emit_hmr_update_module(
            file_path,
            &file_path.to_string_lossy(),
            &source_text,
            class_name,
        )
    }

    /// Asynchronous counterpart to [`Self::emit_hmr_update_module`], compatible with
    /// `BatchingHost` (including host-backed inline style transforms and resource loads).
    pub async fn emit_hmr_update_module_async(
        &self,
        file_path: &str,
        class_name: &str,
    ) -> Result<Option<String>, String> {
        if !self.options.enable_hmr {
            return Ok(None);
        }
        let Ok(source_text) = self.read_file_async(file_path).await else {
            return Ok(None);
        };
        self.compiler()
            .emit_hmr_update_module_async(Path::new(file_path), file_path, &source_text, class_name)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_config(name: &str, tsconfig: &str) -> Result<ProjectConfig, String> {
        let dir = std::env::temp_dir().join(format!(
            "ng-transform-project-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("tsconfig.json");
        std::fs::write(&path, tsconfig).unwrap();
        let config = ProjectConfig::read(&path, false);
        let _ = std::fs::remove_dir_all(&dir);
        config
    }

    #[test]
    fn reads_options_from_package_extends() {
        let dir = std::env::temp_dir().join(format!(
            "ng-transform-project-extends-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let pkg_dir = dir.join("node_modules/@company/tsconfig-ng");
        std::fs::create_dir_all(&pkg_dir).unwrap();
        std::fs::write(
            pkg_dir.join("package.json"),
            r#"{"name": "@company/tsconfig-ng"}"#,
        )
        .unwrap();
        std::fs::write(
            pkg_dir.join("tsconfig.json"),
            r#"{"angularCompilerOptions": {"strictTemplates": false, "preserveWhitespaces": true}}"#,
        )
        .unwrap();
        let tsconfig_path = dir.join("tsconfig.json");
        std::fs::write(&tsconfig_path, r#"{"extends": "@company/tsconfig-ng"}"#).unwrap();

        let config = ProjectConfig::read(&tsconfig_path, false).unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(config.options.type_checking.strict_templates, Some(false));
        assert_eq!(config.options.preserve_whitespaces, Some(true));
    }

    #[test]
    fn reads_partial_compilation_mode_and_validates_options() {
        let config = read_config(
            "partial-compilation-mode",
            r#"{"angularCompilerOptions": {"compilationMode": "partial"}}"#,
        )
        .unwrap();
        assert_eq!(config.options.compilation_mode, CompilationMode::Partial);

        let err = read_config(
            "partial-no-testbed",
            r#"{"angularCompilerOptions": {"compilationMode": "partial", "supportTestBed": false}}"#,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "TestBed support (\"supportTestBed\" option) cannot be disabled in partial compilation mode."
        );

        let err = read_config(
            "partial-no-jit",
            r#"{"angularCompilerOptions": {"compilationMode": "partial", "supportJitMode": false}}"#,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "JIT mode support (\"supportJitMode\" option) cannot be disabled in partial compilation mode."
        );
    }

    #[test]
    fn reads_enable_hmr() {
        let config = read_config(
            "enable-hmr",
            r#"{"angularCompilerOptions": {"_enableHmr": true}}"#,
        )
        .unwrap();
        assert!(config.options.enable_hmr);
    }

    #[test]
    fn reads_external_runtime_styles() {
        let config = read_config(
            "external-runtime-styles",
            r#"{"angularCompilerOptions": {"externalRuntimeStyles": true}}"#,
        )
        .unwrap();
        assert!(config.options.external_runtime_styles);
        let config = read_config("no-external-runtime-styles", "{}").unwrap();
        assert!(!config.options.external_runtime_styles);
    }
}
