//! Stateful per-project compiler session wrapping `ng_transform::incremental::IncrementalSession`,
//! with lazy caching of [`FileTemplateInspection`] and [`ParsedTcb`] for IDE queries.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use ng_analyze::{AnalysisResult, ClassMetadata, FileInvalidation, FileUpdate, NgDiagnostic};
use ng_transform::incremental::IncrementalSession;
use ng_transform::indexing::{ComponentTemplateInspection, FileTemplateInspection};
use ng_transform::project::{Project, ProjectConfig};
use ng_transform::TcbTemplateTarget;

use crate::tcb_ast::{is_position_in_host_binding, ParsedTcb};
use crate::text::{canonicalize_path, get_tcb_path, make_class_key, position_to_byte_offset};
use crate::lsp_types::Position;

/// Resolved component/template context for an IDE query at `(file_path, position)`.
pub struct QuerySetup {
    pub ts_file_path: String,
    pub class_name: String,
    pub class_key: String,
    pub class_span_start: u32,
    pub type_check_id: String,
    pub file_content: String,
    /// UTF-8 byte offset inside `file_content`.
    pub byte_offset: usize,
    pub is_host_binding: bool,
    pub tcb_path: String,
}

/// Resolution of an external `.html` / `.ng.html` template back to its owning `.ts` component.
#[derive(Debug, Clone)]
pub struct TemplateOwner {
    pub ts_file_path: String,
    pub class_name: String,
    pub class_key: String,
    pub symbol_id: u32,
}

/// Wraps [`IncrementalSession`] with IDE-oriented queries and caches.
pub struct CompilerSession {
    pub tsconfig_path: PathBuf,
    session: IncrementalSession,
    dirty: bool,
    inspections: HashMap<String, FileTemplateInspection>,
    parsed_tcbs: HashMap<String, ParsedTcb>,
    /// Reverse index from canonical template path -> owning component(s).
    template_to_owners: HashMap<String, Vec<TemplateOwner>>,
}

impl CompilerSession {
    /// Opens an Angular project from `tsconfig_path` with template type-checking enabled.
    pub fn open(tsconfig_path: &Path) -> Result<Self, String> {
        let config = ProjectConfig::read(tsconfig_path, true)?;
        let option_diagnostics =
            ng_transform::transform::option_diagnostics(&config.options);
        let root_dir = tsconfig_path
            .parent()
            .unwrap_or_else(|| Path::new("/"))
            .to_path_buf();
        let project = Project::open(tsconfig_path, config, true, &root_dir)?;
        let session = IncrementalSession::new(project, option_diagnostics, false, false, true);
        Ok(Self {
            tsconfig_path: tsconfig_path.to_path_buf(),
            session,
            dirty: true,
            inspections: HashMap::new(),
            parsed_tcbs: HashMap::new(),
            template_to_owners: HashMap::new(),
        })
    }

    /// Ensures the incremental compilation pass has run and caches are fresh.
    pub fn ensure_ready(&mut self) -> Result<(), String> {
        if !self.dirty {
            return Ok(());
        }
        let _ = self.session.compile()?;
        self.dirty = false;
        self.rebuild_template_owner_index();
        Ok(())
    }

    /// Applies unsaved buffer edits (LSP `didOpen`/`didChange`).
    pub fn update_file_content(&mut self, updates: Vec<FileUpdate>) -> Result<Vec<String>, String> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        for u in &updates {
            let norm = canonicalize_path(&u.file_path);
            self.inspections.remove(&norm);
            self.parsed_tcbs.remove(&norm);
            // If an external template changed, evict its owning TS file's caches too.
            if let Some(owners) = self.template_to_owners.get(&norm) {
                for owner in owners {
                    self.inspections.remove(&owner.ts_file_path);
                    self.parsed_tcbs.remove(&owner.ts_file_path);
                }
            }
        }
        let invalidated = self.session.update_file_content(updates)?;
        for inv in &invalidated {
            let norm = canonicalize_path(inv);
            self.inspections.remove(&norm);
            self.parsed_tcbs.remove(&norm);
        }
        self.dirty = true;
        Ok(invalidated)
    }

    /// Applies on-disk file invalidations (LSP `didChangeWatchedFiles` / `didClose`).
    pub fn invalidate_files(
        &mut self,
        updates: Vec<FileInvalidation>,
    ) -> Result<Vec<String>, String> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        for u in &updates {
            let norm = canonicalize_path(&u.file_path);
            self.inspections.remove(&norm);
            self.parsed_tcbs.remove(&norm);
            if let Some(owners) = self.template_to_owners.get(&norm) {
                for owner in owners {
                    self.inspections.remove(&owner.ts_file_path);
                    self.parsed_tcbs.remove(&owner.ts_file_path);
                }
            }
        }
        let invalidated = self.session.invalidate_files(updates)?;
        for inv in &invalidated {
            let norm = canonicalize_path(inv);
            self.inspections.remove(&norm);
            self.parsed_tcbs.remove(&norm);
        }
        self.dirty = true;
        Ok(invalidated)
    }

    fn rebuild_template_owner_index(&mut self) {
        self.template_to_owners.clear();
        for (ts_path, meta) in self.session.metadata_by_file() {
            let norm_ts = canonicalize_path(ts_path);
            for cls in &meta.classes {
                let Some(class_name) = &cls.class_name else {
                    continue;
                };
                let Some(comp) = &cls.component else {
                    continue;
                };
                let Some(tpl_url) = &comp.template_url else {
                    continue;
                };
                if tpl_url.resolved_path.is_empty() {
                    continue;
                }
                let norm_tpl = canonicalize_path(&tpl_url.resolved_path);
                self.template_to_owners.entry(norm_tpl).or_default().push(
                    TemplateOwner {
                        ts_file_path: norm_ts.clone(),
                        class_name: class_name.clone(),
                        class_key: make_class_key(class_name, cls.span.start),
                        symbol_id: cls.symbol_id,
                    },
                );
            }
        }
    }

    /// Reads the current content of `file_path` through the analyzer's overlay filesystem.
    pub fn get_file_content(&self, file_path: &str) -> Result<String, String> {
        self.session.project().read_file(Path::new(file_path))
    }

    /// Resolves an external `.html`/`.ng.html` template path to its owning `.ts` component.
    pub fn get_ts_file_for_template(&self, html_path: &str) -> Option<TemplateOwner> {
        let norm = canonicalize_path(html_path);
        self.template_to_owners
            .get(&norm)
            .and_then(|v| v.first().cloned())
    }

    /// Returns all TS files tracked in this project.
    pub fn all_ts_files(&self) -> Vec<String> {
        self.session
            .compiled_files()
            .keys()
            .cloned()
            .collect()
    }

    /// Returns whether `file_path` belongs to this project (either as TS source or template).
    pub fn owns_file(&self, file_path: &str) -> bool {
        let norm = canonicalize_path(file_path);
        if norm.ends_with(".html") {
            return self.template_to_owners.contains_key(&norm);
        }
        self.session.metadata_by_file().contains_key(&norm)
            || self.session.compiled_file(&norm).is_some()
    }

    pub fn get_class_metadata(&self, ts_file_path: &str) -> Option<&AnalysisResult> {
        let norm = canonicalize_path(ts_file_path);
        self.session
            .class_metadata(&norm)
            .or_else(|| self.session.class_metadata(ts_file_path))
    }

    pub fn get_tcb_for_file(&self, ts_file_path: &str) -> Option<&str> {
        let norm = canonicalize_path(ts_file_path);
        self.session
            .compiled_file(&norm)
            .or_else(|| self.session.compiled_file(ts_file_path))
            .and_then(|rec| rec.tcb_code.as_deref())
    }

    pub fn get_template_targets(&self, ts_file_path: &str) -> &[TcbTemplateTarget] {
        let norm = canonicalize_path(ts_file_path);
        self.session
            .compiled_file(&norm)
            .or_else(|| self.session.compiled_file(ts_file_path))
            .map(|rec| rec.template_targets.as_slice())
            .unwrap_or(&[])
    }

    /// Maps `type_check_id` → template path (`templateUrl` resolved path, or `ts_file_path`).
    pub fn get_type_check_id_to_template_map(&self, ts_file_path: &str) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for target in self.get_template_targets(ts_file_path) {
            let tpl = target
                .template_url_resolved_path
                .clone()
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| ts_file_path.to_string());
            map.insert(target.type_check_id.clone(), canonicalize_path(&tpl));
        }
        map
    }

    /// Maps `class_key` (`ClassName:spanStart`) → `type_check_id` (`tcb1`, etc.).
    pub fn get_class_key_to_type_check_id(&self, ts_file_path: &str) -> HashMap<String, String> {
        let mut map = HashMap::new();
        let targets = self.get_template_targets(ts_file_path);
        if let Some(meta) = self.get_class_metadata(ts_file_path) {
            for cls in &meta.classes {
                if let Some(name) = &cls.class_name {
                    let key = make_class_key(name, cls.span.start);
                    if let Some(t) = targets.iter().find(|t| t.class_name == *name) {
                        map.insert(key, t.type_check_id.clone());
                    }
                }
            }
        }
        map
    }

    /// Returns the OXC-parsed [`ParsedTcb`] for `ts_file_path`, parsing and caching it lazily.
    pub fn get_parsed_tcb(&mut self, ts_file_path: &str) -> Option<&ParsedTcb> {
        let norm = canonicalize_path(ts_file_path);
        if !self.parsed_tcbs.contains_key(&norm) {
            let tcb_code = self.get_tcb_for_file(&norm)?.to_string();
            let tcb_path = get_tcb_path(&norm);
            self.parsed_tcbs
                .insert(norm.clone(), ParsedTcb::parse(tcb_path, tcb_code));
        }
        self.parsed_tcbs.get(&norm)
    }

    /// Returns the parsed templates + `AdaptedTcbInput` for `ts_file_path`, caching lazily.
    pub fn get_inspection(&mut self, ts_file_path: &str) -> Result<Option<&FileTemplateInspection>, String> {
        let norm = canonicalize_path(ts_file_path);
        if !self.inspections.contains_key(&norm) {
            let Some(insp) = self.session.project().inspect_file_for_ls(Path::new(&norm))? else {
                return Ok(None);
            };
            self.inspections.insert(norm.clone(), insp);
        }
        Ok(self.inspections.get(&norm))
    }

    /// Returns the [`ComponentTemplateInspection`] for `(ts_file_path, class_key)`.
    pub fn get_component_inspection(
        &mut self,
        ts_file_path: &str,
        class_key: &str,
    ) -> Result<Option<&ComponentTemplateInspection>, String> {
        let Some(insp) = self.get_inspection(ts_file_path)? else {
            return Ok(None);
        };
        Ok(insp.components.iter().find(|c| c.class_key == class_key))
    }

    /// Returns all Angular diagnostics (analyzer + template parse + OOB + DOM schema + 13 AST
    /// extended diagnostics + `NG8113`) keyed by target file path.
    pub fn get_angular_diagnostics_map(&self) -> BTreeMap<String, Vec<NgDiagnostic>> {
        self.session.current_diagnostics_map()
    }

    /// Resolves [`QuerySetup`] for a cursor at `(file_path, position)` — port of `getSetup` in
    /// `type_checker_setup.ts`.
    pub fn resolve_setup(
        &mut self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<QuerySetup>, String> {
        self.ensure_ready()?;
        let norm_file = canonicalize_path(file_path);
        let file_content = match self.get_file_content(&norm_file) {
            Ok(c) => c,
            Err(_) => return Ok(None),
        };
        let byte_offset = position_to_byte_offset(&file_content, position);

        let (ts_file_path, cls_meta, is_host_binding): (String, ClassMetadata, bool) =
            if norm_file.ends_with(".html") {
                let Some(owner) = self.get_ts_file_for_template(&norm_file) else {
                    return Ok(None);
                };
                let Some(meta) = self.get_class_metadata(&owner.ts_file_path) else {
                    return Ok(None);
                };
                let Some(cls) = meta
                    .classes
                    .iter()
                    .find(|c| c.symbol_id == owner.symbol_id)
                    .cloned()
                else {
                    return Ok(None);
                };
                (owner.ts_file_path, cls, false)
            } else {
                let Some(meta) = self.get_class_metadata(&norm_file) else {
                    return Ok(None);
                };
                let mut found: Option<(ClassMetadata, bool)> = None;
                for cls in &meta.classes {
                    if let Some(comp) = &cls.component {
                        if let Some(span) = &comp.template_content_span {
                            if byte_offset >= span.start as usize
                                && byte_offset <= span.end as usize
                            {
                                found = Some((cls.clone(), false));
                                break;
                            }
                        }
                    }
                    if is_position_in_host_binding(cls, byte_offset) {
                        found = Some((cls.clone(), true));
                        break;
                    }
                }
                let Some((cls, is_hb)) = found else {
                    return Ok(None);
                };
                (norm_file.clone(), cls, is_hb)
            };

        let Some(class_name) = cls_meta.class_name.clone() else {
            return Ok(None);
        };
        let class_key = make_class_key(&class_name, cls_meta.span.start);
        let tcb_map = self.get_class_key_to_type_check_id(&ts_file_path);
        let type_check_id = tcb_map
            .get(&class_key)
            .cloned()
            .unwrap_or_else(|| "tcb1".to_string());
        let tcb_path = get_tcb_path(&ts_file_path);

        // Ensure TCB exists for this TS file (may be absent only if no templates/host bindings).
        if self.get_tcb_for_file(&ts_file_path).is_none() {
            return Ok(None);
        }

        Ok(Some(QuerySetup {
            ts_file_path,
            class_name,
            class_key,
            class_span_start: cls_meta.span.start,
            type_check_id,
            file_content,
            byte_offset,
            is_host_binding,
            tcb_path,
        }))
    }
}
