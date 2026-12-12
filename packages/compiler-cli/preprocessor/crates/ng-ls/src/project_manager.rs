//! Multi-project workspace manager — port of
//! `ngp-vscode-ng-language-service/server/src/project_manager.ts`.
//!
//! Supports both:
//! - Explicit Cider project lifecycle (`$/syncProject` / `$/closeProject`), and
//! - Automatic OSS `tsconfig.json` discovery (via `TsGoBackend::get_default_project_for_file`,
//!   loaded-project ownership lookup, and ancestor `tsconfig.json` search).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ng_analyze::{FileInvalidation, FileUpdate};

use crate::language_service::LanguageService;
use crate::text::canonicalize_path;
use crate::tsgo_backend::TsGoBackend;

pub struct ProjectManager {
    projects: HashMap<String, LanguageService>,
    backend: Arc<dyn TsGoBackend>,
}

impl ProjectManager {
    pub fn new(backend: Arc<dyn TsGoBackend>) -> Self {
        Self {
            projects: HashMap::new(),
            backend,
        }
    }

    pub fn backend(&self) -> &Arc<dyn TsGoBackend> {
        &self.backend
    }

    pub fn loaded_tsconfig_paths(&self) -> Vec<String> {
        self.projects.keys().cloned().collect()
    }

    /// Explicitly opens or refreshes a project for `tsconfig_path` (Cider `$/syncProject` or
    /// direct load).
    pub fn sync_project(&mut self, tsconfig_path: &str) -> Result<&mut LanguageService, String> {
        let norm = canonicalize_path(tsconfig_path);
        if !self.projects.contains_key(&norm) {
            let mut ls = LanguageService::open(Path::new(&norm), self.backend.clone())?;
            ls.ensure_ready()?;
            self.projects.insert(norm.clone(), ls);
        }
        Ok(self.projects.get_mut(&norm).unwrap())
    }

    /// Closes and drops a loaded project (Cider `$/closeProject`).
    pub fn close_project(&mut self, tsconfig_path: &str) -> bool {
        let norm = canonicalize_path(tsconfig_path);
        self.projects.remove(&norm).is_some()
    }

    /// Resolves and returns the [`LanguageService`] owning `file_path`, loading its
    /// `tsconfig.json` lazily if not yet open.
    pub fn get_project_for_file(&mut self, file_path: &str) -> Result<Option<&mut LanguageService>, String> {
        let norm = canonicalize_path(file_path);
        if norm.ends_with(".json") {
            return self.sync_project(&norm).map(Some);
        }

        // 1. Check already-loaded projects first.
        let mut owner_key: Option<String> = None;
        for (tsconfig, ls) in &mut self.projects {
            let _ = ls.ensure_ready();
            if ls.session.owns_file(&norm) {
                owner_key = Some(tsconfig.clone());
                break;
            }
        }
        if let Some(key) = owner_key {
            return Ok(self.projects.get_mut(&key));
        }

        // 2. Ask TS7 backend or walk ancestor directories for `tsconfig.json`.
        let tsconfig = self.resolve_tsconfig_path(&norm)?;
        let Some(tsconfig) = tsconfig else {
            return Ok(None);
        };

        let norm_ts = canonicalize_path(&tsconfig);
        self.sync_project(&norm_ts)?;
        let ls = self.projects.get_mut(&norm_ts).unwrap();
        if norm.ends_with(".html") && ls.session.get_ts_file_for_template(&norm).is_none() {
            return Ok(None);
        }
        Ok(Some(ls))
    }

    /// Broadcasts unsaved buffer content updates to all loaded projects that care about these files.
    pub fn update_file_content(&mut self, updates: Vec<FileUpdate>) -> Result<(), String> {
        if updates.is_empty() {
            return Ok(());
        }
        for ls in self.projects.values_mut() {
            let _ = ls.update_file_content(updates.clone());
        }
        Ok(())
    }

    /// Broadcasts disk file invalidations to all loaded projects.
    pub fn invalidate_files(&mut self, updates: Vec<FileInvalidation>) -> Result<(), String> {
        if updates.is_empty() {
            return Ok(());
        }
        for ls in self.projects.values_mut() {
            let _ = ls.invalidate_files(updates.clone());
        }
        Ok(())
    }

    fn resolve_tsconfig_path(&self, file_path: &str) -> Result<Option<String>, String> {
        // Prefer TS7's authoritative project assignment when available.
        if let Ok(Some(tsconfig)) = self.backend.get_default_project_for_file(file_path) {
            if Path::new(&tsconfig).is_file() {
                return Ok(Some(tsconfig));
            }
        }
        // Cold-start `.html` fallback (TS#64610): probe sibling `.ts` file before walking ancestors.
        if file_path.ends_with(".html") {
            let sibling_ts = if let Some(stem) = file_path.strip_suffix(".ng.html") {
                format!("{stem}.ts")
            } else if let Some(stem) = file_path.strip_suffix(".html") {
                format!("{stem}.ts")
            } else {
                String::new()
            };
            if !sibling_ts.is_empty() && Path::new(&sibling_ts).is_file() {
                if let Ok(Some(tsconfig)) = self.backend.get_default_project_for_file(&sibling_ts) {
                    if Path::new(&tsconfig).is_file() {
                        return Ok(Some(tsconfig));
                    }
                }
            }
        }
        Ok(find_nearest_tsconfig(Path::new(file_path))
            .map(|p| canonicalize_path(&p.to_string_lossy())))
    }
}

fn find_nearest_tsconfig(file_path: &Path) -> Option<PathBuf> {
    let mut dir = file_path.parent()?;
    loop {
        for candidate in ["tsconfig.app.json", "tsconfig.json"] {
            let p = dir.join(candidate);
            if p.is_file() {
                return Some(p);
            }
        }
        dir = dir.parent()?;
    }
}
