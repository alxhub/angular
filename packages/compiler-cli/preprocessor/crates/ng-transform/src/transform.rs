//! AST transform orchestrator for Angular components, directives, pipes, modules, and services.

use std::collections::{HashMap, HashSet};

use ng_analyze::analyzer::class_data::DecoratorData;
use ng_analyze::fs::OverlayFileSystem;
use ng_analyze::SignalDebugNameInsertionKind;
use ng_template_pipeline::output::{
    location_to_printed_mapping, ConstantPool, OutputExpr, OutputStmt, PrintedCode, PrintedMapping,
    CORE_MODULE,
};
use oxc_span::Span;

use crate::adapter::*;
use crate::host_bindings::HostBindingDiagnosticsContext;

/// An edit to be applied to the source text.
#[derive(Clone, Debug)]
pub struct SourceEdit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
    pub mappings: Vec<crate::source_map::EditMapping>,
}

/// Compilation options for file transformation.
#[derive(Debug, Clone, Default)]
pub struct TransformOptions {
    pub compilation_mode: crate::compiler_options::CompilationMode,
    pub legacy_optional_chaining: bool,
    pub external_runtime_styles: bool,
    pub external_resources: HashMap<String, String>,
    pub i18n_use_external_ids: Option<bool>,
    pub enable_i18n_legacy_message_id_format: bool,
    /// Whether line endings in ICU expressions are normalized (`i18nNormalizeLineEndingsInICUs`).
    pub i18n_normalize_line_endings_in_icus: bool,
    /// `i18nPreserveWhitespaceForLegacyExtraction`, which ngtsc hands the component handler as
    /// `i18nPreserveSignificantWhitespace` (default `true`): when `false`, i18n message ids are
    /// computed from the message content with whitespace trimmed and interpolations normalized,
    /// as the xi18n operation extracts them.
    pub i18n_preserve_significant_whitespace: Option<bool>,
    /// Whether templates record their elements' source locations with
    /// `ɵɵattachSourceLocations` (`enableTemplateSourceLocations`).
    pub enable_template_source_locations: bool,
    /// `annotateForClosureCompiler` (or Bazel's `tsickle`): the TS pipeline's
    /// `isClosureCompilerEnabled`.
    pub is_closure_compiler_enabled: bool,
    /// `emitDeclarationOnly` together with `_experimentalAllowEmitDeclarationOnly`.
    pub emit_declaration_only: bool,
    /// `onlyPublishPublicTypingsForNgModules`.
    pub only_publish_public_typings_for_ng_modules: bool,
    /// `forbidOrphanComponents`.
    pub forbid_orphan_components: bool,
    /// `supportTestBed`; only an explicit `false` drops `ɵsetClassMetadata`.
    pub support_test_bed: Option<bool>,
    /// `supportJitMode`; only an explicit `false` disables it.
    pub support_jit_mode: Option<bool>,
    /// The project-wide `preserveWhitespaces` default.
    pub preserve_whitespaces: Option<bool>,
    /// `onlyExplicitDeferDependencyImports`.
    pub only_explicit_defer_dependency_imports: bool,
    /// The template parser's `enableSelectorless`.
    pub enable_selectorless: bool,
    /// A real `node_modules` directory packages such as `@angular/common` resolve from, as the
    /// TS pipeline's analyzer gets it (`nodeModulesPathOverride`).
    pub node_modules_path_override: Option<String>,
    /// The type-checking options the type check blocks are generated with (the
    /// `buildTypeCheckingConfig` input).
    pub type_checking: crate::typecheck::tcb::TypeCheckingOptions,
    /// The CLI's `--enable-template-type-checker` (`buildTypeCheckingConfig`'s
    /// `enableTemplateTypeChecker`).
    pub enable_template_type_checker: bool,
    /// `HybridCompiler`'s `rootDirs` for the single-file entry points, whose project is rooted at
    /// `/` (`runPipeline` passes `compilerOptions.rootDirs`); relative ones resolve against that
    /// root. A project compiled from its tsconfig takes them from [`crate::project::ProjectConfig`].
    pub root_dirs: Option<Vec<String>>,
    /// `HybridCompiler`'s `optionDiagnostics`: the compiler option diagnostics
    /// (`verifyCompilerOptions`). When `None`, only the `extendedDiagnostics` options of the
    /// type-checking config are validated (see [`option_diagnostics`]).
    pub option_diagnostics: Option<Vec<ng_analyze::NgDiagnostic>>,
    /// `_enableHmr` (`HybridCompiler.enableHmr`): emits an HMR initializer after every component
    /// and keeps every dependency in scope eager. The analyzer reads the option from the tsconfig
    /// itself to collect the HMR wire data.
    pub enable_hmr: bool,
    /// `HybridCompiler.complianceMode`: emits `ɵsetClassMetadata` outside the class body, omits
    /// forward-reference guards, and pads single-line decorator object literals to match ngtsc
    /// compliance goldens.
    pub compliance_mode: bool,
    /// Optional pre-built type checking configuration override (used by the test driver when a
    /// test suite overrides individual `TypeCheckingConfig` fields directly).
    pub tcb_config_override: Option<crate::typecheck::tcb::NgpTypeCheckingConfig>,
}

/// `HybridCompiler.optionDiagnostics`: `options.option_diagnostics`, or else the diagnostics of
/// the `extendedDiagnostics` options of the type-checking config.
///
/// When there are any, `NgCompiler` constructs neither the extended template checker, the template
/// semantics checker nor the source file validator, so the type check blocks are generated with
/// `disabledExtendedDiagnostics` and the `SourceFileValidator` diagnostics are left out. Note that
/// `controlFlowPreventingContentProjection` is intentionally left alone: ngtsc reports it from the
/// type check block regardless of option diagnostics.
pub fn option_diagnostics(options: &TransformOptions) -> Vec<ng_analyze::NgDiagnostic> {
    if let Some(option_diagnostics) = &options.option_diagnostics {
        return option_diagnostics.clone();
    }
    let tcb_config = crate::typecheck::tcb::build_type_checking_config(
        &options.type_checking,
        options.enable_template_type_checker,
    );
    match &tcb_config.extended_diagnostics {
        Some(extended_diagnostics) => crate::compiler_options::verify_extended_diagnostics_options(
            Some(tcb_config.base.check_template_bodies),
            Some(extended_diagnostics),
        ),
        None => Vec::new(),
    }
}

/// Transforms an Angular component TypeScript file into compiled output with default options.
pub fn transform_component_file(source_text: &str, file_path: &str) -> Result<String, String> {
    transform_component_file_impl(source_text, file_path, TransformOptions::default(), true)
        .map(|output| output.code)
}

/// Transforms an Angular component TypeScript file into compiled output with specified options.
pub fn transform_component_file_with_options(
    source_text: &str,
    file_path: &str,
    options: TransformOptions,
) -> Result<String, String> {
    transform_component_file_impl(source_text, file_path, options, false).map(|output| output.code)
}

/// Transforms a file in the pipeline's local mode (single-file analysis, the mode the tool's
/// `golden.md` captures) with the specified options.
pub fn transform_component_file_local_with_options(
    source_text: &str,
    file_path: &str,
    options: TransformOptions,
) -> Result<String, String> {
    transform_component_file_impl(source_text, file_path, options, true).map(|output| output.code)
}

/// The compiled code of a file and the diagnostics compiling it reported.
#[derive(Debug, Clone)]
pub struct TransformOutput {
    pub code: String,
    /// The analyzer's diagnostics for the file, then the emit's, with UTF-16 spans (as
    /// `.ngdiag.json` records them).
    pub diagnostics: Vec<ng_analyze::NgDiagnostic>,
    /// The file's type-checking file (`<file>.ngtypecheck.ts`), generated when the pipeline
    /// optimizes (`processFile`'s `tcb`).
    pub tcb: Option<TcbFileOutput>,
    /// The edits `code` applied to the file's text, sorted as applied (by start, then end),
    /// with UTF-8 byte offsets: the operations the TS pipeline performs on the file's
    /// `MagicString`, which its source map is generated from (see [`crate::source_map`]).
    /// Empty when the file is emitted unchanged.
    pub edits: Vec<SourceEdit>,
    /// How many of the leading `diagnostics` are the analyzer's (those `prepareChunk` records
    /// for the file); the rest are the emit's (`processFile`'s `diagnostics`).
    pub analyzer_diagnostic_count: usize,
    /// Resolved paths of stylesheets linked from templates via `<link rel="stylesheet">`.
    pub referenced_style_files: Vec<String>,
    /// Whether any template `<link rel="stylesheet">` failed to resolve or load.
    pub has_unresolved_style_links: bool,
}

/// A file's type-checking code and the diagnostics generating it reported (the `code` and
/// `diagnostics` of `processFile`'s `tcb`).
#[derive(Debug, Clone)]
pub struct TcbFileOutput {
    /// The content of `<file>.ngtypecheck.ts` (`combineTcbContent`).
    pub code: String,
    /// The out-of-band and DOM schema diagnostics, with the offsets the TCB generator reports.
    pub diagnostics: Vec<crate::typecheck::diagnostic::Diagnostic>,
    /// Per-component template diagnostic targets keyed by `type_check_id`, with UTF-16 spans.
    pub template_targets: Vec<TcbTemplateTarget>,
}

/// Where diagnostics for a component's TCB are reported when its spans aren't offsets into
/// the component file (external `templateUrl` or indirect inline `template`).
#[derive(Debug, Clone)]
pub struct TcbTemplateTarget {
    pub type_check_id: String,
    pub class_name: String,
    pub template_url_resolved_path: Option<String>,
    pub template_url_span: Option<(u32, u32)>,
    pub template: Option<String>,
    pub has_inline_template_content_span: bool,
    pub template_span: Option<(u32, u32)>,
}

impl TransformOutput {
    /// The output with the file's diagnostics: the analyzer's, whose spans it already converted
    /// to UTF-16 against the file, then the emit's, whose UTF-8 byte spans are converted here
    /// against the text of the file each points into (see [`DiagnosticTexts`]).
    fn new(
        code: String,
        analyzer_diagnostics: Vec<ng_analyze::NgDiagnostic>,
        mut emit_diagnostics: Vec<ng_analyze::NgDiagnostic>,
        texts: &DiagnosticTexts<'_>,
    ) -> Self {
        crate::diagnostics::convert_spans_to_utf16(&mut emit_diagnostics, |path| texts.text(path));
        let analyzer_diagnostic_count = analyzer_diagnostics.len();
        let mut diagnostics: Vec<ng_analyze::NgDiagnostic> = analyzer_diagnostics
            .into_iter()
            .map(crate::diagnostics::with_error_guide)
            .collect();
        diagnostics.extend(
            emit_diagnostics
                .into_iter()
                .map(crate::diagnostics::with_error_guide),
        );
        Self {
            code,
            diagnostics,
            tcb: None,
            edits: Vec::new(),
            analyzer_diagnostic_count,
            referenced_style_files: Vec::new(),
            has_unresolved_style_links: false,
        }
    }
}

/// The texts the emit's diagnostics point into: the compiled file, and the external templates
/// its components' template diagnostics are reported in (`templateDiagnosticLocation`).
struct DiagnosticTexts<'s> {
    source_text: &'s str,
    /// The text of each `templateUrl` file, by the path diagnostics report it under.
    templates: HashMap<String, String>,
}

impl<'s> DiagnosticTexts<'s> {
    fn new(source_text: &'s str) -> Self {
        Self {
            source_text,
            templates: HashMap::new(),
        }
    }

    /// The text of the file at `path`; the compiled file for any path that is not one of its
    /// external templates.
    fn text(&self, path: Option<&str>) -> &str {
        path.and_then(|path| self.templates.get(path))
            .map_or(self.source_text, String::as_str)
    }
}

/// Transforms a file like [`transform_component_file_with_options`] (or, with
/// `local_compilation`, [`transform_component_file_local_with_options`]), also returning the
/// diagnostics it reported.
pub fn transform_component_file_with_diagnostics(
    source_text: &str,
    file_path: &str,
    options: TransformOptions,
    local_compilation: bool,
) -> Result<TransformOutput, String> {
    transform_component_file_impl(source_text, file_path, options, local_compilation)
}

fn transform_component_file_impl(
    source_text: &str,
    file_path: &str,
    options: TransformOptions,
    local_compilation: bool,
) -> Result<TransformOutput, String> {
    let fs = OverlayFileSystem::new();

    for (k, v) in &options.external_resources {
        let abs_k = format!("/{}", k.trim_start_matches("./").trim_start_matches('/'));
        let abs_path = std::path::PathBuf::from(&abs_k);
        fs.upsert_file(abs_path.clone(), v.clone());
        if k != &abs_k {
            fs.upsert_file(std::path::PathBuf::from(k), v.clone());
        }
    }

    let abs_file_str = format!(
        "/{}",
        file_path.trim_start_matches("./").trim_start_matches('/')
    );
    let abs_file_path = std::path::PathBuf::from(&abs_file_str);
    fs.upsert_file(abs_file_path.clone(), source_text.to_string());
    if file_path != abs_file_str {
        fs.upsert_file(std::path::PathBuf::from(file_path), source_text.to_string());
    }

    let tsconfig_path = std::path::PathBuf::from("/tsconfig.json");
    if !options.external_resources.contains_key("tsconfig.json")
        && !options.external_resources.contains_key("/tsconfig.json")
        && !options.external_resources.contains_key("./tsconfig.json")
    {
        // Without a project tsconfig the compilation unit is the file itself (a bare `{}` would
        // `include` every file under `/`).
        let unit = abs_file_str.replace('\\', "\\\\").replace('"', "\\\"");
        fs.upsert_file(
            tsconfig_path.clone(),
            format!("{{\"files\": [\"{}\"]}}", unit),
        );
    }

    // The analyzer is configured from the project's tsconfig exactly as the TS pipeline's is
    // (`Analyzer::new_core_with_fs`: entrypoints, reference emit strategy, and the
    // `generateExtraImportsInLocalMode`/`compileNonExportedClasses` options).
    let analyzer = ng_analyze::Analyzer::new_core_with_fs(
        ng_analyze::AnalyzerOptions {
            tsconfig_path: Some(tsconfig_path.to_string_lossy().into_owned()),
            optimize: Some(!local_compilation),
            virtual_files: None,
            node_modules_path_override: options.node_modules_path_override.clone(),
            allowed_sources: None,
            workspace_name: None,
            root_dirs: None,
            ..Default::default()
        },
        fs,
    )?;
    // `HybridCompiler` resolves relative root directories against the project root, `/` here.
    let root_dirs: Vec<std::path::PathBuf> = options
        .root_dirs
        .iter()
        .flatten()
        .map(|dir| std::path::Path::new("/").join(dir))
        .collect();
    let compiler = FileCompiler {
        analyzer: &analyzer,
        options: &options,
        optimize: !local_compilation,
        root_dir: Some(std::path::Path::new("/")),
        root_dirs: &root_dirs,
        dep_selectors_cache: None,
    };
    match futures::executor::block_on(compiler.compile_internal_async(
        &abs_file_path,
        file_path,
        source_text,
        None,
        None,
    ))? {
        CompileInternalOutput::Full(output) => Ok(output),
        CompileInternalOutput::HmrUpdate(_) => unreachable!(),
    }
}

/// What compiling a file of a project reads besides the file itself: the project's analyzer
/// (whose `AnalysisHost` resolves/loads resources and transforms inline styles) and the compiler
/// options (`HybridCompiler`'s state).
pub(crate) struct FileCompiler<'a> {
    pub(crate) analyzer: &'a ng_analyze::Analyzer,
    pub(crate) options: &'a TransformOptions,
    /// `HybridCompiler.optimize`.
    pub(crate) optimize: bool,
    /// `HybridCompiler.rootDir`, which project-relative paths (`ɵsetClassDebugInfo`'s
    /// `filePath`, `ɵɵattachSourceLocations`' template path) are computed against. `None` for
    /// the single-file entry points, whose files are addressed relative to the root already.
    pub(crate) root_dir: Option<&'a std::path::Path>,
    /// `HybridCompiler.rootDirs`: the project's absolute root directories, which take precedence
    /// over `root_dir` for project-relative paths.
    pub(crate) root_dirs: &'a [std::path::PathBuf],
    /// Optional project-wide cache of dependency components' `<ng-content>` selectors.
    pub(crate) dep_selectors_cache:
        Option<&'a crate::dependency_templates::DependencySelectorsCache>,
}

impl FileCompiler<'_> {
    /// The pipeline's local compilation mode (`isLocalCompilation = !ctx.optimize ||
    /// !!ctx.emitDeclarationOnly`). `runPipeline`/`ngp.ts` drive declaration-only emission
    /// through the plain pipeline's analysis even when optimizing (`analyzeOptimized()` only
    /// without `emitDeclarationOnly`).
    pub(crate) fn is_local_compilation(&self) -> bool {
        !self.optimize || self.options.emit_declaration_only
    }

    pub(crate) fn is_partial_compilation(&self) -> bool {
        !self.is_local_compilation()
            && self.options.compilation_mode == crate::compiler_options::CompilationMode::Partial
    }

    /// The analysis a file is compiled from, and its wire projection (`to_wire`, as streamed by
    /// the analyzer's coordinator) kept in UTF-8 byte offsets: the emit slices the file's `&str`
    /// with its spans, so it is projected without a UTF-16 converter.
    ///
    /// The two pipelines differ in the analysis they compile from, as in the analyzer's
    /// coordinator (`run_coordinator_helper`): the plain pipeline compiles the file's syntactic
    /// analysis, completed locally; the optimized one its cross-file `AnalyzeFileSemantic`
    /// result.
    pub(crate) async fn analyze_and_project_async(
        &self,
        path: &std::path::Path,
        text: &str,
    ) -> Result<
        (
            std::sync::Arc<ng_analyze::FileData>,
            ng_analyze::AnalysisResult,
        ),
        String,
    > {
        let engine = self.analyzer.engine();
        let is_local_compilation = self.is_local_compilation();
        let path_str = path.to_string_lossy();
        let file_id = engine
            .get_virtual_if_interned(&path_str)
            .unwrap_or_else(|| engine.intern_path(path));
        let analysis = if is_local_compilation {
            let ctx = ng_analyze::query::QueryContext::new(engine.clone());
            let syntax_res = (*ctx.analyze_file_syntax(file_id).await).clone();
            std::sync::Arc::new(engine.complete_local_analysis(syntax_res, &ctx).await)
        } else {
            engine.ensure_singletons_fresh(true).await;
            let ctx = ng_analyze::query::QueryContext::new(engine.clone());
            ctx.analyze_file_semantic(file_id).await
        };
        let declaring_exports = ng_analyze::query::QueryContext::new(engine.clone())
            .declaring_export_names(&analysis)
            .await;
        let byte_offsets = ng_analyze::utils::Utf8ToUtf16::new("");
        let path_lookup = |id| engine.lookup_path(id);
        let kind_lookup = |id| engine.lookup_kind(id);
        let r3_symbols_path = engine.r3_symbols_file();
        let wire = analysis
            .to_wire(&ng_analyze::WireContext {
                mode: if is_local_compilation {
                    ng_analyze::WireMode::Syntax
                } else {
                    ng_analyze::WireMode::Semantic
                },
                source_text: text,
                converter: &byte_offsets,
                reference_strategy: engine.reference_strategy(),
                path_lookup: Some(&path_lookup),
                kind_lookup: Some(&kind_lookup),
                declaring_exports: &declaring_exports,
                r3_symbols_path: r3_symbols_path.as_deref(),
                // As the analyzer projects them: only the syntax (local) projection applies it.
                emit_declaration_only: is_local_compilation && self.options.emit_declaration_only,
                experimental_local_compilation: is_local_compilation
                    && engine.experimental_local_compilation,
            })
            .map_err(|e| e.to_string())?;
        Ok((analysis, wire))
    }

    pub(crate) fn analyze_and_project(
        &self,
        path: &std::path::Path,
        text: &str,
    ) -> Result<
        (
            std::sync::Arc<ng_analyze::FileData>,
            ng_analyze::AnalysisResult,
        ),
        String,
    > {
        futures::executor::block_on(self.analyze_and_project_async(path, text))
    }

    /// `getProjectRelativePath` (google3's `src/processor.ts`): `path` relative to the project's
    /// root directories (`rootDirs`, else `rootDir`), the shortest relative path that stays inside
    /// one of them, or `None` when it lies outside all of them. Without any root (the single-file
    /// entry points), files are addressed relative to the root already, so this only drops a
    /// leading `./` or `/`.
    /// https://github.com/angular/angular/blob/c1829f6/packages/compiler-cli/src/ngtsc/util/src/path.ts#L29-L48
    pub(crate) fn project_relative_path(&self, path: &str) -> Option<String> {
        let roots: Vec<&std::path::Path> = if !self.root_dirs.is_empty() {
            self.root_dirs
                .iter()
                .map(std::path::PathBuf::as_path)
                .collect()
        } else if let Some(root_dir) = self.root_dir {
            vec![root_dir]
        } else {
            return None;
        };
        // `path.posix.relative` resolves `.` and `..` segments of both paths first.
        let path = ng_analyze::fs::normalize_path_structural(std::path::Path::new(path));
        roots
            .into_iter()
            .filter_map(|root| {
                let root = ng_analyze::fs::normalize_path_structural(root);
                let relative = pathdiff::diff_paths(&path, &root)?;
                let relative = relative.to_string_lossy().replace('\\', "/");
                (!relative.starts_with("..") && !relative.starts_with('/')).then_some(relative)
            })
            .min_by_key(String::len)
    }

    /// `getRelativeContextFilePath` (google3's `src/processor.ts`): the project-relative path the
    /// Closure `goog.getMsg` message variable names of a file's templates are derived from, as
    /// ngtsc selects the root directory producing the shortest relative path.
    /// https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L568-L580
    pub(crate) fn relative_context_file_path(&self, path: &str) -> String {
        self.project_relative_path(path)
            .unwrap_or_else(|| path.to_string())
            .trim_start_matches('/')
            .to_string()
    }

    /// Collects the compilation chunks of the analyzer's coordinator and prepares the one
    /// containing `file_id` (`HybridCompiler.prepareChunk`), as `runPipeline` drives it:
    /// `analyzeOptimized()` when optimizing (and not emitting declarations only), else
    /// `analyze()`.
    async fn prepare_chunk_of_file_async(
        &self,
        file_id: ng_analyze::FileId,
    ) -> crate::remote_scoping::ChunkContext {
        let Ok(chunks) = self.chunk_results_async(false).await else {
            return Default::default();
        };
        let Some(chunk) = chunks
            .into_iter()
            .filter_map(Result::ok)
            .find(|chunk| chunk.files.iter().any(|f| f.file_id == file_id))
        else {
            return Default::default();
        };
        self.prepare_chunk_async(&chunk).await
    }

    #[cfg(target_arch = "wasm32")]
    fn prepare_chunk_of_file(
        &self,
        file_id: ng_analyze::FileId,
    ) -> crate::remote_scoping::ChunkContext {
        let Ok(chunks) = self.chunk_results(false) else {
            return Default::default();
        };
        let Some(chunk) = chunks
            .into_iter()
            .filter_map(Result::ok)
            .find(|chunk| chunk.files.iter().any(|f| f.file_id == file_id))
        else {
            return Default::default();
        };
        self.prepare_chunk(&chunk)
    }

    async fn chunk_results_async(
        &self,
        delta: bool,
    ) -> Result<Vec<Result<ng_analyze::CompilationChunk, String>>, String> {
        // Drain any prior analysis task handles asynchronously before `start_analysis` runs so
        // `cancel_current_analysis` never nests `block_on` inside an active executor.
        self.analyzer.cancel_current_analysis_async().await;
        #[cfg(not(target_arch = "wasm32"))]
        let spawner = ng_analyze::compiler::analyzer::get_global_pool().clone();
        #[cfg(target_arch = "wasm32")]
        let spawner = ng_analyze::compiler::analyzer::get_local_spawner();

        let receiver = match (self.is_local_compilation(), delta) {
            (true, false) => self.analyzer.analyze_core(spawner),
            (false, false) => self.analyzer.analyze_optimized_core(spawner),
            (true, true) => self.analyzer.analyze_delta_core(spawner),
            (false, true) => self.analyzer.analyze_optimized_delta_core(spawner),
        }?;
        Ok(futures::StreamExt::collect(receiver).await)
    }

    /// The compilation chunks the analyzer's coordinator streams: `analyzeOptimized()` when
    /// optimizing (and not emitting declarations only), else `analyze()` (`run` in `ngp.ts`),
    /// or the delta variants when `delta` is `true`.
    fn chunk_results(
        &self,
        delta: bool,
    ) -> Result<Vec<Result<ng_analyze::CompilationChunk, String>>, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let spawner = ng_analyze::compiler::analyzer::get_global_pool().clone();
            let receiver = match (self.is_local_compilation(), delta) {
                (true, false) => self.analyzer.analyze_core(spawner),
                (false, false) => self.analyzer.analyze_optimized_core(spawner),
                (true, true) => self.analyzer.analyze_delta_core(spawner),
                (false, true) => self.analyzer.analyze_optimized_delta_core(spawner),
            }?;
            Ok(futures::executor::block_on(futures::StreamExt::collect(
                receiver,
            )))
        }
        #[cfg(target_arch = "wasm32")]
        {
            let spawner = ng_analyze::compiler::analyzer::get_local_spawner();
            let mut receiver = match (self.is_local_compilation(), delta) {
                (true, false) => self.analyzer.analyze_core(spawner),
                (false, false) => self.analyzer.analyze_optimized_core(spawner),
                (true, true) => self.analyzer.analyze_delta_core(spawner),
                (false, true) => self.analyzer.analyze_optimized_delta_core(spawner),
            }?;
            let mut results = Vec::new();
            loop {
                ng_analyze::compiler::analyzer::step_local_pool();
                match futures::FutureExt::now_or_never(futures::StreamExt::next(&mut receiver)) {
                    Some(Some(item)) => results.push(item),
                    Some(None) => break,
                    None => {
                        return Err(
                            "WASM analyzer stream stalled while collecting compilation chunks"
                                .to_string(),
                        );
                    }
                }
            }
            Ok(results)
        }
    }

    /// Every compilation chunk of the analysis (see [`Self::chunk_results`]). A chunk the
    /// coordinator failed to analyze is an error, as it ends `run`'s iteration with one.
    pub(crate) fn analyze_chunks(&self) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.chunk_results(false)?.into_iter().collect()
    }

    /// Asynchronous counterpart to [`Self::analyze_chunks`], compatible with `BatchingHost`.
    pub(crate) async fn analyze_chunks_async(
        &self,
    ) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.chunk_results_async(false).await?.into_iter().collect()
    }

    /// The delta compilation chunks since the previous analysis pass (see [`Self::chunk_results`]).
    pub(crate) fn analyze_delta_chunks(&self) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.chunk_results(true)?.into_iter().collect()
    }

    /// Asynchronous counterpart to [`Self::analyze_delta_chunks`], compatible with `BatchingHost`.
    pub(crate) async fn analyze_delta_chunks_async(
        &self,
    ) -> Result<Vec<ng_analyze::CompilationChunk>, String> {
        self.chunk_results_async(true).await?.into_iter().collect()
    }

    pub(crate) fn emitted_classes<'b>(
        &self,
        analysis: &'b ng_analyze::FileData,
    ) -> impl Iterator<Item = &'b ng_analyze::analyzer::ClassData> {
        let is_local_compilation = self.is_local_compilation();
        let mode = if is_local_compilation {
            ng_analyze::WireMode::Syntax
        } else {
            ng_analyze::WireMode::Semantic
        };
        analysis.emitted_classes(
            mode,
            is_local_compilation && self.options.emit_declaration_only,
            is_local_compilation && self.analyzer.engine().experimental_local_compilation,
        )
    }

    /// `HybridCompiler.prepareChunk`: the remote scoping decisions of a chunk's components.
    pub(crate) async fn prepare_chunk_async(
        &self,
        chunk: &ng_analyze::CompilationChunk,
    ) -> crate::remote_scoping::ChunkContext {
        let prepared = futures::future::join_all(chunk.files.iter().map(|chunk_file| async move {
            let text = self
                .analyzer
                .read_module_source_async(&chunk_file.file_path)
                .await
                .ok()?;
            let path = std::path::Path::new(&chunk_file.file_path);
            let (file_analysis, analysis) = self.analyze_and_project_async(path, &text).await.ok()?;
            let templates = self
                .emitted_classes(&file_analysis)
                .zip(&analysis.classes)
                .map(|(class_data, wire_class)| {
                    let DecoratorData::Component(comp_data) = &class_data.decorator else {
                        return None;
                    };
                    let template = parse_component_template(
                        comp_data,
                        wire_class,
                        &text,
                        &chunk_file.file_path,
                        self.options,
                    );
                    template
                        .parsed
                        .errors
                        .is_empty()
                        .then_some(template.parsed.nodes)
                })
                .collect();
            Some((
                chunk_file.file_path.clone(),
                text,
                crate::remote_scoping::ChunkFile {
                    analysis,
                    templates,
                },
            ))
        }))
        .await;
        let mut chunk_texts: HashMap<String, String> = HashMap::new();
        let mut files = Vec::new();
        for item in prepared.into_iter().flatten() {
            chunk_texts.insert(item.0, item.1);
            files.push(item.2);
        }
        crate::remote_scoping::prepare_chunk(
            files,
            chunk.static_edges.as_ref(),
            self.is_partial_compilation(),
            |file_path| {
                chunk_texts
                    .get(file_path)
                    .cloned()
                    .or_else(|| self.analyzer.cached_module_source(file_path))
            },
        )
    }

    pub(crate) fn prepare_chunk(
        &self,
        chunk: &ng_analyze::CompilationChunk,
    ) -> crate::remote_scoping::ChunkContext {
        futures::executor::block_on(self.prepare_chunk_async(chunk))
    }

    /// `processFile` (`src/processor.ts`): compiles the file at `abs_file_path` (addressed as
    /// `file_path` in what the emit records of it) whose text is `source_text`. `chunk_context`
    /// prepares the chunk the file belongs to; it only runs for a file with decorated classes.
    pub(crate) async fn compile_async(
        &self,
        abs_file_path: &std::path::Path,
        file_path: &str,
        source_text: &str,
        chunk_context: &crate::remote_scoping::ChunkContext,
    ) -> Result<TransformOutput, String> {
        match self
            .compile_internal_async(
                abs_file_path,
                file_path,
                source_text,
                Some(chunk_context),
                None,
            )
            .await?
        {
            CompileInternalOutput::Full(output) => Ok(output),
            CompileInternalOutput::HmrUpdate(_) => unreachable!(),
        }
    }

    pub(crate) fn compile(
        &self,
        abs_file_path: &std::path::Path,
        file_path: &str,
        source_text: &str,
        chunk_context: &crate::remote_scoping::ChunkContext,
    ) -> Result<TransformOutput, String> {
        futures::executor::block_on(self.compile_async(
            abs_file_path,
            file_path,
            source_text,
            chunk_context,
        ))
    }

    /// Asynchronous counterpart to [`Self::emit_hmr_update_module`], compatible with `BatchingHost`.
    pub(crate) async fn emit_hmr_update_module_async(
        &self,
        abs_file_path: &std::path::Path,
        file_path: &str,
        source_text: &str,
        class_name: &str,
    ) -> Result<Option<String>, String> {
        if !self.options.enable_hmr {
            return Ok(None);
        }
        match self
            .compile_internal_async(abs_file_path, file_path, source_text, None, Some(class_name))
            .await?
        {
            CompileInternalOutput::HmrUpdate(module) => Ok(module),
            CompileInternalOutput::Full(_) => unreachable!(),
        }
    }

    /// `HybridCompiler.emitHmrUpdateModule`: compiles the standalone HMR update callback module
    /// for `class_name` in `abs_file_path`, or returns `Ok(None)` when HMR is disabled or the
    /// class cannot produce an update module.
    pub(crate) fn emit_hmr_update_module(
        &self,
        abs_file_path: &std::path::Path,
        file_path: &str,
        source_text: &str,
        class_name: &str,
    ) -> Result<Option<String>, String> {
        if !self.options.enable_hmr {
            return Ok(None);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            futures::executor::block_on(self.emit_hmr_update_module_async(
                abs_file_path,
                file_path,
                source_text,
                class_name,
            ))
        }
        #[cfg(target_arch = "wasm32")]
        {
            // On wasm32 synchronous calls, step `LOCAL_POOL` to collect chunks before entering
            // `block_on` so `prepare_chunk_of_file` does not nest executors.
            let engine = self.analyzer.engine();
            let file_id = engine
                .get_virtual_if_interned(file_path)
                .unwrap_or_else(|| engine.intern_path(abs_file_path));
            let chunk_context = self.prepare_chunk_of_file(file_id);
            match futures::executor::block_on(self.compile_internal_async(
                abs_file_path,
                file_path,
                source_text,
                Some(&chunk_context),
                Some(class_name),
            ))? {
                CompileInternalOutput::HmrUpdate(module) => Ok(module),
                CompileInternalOutput::Full(_) => unreachable!(),
            }
        }
    }

    async fn compile_internal_async(
        &self,
        abs_file_path: &std::path::Path,
        file_path: &str,
        source_text: &str,
        provided_chunk_context: Option<&crate::remote_scoping::ChunkContext>,
        hmr_update_target: Option<&str>,
    ) -> Result<CompileInternalOutput, String> {
        let engine = self.analyzer.engine();
        let file_id = engine
            .get_virtual_if_interned(file_path)
            .unwrap_or_else(|| engine.intern_path(abs_file_path));
        enum MaybeOwnedChunkContext<'a> {
            Borrowed(&'a crate::remote_scoping::ChunkContext),
            Owned(crate::remote_scoping::ChunkContext),
        }
        impl std::borrow::Borrow<crate::remote_scoping::ChunkContext> for MaybeOwnedChunkContext<'_> {
            fn borrow(&self) -> &crate::remote_scoping::ChunkContext {
                match self {
                    Self::Borrowed(ctx) => ctx,
                    Self::Owned(ctx) => ctx,
                }
            }
        }
        self.compile_internal_with_lazy_chunk_async(
            abs_file_path,
            file_path,
            source_text,
            |compiler| async move {
                match provided_chunk_context {
                    Some(ctx) => MaybeOwnedChunkContext::Borrowed(ctx),
                    None => MaybeOwnedChunkContext::Owned(
                        compiler.prepare_chunk_of_file_async(file_id).await,
                    ),
                }
            },
            hmr_update_target,
        )
        .await
    }

    async fn compile_internal_with_lazy_chunk_async<'s, C, Fut>(
        &'s self,
        abs_file_path: &std::path::Path,
        file_path: &str,
        source_text: &str,
        chunk_context: impl FnOnce(&'s Self) -> Fut,
        hmr_update_target: Option<&str>,
    ) -> Result<CompileInternalOutput, String>
    where
        C: std::borrow::Borrow<crate::remote_scoping::ChunkContext>,
        Fut: std::future::Future<Output = C>,
    {
        let options = self.options;
        let local_compilation = !self.optimize;
        let is_local_compilation = self.is_local_compilation();
        let is_partial_compilation = self.is_partial_compilation() && hmr_update_target.is_none();
        let abs_file_str = abs_file_path.to_string_lossy().into_owned();
        let (analysis, wire) = self.analyze_and_project_async(abs_file_path, source_text).await?;
        // The file's diagnostics: the analyzer's (`prepareChunk` records them), whose spans the
        // analyzer reports in UTF-16 already, then those the emit reports (`processFile`'s
        // `fileDiagnostics`), with spans in UTF-8 bytes until returned. The analyzer's
        // `SourceFileValidator` diagnostics (NG8110, NG8118) follow its decorator diagnostics, as
        // `prepareChunk` records them, unless the compiler options have diagnostics, which skip
        // the validator.
        let source_file_validator_diagnostics: &[ng_analyze::NgDiagnostic] =
            if option_diagnostics(self.options).is_empty() {
                &wire.source_file_validator_diagnostics
            } else {
                &[]
            };
        let analyzer_diagnostics: Vec<ng_analyze::NgDiagnostic> = wire
            .diagnostics
            .iter()
            .chain(source_file_validator_diagnostics)
            .cloned()
            .collect();
        let mut diagnostics: Vec<ng_analyze::NgDiagnostic> = Vec::new();
        let mut diagnostic_texts = DiagnosticTexts::new(source_text);

        // The implicit signal `debugName`s (`insertSignalDebugNames`), recorded up front so that
        // `sliceGuarded` splices them into re-emitted decorator expressions too — and applied even
        // when the file has no Angular-decorated classes.
        let emit_types = wire
            .format
            .or_else(|| ng_analyze::ModuleFormat::from_path(std::path::Path::new(file_path)))
            .is_some_and(ng_analyze::ModuleFormat::is_ts_source);
        let signal_debug_names = if options.emit_declaration_only {
            Vec::new()
        } else {
            signal_debug_name_insertions(&analysis.signal_debug_names, emit_types)
        };

        if wire.classes.is_empty() {
            if hmr_update_target.is_some() {
                return Ok(CompileInternalOutput::HmrUpdate(None));
            }
            if signal_debug_names.is_empty() {
                return Ok(CompileInternalOutput::Full(TransformOutput::new(
                    source_text.to_string(),
                    analyzer_diagnostics,
                    diagnostics,
                    &diagnostic_texts,
                )));
            }
            let mut edits: Vec<SourceEdit> = signal_debug_names
                .into_iter()
                .map(|insertion| SourceEdit {
                    start: insertion.position as usize,
                    end: insertion.position as usize,
                    replacement: insertion.text,
                    mappings: Vec::new(),
                })
                .collect();
            let result = apply_edits(source_text, &mut edits);
            let mut output =
                TransformOutput::new(result, analyzer_diagnostics, diagnostics, &diagnostic_texts);
            output.edits = edits;
            return Ok(CompileInternalOutput::Full(output));
        }

        // `HybridCompiler.prepareChunk` over the chunk the analyzer's coordinator puts this file in.
        let chunk_context = chunk_context(self).await;
        let chunk_context = chunk_context.borrow();

        // The file's namespace imports, shared by every class (`ExpressionPrinter`), avoiding the
        // alias-shaped names the file binds (`namespaceAliasConflicts`).
        let mut imports = crate::import_manager::ImportManager::with_namespace_alias_conflicts(
            wire.namespace_alias_conflicts.iter().cloned().collect(),
        )
        .with_r3_symbols_specifier(wire.r3_symbols_specifier.clone());

        // Project-relative paths are computed from the file's absolute path, which the root
        // directories are compared with.
        let debug_info_path = self.project_relative_path(&abs_file_str);
        let relative_context_file_path = self.relative_context_file_path(&abs_file_str);
        let mut edits: Vec<SourceEdit> = Vec::new();
        // Shared by every class in the file (`new ConstantPool(ctx.isClosureCompilerEnabled)`).
        let mut pool = ConstantPool::with_closure_compiler(options.is_closure_compiler_enabled);

        // Which declaration introduced each local binding (`importsByBinding`), and the bindings
        // the file's components defer, reconciled after the class loop (`removeDeferredImports`).
        let imports_by_binding = crate::defer::ImportsByBinding::new(&wire.imports);
        let mut deferred_import_state =
            crate::component_dependencies::DeferredImportState::default();
        // All local bindings explicitly listed in `@Component.deferredImports` across standalone
        // components in this file. Computed before the per-class loop so co-bindings on a shared
        // `import` statement (e.g. `import {DeferredCmpA, DeferredCmpB} from './deps'` where sibling
        // components defer different bindings) are recognized as deferrable regardless of class
        // order.
        let mut file_explicitly_deferred_names: HashSet<String> = HashSet::new();
        for wire_class in &wire.classes {
            let Some(component) = &wire_class.component else {
                continue;
            };
            if !component.standalone {
                continue;
            }
            let by_block = component
                .deferred_imports_by_block
                .iter()
                .flat_map(|blocks| blocks.values().flatten());
            for reference in component.deferred_imports.iter().flatten().chain(by_block) {
                if let Some(alias) = &reference.local_alias {
                    file_explicitly_deferred_names.insert(alias.clone());
                }
            }
        }

        let mut all_removed_import_spans = Vec::new();
        let mut seen_removal_spans = HashSet::new();
        let mut referenced_style_files: Vec<String> = Vec::new();
        let mut has_unresolved_style_links = false;
        // The parsed template of each component, keyed by the class's start offset
        // (`templatesByClass`).
        let mut tcb_templates: HashMap<u32, TcbTemplate> = HashMap::new();
        // Component `styles` fields deferred until after the class loop so literals shared across
        // multiple components resolve to their pooled constant on every use (matching `ngtsc` and
        // the two-phase `compileClasses` + `appendCompiledClass` flow in `src/processor.ts`).
        let mut pending_styles: Vec<(
            usize,
            String,
            Vec<ng_template_pipeline::output::ConstLiteral>,
        )> = Vec::new();

        let mut has_compiled_class = false;

        for (class_data, wire_class) in self.emitted_classes(&analysis).zip(&wire.classes) {
            let mut class_pending_style: Option<(
                String,
                Vec<ng_template_pipeline::output::ConstLiteral>,
            )> = None;
            // The per-class emit of `processFile` (`src/processor.ts`), over the wire metadata it
            // reads as `classMeta`.
            let mut remove_span = |edits: &mut Vec<SourceEdit>, span: &ng_analyze::SpanMetadata| {
                if (span.start != 0 || span.end != 0)
                    && seen_removal_spans.insert((span.start, span.end))
                {
                    edits.push(SourceEdit {
                        start: span.start as usize,
                        end: span.end as usize,
                        replacement: String::new(),
                        mappings: Vec::new(),
                    });
                }
            };
            let is_jit = wire_class.component.as_ref().is_some_and(|c| c.is_jit)
                || wire_class.directive.as_ref().is_some_and(|d| d.is_jit)
                // `jit: true` on an NgModule (upstream 92d19c4afc).
                || wire_class.ng_module.as_ref().is_some_and(|m| m.is_jit);
            if !is_jit || !options.emit_declaration_only {
                for span in &wire_class.removal_spans {
                    remove_span(&mut edits, span);
                }
            }

            // Stripping the decorators stops tsickle from tagging statics `@nocollapse`; add it back.
            if options.is_closure_compiler_enabled && !is_jit {
                for insertion in &wire_class.nocollapse_insertions {
                    edits.push(SourceEdit {
                        start: insertion.position as usize,
                        end: insertion.position as usize,
                        replacement: insertion.text.clone(),
                        mappings: Vec::new(),
                    });
                }
            }

            let Some(class_name) = wire_class.class_name.clone() else {
                continue;
            };

            // A `jit: true` class is left to the JIT compiler: its Angular constructor-parameter and
            // member decorators are downleveled into `static ctorParameters` and
            // `static propDecorators` (upstream 0f0ec267c8, 5c00d135e3).
            if is_jit {
                if !options.emit_declaration_only {
                    emit_jit_class_members(
                        wire_class,
                        &class_name,
                        source_text,
                        &signal_debug_names,
                        file_path,
                        options.is_closure_compiler_enabled,
                        &mut imports,
                        &mut deferred_import_state.eagerly_bound_names,
                        &mut edits,
                    )?;
                }
                continue;
            }
            has_compiled_class = true;

            // Deps from the constructor parameters (`buildDeps`); `Inherited` when the factory
            // comes from the base class.
            let built_deps = crate::factory::build_deps(
                wire_class.constructor_params.as_deref(),
                wire_class.uses_inheritance,
            );
            for span in &built_deps.removed_decorator_spans {
                remove_span(&mut edits, span);
            }
            let deps = built_deps.deps;
            let uses_ctor_deps_in_factory = wire_class.pipe.is_some()
                || wire_class.component.is_some()
                || wire_class.directive.is_some()
                || wire_class.ng_module.is_some()
                || (wire_class.injectable.is_some() && wire_class.service.is_none());
            if uses_ctor_deps_in_factory {
                if let crate::factory::R3FactoryDeps::Valid(valid_deps) = &deps {
                    for dep in valid_deps {
                        if let Some(OutputExpr::ReadVar(name)) = &dep.token {
                            deferred_import_state
                                .eagerly_bound_names
                                .insert(crate::module::root_binding_name(name).to_string());
                        }
                    }
                }
            }
            let type_argument_count = wire_class.type_parameters.as_ref().map_or(0, Vec::len);
            let compile_factory = |target: crate::factory::FactoryTarget,
                                   deps: &crate::factory::R3FactoryDeps,
                                   imports: &mut crate::import_manager::ImportManager|
             -> crate::factory::R3CompiledFactory {
                let meta = crate::factory::R3ConstructorFactoryMetadata {
                    name: &class_name,
                    type_expr: OutputExpr::variable(class_name.clone()),
                    type_argument_count,
                    deps,
                    target,
                };
                if is_partial_compilation {
                    crate::partial::compile_declare_factory_function(&meta, imports)
                } else {
                    crate::factory::compile_factory_function(&meta, imports)
                }
            };
            let compile_factory_field = |target: crate::factory::FactoryTarget,
                                         deps: &crate::factory::R3FactoryDeps,
                                         imports: &mut crate::import_manager::ImportManager|
             -> String {
                let factory = compile_factory(target, deps, imports);
                crate::factory::compile_factory_field(&factory, options.is_closure_compiler_enabled)
            };

            // Whether a factory has been generated for the class, so a class with several decorators
            // gets a single `ɵfac` (ngtsc skips a result whose name already exists).
            let mut factory_generated = false;
            let mut decorators_to_emit: Vec<crate::metadata::DecoratorToEmit> = Vec::new();
            // The class members, appended before the class's closing brace in order.
            let mut class_members = String::new();
            let mut class_member_mappings: Vec<crate::source_map::EditMapping> = Vec::new();
            // Deferrable dependencies aggregated across all of a component's `@defer` blocks, loaded
            // by `ɵsetClassMetadataAsync` (`perComponentDeferredDeps`).
            let mut per_component_deferred_deps: Vec<crate::defer::R3DeferPerComponentDependency> =
                Vec::new();
            // NgModule members (`ɵfac` + `ɵmod` + `ɵinj`), emitted after any `ɵprov` from a
            // co-located `@Injectable` decorator (`processor.ts:appendCompiledClass`).
            let mut ng_module_members = String::new();
            // NgModule side-effect statements, emitted after `ɵsetClassMetadata`.
            let mut ng_module_statements = String::new();
            let class_body_insert_pos = (wire_class.span.end.saturating_sub(1)) as usize;
            let class_after_pos = wire_class.span.end as usize;
            // What the component compiled to, when HMR is enabled (`hmrComponent`).
            let mut hmr_component: Option<crate::hmr::HmrComponentCompilation> = None;
            // Extra inputs kept only for the target class when emitting an HMR update module.
            let mut hmr_update_inputs: Option<HmrComponentUpdateInputs<'_>> = None;

            match &class_data.decorator {
                DecoratorData::Component(comp_data)
                    if !chunk_context.is_cyclic(&wire.file_path, &class_name) =>
                {
                    if let Some(wire_component) = &wire_class.component {
                        for hd in wire_component.host_directives.iter().flatten() {
                            if let Some(alias) = &hd.directive.local_alias {
                                deferred_import_state
                                    .eagerly_bound_names
                                    .insert(crate::module::root_binding_name(alias).to_string());
                            }
                        }
                    }
                    let selector = comp_data
                        .effective_selector()
                        .unwrap_or_else(|| "ng-component".to_string());
                    let standalone = comp_data.directive.standalone;
                    let signals = false;
                    // `parseComponentTemplate`: the component's own setting, else the project
                    // default (`HybridCompiler`'s `templateParseOptions.preserveWhitespaces`).
                    let preserve_whitespaces = comp_data
                        .preserve_whitespaces
                        .as_ref()
                        .and_then(ng_analyze::evaluator::Resolved::get_optional)
                        .or(options.preserve_whitespaces)
                        .unwrap_or(false);
                    let has_ng_on_changes = class_data.uses_on_changes;
                    let inputs = convert_inputs_with_source(
                        &comp_data.directive.fields,
                        Some(source_text),
                        &wire_class.later_declaration_references,
                        &signal_debug_names,
                    );
                    let outputs = convert_outputs(&comp_data.directive.fields);
                    // `rawSlice`: sliced with the later-declaration guards, and `providers` /
                    // `viewProviders` with the Closure parenthesization too.
                    let guards = &wire_class.later_declaration_references;
                    let function_spans = options
                        .is_closure_compiler_enabled
                        .then_some(wire_class.decorator_function_spans.as_deref())
                        .flatten();
                    let raw_slice = |span: Option<oxc_span::Span>,
                                     function_spans: Option<&[ng_analyze::SpanMetadata]>| {
                        span.map(|s| {
                            crate::module::slice_guarded_with(
                                source_text,
                                &ng_analyze::SpanMetadata::from_byte_span(s),
                                guards,
                                function_spans,
                                &signal_debug_names,
                            )
                        })
                    };
                    let providers = raw_slice(comp_data.directive.providers_span, function_spans);
                    let view_providers = raw_slice(comp_data.view_providers_span, function_spans);
                    let animations = raw_slice(comp_data.animations_span, None);

                    // A template with parse errors (NG5002) is not compiled further; the processor
                    // reports the errors and moves on to the next class.
                    let ParsedComponentTemplate {
                        parsed: parsed_template,
                        template_parse_source,
                    } = parse_component_template(
                        comp_data,
                        wire_class,
                        source_text,
                        file_path,
                        options,
                    );
                    // An external template's diagnostics are reported in its own file, so their
                    // spans are converted against its text.
                    if let Some(url) = wire_class
                        .component
                        .as_ref()
                        .and_then(|c| c.template_url.as_ref())
                    {
                        diagnostic_texts
                            .templates
                            .insert(url.resolved_path.clone(), template_parse_source.clone());
                    }
                    // `templatesByClass`: the type check block is generated from this template,
                    // whether or not it is compiled, binding its span-faithful parse (`diagNodes`),
                    // which only type-checking (when optimizing) reads.
                    tcb_templates.insert(
                        wire_class.span.start,
                        TcbTemplate {
                            nodes: if is_local_compilation {
                                Vec::new()
                            } else {
                                parse_component_template_for_type_checking(
                                    comp_data,
                                    wire_class,
                                    source_text,
                                    file_path,
                                    options,
                                )
                            },
                            ng_content_selectors: parsed_template.ng_content_selectors.clone(),
                            preserve_whitespaces: parsed_template.preserve_whitespaces,
                            source: (!is_direct_inline_template(comp_data))
                                .then(|| template_parse_source.clone()),
                        },
                    );
                    if !parsed_template.errors.is_empty() {
                        for error in &parsed_template.errors {
                            let start = error.span.start.offset as u32;
                            let mut end = error.span.end.offset as u32;
                            if start == end {
                                end += 1;
                            }
                            diagnostics.push(with_template_diagnostic_location(
                                wire_class.component.as_ref(),
                                &abs_file_str,
                                TemplateDiagnostic {
                                    category: crate::diagnostics::DiagnosticCategory::Error as u8,
                                    code: crate::diagnostics::ErrorCode::TemplateParseError as u32,
                                    message_text: error.msg.clone(),
                                    source_file_path: None,
                                    span: Some(oxc_span::Span::new(start, end)),
                                    related_information: Vec::new(),
                                },
                                |expression| expression,
                            ));
                        }
                        continue;
                    }
                    let template_nodes = parsed_template.nodes;

                    // Foreign component template feature analysis (NG8025–NG8029), which runs for
                    // every component template; any finding poisons the component, so it is not
                    // compiled further either.
                    let foreign_component_names: Vec<String> = comp_data
                        .foreign_imports
                        .iter()
                        .flatten()
                        .map(|foreign| foreign.name.clone())
                        .collect();
                    let foreign_component_diagnostics =
                        crate::foreign_component::analyze_foreign_component_features(
                            &template_nodes,
                            &foreign_component_names,
                        );
                    if !foreign_component_diagnostics.is_empty() {
                        for diagnostic in foreign_component_diagnostics {
                            diagnostics.push(with_template_diagnostic_location(
                                wire_class.component.as_ref(),
                                &abs_file_str,
                                TemplateDiagnostic {
                                    category: crate::diagnostics::DiagnosticCategory::Error as u8,
                                    code: diagnostic.code,
                                    message_text: diagnostic.message,
                                    source_file_path: None,
                                    span: Some(diagnostic.span),
                                    related_information: diagnostic
                                        .related_information
                                        .into_iter()
                                        .map(|rel| TemplateRelatedInformation {
                                            message_text: rel.message,
                                            source_file_path: None,
                                            span: rel.span,
                                        })
                                        .collect(),
                                },
                                |expression| expression,
                            ));
                        }
                        continue;
                    }

                    // NG2027: the legacy `animations` property and the `animate.enter` /
                    // `animate.leave` syntax cannot be combined. ngtsc poisons the component, so
                    // it is not compiled further (the TS pipeline's `processFile`).
                    // https://github.com/angular/angular/blob/551c446/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L792-L806
                    if let Some(animations_span) = comp_data.animations_span {
                        if crate::animations::has_animations(&template_nodes) {
                            diagnostics.push(crate::diagnostics::make_diagnostic(
                                crate::diagnostics::ErrorCode::ComponentAnimationsConflict,
                                "A component cannot have both the '@Component.animations' \
                                 property (legacy animations) and use 'animate.enter' or \
                                 'animate.leave' in the template.",
                                &abs_file_str,
                                Some(animations_span),
                            ));
                            continue;
                        }
                    }

                    let mut final_styles = Vec::new();
                    let mut external_styles = Vec::new();

                    let engine = self.analyzer.engine();
                    let host = engine.host();
                    let component_module_id = engine.lookup_id(wire.file_id);
                    let template_style_owner = comp_data
                        .template_url
                        .as_ref()
                        .filter(|u| !u.resolved_path.is_empty())
                        .map(|u| ng_analyze::ModuleId::from(u.resolved_path.as_str()))
                        .unwrap_or_else(|| component_module_id.clone());
                    let template_diag_span = wire_class
                        .component
                        .as_ref()
                        .and_then(|c| c.template_url_span.or(c.template_span))
                        .map(|s| oxc_span::Span::new(s.start, s.end));

                    // Collect every stylesheet to preprocess via `AnalysisHost::transform_style`
                    // in Angular's precedence order: external `styleUrl(s)`, template `<link>`,
                    // inline `@Component({ styles })`, and template `<style>`. On sync hosts (or
                    // hosts without `transformStyle`), `transform_style` is an immediate no-op.
                    let mut style_requests: Vec<(
                        ng_analyze::StyleTransformRequest,
                        Option<oxc_span::Span>,
                    )> = Vec::new();

                    if options.external_runtime_styles {
                        if let Some(ref urls) = comp_data.style_urls {
                            for u in urls {
                                external_styles.push(u.resolved_path.clone());
                            }
                        }
                    } else if let Some(ref s_from_urls) = comp_data.styles_from_urls {
                        let loaded_urls: Vec<_> = comp_data
                            .style_urls
                            .as_deref()
                            .unwrap_or(&[])
                            .iter()
                            .filter(|u| !u.is_missing)
                            .collect();
                        for (index, raw_css) in s_from_urls.iter().enumerate() {
                            let url_meta = loaded_urls.get(index).copied();
                            let resource_path = url_meta
                                .filter(|u| !u.resolved_path.is_empty())
                                .map(|u| ng_analyze::ModuleId::from(u.resolved_path.as_str()));
                            let span = url_meta.and_then(|u| u.string_literal_span);
                            style_requests.push((
                                ng_analyze::StyleTransformRequest {
                                    containing_file: component_module_id.clone(),
                                    class_name: class_name.clone(),
                                    index: index as u32,
                                    origin: ng_analyze::StyleOrigin::External,
                                    resource_path,
                                    data: raw_css.clone(),
                                },
                                span,
                            ));
                        }
                    } else if let Some(ref urls) = comp_data.style_urls {
                        for (index, u) in urls.iter().enumerate() {
                            let url = &u.url;
                            if let Some(content) = options
                                .external_resources
                                .get(url)
                                .or_else(|| options.external_resources.get(&format!("./{}", url)))
                                .or_else(|| {
                                    url.strip_prefix("./")
                                        .and_then(|s| options.external_resources.get(s))
                                })
                                .or_else(|| options.external_resources.get(&u.resolved_path))
                            {
                                let resource_path = (!u.resolved_path.is_empty())
                                    .then(|| ng_analyze::ModuleId::from(u.resolved_path.as_str()));
                                style_requests.push((
                                    ng_analyze::StyleTransformRequest {
                                        containing_file: component_module_id.clone(),
                                        class_name: class_name.clone(),
                                        index: index as u32,
                                        origin: ng_analyze::StyleOrigin::External,
                                        resource_path,
                                        data: content.clone(),
                                    },
                                    u.string_literal_span,
                                ));
                            }
                        }
                    }
                    // Styles linked from the template (`<link rel="stylesheet">`) follow the
                    // decorator's style URLs, and `<style>` contents follow its inline styles
                    // (`_extractTemplateStyleUrls` and `template.styles` in ngtsc's component
                    // handler). Both route through `AnalysisHost` so bundler hosts (Vite, Angular
                    // CLI) can resolve/load linked stylesheets and preprocess CSS before
                    // `ShadowCss` runs.
                    if !parsed_template.style_urls.is_empty() {
                        if options.external_runtime_styles {
                            let resolved_links = futures::future::join_all(
                                parsed_template.style_urls.iter().map(|url| {
                                    engine.resolve_resource_id(
                                        &abs_file_str,
                                        url,
                                        ng_analyze::ResourceKind::Style,
                                    )
                                }),
                            )
                            .await;
                            for resolved in resolved_links {
                                match resolved {
                                    Ok(Some(res)) => {
                                        let resolved_str = res.id.to_string();
                                        if !referenced_style_files.contains(&resolved_str) {
                                            referenced_style_files.push(resolved_str.clone());
                                        }
                                        external_styles.push(resolved_str);
                                    }
                                    _ => {
                                        has_unresolved_style_links = true;
                                    }
                                }
                            }
                        } else {
                            let loaded_links = futures::future::join_all(
                                parsed_template.style_urls.iter().map(|url| {
                                    engine.read_resource(
                                        &abs_file_str,
                                        url,
                                        ng_analyze::ResourceKind::Style,
                                    )
                                }),
                            )
                            .await;
                            for (index, (url, loaded)) in parsed_template
                                .style_urls
                                .iter()
                                .zip(loaded_links)
                                .enumerate()
                            {
                                let (resolved_path, content) = match loaded {
                                    Some(res) => {
                                        if !res.resolved_path.is_empty()
                                            && !referenced_style_files.contains(&res.resolved_path)
                                        {
                                            referenced_style_files.push(res.resolved_path.clone());
                                        }
                                        let rp = (!res.resolved_path.is_empty())
                                            .then(|| ng_analyze::ModuleId::from(res.resolved_path));
                                        (rp, res.content)
                                    }
                                    None => (None, None),
                                };
                                match content {
                                    Some(content) => style_requests.push((
                                        ng_analyze::StyleTransformRequest {
                                            containing_file: template_style_owner.clone(),
                                            class_name: class_name.clone(),
                                            index: index as u32,
                                            origin: ng_analyze::StyleOrigin::External,
                                            resource_path: resolved_path,
                                            data: content,
                                        },
                                        template_diag_span,
                                    )),
                                    // NG2008, anchored where ngtsc anchors template-sourced
                                    // stylesheet failures: `templateUrl`'s expression for an
                                    // external template, `template`'s for an inline one.
                                    None => {
                                        has_unresolved_style_links = true;
                                        diagnostics.push(crate::diagnostics::make_diagnostic(
                                            crate::diagnostics::ErrorCode::ComponentResourceNotFound,
                                            format!(
                                                "Could not find stylesheet file '{url}' linked from the template."
                                            ),
                                            &abs_file_str,
                                            template_diag_span,
                                        ));
                                    }
                                }
                            }
                        }
                    }

                    if let Some(ref s) = comp_data.styles {
                        if let Some(styles_vec) = s.get_optional() {
                            for (index, raw_css) in styles_vec.0.iter().enumerate() {
                                style_requests.push((
                                    ng_analyze::StyleTransformRequest {
                                        containing_file: component_module_id.clone(),
                                        class_name: class_name.clone(),
                                        index: index as u32,
                                        origin: ng_analyze::StyleOrigin::Component,
                                        resource_path: None,
                                        data: raw_css.clone(),
                                    },
                                    comp_data.styles_span,
                                ));
                            }
                        }
                    }
                    for (index, raw_css) in parsed_template.styles.iter().enumerate() {
                        style_requests.push((
                            ng_analyze::StyleTransformRequest {
                                containing_file: template_style_owner.clone(),
                                class_name: class_name.clone(),
                                index: index as u32,
                                origin: ng_analyze::StyleOrigin::Template,
                                resource_path: None,
                                data: raw_css.clone(),
                            },
                            template_diag_span,
                        ));
                    }

                    if !style_requests.is_empty() {
                        let spans: Vec<Option<oxc_span::Span>> =
                            style_requests.iter().map(|(_, span)| *span).collect();
                        let results = futures::future::join_all(
                            style_requests
                                .into_iter()
                                .map(|(req, _)| host.transform_style(req)),
                        )
                        .await;
                        for (span, outcome) in spans.into_iter().zip(results) {
                            match outcome {
                                Ok(transformed) => {
                                    final_styles.push(transformed.code);
                                }
                                Err(err) => {
                                    diagnostics.push(crate::diagnostics::make_diagnostic(
                                        crate::diagnostics::ErrorCode::ComponentResourceNotFound,
                                        format!("Failed to transform stylesheet: {}", err.message),
                                        &abs_file_str,
                                        span,
                                    ));
                                }
                            }
                        }
                    }

                    // The styles `ɵsetClassMetadata` (and partial `ɵɵngDeclareComponent`) record
                    // (`allStyles`), before shimming.
                    let all_styles = final_styles.clone();

                    let wire_component = wire_class
                        .component
                        .as_ref()
                        .ok_or_else(|| format!("{class_name} has no wire component metadata"))?;
                    let component_deps =
                        crate::component_dependencies::resolve_component_dependencies(
                            &crate::component_dependencies::ComponentDependencyContext {
                                component: wire_component,
                                class: wire_class,
                                class_name: &class_name,
                                template_nodes: &template_nodes,
                                source_text,
                                signal_debug_names: &signal_debug_names,
                                guards: &wire_class.later_declaration_references,
                                is_local_compilation,
                                is_partial: is_partial_compilation,
                                emit_declaration_only: options.emit_declaration_only,
                                is_remote_scoped: chunk_context
                                    .is_remote_scoped(&wire.file_path, &class_name),
                                only_explicit_defer_dependency_imports: options
                                    .only_explicit_defer_dependency_imports,
                                use_poisoned_data: options.enable_template_type_checker
                                    || options.type_checking.enable_template_type_checker
                                        == Some(true)
                                    || options.type_checking.compile_poisoned_components
                                        == Some(true),
                                enable_hmr: options.enable_hmr,
                                file_explicitly_deferred_names: &file_explicitly_deferred_names,
                            },
                            &imports_by_binding,
                            &mut deferred_import_state,
                            &mut imports,
                            &mut crate::diagnostics::DiagnosticSink {
                                file_path: &abs_file_str,
                                diagnostics: &mut diagnostics,
                            },
                        );

                    let uses_inheritance = class_data.uses_inheritance;
                    factory_generated = true;

                    per_component_deferred_deps = component_deps.per_component_deferred_deps;
                    // `@Component` is recorded with its external resources inlined.
                    let has_style_field =
                        wire_component.style_urls.is_some() || wire_component.styles.is_some();
                    let has_template_url = wire_component.template_url.is_some();
                    decorators_to_emit.push(crate::metadata::DecoratorToEmit {
                        decorator_name: wire_component
                            .decorator_name
                            .clone()
                            .unwrap_or_else(|| "Component".to_string()),
                        args_span: wire_component.args_span,
                        preserved_decorator_properties: wire_component
                            .preserved_decorator_properties
                            .clone(),
                        resource_override: (has_style_field || has_template_url).then(|| {
                            crate::metadata::ResourceOverride {
                                inline_styles: all_styles.clone(),
                                inline_template: has_template_url
                                    .then(|| wire_component.template.clone().unwrap_or_default()),
                                strip_style_fields: has_style_field,
                            }
                        }),
                    });

                    if is_partial_compilation {
                        let partial_host = crate::host_bindings::extract_partial_host_metadata(
                            &comp_data.directive,
                            source_text,
                            &mut HostBindingDiagnosticsContext {
                                file_path: &abs_file_str,
                                diagnostics: &mut diagnostics,
                            },
                        )?;
                        let (partial_content_queries, partial_view_queries) =
                            crate::partial::extract_partial_queries(
                                &comp_data.directive.fields,
                                source_text,
                            );
                        let factory = compile_factory(
                            crate::factory::FactoryTarget::Component,
                            &deps,
                            &mut imports,
                        );
                        let factory_member = crate::factory::compile_factory_field(
                            &factory,
                            options.is_closure_compiler_enabled,
                        );
                        let host_directives = convert_host_directives(
                            wire_component.host_directives.as_deref(),
                            &mut imports,
                        );
                        let decl_class_type = crate::factory::type_with_parameters(
                            &OutputExpr::variable(class_name.clone()),
                            type_argument_count,
                        );
                        let is_inline = comp_data.template_url.is_none();
                        let inline_template_literal_expr = is_direct_inline_template(comp_data)
                            .then_some(comp_data.template_span)
                            .flatten()
                            .and_then(|s| source_text.get(s.start as usize..s.end as usize));
                        let template_content = wire_component.template.as_deref().unwrap_or("");
                        let template_source_span = if let Some(url) = &comp_data.template_url {
                            let file = ng_template_parser::parse_util::ParseSourceFile::new(
                                template_content.to_string(),
                                url.resolved_path.clone(),
                            );
                            ng_template_pipeline::output::SourceSpan::new(
                                ng_template_parser::parse_util::ParseSourceSpan::new(
                                    ng_template_parser::parse_util::ParseLocation::new(
                                        file.clone(),
                                        0,
                                        0,
                                        0,
                                    ),
                                    ng_template_parser::parse_util::ParseLocation::new(
                                        file,
                                        template_content.len(),
                                        0,
                                        0,
                                    ),
                                ),
                            )
                        } else if inline_template_literal_expr.is_some() {
                            if let Some(span) = comp_data.template_span {
                                let file = ng_template_parser::parse_util::ParseSourceFile::new(
                                    source_text.to_string(),
                                    file_path.to_string(),
                                );
                                ng_template_pipeline::output::SourceSpan::new(
                                    ng_template_parser::parse_util::ParseSourceSpan::new(
                                        ng_template_parser::parse_util::ParseLocation::new(
                                            file.clone(),
                                            span.start as usize,
                                            0,
                                            0,
                                        ),
                                        ng_template_parser::parse_util::ParseLocation::new(
                                            file,
                                            span.end as usize,
                                            0,
                                            0,
                                        ),
                                    ),
                                )
                            } else {
                                ng_template_pipeline::output::SourceSpan::NONE
                            }
                        } else {
                            ng_template_pipeline::output::SourceSpan::NONE
                        };
                        let raw_encapsulation = comp_data
                            .effective_encapsulation()
                            .map(|v| v as u32)
                            .unwrap_or(0);
                        let (cmp_member, cmp_mappings) =
                            crate::partial::format_declare_component_member(
                                crate::partial::PartialComponentInput {
                                    directive: crate::partial::PartialDirectiveInput {
                                        class_name: &class_name,
                                        decl_class_type: &decl_class_type,
                                        selector: Some(&selector),
                                        standalone,
                                        inputs: &inputs,
                                        outputs: &outputs,
                                        host: &partial_host,
                                        providers: providers.as_deref(),
                                        content_queries: &partial_content_queries,
                                        view_queries: &partial_view_queries,
                                        export_as: wire_component
                                            .export_as
                                            .as_deref()
                                            .unwrap_or(&[]),
                                        uses_inheritance,
                                        uses_on_changes: has_ng_on_changes,
                                        control_create: class_data.control_create.as_ref(),
                                        host_directives: &host_directives,
                                        signals,
                                    },
                                    selector: &selector,
                                    template_nodes: &template_nodes,
                                    template_content,
                                    is_inline,
                                    inline_template_literal_expr,
                                    template_source_span,
                                    ng_content_selectors: &parsed_template.ng_content_selectors,
                                    styles: &all_styles,
                                    dependencies: component_deps.partial_dependencies,
                                    view_providers: view_providers.as_deref(),
                                    animations: animations.as_deref(),
                                    change_detection: comp_data
                                        .effective_change_detection(source_text)
                                        .map(|v| v as u32),
                                    encapsulation: raw_encapsulation,
                                    preserve_whitespaces: parsed_template.preserve_whitespaces,
                                    defer_meta: &component_deps.defer_meta,
                                },
                                &mut imports,
                                options.is_closure_compiler_enabled,
                            )?;
                        class_members.push_str(&factory_member);
                        let static_field_start = class_members.len();
                        if !cmp_mappings.is_empty() {
                            class_member_mappings.extend(printed_mappings_to_edit_mappings(
                                &cmp_mappings,
                                static_field_start,
                                file_path,
                            ));
                        }
                        class_members.push_str(&cmp_member);
                        class_members.push_str(&wire_class.coercion_members);
                    } else {
                        let (content_queries, view_queries) = convert_queries_with_pool(
                            &comp_data.directive.fields,
                            source_text,
                            &mut pool,
                        );
                        let compiled_host_bindings =
                            crate::host_bindings::compile_directive_host_bindings(
                                &comp_data.directive,
                                &class_name,
                                &selector,
                                source_text,
                                &mut pool,
                                options.legacy_optional_chaining,
                                &mut HostBindingDiagnosticsContext {
                                    file_path: &abs_file_str,
                                    diagnostics: &mut diagnostics,
                                },
                            )?;

                        let mut effective_encapsulation = comp_data
                            .effective_encapsulation()
                            .map(|v| v as u32)
                            .unwrap_or(0);
                        // As `compileComponentFromMetadata` does: CSS variables are namespaced in
                        // every encapsulation mode, then the styles are shimmed for emulated
                        // encapsulation.
                        let namespaced_styles: Vec<String> = final_styles
                            .iter()
                            .map(|s| crate::shadow_css::namespace_css_variables(s))
                            .collect();
                        final_styles = if effective_encapsulation == 0 {
                            crate::shadow_css::compile_styles(
                                &namespaced_styles,
                                crate::shadow_css::CONTENT_ATTR,
                                crate::shadow_css::HOST_ATTR,
                            )
                        } else {
                            namespaced_styles
                        };
                        // Upstream drops styles that are blank once shimmed before deciding whether
                        // the component has any.
                        let has_styles = final_styles.iter().any(|s| !s.trim().is_empty())
                            || !external_styles.is_empty();
                        if !has_styles && effective_encapsulation == 0 {
                            effective_encapsulation = 2; // None
                        }

                        let fn_suffix = "Template".to_string();

                        let has_directive_dependencies = component_deps.has_directive_dependencies;

                        // ngtsc's `relativeTemplatePath`: the project-relative path of the file the
                        // template's text lives in (the `templateUrl` resource, or this file for an
                        // inline template). Parse spans locate elements in that file.
                        // https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L815-L825
                        // Source locations are attached only for a template inside the project
                        // (`attachSourceLocations` skips a `null` `relativeTemplatePath`).
                        let debug_locations = options
                            .enable_template_source_locations
                            .then(|| {
                                self.project_relative_path(
                                    comp_data
                                        .template_url
                                        .as_ref()
                                        .map_or(abs_file_str.as_str(), |url| {
                                            url.resolved_path.as_str()
                                        }),
                                )
                            })
                            .flatten()
                            .map(|relative_template_path| {
                                // A template lexed in place in this file has file offsets as spans;
                                // any other template is parsed from its resolved text.
                                let file_text = if is_direct_inline_template(comp_data) {
                                    source_text.to_string()
                                } else {
                                    template_parse_source.clone()
                                };
                                ng_template_pipeline::DebugLocationSource {
                                    relative_template_path,
                                    file_text,
                                }
                            });

                        let debug_locations_for_hmr = (hmr_update_target
                            == Some(class_name.as_str()))
                        .then(|| debug_locations.clone())
                        .flatten();
                        let template_res = compile_component_template(
                            comp_data,
                            &class_name,
                            &template_nodes,
                            source_text,
                            &mut pool,
                            &fn_suffix,
                            options,
                            has_directive_dependencies,
                            component_deps.defer_meta.clone(),
                            &relative_context_file_path,
                            preserve_whitespaces,
                            debug_locations,
                        )?;
                        pool.statements.extend(
                            template_res
                                .embedded_views
                                .iter()
                                .cloned()
                                .map(crate::hmr::embedded_view_to_stmt),
                        );

                        let factory = compile_factory(
                            crate::factory::FactoryTarget::Component,
                            &deps,
                            &mut imports,
                        );
                        let factory_member = crate::factory::compile_factory_field(
                            &factory,
                            options.is_closure_compiler_enabled,
                        );
                        // `ɵcmp` prints after `ɵfac`, so a host directive the file does not bind
                        // takes its namespace import after the factory's.
                        let host_directives = convert_host_directives(
                            wire_component.host_directives.as_deref(),
                            &mut imports,
                        );
                        // The template and the definition print `@angular/core` references through
                        // the file's alias for it (`ExpressionPrinter`).
                        let core = imports.get_or_create_namespace("@angular/core");
                        let host_fields = crate::host_bindings::format_host_binding_fields(
                            &core,
                            &compiled_host_bindings,
                        )?;
                        let template_stmts_code = format_template_statements_with_mappings(
                            &core,
                            &template_res.template_fn,
                        )?;

                        let change_detection = crate::component::change_detection_field(
                            comp_data.effective_change_detection(source_text),
                            comp_data
                                .change_detection_span
                                .and_then(|s| source_text.get(s.start as usize..s.end as usize)),
                            is_local_compilation,
                        );

                        let queries_type = crate::component::format_queries_type(&content_queries);
                        // The analyzer's ready-to-splice coercion members
                        // (`classMeta.coercionMembers`), whose transform types it resolves through
                        // the evaluator.
                        let accept_types = wire_class.coercion_members.clone();

                        // Styles are constant-pool literals (upstream `getConstLiteral`), requested
                        // after the template and host bindings are compiled, as
                        // `compileComponentFromMetadata` does. Blank styles are dropped.
                        let style_literals: Vec<ng_template_pipeline::output::ConstLiteral> =
                            final_styles
                                .iter()
                                .filter(|s| !s.trim().is_empty())
                                .map(|s| {
                                    pool.get_const_literal(
                                        OutputExpr::single_quote_string(s.clone()),
                                        false,
                                    )
                                })
                                .collect();
                        let definition =
                            crate::component::format_component_definition_with_mappings(
                                &core,
                                &class_name,
                                &selector,
                                wire_component.export_as.as_deref().unwrap_or(&[]),
                                standalone,
                                signals,
                                &content_queries,
                                &view_queries,
                                &template_res,
                                &inputs,
                                &outputs,
                                component_deps.dependencies.as_ref(),
                                &template_stmts_code.text,
                                &template_stmts_code.mappings,
                                &host_fields,
                                &host_directives,
                                providers.as_deref(),
                                view_providers.as_deref(),
                                uses_inheritance,
                                has_ng_on_changes,
                                class_data.control_create.as_ref(),
                                &external_styles,
                                Some(effective_encapsulation),
                                animations.as_deref(),
                                change_detection.as_deref(),
                            );
                        // `createComponentType`: `typeWithParameters(meta.type.type,
                        // meta.typeArgumentCount)`, one `any` per class type parameter.
                        let cmp_type = crate::component::compile_component_declaration_type(
                            &core,
                            &crate::factory::type_with_parameters(
                                &OutputExpr::variable(class_name.clone()),
                                type_argument_count,
                            ),
                            &selector,
                            wire_component.export_as.as_deref().unwrap_or(&[]),
                            standalone,
                            &inputs,
                            &outputs,
                            &queries_type,
                            template_res.ng_content_selectors_raw.as_deref(),
                            &host_directives,
                            signals,
                        );

                        // Defer resolving `styles` until after all classes in the file have pooled
                        // their literals, matching `src/processor.ts` (which compiles all classes
                        // before printing them) so a style shared by a later component prints as
                        // its constant on the first component too.
                        let (styles_field, definition_for_hmr) = if style_literals.is_empty() {
                            let def = format!("{}{}", definition.head, definition.tail);
                            (String::new(), def)
                        } else {
                            let placeholder =
                                format!("/*__NGRSC_PENDING_STYLES_{}__*/", pending_styles.len());
                            let resolved_now =
                                crate::component::format_styles_field(&style_literals, &pool);
                            let def_for_hmr =
                                format!("{}{}{}", definition.head, resolved_now, definition.tail);
                            class_pending_style = Some((placeholder.clone(), style_literals));
                            (placeholder, def_for_hmr)
                        };
                        let definition_head_mappings = definition.head_mappings;
                        let definition =
                            format!("{}{}{}", definition.head, styles_field, definition.tail);
                        class_members.push_str(&factory_member);
                        let static_field_start = class_members.len();
                        let static_field = crate::module::create_static_field(
                            "ɵcmp",
                            &definition,
                            Some(&cmp_type),
                            true,
                            options.is_closure_compiler_enabled,
                        );
                        if !definition_head_mappings.is_empty() {
                            if let Some(def_offset) = static_field.find(&definition) {
                                class_member_mappings.extend(printed_mappings_to_edit_mappings(
                                    &definition_head_mappings,
                                    static_field_start + def_offset,
                                    file_path,
                                ));
                            }
                        }
                        class_members.push_str(&static_field);
                        class_members.push_str(&accept_types);

                        if options.enable_hmr {
                            hmr_component = Some(crate::hmr::HmrComponentCompilation {
                                definition: definition_for_hmr,
                                factory: factory.expression,
                                defer: component_deps.defer_meta,
                            });
                            if hmr_update_target == Some(class_name.as_str()) {
                                hmr_update_inputs = Some(HmrComponentUpdateInputs {
                                    comp_data,
                                    wire_component,
                                    selector,
                                    standalone,
                                    signals,
                                    preserve_whitespaces,
                                    has_ng_on_changes,
                                    inputs,
                                    outputs,
                                    providers,
                                    view_providers,
                                    animations,
                                    template_nodes,
                                    final_styles,
                                    external_styles,
                                    effective_encapsulation,
                                    fn_suffix,
                                    debug_locations: debug_locations_for_hmr,
                                    change_detection,
                                });
                            }
                        }
                    }
                }
                // Cyclic component in partial mode: NG3003 is reported and ɵcmp/ɵfac are suppressed.
                DecoratorData::Component(_) => {}
                DecoratorData::Directive(dir_data) => {
                    let wire_directive = wire_class.directive.as_ref().ok_or_else(|| {
                        "Directive class without wire directive metadata".to_string()
                    })?;
                    for hd in wire_directive.host_directives.iter().flatten() {
                        if let Some(alias) = &hd.directive.local_alias {
                            deferred_import_state
                                .eagerly_bound_names
                                .insert(crate::module::root_binding_name(alias).to_string());
                        }
                    }
                    decorators_to_emit.push(crate::metadata::DecoratorToEmit {
                        decorator_name: wire_directive
                            .decorator_name
                            .clone()
                            .unwrap_or_else(|| "Directive".to_string()),
                        args_span: wire_directive.args_span,
                        preserved_decorator_properties: None,
                        resource_override: None,
                    });
                    factory_generated = true;
                    if is_partial_compilation {
                        let selector = dir_data.effective_selector();
                        let inputs = convert_inputs_with_source(
                            &dir_data.fields,
                            Some(source_text),
                            &wire_class.later_declaration_references,
                            &signal_debug_names,
                        );
                        let outputs = convert_outputs(&dir_data.fields);
                        let (partial_content_queries, partial_view_queries) =
                            crate::partial::extract_partial_queries(&dir_data.fields, source_text);
                        let partial_host = crate::host_bindings::extract_partial_host_metadata(
                            dir_data,
                            source_text,
                            &mut HostBindingDiagnosticsContext {
                                file_path: &abs_file_str,
                                diagnostics: &mut diagnostics,
                            },
                        )?;
                        let providers = dir_data.providers_span.map(|span| {
                            crate::module::slice_guarded_with(
                                source_text,
                                &ng_analyze::SpanMetadata::from_byte_span(span),
                                &wire_class.later_declaration_references,
                                options
                                    .is_closure_compiler_enabled
                                    .then_some(wire_class.decorator_function_spans.as_deref())
                                    .flatten(),
                                &signal_debug_names,
                            )
                        });
                        class_members.push_str(&compile_factory_field(
                            crate::factory::FactoryTarget::Directive,
                            &deps,
                            &mut imports,
                        ));
                        let host_directives = convert_host_directives(
                            wire_directive.host_directives.as_deref(),
                            &mut imports,
                        );
                        let decl_class_type = crate::factory::type_with_parameters(
                            &OutputExpr::variable(class_name.clone()),
                            type_argument_count,
                        );
                        class_members.push_str(&crate::partial::format_declare_directive_member(
                            &crate::partial::PartialDirectiveInput {
                                class_name: &class_name,
                                decl_class_type: &decl_class_type,
                                selector: selector.as_deref(),
                                standalone: dir_data.standalone,
                                inputs: &inputs,
                                outputs: &outputs,
                                host: &partial_host,
                                providers: providers.as_deref(),
                                content_queries: &partial_content_queries,
                                view_queries: &partial_view_queries,
                                export_as: wire_directive.export_as.as_deref().unwrap_or(&[]),
                                uses_inheritance: class_data.uses_inheritance,
                                uses_on_changes: class_data.uses_on_changes,
                                control_create: class_data.control_create.as_ref(),
                                host_directives: &host_directives,
                                signals: false,
                            },
                            &mut imports,
                            options.is_closure_compiler_enabled,
                        ));
                        class_members.push_str(&wire_class.coercion_members);
                    } else {
                        let dir = convert_directive(
                            class_data,
                            dir_data,
                            wire_class,
                            wire_directive,
                            &mut imports,
                            options.is_closure_compiler_enabled,
                            source_text,
                            &signal_debug_names,
                            &mut pool,
                            options.legacy_optional_chaining,
                            &mut HostBindingDiagnosticsContext {
                                file_path: &abs_file_str,
                                diagnostics: &mut diagnostics,
                            },
                        )?;
                        class_members.push_str(&compile_factory_field(
                            crate::factory::FactoryTarget::Directive,
                            &deps,
                            &mut imports,
                        ));
                        class_members.push_str(&crate::directive::format_directive_member(
                            &imports.get_or_create_namespace("@angular/core"),
                            &dir,
                            options.is_closure_compiler_enabled,
                        ));
                        class_members.push_str(&wire_class.coercion_members);
                    }
                }
                DecoratorData::Pipe(pipe_data) => {
                    let wire_pipe = wire_class
                        .pipe
                        .as_ref()
                        .ok_or_else(|| "Pipe class without wire pipe metadata".to_string())?;
                    decorators_to_emit.push(crate::metadata::DecoratorToEmit {
                        decorator_name: wire_pipe
                            .decorator_name
                            .clone()
                            .unwrap_or_else(|| "Pipe".to_string()),
                        args_span: wire_pipe.args_span,
                        preserved_decorator_properties: None,
                        resource_override: None,
                    });
                    factory_generated = true;
                    let pipe = convert_pipe(class_data, pipe_data, wire_pipe);
                    let decl_type = pipe.decl_class_type();
                    class_members.push_str(&compile_factory_field(
                        crate::factory::FactoryTarget::Pipe,
                        &deps,
                        &mut imports,
                    ));
                    if is_partial_compilation {
                        class_members.push_str(&crate::partial::format_declare_pipe_member(
                            &pipe.class_name,
                            &decl_type,
                            &pipe.pipe_name,
                            wire_pipe.name.as_deref(),
                            pipe.pure,
                            pipe.standalone,
                            &mut imports,
                            options.is_closure_compiler_enabled,
                        ));
                    } else {
                        class_members.push_str(&crate::pipe::format_pipe_member(
                            &imports.get_or_create_namespace("@angular/core"),
                            &pipe.class_name,
                            &decl_type,
                            &pipe.pipe_name,
                            wire_pipe.name.as_deref(),
                            pipe.pure,
                            pipe.standalone,
                            options.is_closure_compiler_enabled,
                        ));
                    }
                }
                DecoratorData::NgModule(_) => {
                    let wire_module = wire_class.ng_module.as_ref().ok_or_else(|| {
                        "NgModule class without wire NgModule metadata".to_string()
                    })?;
                    // Declaration-only emission records no `@NgModule` for `ɵsetClassMetadata`.
                    if !options.emit_declaration_only {
                        decorators_to_emit.push(crate::metadata::DecoratorToEmit {
                            decorator_name: wire_module
                                .decorator_name
                                .clone()
                                .unwrap_or_else(|| "NgModule".to_string()),
                            args_span: wire_module.args_span,
                            preserved_decorator_properties: None,
                            resource_override: None,
                        });
                    }
                    factory_generated = true;
                    let module = convert_ng_module(class_data, source_text);
                    let factory_member = compile_factory_field(
                        crate::factory::FactoryTarget::NgModule,
                        &deps,
                        &mut imports,
                    );
                    let compiled = crate::module::compile_ng_module_def(
                        &module.class_name,
                        wire_module,
                        crate::module::NgModuleCompileOptions {
                            optimize: !local_compilation,
                            emit_declaration_only: options.emit_declaration_only,
                            only_publish_public_typings_for_ng_modules: options
                                .only_publish_public_typings_for_ng_modules,
                            linker_jit_mode: false,
                            support_jit_mode: options.support_jit_mode,
                            is_closure_compiler_enabled: options.is_closure_compiler_enabled,
                            is_partial: is_partial_compilation,
                        },
                        &wire.classes,
                        wire_class,
                        source_text,
                        &signal_debug_names,
                        &mut crate::remote_scoping::scope_targets(
                            chunk_context,
                            wire_class,
                            wire_module,
                            &wire.file_path,
                        ),
                        &mut imports,
                        &mut crate::diagnostics::DiagnosticSink {
                            file_path: &abs_file_str,
                            diagnostics: &mut diagnostics,
                        },
                    );
                    ng_module_members.push_str(&factory_member);
                    ng_module_members.push_str(&compiled.compiled_mod);
                    ng_module_members.push_str(&compiled.compiled_inj);
                    // The NgModule side-effect statements (`ɵɵsetNgModuleScope`,
                    // `ɵɵregisterNgModuleType`) follow the class and its `ɵsetClassMetadata`.
                    ng_module_statements = compiled.statements;
                }
                // Compiled below from the wire metadata, which also carries the weak `@Injectable`
                // and `@Service` decorators accompanying a primary one.
                DecoratorData::Injectable(_) | DecoratorData::Service(_) => {}
            }

            if let Some(wire_injectable) = &wire_class.injectable {
                decorators_to_emit.push(crate::metadata::DecoratorToEmit {
                    decorator_name: wire_injectable
                        .decorator_name
                        .clone()
                        .unwrap_or_else(|| "Injectable".to_string()),
                    args_span: wire_injectable.args_span,
                    preserved_decorator_properties: None,
                    resource_override: None,
                });
                // `ɵfac`, unless another decorator already generated it.
                if !factory_generated {
                    class_members.push_str(&compile_factory_field(
                        crate::factory::FactoryTarget::Injectable,
                        &deps,
                        &mut imports,
                    ));
                }
                let inj_data = injectable_data(&class_data.decorator)
                    .ok_or_else(|| "Injectable class without injectable data".to_string())?;
                if is_partial_compilation {
                    class_members.push_str(&crate::partial::format_declare_injectable_member(
                        &class_name,
                        inj_data,
                        source_text,
                        &wire_class.later_declaration_references,
                        &signal_debug_names,
                        &mut imports,
                        options.is_closure_compiler_enabled,
                    ));
                } else {
                    let inj = convert_injectable(
                        class_data,
                        inj_data,
                        source_text,
                        &wire_class.later_declaration_references,
                        &signal_debug_names,
                    );
                    class_members.push_str(&crate::injectable::format_injectable_prov_member(
                        &imports.get_or_create_namespace("@angular/core"),
                        &inj,
                        options.is_closure_compiler_enabled,
                    ));
                }
            }

            if !ng_module_members.is_empty() {
                class_members.push_str(&ng_module_members);
            }

            if let Some(wire_service) = &wire_class.service {
                decorators_to_emit.push(crate::metadata::DecoratorToEmit {
                    decorator_name: wire_service
                        .decorator_name
                        .clone()
                        .unwrap_or_else(|| "Service".to_string()),
                    args_span: wire_service.args_span,
                    preserved_decorator_properties: None,
                    resource_override: None,
                });
                // Services don't allow constructor DI, so their factory has no dependencies.
                class_members.push_str(&compile_factory_field(
                    crate::factory::FactoryTarget::Service,
                    &crate::factory::R3FactoryDeps::Valid(Vec::new()),
                    &mut imports,
                ));
                let srv_data = service_data(&class_data.decorator)
                    .ok_or_else(|| "Service class without service data".to_string())?;
                if is_partial_compilation {
                    class_members.push_str(&crate::partial::format_declare_service_member(
                        &class_name,
                        srv_data,
                        source_text,
                        &wire_class.later_declaration_references,
                        &signal_debug_names,
                        &mut imports,
                        options.is_closure_compiler_enabled,
                    ));
                } else {
                    let srv = convert_service(
                        class_data,
                        srv_data,
                        source_text,
                        &wire_class.later_declaration_references,
                        &signal_debug_names,
                    );
                    class_members.push_str(&crate::injectable::format_injectable_prov_member(
                        &imports.get_or_create_namespace("@angular/core"),
                        &srv,
                        options.is_closure_compiler_enabled,
                    ));
                }
            }

            // `supportTestBed: false` drops the metadata TestBed reads.
            let mut class_metadata_stmt: Option<OutputExpr> = None;
            if !decorators_to_emit.is_empty() && options.support_test_bed != Some(false) {
                let metadata_expr = if is_partial_compilation {
                    crate::partial::build_declare_class_metadata(
                        &class_name,
                        &decorators_to_emit,
                        wire_class,
                        source_text,
                        &signal_debug_names,
                        &per_component_deferred_deps,
                        &mut imports,
                        options.is_closure_compiler_enabled,
                        options.compliance_mode,
                    )?
                } else {
                    crate::metadata::build_set_class_metadata(
                        &class_name,
                        &decorators_to_emit,
                        wire_class,
                        source_text,
                        &signal_debug_names,
                        &per_component_deferred_deps,
                        &mut imports,
                        options.is_closure_compiler_enabled,
                        options.compliance_mode,
                    )?
                };
                let emit_outside_class = is_partial_compilation
                    || options.compliance_mode
                    || wire_class.has_non_angular_class_decorators;
                let metadata = crate::metadata::print_set_class_metadata(
                    metadata_expr.clone(),
                    emit_outside_class,
                );
                class_metadata_stmt = Some(metadata_expr);
                if emit_outside_class {
                    // After the class: TypeScript lowers its other decorators to
                    // `C = __decorate([...], C)` after the body, which may replace the class.
                    edits.push(SourceEdit {
                        start: class_after_pos,
                        end: class_after_pos,
                        replacement: format!("\n{metadata}"),
                        mappings: Vec::new(),
                    });
                } else {
                    class_members.push_str(&metadata);
                }
                for param in wire_class.constructor_params.iter().flatten() {
                    if !param.is_type_only {
                        if let Some(type_name) = &param.type_name {
                            let root_name = crate::module::root_binding_name(type_name);
                            if !per_component_deferred_deps
                                .iter()
                                .any(|d| d.symbol_name == root_name)
                            {
                                deferred_import_state
                                    .eagerly_bound_names
                                    .insert(root_name.to_string());
                            }
                        }
                    }
                }
            }

            if !class_members.is_empty() {
                // The definitions are printed through `i0`, which marks `@angular/core` used as the
                // TS printer does when it prints them.
                imports.get_or_create_namespace("@angular/core");
                let needs_leading_newline = source_text[..class_body_insert_pos]
                    .trim_end()
                    .ends_with('{');
                let edit_index = edits.len();
                let leading_newline_len = if needs_leading_newline { 1 } else { 0 };
                for m in &mut class_member_mappings {
                    m.offset += leading_newline_len;
                }
                edits.push(SourceEdit {
                    start: class_body_insert_pos,
                    end: class_body_insert_pos,
                    replacement: format!(
                        "{}{}",
                        if needs_leading_newline { "\n" } else { "" },
                        class_members
                    ),
                    mappings: class_member_mappings,
                });
                if let Some((placeholder, style_literals)) = class_pending_style {
                    pending_styles.push((edit_index, placeholder, style_literals));
                }
            }

            let mut debug_info_stmt: Option<OutputExpr> = None;
            if wire_class.component.is_some() && !is_partial_compilation {
                let debug_info_expr = crate::metadata::build_set_class_debug_info(
                    &class_name,
                    debug_info_path.as_deref(),
                    source_text,
                    wire_class
                        .name_span
                        .map_or(wire_class.span.start, |span| span.start)
                        as usize,
                    options.forbid_orphan_components,
                    &mut imports,
                );
                let debug_info_call = ng_template_pipeline::output::stmt_to_js_single_quotes(
                    &debug_info_expr.clone().to_stmt(),
                )
                .trim_end()
                .to_string();
                debug_info_stmt = Some(debug_info_expr);
                edits.push(SourceEdit {
                    start: class_after_pos,
                    end: class_after_pos,
                    replacement: format!("\n{}", debug_info_call),
                    mappings: Vec::new(),
                });
            }

            if let Some(hmr_component) = hmr_component {
                // `getHmrFilePath`: the project-relative path, else the file's own.
                let hmr_file_path = debug_info_path.as_deref().unwrap_or(&abs_file_str);
                let hmr_meta = crate::hmr::extract_hmr_metadata(
                    &crate::hmr::HmrMetadataOptions {
                        class_name: &class_name,
                        file_path: hmr_file_path,
                        top_level_references: wire_class
                            .top_level_references
                            .as_deref()
                            .unwrap_or_default(),
                        top_level_value_bindings: wire
                            .top_level_value_bindings
                            .as_deref()
                            .unwrap_or_default(),
                        compiled: crate::hmr::HmrCompiledOutput {
                            definition: &hmr_component.definition,
                            factory: &hmr_component.factory,
                            defer_block_metadata: &hmr_component.defer,
                            class_metadata: class_metadata_stmt.as_ref(),
                            debug_info: debug_info_stmt.as_ref(),
                        },
                    },
                    &imports,
                )?;
                // ngtsc appends the initializer to the `ɵcmp` statements, after
                // `ɵsetClassMetadata` and `ɵsetClassDebugInfo`.
                // https://github.com/angular/angular/blob/e3ac727/packages/compiler-cli/src/ngtsc/annotations/common/src/util.ts#L427-L439
                if hmr_update_target == Some(class_name.as_str()) {
                    let update_module = match (hmr_meta, hmr_update_inputs) {
                        (Some(hmr_meta), Some(update_inputs)) => {
                            Some(compile_hmr_update_module(HmrUpdateModuleContext {
                                class_name: &class_name,
                                class_data,
                                wire_class,
                                source_text,
                                abs_file_str: &abs_file_str,
                                relative_context_file_path: &relative_context_file_path,
                                debug_info_path: debug_info_path.as_deref(),
                                emit_types,
                                signal_debug_names: &signal_debug_names,
                                deps: &deps,
                                type_argument_count,
                                decorators_to_emit: &decorators_to_emit,
                                imports_by_binding: &imports_by_binding,
                                file_explicitly_deferred_names: &file_explicitly_deferred_names,
                                is_local_compilation,
                                is_remote_scoped: chunk_context
                                    .is_remote_scoped(&wire.file_path, &class_name),
                                options,
                                hmr_meta: &hmr_meta,
                                inputs: update_inputs,
                            })?)
                        }
                        _ => None,
                    };
                    return Ok(CompileInternalOutput::HmrUpdate(update_module));
                }
                if let Some(hmr_meta) = hmr_meta {
                    let initializer =
                        crate::hmr::compile_hmr_initializer(&hmr_meta, &mut imports, emit_types);
                    let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
                        .with_single_quotes(true)
                        .with_types(emit_types);
                    printer.print_stmt(&initializer.to_stmt());
                    edits.push(SourceEdit {
                        start: class_after_pos,
                        end: class_after_pos,
                        replacement: format!("\n{}", printer.finish().trim_end()),
                        mappings: Vec::new(),
                    });
                }
            }

            // Emitted after `ɵsetClassMetadata`, matching the reference order.
            if !ng_module_statements.is_empty() {
                edits.push(SourceEdit {
                    start: class_after_pos,
                    end: class_after_pos,
                    replacement: format!("\n{}\n", ng_module_statements),
                    mappings: Vec::new(),
                });
            }
        }

        // The target class was not a component (or had errors / no HMR metadata); nothing to update.
        if hmr_update_target.is_some() {
            return Ok(CompileInternalOutput::HmrUpdate(None));
        }

        // Resolve deferred component `styles` fields against the completed constant pool.
        for (edit_index, placeholder, style_literals) in pending_styles {
            let styles_field = crate::component::format_styles_field(&style_literals, &pool);
            if let Some(pos) = edits[edit_index].replacement.find(&placeholder) {
                let old_len = placeholder.len();
                let new_len = styles_field.len();
                edits[edit_index]
                    .replacement
                    .replace_range(pos..pos + old_len, &styles_field);
                for m in &mut edits[edit_index].mappings {
                    if m.offset >= pos + old_len {
                        m.offset = m.offset - old_len + new_len;
                    }
                }
            }
        }

        // `processFile` after its class loop: fold in the eagerly needed `imports` entries, then
        // elide the import declarations only `@defer` blocks need (`removeDeferredImports`).
        deferred_import_state.finish();
        report_eagerly_imported_deferred_dependencies(
            &mut diagnostics,
            &abs_file_str,
            &wire.imports,
            &wire.classes,
            &deferred_import_state.deferred_only_names,
            &deferred_import_state.eagerly_referenced_names,
        );
        let (removal_edits, removed_decls) = if options.enable_hmr {
            (Vec::new(), Vec::new())
        } else {
            crate::defer::remove_deferred_imports(
                source_text,
                &wire.imports,
                &deferred_import_state.deferred_only_names,
                &deferred_import_state.eagerly_bound_names,
            )
        };
        edits.extend(removal_edits);
        // The removed declarations (`removedDecls`), by their spans.
        all_removed_import_spans.extend(
            removed_decls.iter().map(|&index| {
                Span::new(wire.imports[index].span.start, wire.imports[index].span.end)
            }),
        );

        // `insertSignalDebugNames`: give each signal-creating call the analyzer found its implicit
        // `debugName`, appended where the analyzer says. The TS pipeline appends them to its
        // `MagicString` before any removal, so one inside a removed range (a decorator argument
        // re-emitted elsewhere, where `sliceGuarded` splices it in) goes with that range:
        // `appendLeft(p)` attaches to the chunk ending at `p`, which `remove(start, end)` clears
        // for `start < p <= end`.
        let removed_ranges: Vec<(usize, usize)> = edits
            .iter()
            .filter(|edit| edit.start < edit.end && edit.replacement.is_empty())
            .map(|edit| (edit.start, edit.end))
            .collect();
        for insertion in &signal_debug_names {
            let position = insertion.position as usize;
            if removed_ranges
                .iter()
                .any(|&(start, end)| start < position && position <= end)
            {
                continue;
            }
            edits.push(SourceEdit {
                start: insertion.position as usize,
                end: insertion.position as usize,
                replacement: insertion.text.clone(),
                mappings: Vec::new(),
            });
        }

        let mut all_pool_stmts = std::mem::take(&mut pool.statements);
        resolve_deferred_pool_imports(&mut all_pool_stmts, &mut imports);
        let mut pool_statements = String::new();
        let mut pool_mappings: Vec<PrintedMapping> = Vec::new();
        if !all_pool_stmts.is_empty() {
            let core = imports.get_or_create_namespace("@angular/core");
            let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
                .with_single_quotes(true)
                .with_core_namespace(&core);
            printer.print_stmts(&all_pool_stmts);
            let part = trim_printed_code(printer.finish_with_mappings());
            pool_statements.push('\n');
            let base = pool_statements.len();
            pool_statements.push_str(&part.text);
            for mut m in part.mappings {
                m.offset += base;
                pool_mappings.push(m);
            }
            pool_statements.push('\n');
        }

        // Hoist any `import` declarations written after a non-import statement to `importsEnd` so
        // that downstream CommonJS / Closure downleveling never emits a lexical
        // `const ... = require(...)` below a top-level statement that references it.
        // ngtsc adds no imports to a file whose classes are all `jit: true`, so the gate is a
        // compiled class (matching `processor.ts#L2111`).
        let imports_end = wire.imports_end as usize;
        let mut hoisted_imports: Vec<String> = Vec::new();
        // `import X = …` statements move too, like ngtsc's `ImportManager`, in source order.
        if !file_path.ends_with(".d.ts") && has_compiled_class {
            let mut late_imports: Vec<(&ng_analyze::SpanMetadata, &ng_analyze::SpanMetadata)> =
                wire.imports
                    .iter()
                    .filter(|decl| {
                        !all_removed_import_spans
                            .iter()
                            .any(|span| span.start == decl.span.start)
                    })
                    .map(|decl| (&decl.span, &decl.removal_span))
                    .chain(
                        wire.import_equals_declarations
                            .iter()
                            .map(|decl| (&decl.span, &decl.removal_span)),
                    )
                    .filter(|(span, _)| span.start as usize > imports_end)
                    .collect();
            late_imports.sort_by_key(|(span, _)| span.start);
            for (span, removal_span) in late_imports {
                hoisted_imports
                    .push(source_text[span.start as usize..span.end as usize].to_string());
                edits.push(SourceEdit {
                    start: removal_span.start as usize,
                    end: removal_span.end as usize,
                    replacement: String::new(),
                    mappings: Vec::new(),
                });
            }
        }

        let mut top_of_file_statements = String::new();
        let mut top_of_file_mappings: Vec<crate::source_map::EditMapping> = Vec::new();
        let mut first_top = true;
        for s in hoisted_imports
            .into_iter()
            .chain(imports.get_import_statements())
        {
            if !first_top {
                top_of_file_statements.push('\n');
            }
            first_top = false;
            top_of_file_statements.push_str(&s);
        }
        if !pool_statements.is_empty() {
            if !first_top {
                top_of_file_statements.push('\n');
            }
            let pool_base = top_of_file_statements.len();
            top_of_file_statements.push_str(&pool_statements);
            top_of_file_mappings.extend(printed_mappings_to_edit_mappings(
                &pool_mappings,
                pool_base,
                file_path,
            ));
        }
        if !top_of_file_statements.is_empty() {
            let prefix = if imports_end == 0 || source_text.as_bytes()[imports_end - 1] == b'\n' {
                ""
            } else {
                "\n"
            };
            let prefix_len = prefix.len();
            for m in &mut top_of_file_mappings {
                m.offset += prefix_len;
            }
            edits.push(SourceEdit {
                start: imports_end,
                end: imports_end,
                replacement: format!("{}{}\n", prefix, top_of_file_statements),
                mappings: top_of_file_mappings,
            });
        }

        // `processFile`'s type check blocks, generated when optimizing. Their diagnostics come with
        // UTF-16 spans.
        let mut tcb_diagnostics = Vec::new();
        let tcb = if is_local_compilation {
            None
        } else {
            if let Some(cache) = self.dep_selectors_cache {
                crate::dependency_templates::seed_cache_from_file(
                    cache,
                    wire.file_id,
                    source_text,
                    &wire.classes,
                    &tcb_templates,
                );
            }
            generate_file_tcb_async(
                self.analyzer,
                &abs_file_str,
                wire.file_id,
                source_text,
                &wire.classes,
                &tcb_templates,
                &wire.namespace_alias_conflicts,
                options,
                self.dep_selectors_cache,
                &mut tcb_diagnostics,
            )
            .await
        };

        let result = apply_edits(source_text, &mut edits);

        let mut output =
            TransformOutput::new(result, analyzer_diagnostics, diagnostics, &diagnostic_texts);
        if let Some(cycle_diags) = chunk_context.cycle_diagnostics.get(&wire.file_path) {
            output.diagnostics.extend(
                cycle_diags
                    .iter()
                    .cloned()
                    .map(crate::diagnostics::with_error_guide),
            );
        }
        output.diagnostics.extend(
            tcb_diagnostics
                .into_iter()
                .map(crate::diagnostics::with_error_guide),
        );
        output.tcb = tcb;
        output.edits = edits;
        output.referenced_style_files = referenced_style_files;
        output.has_unresolved_style_links = has_unresolved_style_links;
        Ok(CompileInternalOutput::Full(output))
    }
}

enum CompileInternalOutput {
    Full(TransformOutput),
    HmrUpdate(Option<String>),
}

struct HmrComponentUpdateInputs<'a> {
    comp_data: &'a ng_analyze::analyzer::class_data::ComponentData,
    wire_component: &'a ng_analyze::ComponentMetadata,
    selector: String,
    standalone: bool,
    signals: bool,
    preserve_whitespaces: bool,
    has_ng_on_changes: bool,
    inputs: Vec<crate::component::ComponentInputInfo>,
    outputs: Vec<crate::component::ComponentOutputInfo>,
    providers: Option<String>,
    view_providers: Option<String>,
    animations: Option<String>,
    template_nodes: Vec<ng_template_parser::r3_ast::Node>,
    final_styles: Vec<String>,
    external_styles: Vec<String>,
    effective_encapsulation: u32,
    fn_suffix: String,
    debug_locations: Option<ng_template_pipeline::DebugLocationSource>,
    change_detection: Option<String>,
}

struct HmrUpdateModuleContext<'a> {
    class_name: &'a str,
    class_data: &'a ng_analyze::analyzer::ClassData,
    wire_class: &'a ng_analyze::ClassMetadata,
    source_text: &'a str,
    abs_file_str: &'a str,
    relative_context_file_path: &'a str,
    debug_info_path: Option<&'a str>,
    emit_types: bool,
    signal_debug_names: &'a [crate::module::SourceInsertion],
    deps: &'a crate::factory::R3FactoryDeps,
    type_argument_count: usize,
    decorators_to_emit: &'a [crate::metadata::DecoratorToEmit],
    imports_by_binding: &'a crate::defer::ImportsByBinding<'a>,
    file_explicitly_deferred_names: &'a HashSet<String>,
    is_local_compilation: bool,
    is_remote_scoped: bool,
    options: &'a TransformOptions,
    hmr_meta: &'a crate::hmr::R3HmrMetadata,
    inputs: HmrComponentUpdateInputs<'a>,
}

#[allow(clippy::too_many_arguments)]
fn compile_component_template(
    comp_data: &ng_analyze::analyzer::class_data::ComponentData,
    class_name: &str,
    template_nodes: &[ng_template_parser::r3_ast::Node],
    source_text: &str,
    pool: &mut ng_template_pipeline::output::ConstantPool,
    fn_suffix: &str,
    options: &TransformOptions,
    has_directive_dependencies: bool,
    defer_meta: ng_template_pipeline::DeferMetadata,
    relative_context_file_path: &str,
    preserve_whitespaces: bool,
    debug_locations: Option<ng_template_pipeline::DebugLocationSource>,
) -> Result<ng_template_pipeline::TemplateCompilationResult, String> {
    if let Some(ref fi) = comp_data.foreign_imports {
        if !fi.is_empty() {
            let foreign_const_exprs: Vec<OutputExpr> = fi
                .iter()
                .map(|s| {
                    let raw_expr = source_text
                        .get(s.span.start as usize..s.span.end as usize)
                        .map(|v| v.trim().to_string())
                        .unwrap_or_else(|| s.name.clone());
                    OutputExpr::wrapped(raw_expr)
                })
                .collect();
            let foreign_component_names: Vec<String> = fi.iter().map(|s| s.name.clone()).collect();
            return ng_template_pipeline::compile_component_template_full_with_foreign(
                class_name,
                template_nodes,
                pool,
                fn_suffix,
                options.legacy_optional_chaining,
                has_directive_dependencies,
                defer_meta,
                foreign_component_names,
                foreign_const_exprs,
                Some(relative_context_file_path),
                debug_locations,
            );
        }
    }
    ng_template_pipeline::compile_component_template_full_with_defer_deps_and_i18n(
        class_name,
        template_nodes,
        pool,
        fn_suffix,
        options.legacy_optional_chaining,
        has_directive_dependencies,
        defer_meta,
        Some(relative_context_file_path),
        options.i18n_use_external_ids.unwrap_or(true),
        preserve_whitespaces,
        options.enable_i18n_legacy_message_id_format,
        debug_locations,
    )
}

/// Port of `compileHmrUpdateModule` (`src/processor.ts`): recompiles the target component with a
/// fresh per-component constant pool and an `ImportManager` bound to `hmr_meta`'s `ɵhmr*`
/// namespace parameters, then formats `export default function <ClassName>_UpdateMetadata(...)`.
fn compile_hmr_update_module(ctx: HmrUpdateModuleContext<'_>) -> Result<String, String> {
    let options = ctx.options;
    let inputs = ctx.inputs;
    let mut hmr_pool = ConstantPool::with_closure_compiler(options.is_closure_compiler_enabled);
    let mut hmr_imports = crate::import_manager::ImportManager::new();
    for dep in &ctx.hmr_meta.namespace_dependencies {
        hmr_imports.add_namespace_import(&dep.module_name, &dep.assigned_name);
    }

    let (content_queries, view_queries) = convert_queries_with_pool(
        &inputs.comp_data.directive.fields,
        ctx.source_text,
        &mut hmr_pool,
    );
    let mut discarded_diagnostics = Vec::new();
    let compiled_host_bindings = crate::host_bindings::compile_directive_host_bindings(
        &inputs.comp_data.directive,
        ctx.class_name,
        &inputs.selector,
        ctx.source_text,
        &mut hmr_pool,
        options.legacy_optional_chaining,
        &mut HostBindingDiagnosticsContext {
            file_path: ctx.abs_file_str,
            diagnostics: &mut discarded_diagnostics,
        },
    )?;

    let mut discarded_defer_state = crate::component_dependencies::DeferredImportState::default();
    let component_deps = crate::component_dependencies::resolve_component_dependencies(
        &crate::component_dependencies::ComponentDependencyContext {
            component: inputs.wire_component,
            class: ctx.wire_class,
            class_name: ctx.class_name,
            template_nodes: &inputs.template_nodes,
            source_text: ctx.source_text,
            signal_debug_names: ctx.signal_debug_names,
            guards: &ctx.wire_class.later_declaration_references,
            is_local_compilation: ctx.is_local_compilation,
            is_partial: false,
            emit_declaration_only: options.emit_declaration_only,
            is_remote_scoped: ctx.is_remote_scoped,
            only_explicit_defer_dependency_imports: options.only_explicit_defer_dependency_imports,
            use_poisoned_data: options.enable_template_type_checker
                || options.type_checking.compile_poisoned_components == Some(true),
            enable_hmr: options.enable_hmr,
            file_explicitly_deferred_names: ctx.file_explicitly_deferred_names,
        },
        ctx.imports_by_binding,
        &mut discarded_defer_state,
        &mut hmr_imports,
        &mut crate::diagnostics::DiagnosticSink {
            file_path: ctx.abs_file_str,
            diagnostics: &mut discarded_diagnostics,
        },
    );

    let template_res = compile_component_template(
        inputs.comp_data,
        ctx.class_name,
        &inputs.template_nodes,
        ctx.source_text,
        &mut hmr_pool,
        &inputs.fn_suffix,
        options,
        component_deps.has_directive_dependencies,
        component_deps.defer_meta,
        ctx.relative_context_file_path,
        inputs.preserve_whitespaces,
        inputs.debug_locations,
    )?;

    let factory = crate::factory::compile_factory_function(
        &crate::factory::R3ConstructorFactoryMetadata {
            name: ctx.class_name,
            type_expr: OutputExpr::variable(ctx.class_name),
            type_argument_count: ctx.type_argument_count,
            deps: ctx.deps,
            target: crate::factory::FactoryTarget::Component,
        },
        &mut hmr_imports,
    );
    let host_directives = convert_host_directives(
        inputs.wire_component.host_directives.as_deref(),
        &mut hmr_imports,
    );
    let hmr_core = hmr_imports.get_or_create_namespace("@angular/core");
    let host_fields =
        crate::host_bindings::format_host_binding_fields(&hmr_core, &compiled_host_bindings)?;
    let template_stmts_code = format_template_statements(&hmr_core, &template_res.template_fn)?;

    let style_literals: Vec<ng_template_pipeline::output::ConstLiteral> = inputs
        .final_styles
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| hmr_pool.get_const_literal(OutputExpr::single_quote_string(s.clone()), false))
        .collect();
    let def_parts = crate::component::format_component_definition(
        &hmr_core,
        ctx.class_name,
        &inputs.selector,
        inputs.wire_component.export_as.as_deref().unwrap_or(&[]),
        inputs.standalone,
        inputs.signals,
        &content_queries,
        &view_queries,
        &template_res,
        &inputs.inputs,
        &inputs.outputs,
        component_deps.dependencies.as_ref(),
        &template_stmts_code,
        &host_fields,
        &host_directives,
        inputs.providers.as_deref(),
        inputs.view_providers.as_deref(),
        ctx.class_data.uses_inheritance,
        inputs.has_ng_on_changes,
        ctx.class_data.control_create.as_ref(),
        &inputs.external_styles,
        Some(inputs.effective_encapsulation),
        inputs.animations.as_deref(),
        inputs.change_detection.as_deref(),
    );
    let styles_field = crate::component::format_styles_field(&style_literals, &hmr_pool);
    let definition = format!("{}{}{}", def_parts.head, styles_field, def_parts.tail);

    // The update callback replaces `ɵsetClassMetadata` outright, so it never defers dependencies.
    let class_metadata =
        if !ctx.decorators_to_emit.is_empty() && options.support_test_bed != Some(false) {
            Some(crate::metadata::build_set_class_metadata(
                ctx.class_name,
                ctx.decorators_to_emit,
                ctx.wire_class,
                ctx.source_text,
                ctx.signal_debug_names,
                &[],
                &mut hmr_imports,
                options.is_closure_compiler_enabled,
                options.compliance_mode,
            )?)
        } else {
            None
        };
    let debug_info = crate::metadata::build_set_class_debug_info(
        ctx.class_name,
        ctx.debug_info_path,
        ctx.source_text,
        ctx.wire_class
            .name_span
            .map_or(ctx.wire_class.span.start, |span| span.start) as usize,
        options.forbid_orphan_components,
        &mut hmr_imports,
    );

    let mut constant_statements = std::mem::take(&mut hmr_pool.statements);
    resolve_deferred_pool_imports(&mut constant_statements, &mut hmr_imports);
    constant_statements.extend(
        template_res
            .embedded_views
            .into_iter()
            .map(crate::hmr::embedded_view_to_stmt),
    );

    let mut cmp_statements = Vec::new();
    if let Some(class_metadata) = class_metadata {
        cmp_statements.push(class_metadata.to_stmt());
    }
    cmp_statements.push(debug_info.to_stmt());

    Ok(crate::hmr::get_hmr_update_declaration(
        vec![
            crate::hmr::HmrUpdateDefinition {
                name: "ɵfac".to_string(),
                initializer: Some(factory.expression),
                statements: Vec::new(),
            },
            crate::hmr::HmrUpdateDefinition {
                name: "ɵcmp".to_string(),
                initializer: Some(OutputExpr::wrapped(definition)),
                statements: cmp_statements,
            },
        ],
        constant_statements,
        ctx.hmr_meta,
        &hmr_core,
        ctx.emit_types,
    ))
}

/// Sorts `edits` by `(start, end)` and splices them into `source_text`.
fn apply_edits(source_text: &str, edits: &mut [SourceEdit]) -> String {
    edits.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| a.end.cmp(&b.end)));
    let mut result = String::with_capacity(source_text.len() + 1024);
    let mut cursor = 0;

    for edit in edits.iter() {
        if edit.start > cursor {
            result.push_str(&source_text[cursor..edit.start]);
        }
        result.push_str(&edit.replacement);
        cursor = edit.end.max(cursor);
    }

    if cursor < source_text.len() {
        result.push_str(&source_text[cursor..]);
    }
    result
}

/// A component's parsed template, as the type check block reads it.
pub(crate) struct TcbTemplate {
    pub(crate) nodes: Vec<ng_template_parser::r3_ast::Node>,
    pub(crate) ng_content_selectors: Vec<String>,
    pub(crate) preserve_whitespaces: bool,
    /// The text the template was parsed from, unless it was lexed in place in the component's
    /// file (see `TcbTargetInput::template_source`).
    pub(crate) source: Option<String>,
}

/// The type check blocks of a file: `processFile`'s `buildTcbTargets`, `prepareTcbTargets`,
/// `generateTcbCode` and `combineTcbContent`, reporting the generator's diagnostics, with UTF-16
/// spans, into `diagnostics`.
#[allow(clippy::too_many_arguments)]
async fn generate_file_tcb_async(
    analyzer: &ng_analyze::Analyzer,
    file_path: &str,
    file_id: ng_analyze::FileId,
    content: &str,
    classes: &[ng_analyze::ClassMetadata],
    tcb_templates: &HashMap<u32, TcbTemplate>,
    namespace_alias_conflicts: &[String],
    options: &TransformOptions,
    dep_selectors_cache: Option<&crate::dependency_templates::DependencySelectorsCache>,
    diagnostics: &mut Vec<ng_analyze::NgDiagnostic>,
) -> Option<TcbFileOutput> {
    use crate::typecheck::tcb;

    let mut tcb_config = options.tcb_config_override.clone().unwrap_or_else(|| {
        tcb::build_type_checking_config(
            &options.type_checking,
            options.enable_template_type_checker,
        )
    });
    tcb_config.disabled_extended_diagnostics = !option_diagnostics(options).is_empty();
    let resolved_declarations =
        crate::dependency_templates::resolve_ng_content_selectors_async(
            analyzer,
            file_path,
            file_id,
            content,
            classes,
            tcb_templates,
            options,
            tcb_config.use_poisoned_data,
            dep_selectors_cache,
        )
        .await;
    let tcb_targets = build_tcb_targets(
        classes,
        tcb_templates,
        &resolved_declarations,
        options,
        &tcb_config,
    );
    let prepared =
        tcb::prepare_tcb_targets(file_path, &tcb_targets, content, &tcb_config, classes)?;
    let tcb_result = tcb::generate_tcb_code(
        file_path,
        &prepared,
        &tcb_config,
        content,
        Some(namespace_alias_conflicts),
    )?;
    let code = tcb::combine_tcb_content(&tcb_result, file_path, content, classes);
    let content_offsets = ng_analyze::utils::Utf8ToUtf16::new(content);

    for diag in &tcb_result.diagnostics {
        let component = prepared
            .targets
            .iter()
            .find(|target| target.type_check_id == diag.type_check_id)
            .and_then(|target| target.comp.class_meta.component.as_ref());

        let span = |start: usize, end: usize| oxc_span::Span::new(start as u32, end as u32);
        // `generateTcbCode` reports UTF-16 spans, so the component's spans (an indirect template's
        // `template` expression, an external template's `templateUrl`) are converted to match.
        diagnostics.push(with_template_diagnostic_location(
            component,
            file_path,
            TemplateDiagnostic {
                category: if diag.category
                    == ng_typecheck::oob::OutOfBandDiagnosticCategory::Warning
                {
                    0
                } else {
                    1
                },
                code: diag.code.unwrap_or(8000),
                message_text: diag.message.clone(),
                source_file_path: diag.source_file_path.clone(),
                span: Some(span(diag.start, diag.end)),
                related_information: diag
                    .related_information
                    .iter()
                    .map(|rel| TemplateRelatedInformation {
                        message_text: rel.message.clone(),
                        source_file_path: rel.source_file_path.clone(),
                        span: span(rel.start, rel.end),
                    })
                    .collect(),
            },
            |mut component_span| {
                if let Some(mut converter) = content_offsets.converter() {
                    converter.convert_span(&mut component_span);
                }
                component_span
            },
        ));
    }

    let convert_utf16_span = |span: Option<&ng_analyze::SpanMetadata>| -> Option<(u32, u32)> {
        let span = span?;
        let mut oxc_span = oxc_span::Span::new(span.start, span.end);
        if let Some(mut converter) = content_offsets.converter() {
            converter.convert_span(&mut oxc_span);
        }
        Some((oxc_span.start, oxc_span.end))
    };
    let template_targets = prepared
        .targets
        .iter()
        .filter_map(|target| {
            let comp = target.comp.class_meta.component.as_ref()?;
            let class_name = comp.class_name.clone()?;
            Some(TcbTemplateTarget {
                type_check_id: target.type_check_id.clone(),
                class_name,
                template_url_resolved_path: comp
                    .template_url
                    .as_ref()
                    .map(|url| url.resolved_path.clone()),
                template_url_span: convert_utf16_span(comp.template_url_span.as_ref()),
                template: comp.template.clone(),
                has_inline_template_content_span: comp.template_content_span.is_some(),
                template_span: convert_utf16_span(comp.template_span.as_ref()),
            })
        })
        .collect();

    Some(TcbFileOutput {
        code,
        diagnostics: tcb_result.diagnostics,
        template_targets,
    })
}

/// `buildTcbTargets` (`src/processor.ts`).
pub(crate) fn build_tcb_targets<'t>(
    classes: &'t [ng_analyze::ClassMetadata],
    tcb_templates: &'t HashMap<u32, TcbTemplate>,
    resolved_declarations: &'t HashMap<u32, Vec<ng_analyze::DeclarationMetadata>>,
    options: &TransformOptions,
    tcb_config: &crate::typecheck::tcb::NgpTypeCheckingConfig,
) -> Vec<crate::typecheck::tcb::TcbTargetInput<'t>> {
    use crate::typecheck::tcb::{
        build_pipe_registry, metadata_to_declaration, parse_schemas, DeclarationSourceMetadata,
        TcbTargetInput,
    };

    let mut tcb_targets = Vec::new();

    for cls in classes {
        let Some(class_name) = &cls.class_name else {
            continue;
        };

        if let Some(component) = &cls.component {
            // `buildTcbTargets`: a component whose analysis failed is not type-checked unless
            // `usePoisonedData` asks for it.
            if component.is_jit || (component.is_poisoned && !tcb_config.use_poisoned_data) {
                continue;
            }
            let Some(parsed) = tcb_templates.get(&cls.span.start) else {
                continue;
            };

            let parsed_schemas = parse_schemas(component);

            let selectorless_enabled = options.enable_selectorless
                && crate::typecheck::selectorless::analyze_template_for_selectorless(&parsed.nodes)
                    .is_selectorless;

            let declarations = resolved_declarations
                .get(&cls.span.start)
                .map(Vec::as_slice)
                .or(component.resolved_declarations.as_deref())
                .unwrap_or_default();
            // 9. Collect component for TCB generation (optimize mode only)
            tcb_targets.push(TcbTargetInput {
                class_meta: cls,
                class_name: class_name.clone(),
                template_nodes: &parsed.nodes,
                template_source: parsed.source.as_deref(),
                declarations,
                enable_selectorless: options.enable_selectorless,
                selectorless_enabled,
                foreign_imports: component.foreign_imports.as_deref(),
                own_declaration: metadata_to_declaration(
                    DeclarationSourceMetadata::Component(component),
                    cls,
                    "component",
                    Some(&parsed.ng_content_selectors),
                ),
                host_properties: if tcb_config.type_check_host_bindings {
                    &component.host_properties
                } else {
                    &[]
                },
                host_bindings: if tcb_config.type_check_host_bindings {
                    &cls.host_bindings
                } else {
                    &[]
                },
                host_listeners: if tcb_config.type_check_host_bindings {
                    &cls.host_listeners
                } else {
                    &[]
                },
                is_standalone: component.standalone,
                preserve_whitespaces: Some(parsed.preserve_whitespaces),
                schemas: parsed_schemas,
                type_parameters: cls.type_parameters.as_deref(),
                pipe_registry: Some(build_pipe_registry(declarations)),
            });
        } else if let Some(directive) = &cls.directive {
            if directive.is_jit || !tcb_config.type_check_host_bindings {
                continue;
            }
            let has_host_bindings = !directive.host_properties.is_empty()
                || !cls.host_bindings.is_empty()
                || !cls.host_listeners.is_empty();

            if has_host_bindings {
                tcb_targets.push(TcbTargetInput {
                    class_meta: cls,
                    class_name: class_name.clone(),
                    template_nodes: &[],
                    template_source: None,
                    declarations: &[],
                    own_declaration: metadata_to_declaration(
                        DeclarationSourceMetadata::Directive(directive),
                        cls,
                        "directive",
                        None,
                    ),
                    host_properties: &directive.host_properties,
                    host_bindings: &cls.host_bindings,
                    host_listeners: &cls.host_listeners,
                    is_standalone: directive.standalone,
                    preserve_whitespaces: None,
                    schemas: Vec::new(),
                    type_parameters: cls.type_parameters.as_deref(),
                    pipe_registry: None,
                    enable_selectorless: false,
                    selectorless_enabled: false,
                    foreign_imports: None,
                });
            }
        }
    }

    tcb_targets
}

/// The `@Injectable` data of a class: its primary decorator, or the weak one accompanying it.
fn injectable_data(
    decorator: &DecoratorData,
) -> Option<&ng_analyze::analyzer::class_data::InjectableData> {
    match decorator {
        DecoratorData::Injectable(data) => Some(data),
        DecoratorData::Component(data) => data.directive.injectable.as_ref(),
        DecoratorData::Directive(data) => data.injectable.as_ref(),
        DecoratorData::Pipe(data) => data.injectable.as_ref(),
        DecoratorData::NgModule(data) => data.injectable.as_ref(),
        DecoratorData::Service(_) => None,
    }
}

/// The `@Service` data of a class: its primary decorator, or the weak one accompanying it.
fn service_data(
    decorator: &DecoratorData,
) -> Option<&ng_analyze::analyzer::class_data::ServiceData> {
    match decorator {
        DecoratorData::Service(data) => Some(data),
        DecoratorData::Component(data) => data.directive.service.as_ref(),
        DecoratorData::Directive(data) => data.service.as_ref(),
        DecoratorData::Pipe(data) => data.service.as_ref(),
        DecoratorData::NgModule(data) => data.service.as_ref(),
        DecoratorData::Injectable(_) => None,
    }
}

/// The `jit: true` branch of `processFile`'s class loop (`src/processor.ts`): the
/// `static ctorParameters` and `static propDecorators` members ngtsc's
/// `downlevel_decorators_transform` would add, appended before the class's closing brace.
#[allow(clippy::too_many_arguments)]
fn emit_jit_class_members(
    class_meta: &ng_analyze::ClassMetadata,
    class_name: &str,
    source: &str,
    signal_debug_names: &[crate::module::SourceInsertion],
    file_path: &str,
    is_closure_compiler_enabled: bool,
    imports: &mut crate::import_manager::ImportManager,
    eagerly_bound_names: &mut HashSet<String>,
    edits: &mut Vec<SourceEdit>,
) -> Result<(), String> {
    // TODO: this was added to avoid invalidating the import graph since we're almost always
    // guaranteed to need a core import. Figure out if we still need it.
    imports.get_or_create_namespace("@angular/core");
    let emit_types = file_path.ends_with(".ts") || file_path.ends_with(".mts");
    let print = |expr: &OutputExpr| {
        let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
            .with_single_quotes(true)
            .with_types(emit_types);
        printer.print_expr(expr);
        printer.finish()
    };
    let insert_pos = class_meta.span.end.saturating_sub(1) as usize;
    let nocollapse = if is_closure_compiler_enabled {
        "/** @nocollapse */\n  "
    } else {
        ""
    };

    if let Some(constructor_params) = &class_meta.constructor_params {
        for param in constructor_params {
            let has_ng_decorators = param.decorators.iter().any(|d| d.is_angular);
            if let (true, false, Some(type_name)) = (
                param.has_type || has_ng_decorators,
                param.is_type_only,
                &param.type_name,
            ) {
                let local = type_name.split('.').next().unwrap_or(type_name);
                eagerly_bound_names.insert(local.to_string());
            }
        }
        let ctor_expr = crate::metadata::build_jit_ctor_parameters_expr(
            constructor_params,
            source,
            signal_debug_names,
        );
        edits.push(SourceEdit {
            start: insert_pos,
            end: insert_pos,
            // ts-ignore is necessary to suppress errors if the base class has `ctorParameters`.
            replacement: format!(
                "\n  {nocollapse}// @ts-ignore\n  static ctorParameters = {};\n",
                print(&ctor_expr)
            ),
            mappings: Vec::new(),
        });
    }

    let prop_expr = crate::metadata::build_prop_decorators_expr(
        class_meta,
        source,
        signal_debug_names,
        class_name,
        &class_meta.later_declaration_references,
        true,
        imports,
    )?;
    if let Some(prop_expr) = prop_expr {
        edits.push(SourceEdit {
            start: insert_pos,
            end: insert_pos,
            // ts-ignore is necessary to suppress errors if the base class has `propDecorators`.
            replacement: format!(
                "\n  {nocollapse}// @ts-ignore\n  static propDecorators{} = {};\n",
                if emit_types { ": any" } else { "" },
                print(&prop_expr)
            ),
            mappings: Vec::new(),
        });
    }
    Ok(())
}

/// `insertSignalDebugNames` (`src/processor.ts`): the text given to each signal-creating call the
/// analyzer found, recorded per file like `signalDebugNameInsertionsBySource`. Upstream adds a
/// `@ts-ignore`; the TS pipeline diverges with `as []` wherever it emits types.
fn signal_debug_name_insertions(
    insertions: &[ng_analyze::SignalDebugNameInsertion],
    emit_types: bool,
) -> Vec<crate::module::SourceInsertion> {
    insertions
        .iter()
        .map(|insertion| {
            let debug_name = format!(
                "{{ debugName: {} }}",
                crate::ts_escape::json_stringify(&insertion.debug_name)
            );
            let text = match insertion.kind {
                SignalDebugNameInsertionKind::Options { has_properties } => format!(
                    "...(ngDevMode ? {debug_name} : /* istanbul ignore next */ {{}}){}",
                    if has_properties { ", " } else { "" },
                ),
                SignalDebugNameInsertionKind::Arguments {
                    has_arguments,
                    prepend_undefined,
                } => {
                    let separator = if has_arguments { ", " } else { "" };
                    let dev_args = if prepend_undefined {
                        format!("undefined, {debug_name}")
                    } else {
                        debug_name
                    };
                    let spread =
                        format!("...(ngDevMode ? [{dev_args}] : /* istanbul ignore next */ [])");
                    if emit_types {
                        format!("{separator}{spread} as []")
                    } else {
                        format!("{separator}/* @ts-ignore */ {spread}")
                    }
                }
            };
            crate::module::SourceInsertion {
                position: insertion.position,
                text,
            }
        })
        .collect()
}

/// A component template parsed as `parseComponentTemplate` (`src/processor.ts`) parses it.
pub(crate) struct ParsedComponentTemplate {
    pub parsed: ng_template_parser::ParsedTemplate,
    /// The text of a template that is not lexed in place in the component's file.
    pub template_parse_source: String,
}

/// Whether a component's template is an inline literal lexed in place in its file (ngtsc's
/// `direct` template source mapping): only without a `templateUrl`, which takes precedence over
/// `template` (ngtsc's `parseTemplateDeclaration`).
pub(crate) fn is_direct_inline_template(
    comp_data: &ng_analyze::analyzer::class_data::ComponentData,
) -> bool {
    comp_data.template_url.is_none()
        && comp_data.template.is_some()
        && comp_data.template_content_span.is_some()
}

/// The template parse options `parseComponentTemplate` (`src/processor.ts`) shares between the
/// primary parse and the type-checking parse (`HybridCompiler`'s `templateParseOptions`).
pub(crate) fn template_parse_options(
    options: &TransformOptions,
) -> ng_template_parser::ParseTemplateOptions {
    ng_template_parser::ParseTemplateOptions {
        enable_i18n_legacy_message_id_format: options.enable_i18n_legacy_message_id_format,
        i18n_normalize_line_endings_in_icus: options.i18n_normalize_line_endings_in_icus,
        enable_selectorless: options.enable_selectorless,
        // ngtsc's `preserveSignificantWhitespace: this.i18nPreserveSignificantWhitespace`; the
        // type-checking parse overrides it with `true`.
        preserve_significant_whitespace: Some(
            options.i18n_preserve_significant_whitespace.unwrap_or(true),
        ),
        ..Default::default()
    }
}

/// Port of `parseComponentTemplate` (`src/processor.ts`): the primary parse a component is
/// compiled from.
pub(crate) fn parse_component_template(
    comp_data: &ng_analyze::analyzer::class_data::ComponentData,
    wire_class: &ng_analyze::ClassMetadata,
    source_text: &str,
    file_path: &str,
    options: &TransformOptions,
) -> ParsedComponentTemplate {
    // `parseComponentTemplate`: the component's own setting, else the project default
    // (`HybridCompiler`'s `templateParseOptions.preserveWhitespaces`).
    let parse_options = ng_template_parser::ParseTemplateOptions {
        preserve_whitespaces: comp_data
            .preserve_whitespaces
            .as_ref()
            .and_then(ng_analyze::evaluator::Resolved::get_optional)
            .or(options.preserve_whitespaces)
            .unwrap_or(false),
        ..template_parse_options(options)
    };
    parse_component_template_with(comp_data, wire_class, source_text, file_path, parse_options)
}

/// The `diagNodes` of `parseComponentTemplate` (`src/processor.ts`): the template parsed a second
/// time with whitespace, line endings and leading trivia preserved, as ngtsc's
/// `parseExtractedTemplate` does, so that the spans of its nodes are exact offsets into the
/// template's text. Type-checking binds against these: the primary parse collapses whitespace
/// before it parses a text node's interpolations, which moves every expression after an indented
/// line break.
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/annotations/component/src/resources.ts#L326-L347
pub(crate) fn parse_component_template_for_type_checking(
    comp_data: &ng_analyze::analyzer::class_data::ComponentData,
    wire_class: &ng_analyze::ClassMetadata,
    source_text: &str,
    file_path: &str,
    options: &TransformOptions,
) -> Vec<ng_template_parser::r3_ast::Node> {
    parse_component_template_for_indexing(comp_data, wire_class, source_text, file_path, options)
        .parsed
        .nodes
}

/// Like [`parse_component_template_for_type_checking`], returning both the span-faithful
/// [`ng_template_parser::ParsedTemplate`] (`diagNodes`) and its parse source text so the indexer
/// can convert UTF-8 byte spans into UTF-16 offsets.
pub(crate) fn parse_component_template_for_indexing(
    comp_data: &ng_analyze::analyzer::class_data::ComponentData,
    wire_class: &ng_analyze::ClassMetadata,
    source_text: &str,
    file_path: &str,
    options: &TransformOptions,
) -> ParsedComponentTemplate {
    let diag_parse_options = ng_template_parser::ParseTemplateOptions {
        preserve_whitespaces: true,
        preserve_line_endings: true,
        preserve_significant_whitespace: Some(true),
        leading_trivia_chars: Some(Vec::new()),
        ..template_parse_options(options)
    };
    parse_component_template_with(
        comp_data,
        wire_class,
        source_text,
        file_path,
        diag_parse_options,
    )
}

fn parse_component_template_with(
    comp_data: &ng_analyze::analyzer::class_data::ComponentData,
    wire_class: &ng_analyze::ClassMetadata,
    source_text: &str,
    file_path: &str,
    parse_options: ng_template_parser::ParseTemplateOptions,
) -> ParsedComponentTemplate {
    // A `template` literal is parsed out of this file's source text so its spans are offsets
    // into it. An external template, or an inline one computed by any other expression, is
    // parsed on its own: its spans are offsets into the template string (ngtsc's `external` and
    // `indirect` source mappings).
    if let (true, Some(content_span)) = (
        is_direct_inline_template(comp_data),
        comp_data.template_content_span,
    ) {
        return ParsedComponentTemplate {
            parsed: parse_direct_inline_template(
                source_text,
                file_path,
                content_span,
                parse_options,
            ),
            template_parse_source: String::new(),
        };
    }
    // The analyzer's resolved `template` (the loaded `templateUrl` resource, or the evaluated
    // expression), or an empty template when it did not resolve to a string — ngtsc's
    // `createEmptyTemplate` recovery after NG1010.
    let template = wire_class
        .component
        .as_ref()
        .and_then(|c| c.template.clone())
        .unwrap_or_default();
    let template_url = wire_class
        .component
        .as_ref()
        .and_then(|c| c.template_url.as_ref())
        .map(|u| u.resolved_path.as_str())
        .unwrap_or("");
    ParsedComponentTemplate {
        parsed: ng_template_parser::parse_template(&template, template_url, &parse_options),
        template_parse_source: template,
    }
}

/// Port of `parseDirectInlineTemplate` (`src/compiler-utils.ts`): the template literal at
/// `content_span` is lexed in place in `source_text`, with escape sequences processed
/// (`escapedString`), as ngtsc's `parseExtractedTemplate` does, so that its spans are offsets
/// into the file.
fn parse_direct_inline_template(
    source_text: &str,
    file_path: &str,
    content_span: oxc_span::Span,
    options: ng_template_parser::ParseTemplateOptions,
) -> ng_template_parser::ParsedTemplate {
    let (line, character) = offset_to_position(source_text, content_span.start as usize);
    ng_template_parser::parse_template(
        source_text,
        file_path,
        &ng_template_parser::ParseTemplateOptions {
            escaped_string: true,
            i18n_normalize_line_endings_in_icus: true,
            range: Some(ng_template_parser::ml_parser::lexer::LexerRange {
                start_pos: content_span.start as usize,
                end_pos: content_span.end as usize,
                start_line: line,
                start_col: character,
            }),
            ..options
        },
    )
}

/// Port of `offsetToPosition` (`src/tcb_util.ts`): the zero-based line (lines split on `\n`) and
/// UTF-16 column of a byte offset into `content`.
pub(crate) fn offset_to_position(content: &str, offset: usize) -> (usize, usize) {
    let prefix = &content[..offset.min(content.len())];
    let line_start = prefix.rfind('\n').map_or(0, |i| i + 1);
    let line = prefix.bytes().filter(|&b| b == b'\n').count();
    (line, prefix[line_start..].encode_utf16().count())
}

fn printed_mappings_to_edit_mappings(
    mappings: &[PrintedMapping],
    base_offset: usize,
    primary_file_path: &str,
) -> Vec<crate::source_map::EditMapping> {
    mappings
        .iter()
        .map(|m| {
            let source = if m.source == primary_file_path {
                crate::source_map::MappingSource::Original
            } else {
                crate::source_map::MappingSource::External {
                    url: m.source.clone(),
                    content: m.source_content.clone(),
                }
            };
            crate::source_map::EditMapping {
                offset: base_offset + m.offset,
                source,
                line: m.line,
                column: m.column,
            }
        })
        .collect()
}

fn trim_printed_code(printed: PrintedCode) -> PrintedCode {
    let trimmed = printed.text.trim();
    if trimmed.is_empty() {
        return PrintedCode::default();
    }
    let start = trimmed.as_ptr() as usize - printed.text.as_ptr() as usize;
    let end = start + trimmed.len();
    let mappings = printed
        .mappings
        .into_iter()
        .map(|mut m| {
            m.offset = m.offset.clamp(start, end) - start;
            m
        })
        .collect();
    PrintedCode {
        text: trimmed.to_string(),
        mappings,
    }
}

type ChainedCall<'a> = (
    &'a Vec<OutputExpr>,
    Option<&'a ng_template_parser::parse_util::ParseSourceSpan>,
);

fn unwrap_invoke_chain(expr: &OutputExpr) -> (Option<&OutputExpr>, Vec<ChainedCall<'_>>) {
    let mut current = expr;
    let mut calls = Vec::new();
    loop {
        let span = current.source_span();
        match current.unwrap_span() {
            OutputExpr::InvokeFunctionExpr { fn_expr, args, .. } => {
                calls.push((args, span));
                current = fn_expr;
            }
            other => {
                calls.reverse();
                return (Some(other), calls);
            }
        }
    }
}

fn format_expr_to_js_with_consts_mapped(
    core: &str,
    expr: &OutputExpr,
    const_vars: &HashSet<String>,
    indent_level: usize,
) -> PrintedCode {
    let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
        .with_single_quotes(true)
        .with_core_namespace(core)
        .with_const_variables(const_vars.iter().map(String::as_str))
        .with_indent_level(indent_level);
    printer.print_expr(expr);
    printer.finish_with_mappings()
}

fn print_stmt_with_consts_mapped(
    core: &str,
    stmt: &OutputStmt,
    const_vars: &HashSet<String>,
    indent_level: usize,
) -> PrintedCode {
    let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
        .with_single_quotes(true)
        .with_core_namespace(core)
        .with_const_variables(const_vars.iter().map(String::as_str))
        .with_indent_level(indent_level);
    printer.print_stmt(stmt);
    printer.finish_with_mappings()
}

fn push_indented_arg_mapped(
    out: &mut String,
    mappings: &mut Vec<PrintedMapping>,
    indent: &str,
    arg: PrintedCode,
) {
    if arg.text.is_empty() {
        return;
    }
    if let Some(rest) = arg
        .text
        .trim_start_matches(' ')
        .strip_prefix("// @ts-ignore\n")
    {
        let stripped_prefix_len = arg.text.len() - rest.len();
        out.push_str(indent);
        out.push_str("// @ts-ignore\n");
        out.push_str(indent);
        let base = out.len();
        out.push_str(rest);
        out.push_str(",\n");
        for mut m in arg.mappings {
            m.offset = base + m.offset.saturating_sub(stripped_prefix_len);
            mappings.push(m);
        }
        return;
    }
    out.push_str(indent);
    let base = out.len();
    out.push_str(&arg.text);
    out.push_str(",\n");
    for mut m in arg.mappings {
        m.offset += base;
        mappings.push(m);
    }
}

fn format_listener_chain(
    core: &str,
    callee_name: &str,
    calls: &[ChainedCall<'_>],
    const_vars: &HashSet<String>,
) -> PrintedCode {
    let mut out = String::new();
    let mut mappings = Vec::new();
    let mut first = true;
    let mut prev_span: Option<&ng_template_parser::parse_util::ParseSourceSpan> = None;
    for (i, (args, span)) in calls.iter().enumerate() {
        if args.len() < 2 {
            continue;
        }
        let is_last = i == calls.len() - 1;
        let event_name = format_expr_to_js_with_consts_mapped(core, &args[0], const_vars, 0).text;
        let fn_expr = args[1].unwrap_span();
        let OutputExpr::FunctionExpr {
            name, params, body, ..
        } = fn_expr
        else {
            continue;
        };
        let fn_name = name.as_deref().unwrap_or("");
        let has_event = params.iter().any(|p| p.name == "$event");
        let (fn_sig_oneline, fn_sig_multiline) = if has_event {
            (
                format!("function {}($event: any): any {{", fn_name),
                format!(
                    "function {}(\n            $event: any,\n          ): any {{",
                    fn_name
                ),
            )
        } else {
            (
                format!("function {}(): any {{", fn_name),
                format!("function {}(): any {{", fn_name),
            )
        };

        let inline_chain = if first {
            false
        } else {
            let inline_start = format!("({}, {}", event_name, fn_sig_oneline);
            let combined = format!("        }}){}", inline_start);
            combined.chars().count() <= 100
        };
        let body_indent_level = if inline_chain { 5 } else { 6 };

        let mut body_printer = ng_template_pipeline::output::OutputAstPrinter::new()
            .with_single_quotes(true)
            .with_core_namespace(core)
            .with_const_variables(const_vars.iter().map(String::as_str))
            .with_indent_level(body_indent_level);
        body_printer.print_stmts(body);
        let printed_body = body_printer.finish_with_mappings();

        if first {
            out.push_str("        ");
            if let Some(s) = span.filter(|s| !s.start.file.url.is_empty()) {
                mappings.push(location_to_printed_mapping(out.len(), &s.start));
            }
            out.push_str(&format!("{}.{}(\n", core, callee_name));
            out.push_str(&format!("          {},\n", event_name));
            let sig_full = format!("          {}", fn_sig_oneline);
            if sig_full.len() <= 100 {
                out.push_str(&sig_full);
            } else {
                out.push_str("          ");
                out.push_str(&fn_sig_multiline);
            }
            out.push('\n');
            let body_base = out.len();
            out.push_str(&printed_body.text);
            for mut m in printed_body.mappings {
                m.offset += body_base;
                mappings.push(m);
            }
            out.push_str("          },\n");
            out.push_str("        )");
            first = false;
        } else {
            if let Some(ps) = prev_span.filter(|s| !s.end.file.url.is_empty()) {
                mappings.push(location_to_printed_mapping(out.len(), &ps.end));
            }
            if inline_chain {
                out.push_str(&format!("({}, {}\n", event_name, fn_sig_oneline));
                let body_base = out.len();
                out.push_str(&printed_body.text);
                for mut m in printed_body.mappings {
                    m.offset += body_base;
                    mappings.push(m);
                }
                if is_last {
                    out.push_str("        })");
                    if let Some(s) = span.filter(|s| !s.end.file.url.is_empty()) {
                        mappings.push(location_to_printed_mapping(out.len(), &s.end));
                    }
                    out.push_str(";\n");
                } else {
                    out.push_str("        })");
                }
            } else {
                out.push_str("(\n");
                out.push_str(&format!("          {},\n", event_name));
                let sig_full = format!("          {}", fn_sig_oneline);
                if sig_full.len() <= 100 {
                    out.push_str(&sig_full);
                } else {
                    out.push_str("          ");
                    out.push_str(&fn_sig_multiline);
                }
                out.push('\n');
                let body_base = out.len();
                out.push_str(&printed_body.text);
                for mut m in printed_body.mappings {
                    m.offset += body_base;
                    mappings.push(m);
                }
                if is_last {
                    out.push_str("          },\n        )");
                    if let Some(s) = span.filter(|s| !s.end.file.url.is_empty()) {
                        mappings.push(location_to_printed_mapping(out.len(), &s.end));
                    }
                    out.push_str(";\n");
                } else {
                    out.push_str("          },\n        )");
                }
            }
        }
        prev_span = *span;
    }
    PrintedCode {
        text: out,
        mappings,
    }
}

fn format_property_chain(
    core: &str,
    callee_name: &str,
    calls: &[ChainedCall<'_>],
    const_vars: &HashSet<String>,
) -> PrintedCode {
    let mut out = String::new();
    let mut mappings = Vec::new();
    let mut cur_line = format!("        {}.{}", core, callee_name);
    let mut cur_line_mappings: Vec<PrintedMapping> = Vec::new();
    if let Some(first_span) = calls
        .first()
        .and_then(|(_, s)| *s)
        .filter(|s| !s.start.file.url.is_empty())
    {
        cur_line_mappings.push(location_to_printed_mapping(8, &first_span.start));
    }

    let mut prev_span: Option<&ng_template_parser::parse_util::ParseSourceSpan> = None;
    for (i, (args, span)) in calls.iter().enumerate() {
        if args.len() < 2 {
            continue;
        }
        let p_name = format_expr_to_js_with_consts_mapped(core, &args[0], const_vars, 5);
        let p_val = format_expr_to_js_with_consts_mapped(core, &args[1], const_vars, 5);
        let has_multiline = p_name.text.contains('\n') || p_val.text.contains('\n');
        let call_len = 4 + p_name.text.len() + p_val.text.len();

        if i > 0 {
            if let Some(ps) = prev_span.filter(|s| !s.end.file.url.is_empty()) {
                cur_line_mappings.push(location_to_printed_mapping(cur_line.len(), &ps.end));
            }
        }

        if !has_multiline && cur_line.len() + call_len <= 100 {
            cur_line.push('(');
            let name_base = cur_line.len();
            cur_line.push_str(&p_name.text);
            for mut m in p_name.mappings {
                m.offset += name_base;
                cur_line_mappings.push(m);
            }
            cur_line.push_str(", ");
            let val_base = cur_line.len();
            cur_line.push_str(&p_val.text);
            for mut m in p_val.mappings {
                m.offset += val_base;
                cur_line_mappings.push(m);
            }
            cur_line.push(')');
        } else {
            cur_line.push('(');
            let line_base = out.len();
            out.push_str(&cur_line);
            for mut m in std::mem::take(&mut cur_line_mappings) {
                m.offset += line_base;
                mappings.push(m);
            }
            out.push('\n');
            push_indented_arg_mapped(&mut out, &mut mappings, "          ", p_name);
            push_indented_arg_mapped(&mut out, &mut mappings, "          ", p_val);
            cur_line = "        )".to_string();
        }
        prev_span = *span;
    }
    if let Some(last_span) = prev_span.filter(|s| !s.end.file.url.is_empty()) {
        cur_line_mappings.push(location_to_printed_mapping(cur_line.len(), &last_span.end));
    }
    cur_line.push(';');
    let line_base = out.len();
    out.push_str(&cur_line);
    for mut m in cur_line_mappings {
        m.offset += line_base;
        mappings.push(m);
    }
    out.push('\n');
    PrintedCode {
        text: out,
        mappings,
    }
}

fn format_template_statement(
    core: &str,
    stmt: &OutputStmt,
    const_vars: &HashSet<String>,
) -> PrintedCode {
    let OutputStmt::ExpressionStmt(expr) = stmt else {
        return print_stmt_with_consts_mapped(core, stmt, const_vars, 4);
    };

    let (callee_opt, calls) = unwrap_invoke_chain(expr);
    let Some(callee) = callee_opt else {
        return print_stmt_with_consts_mapped(core, stmt, const_vars, 4);
    };

    let callee_name = match callee {
        OutputExpr::ExternalExpr { module, name } if module.as_deref() == Some(CORE_MODULE) => {
            name.as_str()
        }
        _ => "",
    };

    // The hand-laid-out chain formats only print `(name, value)` / `(name, handler)` pairs, so
    // a chain carrying any further argument (a property sanitizer, a listener's event target
    // resolver) goes through the generic printer, which prints every argument.
    let only_pairs = calls.iter().all(|(args, _)| args.len() == 2);
    match callee_name {
        "ɵɵlistener" | "ɵɵtwoWayListener" if calls.len() > 1 && only_pairs => {
            format_listener_chain(core, callee_name, &calls, const_vars)
        }
        "ɵɵproperty" | "ɵɵtwoWayProperty" if calls.len() > 1 && only_pairs => {
            format_property_chain(core, callee_name, &calls, const_vars)
        }
        _ => print_stmt_with_consts_mapped(core, stmt, const_vars, 4),
    }
}

/// Prints the body of a template (or host bindings) function, `@angular/core` references through
/// `core`, the file's alias for it.
pub(crate) fn format_template_statements(
    core: &str,
    fn_expr: &OutputExpr,
) -> Result<String, String> {
    Ok(format_template_statements_with_mappings(core, fn_expr)?.text)
}

/// Like [`format_template_statements`], also returning fine-grained source-map points.
pub(crate) fn format_template_statements_with_mappings(
    core: &str,
    fn_expr: &OutputExpr,
) -> Result<PrintedCode, String> {
    let OutputExpr::FunctionExpr { body, .. } = fn_expr else {
        return Err("Expected FunctionExpr".to_string());
    };

    let mut out = String::new();
    let mut mappings = Vec::new();
    let mut const_vars = HashSet::new();
    for stmt in body {
        match stmt {
            OutputStmt::IfStmt {
                condition,
                true_case,
                ..
            } => {
                let cond_str = condition.to_js_with_core(core);
                out.push_str(&format!("      if ({}) {{\n", cond_str));
                for s in true_case {
                    let formatted = format_template_statement(core, s, &const_vars);
                    let base = out.len();
                    out.push_str(&formatted.text);
                    for mut m in formatted.mappings {
                        m.offset += base;
                        mappings.push(m);
                    }
                    if let OutputStmt::DeclareVarStmt {
                        name,
                        modifier: ng_template_pipeline::output::VarModifier::Const,
                        ..
                    } = s
                    {
                        const_vars.insert(name.clone());
                    }
                }
                out.push_str("      }\n");
            }
            other => {
                let formatted = print_stmt_with_consts_mapped(core, other, &const_vars, 3);
                let base = out.len();
                out.push_str(&formatted.text);
                for mut m in formatted.mappings {
                    m.offset += base;
                    mappings.push(m);
                }
                if let OutputStmt::DeclareVarStmt {
                    name,
                    modifier: ng_template_pipeline::output::VarModifier::Const,
                    ..
                } = other
                {
                    const_vars.insert(name.clone());
                }
            }
        }
    }

    Ok(PrintedCode {
        text: out,
        mappings,
    })
}

/// The TS pipeline's `reportEagerlyImportedDeferredDependencies` (NG8014): an import declaring a
/// symbol listed in a component's `deferredImports` that cannot be dropped, because another of its
/// bindings (or the same one) is used eagerly. ngtsc reports this at the top of `resolve()`.
/// https://github.com/angular/angular/blob/main/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L1312-L1335
fn report_eagerly_imported_deferred_dependencies(
    diagnostics: &mut Vec<ng_analyze::NgDiagnostic>,
    file_path: &str,
    import_declarations: &[ng_analyze::ImportDeclarationMetadata],
    classes: &[ng_analyze::ClassMetadata],
    deferred_only_names: &HashSet<String>,
    eagerly_referenced_names: &HashSet<String>,
) {
    let mut deferred_names_by_class: Vec<HashSet<&str>> = Vec::new();
    let mut explicitly_deferred_names: HashSet<&str> = HashSet::new();
    for class_meta in classes {
        let Some(component) = &class_meta.component else {
            continue;
        };
        let by_block = component
            .deferred_imports_by_block
            .iter()
            .flat_map(|blocks| blocks.values().flatten());
        let mut class_names: HashSet<&str> = HashSet::new();
        for reference in component.deferred_imports.iter().flatten().chain(by_block) {
            if let Some(alias) = &reference.local_alias {
                explicitly_deferred_names.insert(alias);
                class_names.insert(alias);
            }
        }
        if !class_names.is_empty() {
            deferred_names_by_class.push(class_names);
        }
    }
    if explicitly_deferred_names.is_empty() {
        return;
    }

    for class_deferred_names in &deferred_names_by_class {
        for decl in import_declarations {
            if !decl
                .bindings
                .iter()
                .any(|binding| class_deferred_names.contains(binding.local.as_str()))
            {
                continue;
            }
            // ngtsc asks whether the declaration would survive its JavaScript emit, so a type-only
            // binding or a type-position reference does not block deferral (`value_referenced`).
            //
            // A name listed in `deferredImports` is excused by `markAsDeferrableCandidate` at
            // analysis time whether or not the compiler ends up deferring it, so it counts as a
            // deferred candidate here even when it is absent from `deferred_only_names` (which
            // only holds the names this compiler actually deferred).
            let can_defer = decl.bindings.iter().all(|binding| {
                binding.is_type
                    || ((deferred_only_names.contains(&binding.local)
                        || explicitly_deferred_names.contains(binding.local.as_str()))
                        && !eagerly_referenced_names.contains(&binding.local)
                        && !binding.value_referenced)
            });
            if can_defer {
                continue;
            }
            diagnostics.push(crate::diagnostics::make_diagnostic(
                crate::diagnostics::ErrorCode::DeferredDependencyImportedEagerly,
                "This import contains symbols that are used both inside and outside of the \
                 `@Component.deferredImports` fields in the file. This renders all these defer \
                 imports useless as this import remains and its module is eagerly loaded. To fix \
                 this, make sure that all symbols from the import are *only* used within \
                 `@Component.deferredImports` arrays and there are no other references to those \
                 symbols present in this file.",
                file_path,
                Some(oxc_span::Span::new(decl.span.start, decl.span.end)),
            ));
        }
    }
}

/// The TS pipeline's `templateDiagnosticLocation`: where a diagnostic about `span` of a
/// component's template is reported, following ngtsc's `makeTemplateDiagnostic` for each kind of
/// template source mapping: in the template file for an external template, in this file for an
/// inline literal lexed in place (`direct`, whose spans are file offsets), and at the `template`
/// expression for an inline template computed by any other expression (`indirect`).
///
/// `expression_span` re-expresses the `template` expression's span (UTF-8 byte offsets into
/// this file) in the unit of `span`.
fn template_diagnostic_location(
    component: &ng_analyze::ComponentMetadata,
    file_path: &str,
    span: oxc_span::Span,
    expression_span: impl FnOnce(oxc_span::Span) -> oxc_span::Span,
) -> (String, oxc_span::Span) {
    if let Some(url) = &component.template_url {
        return (url.resolved_path.clone(), span);
    }
    if component.template_content_span.is_some() {
        return (file_path.to_string(), span);
    }
    match component.template_span {
        // TODO(parity): for an `indirect` template ngtsc reports the diagnostic at `span` inside
        // a synthetic `<file> (<ComponentName> template)` source file holding the resolved
        // template, and points related information ("Error occurs in the template of component
        // …") at the `template` expression. `NgDiagnostic` cannot carry a synthetic file, so only
        // the expression location is reported.
        Some(expression) => (
            file_path.to_string(),
            expression_span(oxc_span::Span::new(expression.start, expression.end)),
        ),
        None => (file_path.to_string(), span),
    }
}

/// A diagnostic about a component's template, before it is located (the `diag` argument of
/// `withTemplateDiagnosticLocation`).
struct TemplateDiagnostic {
    category: u8,
    code: u32,
    message_text: String,
    /// The file `span` points into, when it is not the component's template.
    source_file_path: Option<String>,
    span: Option<oxc_span::Span>,
    related_information: Vec<TemplateRelatedInformation>,
}

/// Related information of a [`TemplateDiagnostic`].
struct TemplateRelatedInformation {
    message_text: String,
    source_file_path: Option<String>,
    span: oxc_span::Span,
}

/// The TS pipeline's `withTemplateDiagnosticLocation`: maps a template diagnostic and its related
/// information to their target template locations (see [`template_diagnostic_location`]), and
/// for external templates (`templateUrl`), appends the secondary related information entry
/// pointing to `component.templateUrlSpan` in the component's source file (mirroring ngtsc's
/// `makeTemplateDiagnostic`).
///
/// `component_span` re-expresses a span of the component's metadata (UTF-8 byte offsets into
/// `file_path`) in the unit of the diagnostic's spans.
fn with_template_diagnostic_location(
    component: Option<&ng_analyze::ComponentMetadata>,
    file_path: &str,
    diag: TemplateDiagnostic,
    component_span: impl Fn(oxc_span::Span) -> oxc_span::Span,
) -> ng_analyze::NgDiagnostic {
    let has_explicit_file = diag.source_file_path.is_some();
    let locate = |source_file_path: Option<String>, span: oxc_span::Span| match source_file_path {
        Some(source_file_path) => (source_file_path, span),
        None => match component {
            Some(component) => {
                template_diagnostic_location(component, file_path, span, &component_span)
            }
            None => (file_path.to_string(), span),
        },
    };
    let (loc_file_path, loc_span) = match diag.span {
        Some(span) => {
            let (path, span) = locate(diag.source_file_path, span);
            (path, Some(span))
        }
        None => (
            diag.source_file_path
                .unwrap_or_else(|| file_path.to_string()),
            None,
        ),
    };
    let to_span_metadata = |span: oxc_span::Span| ng_analyze::SpanMetadata {
        start: span.start,
        end: span.end,
    };

    let mut related_information: Vec<ng_analyze::NgRelatedInformation> = diag
        .related_information
        .into_iter()
        .map(|rel| {
            let (path, span) = locate(rel.source_file_path, rel.span);
            ng_analyze::NgRelatedInformation {
                file_path: path,
                span: to_span_metadata(span),
                message_text: rel.message_text,
            }
        })
        .collect();

    if let Some(component) = component.filter(|_| !has_explicit_file) {
        if let (Some(_), Some(template_url_span), Some(class_name)) = (
            &component.template_url,
            &component.template_url_span,
            &component.class_name,
        ) {
            let type_for_message = if diag.category == 0 {
                "Warning"
            } else {
                "Error"
            };
            related_information.push(ng_analyze::NgRelatedInformation {
                file_path: file_path.to_string(),
                span: to_span_metadata(component_span(oxc_span::Span::new(
                    template_url_span.start,
                    template_url_span.end,
                ))),
                message_text: format!(
                    "{type_for_message} occurs in the template of component {class_name}."
                ),
            });
        }
    }

    ng_analyze::NgDiagnostic {
        category: diag.category,
        code: diag.code,
        message_text: diag.message_text,
        file_path: Some(loc_file_path),
        span: loc_span.map(to_span_metadata),
        next: Vec::new(),
        related_information,
    }
}

/// Resolves any deferred `OutputExpr::ExternalExpr` module specifiers (prefixed with
/// [`crate::module::UNRESOLVED_MODULE_PREFIX`]) inside `ConstantPool` statements via `imports`.
/// Called right before printing the pool — after all classes in the file — so namespace aliases
/// are allocated in the exact order `processor.ts` prints them.
fn resolve_deferred_pool_imports(
    stmts: &mut [OutputStmt],
    imports: &mut crate::import_manager::ImportManager,
) {
    let mut resolver = |expr: OutputExpr, _flags: ng_template_pipeline::ir::VisitorContextFlag| {
        if let OutputExpr::ExternalExpr {
            module: Some(ref m),
            ref name,
        } = expr
        {
            if let Some(specifier) = m.strip_prefix(crate::module::UNRESOLVED_MODULE_PREFIX) {
                let ns = imports.get_or_create_namespace(specifier);
                return OutputExpr::external(Some(ns), name.clone());
            }
        }
        expr
    };
    for stmt in stmts {
        ng_template_pipeline::ir::expression::transform_expressions_in_statement(
            stmt,
            &mut resolver,
            ng_template_pipeline::ir::VisitorContextFlag::NONE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile, ParseSourceSpan};
    use ng_template_pipeline::output::{FnParam, SourceSpan};
    use std::sync::Arc;

    fn test_span(file: &Arc<ParseSourceFile>, start: usize, end: usize) -> SourceSpan {
        SourceSpan::new(ParseSourceSpan::new(
            ParseLocation::new(Arc::clone(file), start, 0, start),
            ParseLocation::new(Arc::clone(file), end, 0, end),
        ))
    }

    #[test]
    fn multiline_template_literal_in_property_and_listener_preserves_inner_indentation() {
        let file = ParseSourceFile::new("`line1\n  line2\nline3`", "test.html");
        let tpl_expr = || {
            OutputExpr::template_literal(vec!["line1\n  line2\nline3".to_string()], vec![])
                .with_span(test_span(&file, 0, 21))
        };

        // 1. Single statement inside `if (rf & 2)` (indent level 4 = 8 spaces).
        let single_prop = OutputStmt::expression(OutputExpr::call(
            OutputExpr::external(Some(CORE_MODULE.to_string()), "ɵɵproperty"),
            vec![OutputExpr::single_quote_string("a"), tpl_expr()],
        ));

        // 2. Chained `ɵɵproperty` (exercises `push_indented_arg_mapped` at indent level 5 = 10 spaces).
        let chained_prop = OutputStmt::expression(OutputExpr::call(
            OutputExpr::call(
                OutputExpr::external(Some(CORE_MODULE.to_string()), "ɵɵproperty"),
                vec![
                    OutputExpr::single_quote_string("first"),
                    OutputExpr::variable("ctx"),
                ],
            ),
            vec![OutputExpr::single_quote_string("second"), tpl_expr()],
        ));

        // 3. Chained `ɵɵlistener` (exercises both 12-space first body and 10-space inline body).
        let first_listener_fn = OutputExpr::fn_expr(
            Some("App_click_0_listener".to_string()),
            vec![],
            vec![OutputStmt::return_expr(tpl_expr())],
        );
        let second_listener_fn = OutputExpr::fn_expr(
            Some("App_blur_0_listener".to_string()),
            vec![FnParam::new("$event")],
            vec![OutputStmt::return_expr(tpl_expr())],
        );
        let chained_listener = OutputStmt::expression(OutputExpr::call(
            OutputExpr::call(
                OutputExpr::external(Some(CORE_MODULE.to_string()), "ɵɵlistener"),
                vec![OutputExpr::single_quote_string("click"), first_listener_fn],
            ),
            vec![OutputExpr::single_quote_string("blur"), second_listener_fn],
        ));

        // 4. Top-level statement outside `if` (indent level 3 = 6 spaces).
        let top_level_stmt = OutputStmt::declare_const("val", tpl_expr(), None);

        let fn_expr = OutputExpr::fn_expr(
            Some("App_Template".to_string()),
            vec![FnParam::new("rf"), FnParam::new("ctx")],
            vec![
                top_level_stmt,
                OutputStmt::if_stmt(
                    OutputExpr::variable("rf & 1"),
                    vec![chained_listener],
                    vec![],
                ),
                OutputStmt::if_stmt(
                    OutputExpr::variable("rf & 2"),
                    vec![single_prop, chained_prop],
                    vec![],
                ),
            ],
        );

        let printed =
            format_template_statements_with_mappings("i0", &fn_expr).expect("should format");
        let expected = concat!(
            "      const val = `line1\n  line2\nline3`;\n",
            "      if (rf & 1) {\n",
            "        i0.ɵɵlistener(\n",
            "          'click',\n",
            "          function App_click_0_listener(): any {\n",
            "            return `line1\n  line2\nline3`;\n",
            "          },\n",
            "        )('blur', function App_blur_0_listener($event: any): any {\n",
            "          return `line1\n  line2\nline3`;\n",
            "        });\n",
            "      }\n",
            "      if (rf & 2) {\n",
            "        i0.ɵɵproperty('a', `line1\n  line2\nline3`);\n",
            "        i0.ɵɵproperty('first', ctx)(\n",
            "          'second',\n",
            "          `line1\n  line2\nline3`,\n",
            "        );\n",
            "      }\n",
        );
        assert_eq!(printed.text, expected);

        // Every template literal start mapping (source_offset == 0) must land on an opening backtick.
        let backtick_starts: Vec<usize> = printed
            .mappings
            .iter()
            .filter(|m| m.source_offset == 0)
            .map(|m| m.offset)
            .collect();
        assert_eq!(backtick_starts.len(), 5);
        for offset in backtick_starts {
            assert!(
                printed.text[offset..].starts_with("`line1\n  line2\nline3`"),
                "mapping offset {offset} did not land on template literal: {:?}",
                &printed.text[offset..printed.text.len().min(offset + 30)]
            );
        }
    }
}
