//! Incremental compilation support: a port of `packages/compiler-cli/preprocessor/src/incremental.ts`,
//! `processed_file_cache.ts`, and the stateful incremental lifecycle of `hybrid_compiler.ts`.
//!
//! Tracks per-file semantic dependencies, external resources, remote scoping, and compiled output
//! fingerprints across incremental rebuilds so unchanged files are neither re-transformed nor
//! re-emitted, while broken builds preserve all pending changes against the last emitted baseline.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use ng_analyze::{
    AnalysisResult, ClassMetadata, CompilationChunk, DeclarationMetadata, FileInvalidation,
    FileUpdate, FileUpdateType, IdKind, ModuleFormat, NgDiagnostic, SpanMetadata,
};
use serde::Serialize;

use crate::dependency_templates::{
    is_declaration_file_path, needs_ng_content_selectors, ng_content_signature,
};
use crate::project::Project;
use crate::remote_scoping::{ChunkContext, UsedTemplateDeclarations};
use crate::source_map::{generate_map, SourceMapOptions};
use crate::transform::TcbTemplateTarget;

/// A 128-bit fingerprint of `pieces`, in order (port of `fingerprintOf` in
/// `processed_file_cache.ts`).
///
/// Not cryptographic: guards against accidental collisions between successive inputs of one file.
/// Feeds every UTF-16 code unit into two independently seeded 64-bit lanes (cyrb53-style mixing),
/// separated by unambiguous piece boundaries (`0xffff` + piece length).
pub fn fingerprint_of(pieces: &[&str]) -> String {
    let mut a1: u32 = 0xdead_beef;
    let mut a2: u32 = 0x41c6_ce57;
    let mut b1: u32 = 0x9e37_79b9;
    let mut b2: u32 = 0x85eb_ca6b;

    let mut feed = |code: u32| {
        a1 = (a1 ^ code).wrapping_mul(2_654_435_761);
        a2 = (a2 ^ code).wrapping_mul(1_597_334_677);
        b1 = (b1 ^ code).wrapping_mul(2_246_822_507);
        b2 = (b2 ^ code).wrapping_mul(3_266_489_909);
    };

    for piece in pieces {
        let mut utf16_len: u32 = 0;
        for unit in piece.encode_utf16() {
            feed(u32::from(unit));
            utf16_len = utf16_len.wrapping_add(1);
        }
        // Piece boundaries are made unambiguous by a separator and the piece's UTF-16 length.
        feed(0xffff);
        feed(utf16_len & 0xffff);
        feed(utf16_len >> 16);
    }

    let finish = |mut h1: u32, mut h2: u32| -> (u32, u32) {
        h1 = (h1 ^ (h1 >> 16)).wrapping_mul(2_246_822_507)
            ^ (h2 ^ (h2 >> 13)).wrapping_mul(3_266_489_909);
        h2 = (h2 ^ (h2 >> 16)).wrapping_mul(2_246_822_507)
            ^ (h1 ^ (h1 >> 13)).wrapping_mul(3_266_489_909);
        (h1, h2)
    };

    let (w0, w1) = finish(a1, a2);
    let (w2, w3) = finish(b1, b2);
    format!("{w0:08x}{w1:08x}{w2:08x}{w3:08x}")
}

/// Keeps each file's processed output across the builds of a session, reused only when its
/// input fingerprint is identical (port of `ProcessedFileCache` in `processed_file_cache.ts`).
#[derive(Debug, Default)]
pub struct ProcessedFileCache<T> {
    entries: HashMap<String, (String, T)>,
}

impl<T> ProcessedFileCache<T> {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    pub fn get(&self, file_path: &str, fingerprint: &str) -> Option<&T> {
        self.entries
            .get(file_path)
            .and_then(|(fp, value)| (fp == fingerprint).then_some(value))
    }

    pub fn set(&mut self, file_path: String, fingerprint: String, value: T) {
        self.entries.insert(file_path, (fingerprint, value));
    }

    pub fn delete(&mut self, file_path: &str) {
        self.entries.remove(file_path);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// A template dependency as a component's emitted output refers to it: ngtsc's `SemanticReference`
/// together with the facts its `isPublicApiAffected` compares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedDeclaration {
    /// Declaring file and class name (`filePath#ClassName`).
    pub identity: String,
    /// How the output imports the dependency (`specifier$symbol`); `None` if bound locally.
    pub import_path: Option<String>,
    /// Serialized public API; changes force dependent components to re-emit.
    pub public_api: String,
}

/// ngtsc's `ComponentSymbol`, restricted to what `isEmitAffected` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentSemantics {
    pub used_directives: Vec<UsedDeclaration>,
    pub used_pipes: Vec<UsedDeclaration>,
    pub is_remotely_scoped: bool,
    /// Key of the NgModule declaring the component, if any (`filePath#symbolId`).
    pub declaring_ng_module: Option<String>,
}

/// What one processed file contributes to the decision of which files to re-emit.
#[derive(Clone, Debug)]
pub struct FileSemantics {
    /// Direct static TS import dependencies resolved by the analyzer.
    pub dependencies: Vec<String>,
    /// External templates and stylesheets the file's components use.
    pub resources: Vec<String>,
    /// Components declared in the file, keyed by class name.
    pub components: BTreeMap<String, ComponentSemantics>,
    /// Serialized injector imports of each NgModule declared in the file, keyed by class name.
    pub ng_module_injector_imports: BTreeMap<String, String>,
    /// Fingerprint of the file's processed `.ng.ts` output, or `None` when processing failed.
    pub output: Option<String>,
}

/// Decision filter returned by [`IncrementalEmitTracker::create_emit_filter`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmitFilter {
    /// When `true`, every file in the program must be emitted (initial build or after a `.d.ts`
    /// change invalidated the baseline).
    pub emit_all: bool,
    /// Files already emitted as of the last successful emit baseline.
    pub emitted: Vec<String>,
    /// Files that must be re-emitted on this build even if previously emitted.
    pub needs_emit: Vec<String>,
}

impl EmitFilter {
    /// Returns whether `file_path` must be emitted on the current build.
    pub fn should_emit(&self, file_path: &str) -> bool {
        if self.emit_all {
            return true;
        }
        !self.emitted.iter().any(|p| p == file_path)
            || self.needs_emit.iter().any(|p| p == file_path)
    }
}

/// Decides which files an incremental build has to re-emit, mirroring ngtsc's
/// `IncrementalCompilation` and `SemanticDepGraphUpdater` (port of `IncrementalEmitTracker` in
/// `incremental.ts`).
#[derive(Debug, Default)]
pub struct IncrementalEmitTracker {
    /// Semantics of every file as last processed.
    current: BTreeMap<String, FileSemantics>,
    /// `current` as of the last successful emit; `None` until then, or after a full invalidation.
    baseline: Option<BTreeMap<String, FileSemantics>>,
    /// Files whose output is up to date as of the baseline.
    emitted: BTreeSet<String>,
    /// Source files and resources changed or deleted since the baseline.
    changed_since_baseline: HashSet<String>,
}

impl IncrementalEmitTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops the incremental emit baseline so all files are re-emitted on the next pass.
    pub fn invalidate_baseline(&mut self) {
        self.baseline = None;
        self.emitted.clear();
    }

    /// Records that `changed` or `deleted` paths were modified. A change is a change even when the
    /// content is identical, matching ngtsc.
    pub fn record_changes<F>(
        &mut self,
        changed: &[String],
        deleted: &[String],
        is_declaration_file: F,
    ) where
        F: Fn(&str) -> bool,
    {
        for path in changed {
            self.record_change(path, &is_declaration_file);
        }
        for path in deleted {
            self.record_change(path, &is_declaration_file);
            self.current.remove(path);
            self.emitted.remove(path);
        }
    }

    fn record_change<F>(&mut self, path: &str, is_declaration_file: &F)
    where
        F: Fn(&str) -> bool,
    {
        // ngtsc starts a fresh compilation whenever a declaration file changes, as the change may
        // affect anything that consumes it.
        if is_declaration_file(path) {
            self.invalidate_baseline();
        }
        self.changed_since_baseline.insert(path.to_string());
    }

    /// Records the semantics of `result` as just processed, replacing what was recorded before.
    /// `output_fingerprint` is `None` if processing failed.
    pub fn record_file(
        &mut self,
        result: &AnalysisResult,
        used_by_class: Option<&HashMap<String, UsedTemplateDeclarations>>,
        remote_scoped_classes: Option<&HashSet<String>>,
        extra_resources: Option<&[String]>,
        output_fingerprint: Option<String>,
    ) {
        let file_path = &result.file_path;
        let previous_file = self.current.get(file_path);
        let mut resources: Vec<String> =
            extra_resources.map(<[String]>::to_vec).unwrap_or_default();
        let mut components = BTreeMap::new();
        let mut ng_module_injector_imports = BTreeMap::new();

        for class_meta in &result.classes {
            if let (Some(ng_module), Some(class_name)) =
                (&class_meta.ng_module, &class_meta.class_name)
            {
                let key = serde_json::to_string(&(
                    &ng_module.injector_imports,
                    &ng_module.injector_import_raw_spans,
                ))
                .unwrap_or_default();
                ng_module_injector_imports.insert(class_name.clone(), key);
            }

            let (Some(component), Some(class_name)) =
                (&class_meta.component, &class_meta.class_name)
            else {
                continue;
            };

            if let Some(template_url) = &component.template_url {
                resources.push(template_url.resolved_path.clone());
            }
            if let Some(style_urls) = &component.style_urls {
                for style_url in style_urls {
                    resources.push(style_url.resolved_path.clone());
                }
            }

            let class_key = format!("{file_path}#{class_name}");
            let prior_component = previous_file.and_then(|f| f.components.get(class_name));
            let (used_directives, used_pipes) =
                match used_by_class.and_then(|map| map.get(&class_key)) {
                    Some(used) => (
                        used.directives
                            .iter()
                            .map(|d| to_used_declaration(d, file_path))
                            .collect(),
                        used.pipes
                            .iter()
                            .map(|d| to_used_declaration(d, file_path))
                            .collect(),
                    ),
                    None => (
                        prior_component
                            .map(|c| c.used_directives.clone())
                            .unwrap_or_default(),
                        prior_component
                            .map(|c| c.used_pipes.clone())
                            .unwrap_or_default(),
                    ),
                };

            let is_remotely_scoped =
                remote_scoped_classes.is_some_and(|set| set.contains(&class_key));
            let declaring_ng_module = component
                .declaring_ng_module
                .as_ref()
                .map(|m| format!("{}#{}", m.file_path, m.symbol_id));

            components.insert(
                class_name.clone(),
                ComponentSemantics {
                    used_directives,
                    used_pipes,
                    is_remotely_scoped,
                    declaring_ng_module,
                },
            );
        }

        self.current.insert(
            file_path.clone(),
            FileSemantics {
                dependencies: result.static_dependencies.clone(),
                resources,
                components,
                ng_module_injector_imports,
                output: output_fingerprint,
            },
        );
    }

    /// Computes the emit filter for the current build.
    pub fn create_emit_filter(&self) -> EmitFilter {
        let Some(baseline) = &self.baseline else {
            return EmitFilter {
                emit_all: true,
                emitted: Vec::new(),
                needs_emit: Vec::new(),
            };
        };
        let needs_emit = self.determine_files_to_re_emit(baseline);
        EmitFilter {
            emit_all: false,
            emitted: self.emitted.iter().cloned().collect(),
            needs_emit: needs_emit.into_iter().collect(),
        }
    }

    /// Records that the current build's output was emitted, making the current state the baseline
    /// of the next build.
    pub fn record_successful_emit<I, S>(&mut self, emitted_files: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for file_path in emitted_files {
            self.emitted.insert(file_path.into());
        }
        self.baseline = Some(self.current.clone());
        self.changed_since_baseline.clear();
    }

    fn determine_files_to_re_emit(
        &self,
        baseline: &BTreeMap<String, FileSemantics>,
    ) -> BTreeSet<String> {
        let changed = &self.changed_since_baseline;
        let mut needs_emit = BTreeSet::new();

        for (file_path, semantics) in &self.current {
            let previous = baseline.get(file_path);
            let affected = changed.contains(file_path)
                || previous.is_none_or(|prev| {
                    semantics.output != prev.output
                        || semantics
                            .dependencies
                            .iter()
                            .any(|dep| changed.contains(dep))
                        || prev.dependencies.iter().any(|dep| changed.contains(dep))
                        || semantics.resources.iter().any(|res| changed.contains(res))
                        || prev.resources.iter().any(|res| changed.contains(res))
                        || is_any_component_emit_affected(semantics, prev)
                        || is_any_ng_module_emit_affected(semantics, prev)
                });
            if affected {
                needs_emit.insert(file_path.clone());
            }
        }

        let current_scopes = remote_scopes_by_ng_module(&self.current);
        let previous_scopes = remote_scopes_by_ng_module(baseline);
        let all_ng_modules: BTreeSet<&String> = current_scopes
            .keys()
            .chain(previous_scopes.keys())
            .collect();
        for ng_module in all_ng_modules {
            if current_scopes.get(ng_module) != previous_scopes.get(ng_module) {
                needs_emit.insert(ng_module_file(ng_module).to_string());
            }
        }

        needs_emit
    }
}

fn to_used_declaration(decl: &DeclarationMetadata, consumer_path: &str) -> UsedDeclaration {
    let import_path = decl
        .r#ref
        .consumer_import
        .as_ref()
        .map(|ci| format!("{}${}", ci.specifier, ci.symbol));
    UsedDeclaration {
        identity: format!(
            "{}#{}",
            decl.file_path.as_deref().unwrap_or(consumer_path),
            decl.name
        ),
        import_path,
        public_api: public_api_of(decl),
    }
}

/// The parts of a declaration whose change requires the components using it to be re-emitted,
/// mirroring `DirectiveSymbol.isPublicApiAffected` and `PipeSymbol.isPublicApiAffected`.
///
/// Directives and components share the `"directive"` tag so turning one into the other does not
/// force dependents to re-emit, and `required`, `is_signal`, and the backing class property name
/// are excluded because they only affect type-checking.
fn public_api_of(decl: &DeclarationMetadata) -> String {
    if decl.declaration_type == "pipe" {
        return serde_json::to_string(&("pipe", &decl.pipe_name)).unwrap_or_default();
    }
    let mut inputs: Vec<&str> = Vec::new();
    let mut outputs: Vec<&str> = Vec::new();
    let fields = decl
        .flattened_fields
        .as_deref()
        .or(decl.fields.as_deref())
        .unwrap_or(&[]);
    for field in fields {
        if let Some(input) = &field.input {
            let public_name = input
                .alias
                .as_deref()
                .filter(|a| !a.is_empty())
                .unwrap_or(input.name.as_str());
            if !inputs.contains(&public_name) {
                inputs.push(public_name);
            }
        }
        if let Some(output) = &field.output {
            let public_name = output
                .alias
                .as_deref()
                .filter(|a| !a.is_empty())
                .unwrap_or(output.name.as_str());
            if !outputs.contains(&public_name) {
                outputs.push(public_name);
            }
        }
    }
    serde_json::to_string(&(
        "directive",
        &decl.selector,
        &inputs,
        &outputs,
        &decl.export_as,
    ))
    .unwrap_or_default()
}

fn is_any_component_emit_affected(semantics: &FileSemantics, previous: &FileSemantics) -> bool {
    for (class_name, component) in &semantics.components {
        let Some(prior) = previous.components.get(class_name) else {
            return true;
        };
        if component.is_remotely_scoped != prior.is_remotely_scoped
            || component.used_directives != prior.used_directives
            || component.used_pipes != prior.used_pipes
        {
            return true;
        }
    }
    false
}

fn is_any_ng_module_emit_affected(semantics: &FileSemantics, previous: &FileSemantics) -> bool {
    for (class_name, injector_imports) in &semantics.ng_module_injector_imports {
        if previous.ng_module_injector_imports.get(class_name) != Some(injector_imports) {
            return true;
        }
    }
    false
}

/// For each NgModule, the dependencies of the components it remotely scopes, keyed by component.
/// Mirrors `NgModuleSymbol.remotelyScopedComponents`: records references (`identity`,
/// `import_path`) only, not public APIs.
fn remote_scopes_by_ng_module(
    files: &BTreeMap<String, FileSemantics>,
) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut scopes: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (file_path, semantics) in files {
        for (class_name, component) in &semantics.components {
            if !component.is_remotely_scoped {
                continue;
            }
            let Some(ng_module) = &component.declaring_ng_module else {
                continue;
            };
            let dir_refs: Vec<(&str, Option<&str>)> = component
                .used_directives
                .iter()
                .map(|d| (d.identity.as_str(), d.import_path.as_deref()))
                .collect();
            let pipe_refs: Vec<(&str, Option<&str>)> = component
                .used_pipes
                .iter()
                .map(|d| (d.identity.as_str(), d.import_path.as_deref()))
                .collect();
            let serialized = serde_json::to_string(&(dir_refs, pipe_refs)).unwrap_or_default();
            scopes
                .entry(ng_module.clone())
                .or_default()
                .insert(format!("{file_path}#{class_name}"), serialized);
        }
    }
    scopes
}

fn ng_module_file(ng_module_key: &str) -> &str {
    match ng_module_key.rfind('#') {
        Some(idx) => &ng_module_key[..idx],
        None => ng_module_key,
    }
}

/// Resource metadata for a class (used by `createNgpTestCompiler` when `include_class_metadata`
/// is enabled).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassResourceInfo {
    pub class_name: String,
    pub decorated_span: SpanMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_url_resolved_path: Option<String>,
    pub style_urls: Vec<StyleUrlInfo>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleUrlInfo {
    pub resolved_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub string_literal_span: Option<SpanMetadata>,
}

/// Persistent compiled output for one file across incremental builds.
#[derive(Clone, Debug)]
pub struct CompiledFileRecord {
    pub file_path: String,
    pub code: String,
    pub source_map_json: Option<String>,
    pub tcb_code: Option<String>,
    pub template_targets: Vec<TcbTemplateTarget>,
    pub classes: Vec<ClassResourceInfo>,
    pub output_fingerprint: String,
}

/// Output of a single [`IncrementalSession::compile`] pass.
#[derive(Clone, Debug)]
pub struct IncrementalCompileResult {
    pub option_diagnostics: Vec<NgDiagnostic>,
    pub diagnostics_map: BTreeMap<String, Vec<NgDiagnostic>>,
    pub files: Vec<CompiledFileRecord>,
    pub process_errors: Vec<(String, String)>,
    pub emit_filter: EmitFilter,
}

#[derive(Clone, Debug)]
struct DiagnosticContribution {
    target: String,
    diag: NgDiagnostic,
}

/// Stateful incremental compilation session over a [`Project`], porting `HybridCompiler`'s
/// incremental lifecycle (delta analysis, cross-build output retention, diagnostic replacement,
/// resource & `<ng-content>` dependency tracking, and [`IncrementalEmitTracker`]).
pub struct IncrementalSession {
    project: Project,
    option_diagnostics: Vec<NgDiagnostic>,
    wants_source_maps: bool,
    emit_declaration_only: bool,
    include_class_metadata: bool,
    tracker: IncrementalEmitTracker,
    has_compiled: bool,
    known_formats: HashMap<String, ModuleFormat>,
    known_resources: HashSet<String>,
    known_virtual_files: HashSet<String>,
    metadata_by_file: HashMap<String, AnalysisResult>,
    last_chunk_by_file: HashMap<String, CompilationChunk>,
    template_style_urls_by_file: HashMap<String, Vec<String>>,
    unresolved_template_style_files: HashSet<String>,
    component_template_consumers: HashMap<String, HashSet<String>>,
    ng_content_signature_by_file: HashMap<String, String>,
    js_dirty_files: BTreeSet<String>,
    analysis_diagnostics_by_source: BTreeMap<String, Vec<DiagnosticContribution>>,
    processed_diagnostics_by_source: BTreeMap<String, Vec<DiagnosticContribution>>,
    current_compiled_files: BTreeMap<String, CompiledFileRecord>,
    current_process_errors: BTreeMap<String, String>,
}

impl IncrementalSession {
    pub fn new(
        project: Project,
        option_diagnostics: Vec<NgDiagnostic>,
        wants_source_maps: bool,
        emit_declaration_only: bool,
        include_class_metadata: bool,
    ) -> Self {
        Self {
            project,
            option_diagnostics,
            wants_source_maps,
            emit_declaration_only,
            include_class_metadata,
            tracker: IncrementalEmitTracker::new(),
            has_compiled: false,
            known_formats: HashMap::new(),
            known_resources: HashSet::new(),
            known_virtual_files: HashSet::new(),
            metadata_by_file: HashMap::new(),
            last_chunk_by_file: HashMap::new(),
            template_style_urls_by_file: HashMap::new(),
            unresolved_template_style_files: HashSet::new(),
            component_template_consumers: HashMap::new(),
            ng_content_signature_by_file: HashMap::new(),
            js_dirty_files: BTreeSet::new(),
            analysis_diagnostics_by_source: BTreeMap::new(),
            processed_diagnostics_by_source: BTreeMap::new(),
            current_compiled_files: BTreeMap::new(),
            current_process_errors: BTreeMap::new(),
        }
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn option_diagnostics(&self) -> &[NgDiagnostic] {
        &self.option_diagnostics
    }

    /// Returns the last analyzed metadata for every file in the session.
    pub fn metadata_by_file(&self) -> &HashMap<String, AnalysisResult> {
        &self.metadata_by_file
    }

    /// Returns the last analyzed metadata for `file_path`, if present.
    pub fn class_metadata(&self, file_path: &str) -> Option<&AnalysisResult> {
        self.metadata_by_file.get(file_path)
    }

    /// Returns the compiled record (including TCB code and template targets) for `file_path`.
    pub fn compiled_file(&self, file_path: &str) -> Option<&CompiledFileRecord> {
        self.current_compiled_files.get(file_path)
    }

    /// Returns all currently compiled file records in the session.
    pub fn compiled_files(&self) -> &BTreeMap<String, CompiledFileRecord> {
        &self.current_compiled_files
    }

    /// Returns the current merged diagnostics map keyed by target file path.
    pub fn current_diagnostics_map(&self) -> BTreeMap<String, Vec<NgDiagnostic>> {
        self.build_diagnostics_map()
    }

    /// Applies virtual file content updates (e.g. a synthesized `tsconfig.json` whose root files
    /// changed) and records them for incremental invalidation.
    pub fn update_file_content(&mut self, updates: Vec<FileUpdate>) -> Result<Vec<String>, String> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        let invalidations: Vec<(String, FileUpdateType, Option<IdKind>, Option<ModuleFormat>)> =
            updates
                .iter()
                .map(|u| {
                    (
                        u.file_path.clone(),
                        FileUpdateType::Changed,
                        u.id_kind,
                        u.format,
                    )
                })
                .collect();
        self.record_invalidations(&invalidations);
        self.project.clear_resolver_cache();
        let invalidated = self.project.analyzer().update_file_content_core(updates)?;
        self.invalidate_dep_selectors(&invalidated);
        Ok(invalidated)
    }

    /// Applies host file invalidations (created / changed / deleted files on the underlying FS)
    /// and records them for incremental emit tracking.
    pub fn invalidate_files(
        &mut self,
        updates: Vec<FileInvalidation>,
    ) -> Result<Vec<String>, String> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        let invalidations: Vec<(String, FileUpdateType, Option<IdKind>, Option<ModuleFormat>)> =
            updates
                .iter()
                .map(|u| (u.file_path.clone(), u.update_type, u.id_kind, None))
                .collect();
        self.record_invalidations(&invalidations);
        self.project.clear_resolver_cache();
        let invalidated = self.project.analyzer().invalidate_files_core(updates)?;
        self.invalidate_dep_selectors(&invalidated);
        Ok(invalidated)
    }

    /// Replaces the session's entry points (useful for bundler hosts driving dynamic entry graphs)
    /// and returns any invalidated paths.
    pub fn set_entry_points(
        &mut self,
        entry_points: Vec<ng_analyze::ModuleRef>,
    ) -> Result<Vec<String>, String> {
        let invalidated = self
            .project
            .analyzer()
            .set_entry_points_refs_core(entry_points)?;
        self.invalidate_dep_selectors(&invalidated);
        Ok(invalidated)
    }

    /// Clears resolution caches across the host and analyzer and returns any invalidated paths.
    pub fn clear_resolution_cache(&mut self) -> Result<Vec<String>, String> {
        self.project.clear_resolver_cache();
        let invalidated = self.project.analyzer().clear_resolution_cache_core()?;
        self.invalidate_dep_selectors(&invalidated);
        Ok(invalidated)
    }

    /// Returns components that reference the given template or stylesheet resource (useful for
    /// Vite/bundler watch & HMR invalidation).
    pub fn get_ts_file_for_template(
        &self,
        template_ref: ng_analyze::ModuleRef,
    ) -> Option<Vec<ng_analyze::TemplateUsage>> {
        self.project
            .analyzer()
            .get_ts_file_for_template_ref_core(template_ref)
    }

    /// Runs an initial (full) or incremental (delta) compilation pass, compiling only dirty
    /// chunks on rebuilds while returning the complete current state of all compiled files,
    /// diagnostics, and the incremental emit filter.
    pub fn compile(&mut self) -> Result<IncrementalCompileResult, String> {
        let use_delta = self.has_compiled;
        let chunks = if use_delta {
            self.project.delta_chunks()?
        } else {
            self.js_dirty_files.clear();
            self.current_compiled_files.clear();
            self.current_process_errors.clear();
            self.project.chunks()?
        };

        let mut processed_in_pass: HashSet<String> = HashSet::new();

        futures::executor::block_on(self.process_chunks_async(chunks, &mut processed_in_pass));

        // Drain files dirtied by cross-file `<ng-content>` signature changes or template-linked
        // stylesheet edits that were not already re-processed by the analyzer's delta pass.
        if use_delta {
            while !self.js_dirty_files.is_empty() {
                let mut refreshed_chunks = Vec::new();
                while let Some(dirty_file) = self.js_dirty_files.pop_first() {
                    if processed_in_pass.contains(&dirty_file) {
                        continue;
                    }
                    if let Some(refreshed_chunk) = self.build_refreshed_chunk(&dirty_file) {
                        refreshed_chunks.push(refreshed_chunk);
                    }
                }
                if refreshed_chunks.is_empty() {
                    break;
                }
                futures::executor::block_on(
                    self.process_chunks_async(refreshed_chunks, &mut processed_in_pass),
                );
            }
        }

        self.has_compiled = true;
        Ok(self.build_compile_result())
    }

    /// Asynchronous counterpart to [`Self::compile`], compatible with [`ng_analyze::BatchingHost`].
    ///
    /// Suspends cleanly across host waves (`resolve`, `resolveResource`, `load`, and
    /// `transformStyle`) and prepares/compiles all chunks concurrently so inline style transforms
    /// and template resource loads across standalone components coalesce into a single host wave.
    pub async fn compile_async(&mut self) -> Result<IncrementalCompileResult, String> {
        let use_delta = self.has_compiled;
        let chunks = if use_delta {
            self.project.delta_chunks_async().await?
        } else {
            self.js_dirty_files.clear();
            self.current_compiled_files.clear();
            self.current_process_errors.clear();
            self.project.chunks_async().await?
        };

        let mut processed_in_pass: HashSet<String> = HashSet::new();

        self.process_chunks_async(chunks, &mut processed_in_pass)
            .await;

        if use_delta {
            while !self.js_dirty_files.is_empty() {
                let mut refreshed_chunks = Vec::new();
                while let Some(dirty_file) = self.js_dirty_files.pop_first() {
                    if processed_in_pass.contains(&dirty_file) {
                        continue;
                    }
                    if let Some(refreshed_chunk) = self.build_refreshed_chunk(&dirty_file) {
                        refreshed_chunks.push(refreshed_chunk);
                    }
                }
                if refreshed_chunks.is_empty() {
                    break;
                }
                self.process_chunks_async(refreshed_chunks, &mut processed_in_pass)
                    .await;
            }
        }

        self.has_compiled = true;
        Ok(self.build_compile_result())
    }

    fn build_refreshed_chunk(&self, dirty_file: &str) -> Option<CompilationChunk> {
        let prev_chunk = self.last_chunk_by_file.get(dirty_file).cloned()?;
        let refreshed_files: Vec<AnalysisResult> = prev_chunk
            .files
            .into_iter()
            .map(|f| {
                self.metadata_by_file
                    .get(&f.file_path)
                    .cloned()
                    .unwrap_or(f)
            })
            .collect();
        Some(CompilationChunk {
            files: refreshed_files,
            static_edges: prev_chunk.static_edges,
            removed_files: None,
            declaration_files: None,
        })
    }

    fn build_compile_result(&self) -> IncrementalCompileResult {
        IncrementalCompileResult {
            option_diagnostics: self.option_diagnostics.clone(),
            diagnostics_map: self.build_diagnostics_map(),
            files: self.current_compiled_files.values().cloned().collect(),
            process_errors: self
                .current_process_errors
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            emit_filter: self.tracker.create_emit_filter(),
        }
    }

    /// Returns the current emit filter (equivalent to `HybridCompiler.createEmitFilter`).
    pub fn create_emit_filter(&self) -> EmitFilter {
        self.tracker.create_emit_filter()
    }

    /// Records the source files whose `.js`/`.d.ts` outputs were emitted in the current build,
    /// advancing the incremental emit baseline.
    pub fn record_successful_emit<I, S>(&mut self, emitted_files: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.tracker.record_successful_emit(emitted_files);
    }

    /// Delegates HMR update module compilation to the live [`Project`].
    pub fn emit_hmr_update_module(
        &self,
        file_path: &Path,
        class_name: &str,
    ) -> Result<Option<String>, String> {
        self.project.emit_hmr_update_module(file_path, class_name)
    }

    /// Asynchronous counterpart to [`Self::emit_hmr_update_module`], compatible with
    /// [`ng_analyze::BatchingHost`].
    pub async fn emit_hmr_update_module_async(
        &self,
        file_path: &str,
        class_name: &str,
    ) -> Result<Option<String>, String> {
        self.project
            .emit_hmr_update_module_async(file_path, class_name)
            .await
    }

    /// Delegates component indexing to the live [`Project`].
    pub fn get_indexed_components(&self) -> Result<Vec<crate::indexing::IndexedComponent>, String> {
        self.project.get_indexed_components()
    }

    fn is_declaration_file(&self, file_path: &str) -> bool {
        if let Some(format) = self.known_formats.get(file_path) {
            return format.is_dts();
        }
        is_declaration_file_path(Some(file_path))
    }

    fn invalidate_dep_selectors(&self, invalidated_paths: &[String]) {
        for path in invalidated_paths {
            if let Some(meta) = self.metadata_by_file.get(path) {
                self.project.invalidate_dep_selectors_for_file(meta.file_id);
            }
        }
    }

    fn record_invalidations(
        &mut self,
        updates: &[(String, FileUpdateType, Option<IdKind>, Option<ModuleFormat>)],
    ) {
        let raw_paths: Vec<String> = updates.iter().map(|(p, _, _, _)| p.clone()).collect();
        let canonical_paths = self.project.analyzer().canonical_paths_core(raw_paths);

        let mut changed = Vec::new();
        let mut deleted = Vec::new();
        let mut reset_baseline = false;

        for ((host_path, update_type, id_kind, format), canonical) in
            updates.iter().zip(canonical_paths)
        {
            let is_virtual = *id_kind == Some(IdKind::Virtual)
                || (id_kind.is_none() && self.known_virtual_files.contains(host_path));
            if is_virtual {
                self.known_virtual_files.insert(host_path.clone());
            }
            let file_path = if is_virtual {
                host_path.clone()
            } else {
                canonical
            };

            if self.is_declaration_file(&file_path) {
                reset_baseline = true;
            }
            if let Some(fmt) = format {
                self.known_formats.insert(file_path.clone(), *fmt);
            }

            // A resource no component is known to use may still be read during processing (e.g. a
            // template `<link rel="stylesheet">` that failed before).
            if !is_virtual
                && !is_source_or_config_file(&file_path)
                && !self.known_formats.contains_key(&file_path)
                && !self.last_chunk_by_file.contains_key(&file_path)
                && !self.known_resources.contains(&file_path)
            {
                let all_known: Vec<String> = self.last_chunk_by_file.keys().cloned().collect();
                self.js_dirty_files.extend(all_known);
            }

            let style_owners: Vec<String> = self
                .template_style_urls_by_file
                .iter()
                .filter(|(_, styles)| styles.contains(&file_path))
                .map(|(owner, _)| owner.clone())
                .collect();
            self.js_dirty_files.extend(style_owners);

            if *update_type == FileUpdateType::Deleted {
                self.evict_removed_file(&file_path);
                deleted.push(file_path);
            } else {
                changed.push(file_path);
            }
        }

        if !changed.is_empty() {
            let unresolved: Vec<String> = self
                .unresolved_template_style_files
                .iter()
                .cloned()
                .collect();
            self.js_dirty_files.extend(unresolved);
        }

        if reset_baseline {
            self.tracker.invalidate_baseline();
        }
        let known_formats = &self.known_formats;
        self.tracker.record_changes(&changed, &deleted, |path| {
            known_formats.get(path).copied().map_or_else(
                || is_declaration_file_path(Some(path)),
                ModuleFormat::is_dts,
            )
        });
        for file_path in &deleted {
            self.known_formats.remove(file_path);
        }
    }

    fn evict_removed_file(&mut self, file_path: &str) {
        self.analysis_diagnostics_by_source.remove(file_path);
        self.processed_diagnostics_by_source.remove(file_path);
        self.metadata_by_file.remove(file_path);
        self.known_virtual_files.remove(file_path);
        self.last_chunk_by_file.remove(file_path);
        self.current_compiled_files.remove(file_path);
        self.current_process_errors.remove(file_path);
        self.template_style_urls_by_file.remove(file_path);
        self.unresolved_template_style_files.remove(file_path);
        self.ng_content_signature_by_file.remove(file_path);
        self.js_dirty_files.remove(file_path);
        self.component_template_consumers.remove(file_path);
        for consumers in self.component_template_consumers.values_mut() {
            consumers.remove(file_path);
        }
    }

    fn record_metadata(&mut self, result: &AnalysisResult) {
        if result.id_kind == Some(IdKind::Virtual) {
            self.known_virtual_files.insert(result.file_path.clone());
        }
        if let Some(format) = result.format {
            self.known_formats.insert(result.file_path.clone(), format);
        }
        self.metadata_by_file
            .insert(result.file_path.clone(), result.clone());
        self.record_component_template_consumers(&result.file_path, result);
    }

    fn record_component_template_consumers(&mut self, file_path: &str, result: &AnalysisResult) {
        for consumers in self.component_template_consumers.values_mut() {
            consumers.remove(file_path);
        }
        let mut ng_content_parts = Vec::new();
        for cls in &result.classes {
            let Some(component) = &cls.component else {
                continue;
            };
            if let Some(class_name) = &cls.class_name {
                let sig = ng_content_signature(component.template.as_deref().unwrap_or(""));
                ng_content_parts.push(format!("{class_name}:{sig}"));
            }
            if let Some(template_url) = &component.template_url {
                if !template_url.resolved_path.is_empty() {
                    self.known_resources
                        .insert(template_url.resolved_path.clone());
                    if template_url.id_kind == Some(IdKind::Virtual) {
                        self.known_virtual_files
                            .insert(template_url.resolved_path.clone());
                    }
                }
            }
            if let Some(style_urls) = &component.style_urls {
                for style_url in style_urls {
                    if !style_url.resolved_path.is_empty() {
                        self.known_resources.insert(style_url.resolved_path.clone());
                        if style_url.id_kind == Some(IdKind::Virtual) {
                            self.known_virtual_files
                                .insert(style_url.resolved_path.clone());
                        }
                    }
                }
            }

            let by_block = component
                .resolved_deferred_declarations_by_block
                .iter()
                .flat_map(|map| map.values().flatten());
            let all_decls = component
                .resolved_declarations
                .iter()
                .flatten()
                .chain(component.resolved_deferred_declarations.iter().flatten())
                .chain(by_block);
            for decl in all_decls {
                if !needs_ng_content_selectors(decl) {
                    continue;
                }
                let Some(dep_path) = decl.file_path.as_deref() else {
                    continue;
                };
                if dep_path == file_path {
                    continue;
                }
                self.component_template_consumers
                    .entry(dep_path.to_string())
                    .or_default()
                    .insert(file_path.to_string());
            }
        }

        let next_signature = ng_content_parts.join(";");
        let prev_signature = self
            .ng_content_signature_by_file
            .insert(file_path.to_string(), next_signature.clone());
        if prev_signature
            .as_deref()
            .is_some_and(|prev| prev != next_signature)
        {
            self.project
                .invalidate_dep_selectors_for_file(result.file_id);
            if let Some(consumers) = self.component_template_consumers.get(file_path) {
                self.js_dirty_files.extend(consumers.iter().cloned());
            }
        }
    }

    async fn process_chunks_async(
        &mut self,
        chunks: Vec<CompilationChunk>,
        processed_in_pass: &mut HashSet<String>,
    ) {
        let skip_source_file_validator = !self.option_diagnostics.is_empty();
        let mut active_chunks: Vec<CompilationChunk> = Vec::new();

        for chunk in chunks {
            if let Some(declaration_files) = &chunk.declaration_files {
                for file_path in declaration_files {
                    self.known_formats
                        .insert(file_path.clone(), ModuleFormat::Dts);
                }
            }
            if let Some(removed_files) = &chunk.removed_files {
                if !removed_files.is_empty() {
                    for removed in removed_files {
                        self.evict_removed_file(removed);
                    }
                    let known_formats = &self.known_formats;
                    self.tracker.record_changes(&[], removed_files, |path| {
                        known_formats.get(path).copied().map_or_else(
                            || is_declaration_file_path(Some(path)),
                            ModuleFormat::is_dts,
                        )
                    });
                    for removed in removed_files {
                        self.known_formats.remove(removed);
                    }
                }
            }

            if chunk.files.is_empty() {
                continue;
            }

            for file in &chunk.files {
                processed_in_pass.insert(file.file_path.clone());
                self.record_metadata(file);
                self.last_chunk_by_file
                    .insert(file.file_path.clone(), chunk.clone());

                let sfv: &[NgDiagnostic] = if skip_source_file_validator {
                    &[]
                } else {
                    &file.source_file_validator_diagnostics
                };
                let contributions: Vec<DiagnosticContribution> = file
                    .diagnostics
                    .iter()
                    .chain(sfv)
                    .cloned()
                    .map(|diag| DiagnosticContribution {
                        target: file.file_path.clone(),
                        diag: crate::diagnostics::with_error_guide(diag),
                    })
                    .collect();
                if contributions.is_empty() {
                    self.analysis_diagnostics_by_source.remove(&file.file_path);
                } else {
                    self.analysis_diagnostics_by_source
                        .insert(file.file_path.clone(), contributions);
                }
            }
            active_chunks.push(chunk);
        }

        if active_chunks.is_empty() {
            return;
        }

        // Prepare all chunks concurrently, then compile every non-`.d.ts` file across all chunks
        // concurrently so `BatchingHost` coalesces inline style transforms and template resource
        // loads across standalone components into shared waves.
        let chunk_contexts: Vec<ChunkContext> = {
            let project = &self.project;
            futures::future::join_all(
                active_chunks
                    .iter()
                    .map(|chunk| project.prepare_chunk_async(chunk)),
            )
            .await
        };

        let compile_targets: Vec<(usize, &AnalysisResult)> = active_chunks
            .iter()
            .enumerate()
            .flat_map(|(chunk_idx, chunk)| {
                chunk
                    .files
                    .iter()
                    .filter(|file| !self.is_declaration_file(&file.file_path))
                    .map(move |file| (chunk_idx, file))
            })
            .collect();

        let compiled_outcomes = {
            let project = &self.project;
            let chunk_contexts_ref = &chunk_contexts;
            futures::future::join_all(compile_targets.iter().map(|&(chunk_idx, file)| async move {
                let Ok(content) = project.read_file_async(&file.file_path).await else {
                    return None;
                };
                let outcome = project
                    .compile_file_async(
                        Path::new(&file.file_path),
                        &content,
                        &chunk_contexts_ref[chunk_idx],
                    )
                    .await;
                Some((content, outcome))
            }))
            .await
        };

        for ((chunk_idx, file), compiled) in compile_targets.into_iter().zip(compiled_outcomes) {
            self.record_compiled_file(file, &chunk_contexts[chunk_idx], compiled);
        }
    }

    fn record_compiled_file(
        &mut self,
        file: &AnalysisResult,
        chunk_context: &ChunkContext,
        compiled: Option<(String, Result<crate::TransformOutput, String>)>,
    ) {
        let Some((content, outcome)) = compiled else {
            self.current_compiled_files.remove(&file.file_path);
            self.current_process_errors.remove(&file.file_path);
            self.processed_diagnostics_by_source.remove(&file.file_path);
            self.tracker.record_file(
                file,
                Some(&chunk_context.used_template_declarations),
                Some(&chunk_context.remote_scoped_classes),
                self.template_style_urls_by_file
                    .get(&file.file_path)
                    .map(Vec::as_slice),
                None,
            );
            return;
        };

        let classes = if self.include_class_metadata {
            extract_class_resource_info(&file.classes)
        } else {
            Vec::new()
        };

        match outcome {
            Ok(processed) => {
                let processed_contributions: Vec<DiagnosticContribution> = processed.diagnostics
                    [processed.analyzer_diagnostic_count..]
                    .iter()
                    .cloned()
                    .map(|diag| {
                        let target = diag
                            .file_path
                            .as_deref()
                            .unwrap_or(&file.file_path)
                            .to_string();
                        DiagnosticContribution { target, diag }
                    })
                    .collect();
                if processed_contributions.is_empty() {
                    self.processed_diagnostics_by_source.remove(&file.file_path);
                } else {
                    self.processed_diagnostics_by_source
                        .insert(file.file_path.clone(), processed_contributions);
                }

                if processed.referenced_style_files.is_empty() {
                    self.template_style_urls_by_file.remove(&file.file_path);
                } else {
                    for style_file in &processed.referenced_style_files {
                        self.known_resources.insert(style_file.clone());
                    }
                    self.template_style_urls_by_file
                        .insert(file.file_path.clone(), processed.referenced_style_files);
                }
                if processed.has_unresolved_style_links {
                    self.unresolved_template_style_files
                        .insert(file.file_path.clone());
                } else {
                    self.unresolved_template_style_files.remove(&file.file_path);
                }

                let source_map_json = self.wants_source_maps.then(|| {
                    generate_map(
                        &content,
                        &processed.edits,
                        SourceMapOptions {
                            file: None,
                            source: Some(&file.file_path),
                            include_content: false,
                        },
                    )
                    .to_json()
                });
                let (tcb_code, template_targets) = match processed.tcb {
                    Some(tcb) if !self.emit_declaration_only => {
                        (Some(tcb.code), tcb.template_targets)
                    }
                    _ => (None, Vec::new()),
                };

                let output_fingerprint = fingerprint_of(&[&processed.code]);
                let extra_resources = self
                    .template_style_urls_by_file
                    .get(&file.file_path)
                    .map(Vec::as_slice);
                self.tracker.record_file(
                    file,
                    Some(&chunk_context.used_template_declarations),
                    Some(&chunk_context.remote_scoped_classes),
                    extra_resources,
                    Some(output_fingerprint.clone()),
                );

                self.current_process_errors.remove(&file.file_path);
                self.current_compiled_files.insert(
                    file.file_path.clone(),
                    CompiledFileRecord {
                        file_path: file.file_path.clone(),
                        code: processed.code,
                        source_map_json,
                        tcb_code,
                        template_targets,
                        classes,
                        output_fingerprint,
                    },
                );
            }
            Err(message) => {
                self.processed_diagnostics_by_source.remove(&file.file_path);
                self.current_compiled_files.remove(&file.file_path);
                self.current_process_errors
                    .insert(file.file_path.clone(), message);
                let extra_resources = self
                    .template_style_urls_by_file
                    .get(&file.file_path)
                    .map(Vec::as_slice);
                self.tracker.record_file(
                    file,
                    Some(&chunk_context.used_template_declarations),
                    Some(&chunk_context.remote_scoped_classes),
                    extra_resources,
                    None,
                );
            }
        }
    }

    fn build_diagnostics_map(&self) -> BTreeMap<String, Vec<NgDiagnostic>> {
        let mut map: BTreeMap<String, Vec<NgDiagnostic>> = BTreeMap::new();
        for contributions in self.analysis_diagnostics_by_source.values() {
            for c in contributions {
                map.entry(c.target.clone())
                    .or_default()
                    .push(c.diag.clone());
            }
        }
        for contributions in self.processed_diagnostics_by_source.values() {
            for c in contributions {
                map.entry(c.target.clone())
                    .or_default()
                    .push(c.diag.clone());
            }
        }
        map
    }
}

/// Extracts class resource metadata for `createNgpTestCompiler` (`include_class_metadata`).
pub fn extract_class_resource_info(classes: &[ClassMetadata]) -> Vec<ClassResourceInfo> {
    classes
        .iter()
        .filter_map(|cls| {
            let class_name = cls.class_name.clone()?;
            let comp = cls.component.as_ref();
            let template_url_resolved_path = comp
                .and_then(|c| c.template_url.as_ref())
                .map(|u| u.resolved_path.clone());
            let style_urls = comp
                .and_then(|c| c.style_urls.as_ref())
                .map(|urls| {
                    urls.iter()
                        .map(|u| StyleUrlInfo {
                            resolved_path: u.resolved_path.clone(),
                            string_literal_span: u.string_literal_span,
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(ClassResourceInfo {
                class_name,
                decorated_span: cls.decorated_span,
                template_url_resolved_path,
                style_urls,
            })
        })
        .collect()
}

fn is_source_or_config_file(file_path: &str) -> bool {
    let Some((_, ext)) = file_path.rsplit_once('.') else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" | "json"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TestWorkspace {
        dir: PathBuf,
        session: Option<IncrementalSession>,
    }

    impl TestWorkspace {
        fn new(name: &str) -> Self {
            let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "ng-transform-incremental-{name}-{}-{id}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let ws = Self { dir, session: None };
            // Provide minimal @angular/core typings so decorator resolution works without node_modules.
            ws.write(
                "node_modules/@angular/core/index.d.ts",
                r#"
                export declare const Component: any;
                export declare const Directive: any;
                export declare const Pipe: any;
                export declare const NgModule: any;
                export declare const Injectable: any;
                export declare const Input: any;
                export declare const Output: any;
                export declare const EventEmitter: any;
                export declare const NO_ERRORS_SCHEMA: any;
                "#,
            );
            ws.write(
                "node_modules/@angular/core/package.json",
                r#"{"name": "@angular/core", "types": "index.d.ts"}"#,
            );
            ws
        }

        fn path(&self, rel: &str) -> PathBuf {
            self.dir.join(rel)
        }

        fn abs_str(&self, rel: &str) -> String {
            let p = self.path(rel);
            std::fs::canonicalize(&p)
                .unwrap_or(p)
                .to_string_lossy()
                .into_owned()
        }

        fn write(&self, rel: &str, content: &str) {
            let p = self.path(rel);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&p, content).unwrap();
        }

        fn open_session(&mut self, root_files: &[&str]) {
            let files_json: Vec<String> = root_files
                .iter()
                .map(|f| format!("\"{}\"", self.path(f).to_string_lossy()))
                .collect();
            self.write(
                "tsconfig.json",
                &format!(
                    "{{\"compilerOptions\": {{\"experimentalDecorators\": true}}, \"files\": [{}]}}",
                    files_json.join(", ")
                ),
            );
            let tsconfig_path = self.path("tsconfig.json");
            let config = crate::project::ProjectConfig::read(&tsconfig_path, false).unwrap();
            let project = Project::open(&tsconfig_path, config, true, &self.dir).unwrap();
            self.session = Some(IncrementalSession::new(
                project,
                Vec::new(),
                false,
                false,
                false,
            ));
        }

        fn session(&mut self) -> &mut IncrementalSession {
            self.session.as_mut().expect("session not opened")
        }

        /// Compiles and simulates a successful emit of all files accepted by `emit_filter`.
        /// Returns the relative paths of the files that were emitted.
        fn compile_and_emit(&mut self) -> (IncrementalCompileResult, BTreeSet<String>) {
            let res = self.session().compile().unwrap();
            let mut emitted_abs = Vec::new();
            let mut emitted_rel = BTreeSet::new();
            let canonical_dir =
                std::fs::canonicalize(&self.dir).unwrap_or_else(|_| self.dir.clone());
            for file in &res.files {
                if res.emit_filter.should_emit(&file.file_path) {
                    emitted_abs.push(file.file_path.clone());
                    let rel = Path::new(&file.file_path)
                        .strip_prefix(&canonical_dir)
                        .or_else(|_| Path::new(&file.file_path).strip_prefix(&self.dir))
                        .unwrap_or_else(|_| Path::new(&file.file_path))
                        .to_string_lossy()
                        .into_owned();
                    emitted_rel.insert(rel);
                }
            }
            self.session().record_successful_emit(emitted_abs);
            (res, emitted_rel)
        }

        /// Compiles without recording a successful emit (simulating a broken build with
        /// `noEmitOnError: true`).
        fn compile_broken(&mut self) -> IncrementalCompileResult {
            self.session().compile().unwrap()
        }

        fn edit_and_invalidate(&mut self, rel: &str, content: &str) {
            let existed = self.path(rel).exists();
            self.write(rel, content);
            let abs = self.abs_str(rel);
            let update_type = if existed {
                FileUpdateType::Changed
            } else {
                FileUpdateType::Created
            };
            self.session()
                .invalidate_files(vec![FileInvalidation {
                    file_path: abs,
                    update_type,
                    id_kind: None,
                }])
                .unwrap();
        }

        fn invalidate_unchanged(&mut self, rel: &str) {
            let abs = self.abs_str(rel);
            self.session()
                .invalidate_files(vec![FileInvalidation {
                    file_path: abs,
                    update_type: FileUpdateType::Changed,
                    id_kind: None,
                }])
                .unwrap();
        }
    }

    impl Drop for TestWorkspace {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn fingerprint_distinguishes_piece_boundaries() {
        assert_eq!(fingerprint_of(&["ab", "c"]), fingerprint_of(&["ab", "c"]));
        assert_ne!(fingerprint_of(&["ab", "c"]), fingerprint_of(&["a", "bc"]));
        assert_eq!(fingerprint_of(&["hello"]).len(), 32);
    }

    #[test]
    fn processed_file_cache_matches_fingerprint_only() {
        let mut cache = ProcessedFileCache::new();
        cache.set("/a.ts".to_string(), "fp1".to_string(), 42);
        assert_eq!(cache.get("/a.ts", "fp1"), Some(&42));
        assert_eq!(cache.get("/a.ts", "fp2"), None);
        cache.delete("/a.ts");
        assert_eq!(cache.get("/a.ts", "fp1"), None);
    }

    #[test]
    fn skips_unrelated_service_on_component_invalidation() {
        let mut ws = TestWorkspace::new("skip-service");
        ws.write(
            "service.ts",
            r#"
            import {Injectable} from '@angular/core';
            @Injectable()
            export class Service {}
            "#,
        );
        ws.write(
            "test.ts",
            r#"
            import {Component} from '@angular/core';
            import {Service} from './service';
            @Component({selector: 'cmp', template: 'cmp'})
            export class Cmp {
              constructor(service: Service) {}
            }
            "#,
        );
        ws.open_session(&["service.ts", "test.ts"]);

        let (_, initial) = ws.compile_and_emit();
        assert_eq!(initial, set(&["service.ts", "test.ts"]));

        ws.invalidate_unchanged("test.ts");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["test.ts"]));
    }

    #[test]
    fn rebuilds_only_component_whose_external_template_changed() {
        let mut ws = TestWorkspace::new("external-template");
        ws.write("cmp1.html", "cmp1");
        ws.write("cmp2.html", "cmp2");
        ws.write(
            "cmp1.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp1', templateUrl: './cmp1.html', standalone: false})
            export class Cmp1 {}
            "#,
        );
        ws.write(
            "cmp2.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp2', templateUrl: './cmp2.html', standalone: false})
            export class Cmp2 {}
            "#,
        );
        ws.write(
            "mod.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {Cmp1} from './cmp1';
            import {Cmp2} from './cmp2';
            @NgModule({declarations: [Cmp1, Cmp2]})
            export class Mod {}
            "#,
        );
        ws.open_session(&["cmp1.ts", "cmp2.ts", "mod.ts"]);

        let (_, initial) = ws.compile_and_emit();
        assert_eq!(initial, set(&["cmp1.ts", "cmp2.ts", "mod.ts"]));

        ws.edit_and_invalidate("cmp1.html", "changed");
        let (res, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["cmp1.ts"]));
        let cmp1 = res
            .files
            .iter()
            .find(|f| f.file_path.ends_with("cmp1.ts"))
            .unwrap();
        assert!(cmp1.code.contains("changed"));
    }

    #[test]
    fn rebuilds_component_whose_partial_eval_dependency_changed() {
        let mut ws = TestWorkspace::new("partial-eval-dep");
        ws.write("constants.ts", "export const SELECTOR = 'cmp';");
        ws.write(
            "component1.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp1', template: 'cmp'})
            export class Cmp1 {}
            "#,
        );
        ws.write(
            "component2.ts",
            r#"
            import {Component} from '@angular/core';
            import {SELECTOR} from './constants';
            @Component({selector: SELECTOR, template: 'cmp'})
            export class Cmp2 {}
            "#,
        );
        ws.open_session(&["constants.ts", "component1.ts", "component2.ts"]);

        ws.compile_and_emit();
        ws.invalidate_unchanged("constants.ts");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["constants.ts", "component2.ts"]));
    }

    #[test]
    fn semantic_public_api_changes_filter_dependents() {
        let mut ws = TestWorkspace::new("semantic-public-api");
        ws.write(
            "dep.ts",
            r#"
            import {Directive, Input} from '@angular/core';
            @Directive({selector: '[dep]', standalone: false})
            export class Dep {
              @Input() input!: string;
            }
            "#,
        );
        ws.write(
            "cmp.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp', template: '<div dep></div>', standalone: false})
            export class Cmp {}
            "#,
        );
        ws.write(
            "mod.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {Cmp} from './cmp';
            import {Dep} from './dep';
            @NgModule({declarations: [Cmp, Dep]})
            export class Mod {}
            "#,
        );
        ws.open_session(&["dep.ts", "cmp.ts", "mod.ts"]);
        ws.compile_and_emit();

        // 1. Making input required does NOT change emit public API -> cmp.ts is NOT re-emitted.
        ws.edit_and_invalidate(
            "dep.ts",
            r#"
            import {Directive, Input} from '@angular/core';
            @Directive({selector: '[dep]', standalone: false})
            export class Dep {
              @Input({required: true}) input!: string;
            }
            "#,
        );
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["dep.ts", "mod.ts"]));

        // 2. Turning Directive into Component with same selector & inputs -> cmp.ts NOT re-emitted.
        ws.edit_and_invalidate(
            "dep.ts",
            r#"
            import {Component, Input} from '@angular/core';
            @Component({selector: '[dep]', template: 'Dep', standalone: false})
            export class Dep {
              @Input({required: true}) input!: string;
            }
            "#,
        );
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["dep.ts", "mod.ts"]));

        // 3. Renaming public input binding -> changes public API -> cmp.ts IS re-emitted.
        ws.edit_and_invalidate(
            "dep.ts",
            r#"
            import {Component, Input} from '@angular/core';
            @Component({selector: '[dep]', template: 'Dep', standalone: false})
            export class Dep {
              @Input('renamed') input!: string;
            }
            "#,
        );
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["dep.ts", "mod.ts", "cmp.ts"]));
    }

    #[test]
    fn remote_scoping_emits_module_only_when_remote_scope_changes() {
        let mut ws = TestWorkspace::new("remote-scoping");
        ws.write(
            "dir.ts",
            r#"
            import {Directive} from '@angular/core';
            @Directive({selector: '[dir]', standalone: false})
            export class Dir {}
            "#,
        );
        ws.write("cmp-a.html", "<cmp-b></cmp-b>");
        ws.write(
            "cmp-a.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp-a', templateUrl: './cmp-a.html', standalone: false})
            export class MyCmpA {}
            "#,
        );
        ws.write("cmp-b.html", "<cmp-a></cmp-a>");
        ws.write(
            "cmp-b.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp-b', templateUrl: './cmp-b.html', standalone: false})
            export class MyCmpB {}
            "#,
        );
        ws.write(
            "mod.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {MyCmpA} from './cmp-a';
            import {MyCmpB} from './cmp-b';
            import {Dir} from './dir';
            @NgModule({declarations: [MyCmpA, MyCmpB, Dir]})
            export class MyMod {}
            "#,
        );
        ws.open_session(&["dir.ts", "cmp-a.ts", "cmp-b.ts", "mod.ts"]);
        ws.compile_and_emit();

        // Unrelated text change inside remotely-scoped cmp-b's template: only cmp-b.ts re-emits.
        ws.edit_and_invalidate("cmp-b.html", "<cmp-a>Update</cmp-a>");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["cmp-b.ts"]));

        // Adding `dir` inside remotely-scoped cmp-b's template: cmp-b.ts AND mod.ts re-emit.
        ws.edit_and_invalidate("cmp-b.html", "<cmp-a dir>Update</cmp-a>");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["cmp-b.ts", "mod.ts"]));

        // Breaking the cycle by clearing cmp-a's template: cmp-a.ts, cmp-b.ts, AND mod.ts re-emit.
        ws.edit_and_invalidate("cmp-a.html", "");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["cmp-a.ts", "cmp-b.ts", "mod.ts"]));
    }

    #[test]
    fn remembers_template_and_ts_changes_across_broken_builds() {
        let mut ws = TestWorkspace::new("chained-errors");
        ws.write("a.html", "initial");
        ws.write(
            "a.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'a-cmp', templateUrl: './a.html', standalone: false})
            export class ACmp {}
            "#,
        );
        ws.write(
            "b.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'b-cmp', template: '<a-cmp></a-cmp>', standalone: false})
            export class BCmp {}
            "#,
        );
        ws.write(
            "module.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {ACmp} from './a';
            import {BCmp} from './b';
            @NgModule({declarations: [ACmp, BCmp]})
            export class Module {}
            "#,
        );
        ws.write("other.ts", "export class Other {}");
        ws.write("unrelated.ts", "export class Unrelated {}");
        ws.open_session(&["a.ts", "b.ts", "module.ts", "other.ts", "unrelated.ts"]);
        ws.compile_and_emit();

        // Broken build: modify a.html AND introduce syntax error in other.ts.
        ws.edit_and_invalidate("a.html", "changed template");
        ws.edit_and_invalidate("other.ts", "export class Other");
        let _ = ws.compile_broken();

        // Fix other.ts: ONLY a.ts and other.ts should be emitted (not b.ts, module.ts, unrelated.ts).
        ws.edit_and_invalidate("other.ts", "export class Other {}");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["a.ts", "other.ts"]));
    }

    #[test]
    fn declaration_file_change_invalidates_baseline_and_reemits_all() {
        let mut ws = TestWorkspace::new("dts-invalidation");
        ws.write("foo_selector.d.ts", "export const fooSelector = 'foo';");
        ws.write(
            "cmp1.ts",
            r#"
            import {Component} from '@angular/core';
            import {fooSelector} from './foo_selector';
            @Component({selector: fooSelector, template: 'cmp1'})
            export class Cmp1 {}
            "#,
        );
        ws.write(
            "cmp2.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp2', template: 'cmp2'})
            export class Cmp2 {}
            "#,
        );
        ws.open_session(&["cmp1.ts", "cmp2.ts", "foo_selector.d.ts"]);
        ws.compile_and_emit();

        ws.invalidate_unchanged("foo_selector.d.ts");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["cmp1.ts", "cmp2.ts"]));
    }

    #[test]
    fn recovers_when_missing_template_file_is_created_later() {
        let mut ws = TestWorkspace::new("missing-template");
        ws.write(
            "app.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'app', templateUrl: './missing.html'})
            export class AppComponent {}
            "#,
        );
        ws.open_session(&["app.ts"]);

        let broken = ws.compile_broken();
        let all_diags: Vec<_> = broken.diagnostics_map.values().flatten().collect();
        assert_eq!(all_diags.len(), 1);
        assert_eq!(all_diags[0].code, 2008);

        ws.edit_and_invalidate("missing.html", "<span>Now exists</span>");
        let (fixed, emitted) = ws.compile_and_emit();
        let remaining_diags: Vec<_> = fixed.diagnostics_map.values().flatten().collect();
        assert!(remaining_diags.is_empty());
        assert_eq!(emitted, set(&["app.ts"]));
        let app = fixed
            .files
            .iter()
            .find(|f| f.file_path.ends_with("app.ts"))
            .unwrap();
        assert!(app.code.contains("Now exists"));
    }

    #[test]
    fn rebuilds_component_removed_from_ng_module() {
        let mut ws = TestWorkspace::new("removed-from-ngmodule");
        ws.write(
            "dep.ts",
            r#"
            import {Directive, NgModule} from '@angular/core';
            @Directive({selector: '[dep]', standalone: false})
            export class DepDir {}
            @NgModule({declarations: [DepDir], exports: [DepDir]})
            export class DepModule {}
            "#,
        );
        ws.write(
            "cmp.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'test-cmp', template: '<div dep></div>', standalone: false})
            export class Cmp {}
            "#,
        );
        ws.write(
            "module.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {Cmp} from './cmp';
            import {DepModule} from './dep';
            @NgModule({declarations: [Cmp], imports: [DepModule]})
            export class Module {}
            "#,
        );
        ws.open_session(&["dep.ts", "cmp.ts", "module.ts"]);
        let (initial_res, _) = ws.compile_and_emit();
        let cmp_before = initial_res
            .files
            .iter()
            .find(|f| f.file_path.ends_with("cmp.ts"))
            .unwrap();
        assert!(cmp_before.code.contains("DepDir"));

        ws.edit_and_invalidate(
            "module.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {DepModule} from './dep';
            @NgModule({declarations: [], imports: [DepModule]})
            export class Module {}
            "#,
        );
        let (after_res, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["cmp.ts", "module.ts"]));
        let cmp_after = after_res
            .files
            .iter()
            .find(|f| f.file_path.ends_with("cmp.ts"))
            .unwrap();
        assert!(!cmp_after.code.contains("DepDir"));
    }

    #[test]
    fn reemits_ng_module_when_standalone_component_provider_status_changes() {
        let mut ws = TestWorkspace::new("provider-status");
        ws.write(
            "provider-dep.ts",
            r#"
            import {Injectable, NgModule} from '@angular/core';
            @Injectable()
            export class Service {}
            @NgModule({providers: [Service]})
            export class DepModule {}
            "#,
        );
        ws.write(
            "standalone-cmp.ts",
            r#"
            import {Component} from '@angular/core';
            import {DepModule} from './provider-dep';
            @Component({template: '', imports: [DepModule]})
            export class Cmp {}
            "#,
        );
        ws.write(
            "module.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {Cmp} from './standalone-cmp';
            @NgModule({imports: [Cmp]})
            export class Module {}
            "#,
        );
        ws.open_session(&["provider-dep.ts", "standalone-cmp.ts", "module.ts"]);
        ws.compile_and_emit();

        ws.edit_and_invalidate(
            "provider-dep.ts",
            r#"
            import {NgModule} from '@angular/core';
            @NgModule({})
            export class DepModule {}
            "#,
        );
        let (_, emitted) = ws.compile_and_emit();
        assert!(emitted.contains("module.ts"));
        assert!(emitted.contains("provider-dep.ts"));
    }

    #[test]
    fn emits_new_file_introduced_during_broken_build() {
        let mut ws = TestWorkspace::new("new-file-broken-build");
        ws.write("other.ts", "import '@angular/core';\nexport class Other {}");
        ws.write("unrelated.ts", "export class Unrelated {}");
        ws.open_session(&["other.ts", "unrelated.ts"]);
        let (_, initial) = ws.compile_and_emit();
        assert_eq!(initial, set(&["other.ts", "unrelated.ts"]));

        // Introduce cmp.ts and break other.ts simultaneously, updating virtual tsconfig roots.
        ws.write(
            "cmp.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'test-cmp', template: '...'})
            export class TestCmp {}
            "#,
        );
        ws.write("other.ts", "export class Other");
        let new_tsconfig = format!(
            "{{\"compilerOptions\": {{\"experimentalDecorators\": true}}, \"files\": [\"{}\", \"{}\", \"{}\"]}}",
            ws.path("other.ts").to_string_lossy(),
            ws.path("unrelated.ts").to_string_lossy(),
            ws.path("cmp.ts").to_string_lossy(),
        );
        let tsconfig_abs = ws.abs_str("tsconfig.json");
        ws.session()
            .update_file_content(vec![FileUpdate {
                file_path: tsconfig_abs,
                content: new_tsconfig,
                id_kind: None,
                format: None,
            }])
            .unwrap();
        let cmp_abs = ws.abs_str("cmp.ts");
        let other_abs = ws.abs_str("other.ts");
        ws.session()
            .invalidate_files(vec![
                FileInvalidation {
                    file_path: cmp_abs,
                    update_type: FileUpdateType::Created,
                    id_kind: None,
                },
                FileInvalidation {
                    file_path: other_abs,
                    update_type: FileUpdateType::Changed,
                    id_kind: None,
                },
            ])
            .unwrap();
        let _ = ws.compile_broken();

        // Fix other.ts: both newly added cmp.ts and other.ts must emit, NOT unrelated.ts.
        ws.edit_and_invalidate("other.ts", "export class Other {}");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["cmp.ts", "other.ts"]));
    }

    #[test]
    fn emits_dependent_component_when_public_api_changes_during_broken_build() {
        let mut ws = TestWorkspace::new("public-api-broken-build");
        ws.write("other.ts", "export const FOO = true;");
        ws.write(
            "dir.ts",
            r#"
            import {Directive, Input} from '@angular/core';
            @Directive({selector: '[dir]', standalone: false})
            export class Dir {
              @Input() dirIn!: string;
            }
            "#,
        );
        ws.write(
            "cmp.ts",
            r#"
            import {Component} from '@angular/core';
            import './other';
            @Component({selector: 'test-cmp', template: '<div dir></div>', standalone: false})
            export class Cmp {}
            "#,
        );
        ws.write(
            "mod.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {Cmp} from './cmp';
            import {Dir} from './dir';
            @NgModule({declarations: [Cmp, Dir]})
            export class Mod {}
            "#,
        );
        ws.open_session(&["other.ts", "dir.ts", "cmp.ts", "mod.ts"]);
        ws.compile_and_emit();

        // Change Dir's public API AND break other.ts in the same build.
        ws.edit_and_invalidate(
            "dir.ts",
            r#"
            import {Directive, Input} from '@angular/core';
            @Directive({selector: '[dir]', standalone: false})
            export class Dir {
              @Input() dirIn_changed!: string;
            }
            "#,
        );
        ws.edit_and_invalidate("other.ts", "export const FOO = ;");
        let _ = ws.compile_broken();

        // Fix other.ts: dir.ts, mod.ts, other.ts, AND cmp.ts must all be emitted.
        ws.edit_and_invalidate("other.ts", "export const FOO = false;");
        let (_, emitted) = ws.compile_and_emit();
        assert_eq!(emitted, set(&["dir.ts", "mod.ts", "other.ts", "cmp.ts"]));
    }

    fn drive_batching_future<T, F>(
        fut: impl std::future::Future<Output = T>,
        batch_host: &ng_analyze::BatchingHost,
        mut handle_batch: F,
    ) -> T
    where
        F: FnMut(ng_analyze::HostRequestBatch) -> ng_analyze::HostBatchResults,
    {
        let mut fut = Box::pin(fut);
        let waker = futures::task::noop_waker();
        let mut cx = std::task::Context::from_waker(&waker);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if let std::task::Poll::Ready(val) = fut.as_mut().poll(&mut cx) {
                return val;
            }
            if let Some(batch) = batch_host.take_pending_batch() {
                let results = handle_batch(batch.clone());
                batch_host.provide_results(batch.id, results).unwrap();
                continue;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "BatchingHost future timed out"
            );
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
    }

    #[test]
    fn batching_host_transforms_inline_styles_loads_resources_and_supports_hmr() {
        use ng_analyze::{
            AnalyzerOptions, HostBatchResults, InlineStyleOrigin, ModuleFormat, ModuleRef,
            StyleTransformRequest, WireLoadResult, WireResolveResult, WireResourceResolveResult,
            WireSlotOutcome, WireStyleTransformResult,
        };
        use std::sync::{Arc, Mutex};

        let files: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::from([
            (
                "/node_modules/@angular/core/index.d.ts".to_string(),
                "export declare function Component(opts: any): ClassDecorator;\n\
                 export declare enum ViewEncapsulation { Emulated = 0, None = 2, ShadowDom = 3 }\n"
                    .to_string(),
            ),
            (
                "/app/tokens.ts".to_string(),
                "export const SHARED_STYLE = '$brand: crimson; .shared { color: $brand; }';\n"
                    .to_string(),
            ),
            (
                "/app/app.html".to_string(),
                "<link rel=\"stylesheet\" href=\"./linked.scss\">\n\
                 <style>$pad: 8px; .tpl { padding: $pad; }</style>\n\
                 <div class=\"card\">hi</div>\n"
                    .to_string(),
            ),
            (
                "/app/ext.scss".to_string(),
                ".ext { color: blue; }".to_string(),
            ),
            (
                "/app/linked.scss".to_string(),
                ".linked { margin: 4px; }".to_string(),
            ),
            (
                "/app/app.ts".to_string(),
                "import {Component} from '@angular/core';\n\
                 import {SHARED_STYLE} from './tokens';\n\
                 @Component({\n\
                   selector: 'app-root',\n\
                   templateUrl: './app.html',\n\
                   styleUrls: ['./ext.scss'],\n\
                   styles: [SHARED_STYLE, '$bg: ivory; :host { background: $bg; }'],\n\
                 })\n\
                 export class AppComponent {}\n"
                    .to_string(),
            ),
            (
                "/app/empty_style.ts".to_string(),
                "import {Component} from '@angular/core';\n\
                 @Component({\n\
                   selector: 'empty-cmp',\n\
                   template: '<span>ok</span>',\n\
                   styles: ['$only-var: 1px;'],\n\
                 })\n\
                 export class EmptyStyleCmp {}\n"
                    .to_string(),
            ),
        ])));

        let seen_style_requests: Arc<Mutex<Vec<StyleTransformRequest>>> =
            Arc::new(Mutex::new(Vec::new()));

        let transform_options = crate::TransformOptions {
            enable_hmr: true,
            ..crate::TransformOptions::default()
        };
        let (project, batch_host) = Project::open_with_batching_host(
            AnalyzerOptions {
                optimize: Some(true),
                enable_hmr: Some(true),
                ..Default::default()
            },
            Some(vec![
                ModuleRef::Path("/app/app.ts".to_string()),
                ModuleRef::Path("/app/empty_style.ts".to_string()),
            ]),
            transform_options,
            true,
            Some(PathBuf::from("/app")),
            Vec::new(),
            true,
        )
        .unwrap();

        let mut session = IncrementalSession::new(project, Vec::new(), false, false, false);

        let files_for_host = files.clone();
        let seen_for_host = seen_style_requests.clone();
        let answer = move |batch: ng_analyze::HostRequestBatch| {
            let map = files_for_host.lock().unwrap();
            let resolve = batch
                .resolve
                .iter()
                .map(|req| {
                    if req.specifier == "@angular/core" {
                        return Some(WireSlotOutcome::Ok(WireResolveResult {
                            id: "/node_modules/@angular/core/index.d.ts".into(),
                            id_kind: IdKind::Path,
                            format: Some(ModuleFormat::Dts),
                            external: true,
                            code: None,
                        }));
                    }
                    let base = Path::new(req.importer.as_str())
                        .parent()
                        .unwrap_or(Path::new("/"));
                    let candidate = format!("{}.ts", base.join(&req.specifier).display());
                    let norm = ng_analyze::fs::normalize_path_structural(Path::new(&candidate))
                        .to_string_lossy()
                        .into_owned();
                    map.contains_key(&norm).then(|| {
                        WireSlotOutcome::Ok(WireResolveResult {
                            id: norm.into(),
                            id_kind: IdKind::Path,
                            format: Some(ModuleFormat::Ts),
                            external: false,
                            code: None,
                        })
                    })
                })
                .collect();

            let resolve_resource = batch
                .resolve_resource
                .iter()
                .map(|req| {
                    let base = Path::new(req.containing_file.as_str())
                        .parent()
                        .unwrap_or(Path::new("/"));
                    let joined = base.join(&req.url);
                    let norm = ng_analyze::fs::normalize_path_structural(&joined)
                        .to_string_lossy()
                        .into_owned();
                    map.contains_key(&norm).then(|| {
                        WireSlotOutcome::Ok(WireResourceResolveResult {
                            id: norm.into(),
                            id_kind: IdKind::Path,
                            code: None,
                        })
                    })
                })
                .collect();

            let load = batch
                .load
                .iter()
                .map(|req| {
                    let text = map.get(req.id.as_str())?;
                    let format = if req.kind == ng_analyze::LoadKind::Module {
                        ModuleFormat::from_path(Path::new(req.id.as_str()))
                    } else {
                        None
                    };
                    Some(WireSlotOutcome::Ok(WireLoadResult {
                        code: text.clone(),
                        format,
                    }))
                })
                .collect();

            let transform_style = batch
                .transform_style
                .iter()
                .map(|req| {
                    seen_for_host.lock().unwrap().push(req.clone());
                    let compiled = match req.data.as_str() {
                        "$brand: crimson; .shared { color: $brand; }" => {
                            ".shared { color: crimson; }"
                        }
                        "$bg: ivory; :host { background: $bg; }" => ":host { background: ivory; }",
                        "$pad: 8px; .tpl { padding: $pad; }" => ".tpl { padding: 8px; }",
                        "$only-var: 1px;" => "   ",
                        other => other,
                    };
                    Some(WireSlotOutcome::Ok(WireStyleTransformResult {
                        code: compiled.to_string(),
                    }))
                })
                .collect();

            HostBatchResults {
                resolve,
                resolve_resource,
                load,
                transform_style,
            }
        };

        let res = drive_batching_future(session.compile_async(), &batch_host, &answer).unwrap();
        assert!(
            res.diagnostics_map.is_empty(),
            "unexpected diagnostics: {:?}",
            res.diagnostics_map
        );

        let app_file = res
            .files
            .iter()
            .find(|f| f.file_path == "/app/app.ts")
            .expect("app.ts compiled");
        // External styleUrls, template <link>, preprocessed inline styles (constant + literal),
        // and preprocessed template <style> must ALL be shimmed by ng-shadow-css AFTER host
        // preprocessing.
        assert!(
            app_file.code.contains(".ext[_ngcontent-%COMP%]"),
            "missing shimmed external styleUrls in:\n{}",
            app_file.code
        );
        assert!(
            app_file.code.contains(".linked[_ngcontent-%COMP%]"),
            "missing shimmed template <link> in:\n{}",
            app_file.code
        );
        assert!(
            app_file
                .code
                .contains(".shared[_ngcontent-%COMP%] { color: crimson; }"),
            "missing preprocessed & shimmed constant inline style in:\n{}",
            app_file.code
        );
        assert!(
            app_file
                .code
                .contains("[_nghost-%COMP%] { background: ivory; }"),
            "missing preprocessed & shimmed :host inline style in:\n{}",
            app_file.code
        );
        assert!(
            app_file
                .code
                .contains(".tpl[_ngcontent-%COMP%] { padding: 8px; }"),
            "missing preprocessed & shimmed template <style> in:\n{}",
            app_file.code
        );

        // Component whose inline style compiles to blank CSS must downgrade Emulated -> None (2).
        let empty_file = res
            .files
            .iter()
            .find(|f| f.file_path == "/app/empty_style.ts")
            .expect("empty_style.ts compiled");
        assert!(
            empty_file.code.contains("encapsulation: 2"),
            "expected Emulated -> None downgrade when transformed CSS is blank:\n{}",
            empty_file.code
        );

        let seen = seen_style_requests.lock().unwrap().clone();
        assert!(seen.iter().any(|r| {
            r.class_name == "AppComponent"
                && r.origin == InlineStyleOrigin::External
                && r.resource_path.as_ref().map(|p| p.as_str()) == Some("/app/ext.scss")
        }));
        assert!(seen.iter().any(|r| {
            r.class_name == "AppComponent"
                && r.origin == InlineStyleOrigin::External
                && r.resource_path.as_ref().map(|p| p.as_str()) == Some("/app/linked.scss")
        }));
        assert!(seen.iter().any(|r| {
            r.class_name == "AppComponent"
                && r.origin == InlineStyleOrigin::Template
                && r.containing_file.as_str() == "/app/app.html"
        }));

        // HMR update module must also run transform_style over BatchingHost.
        let hmr_mod = drive_batching_future(
            session.emit_hmr_update_module_async("/app/app.ts", "AppComponent"),
            &batch_host,
            &answer,
        )
        .unwrap()
        .expect("HMR update module emitted");
        assert!(
            hmr_mod.contains("[_nghost-%COMP%] { background: ivory; }"),
            "HMR update module must contain preprocessed & shimmed inline CSS:\n{hmr_mod}"
        );
    }
}
