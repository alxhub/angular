//! Resolving a target inside an Angular CLI workspace to its project's tsconfig: a port of
//! `resolveWorkspaceConfig` (`src/workspace.ts`), as `main.ts` uses it.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

/// The parts of `WorkspaceConfig` that `main.ts` reads. `resolveWorkspaceConfig` also returns the
/// project root, the build target's entry point, `index.html`, assets and styles, and the
/// tsconfig's compiler options; `main.ts` reads none of the former, and ngrsc reads the compiler options from
/// `tsConfig` itself (`ProjectConfig::read`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WorkspaceConfig {
    /// The directory of `angular.json`.
    pub workspace_root: PathBuf,
    /// The absolute path of the project's build target's `tsConfig`.
    pub ts_config: PathBuf,
}

/// `resolveWorkspaceConfig(targetPath)`: finds the nearest `angular.json` at or above the target
/// (its directory, when the target is a file), picks the workspace project containing the
/// target (the one with the longest root; else the first application project, else the first
/// project) and returns its build target's tsconfig.
///
/// `Ok(None)` when there is no `angular.json`, or when it does not parse (with a warning, as
/// `resolveWorkspaceConfig` warns). An `angular.json` that cannot be read, has no projects, or
/// whose chosen project has no build target or no `tsConfig` is an error.
pub(crate) fn resolve_workspace_config(
    target_path: &Path,
) -> Result<Option<WorkspaceConfig>, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let absolute_target = resolve(&cwd, target_path);
    let is_file = absolute_target.is_file();
    let start = if is_file {
        absolute_target.parent().unwrap_or(&absolute_target)
    } else {
        &absolute_target
    };

    let Some(angular_json_path) = start
        .ancestors()
        .map(|dir| dir.join("angular.json"))
        .find(|candidate| candidate.exists())
    else {
        return Ok(None);
    };

    let workspace_root = angular_json_path
        .parent()
        .unwrap_or(Path::new("/"))
        .to_path_buf();
    let mut content = std::fs::read_to_string(&angular_json_path)
        .map_err(|e| format!("Cannot read {}: {e}", angular_json_path.display()))?;
    let workspace = json_strip_comments::strip(&mut content)
        .ok()
        .and_then(|()| serde_json::from_str::<Value>(&content).ok());
    let Some(workspace) = workspace else {
        #[allow(clippy::print_stderr)]
        {
            eprintln!(
                "Warning: Failed to parse angular.json at {}",
                angular_json_path.display()
            );
        }
        return Ok(None);
    };

    let empty = Map::new();
    let projects = workspace
        .get("projects")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    if projects.is_empty() {
        return Err(format!(
            "No projects found in {}",
            angular_json_path.display()
        ));
    }
    let project_root_of = |project: &Value| {
        project
            .get("root")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };

    // 1. Find all projects that contain the target path.
    let normalize = |path: &Path| -> PathBuf {
        if cfg!(any(target_os = "windows", target_os = "macos")) {
            PathBuf::from(path.to_string_lossy().to_lowercase())
        } else {
            path.to_path_buf()
        }
    };
    let normalized_target = normalize(&absolute_target);
    let mut matching_projects: Vec<(&String, &Value)> = projects
        .iter()
        .filter(|(_, project)| {
            let project_root_abs = resolve(&workspace_root, project_root_of(project));
            // The target is strictly inside or equal to the project root.
            normalized_target.starts_with(normalize(&project_root_abs))
        })
        .collect();
    // Sort by root length descending to get the most specific match (e.g. 'projects/app' wins
    // over ''). The sort is stable, as `Array.prototype.sort` is.
    matching_projects.sort_by_key(|(_, project)| std::cmp::Reverse(project_root_of(project).len()));

    // 2. Fall back to the first application project, or just the first project.
    let (project_name, project) = matching_projects
        .first()
        .copied()
        .or_else(|| {
            projects.iter().find(|(_, project)| {
                project.get("projectType").and_then(Value::as_str) == Some("application")
            })
        })
        .or_else(|| projects.iter().next())
        .expect("projects is not empty");

    let build_target = project
        .get("architect")
        .and_then(|architect| architect.get("build"))
        .or_else(|| {
            project
                .get("targets")
                .and_then(|targets| targets.get("build"))
        })
        .filter(|build| truthy(build));
    let Some(build_target) = build_target else {
        return Err(format!(
            "Project {project_name} does not have a build target in {}",
            angular_json_path.display()
        ));
    };

    let ts_config = build_target
        .get("options")
        .and_then(|options| options.get("tsConfig"))
        .filter(|ts_config| truthy(ts_config));
    let Some(ts_config) = ts_config else {
        return Err(format!(
            "Project {project_name} build target does not specify a tsConfig in {}",
            angular_json_path.display()
        ));
    };
    // `path.resolve` stringifies a non-string argument.
    let ts_config = match ts_config {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };

    Ok(Some(WorkspaceConfig {
        ts_config: resolve(&workspace_root, &ts_config),
        workspace_root,
    }))
}

/// JavaScript truthiness of a JSON value.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `path.resolve(base, relative)`: `relative` joined onto the absolute `base` (or `relative`
/// itself when absolute), with `.` and `..` segments normalized away.
pub(crate) fn resolve(base: &Path, relative: impl AsRef<Path>) -> PathBuf {
    let joined = base.join(relative);
    let mut resolved = PathBuf::new();
    for component in joined.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                resolved.pop();
            }
            other => resolved.push(other),
        }
    }
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh directory under the system temp dir, removed when dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("ngrsc-workspace-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }

        fn write(&self, path: &str, content: &str) -> PathBuf {
            let path = self.0.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, content).unwrap();
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const TWO_PROJECTS: &str = r#"{
        // Comments are allowed.
        "projects": {
            "lib": {
                "root": "projects/lib",
                "projectType": "library",
                "architect": {"build": {"options": {"tsConfig": "projects/lib/tsconfig.lib.json"}}}
            },
            "app": {
                "root": "",
                "projectType": "application",
                "architect": {"build": {"options": {"tsConfig": "tsconfig.app.json"}}}
            }
        }
    }"#;

    #[test]
    fn no_angular_json_is_none() {
        let dir = TempDir::new("none");
        let target = dir.write("tsconfig.json", "{}");
        assert_eq!(resolve_workspace_config(&target).unwrap(), None);
    }

    #[test]
    fn angular_json_resolves_to_the_application_project() {
        let dir = TempDir::new("app");
        let angular_json = dir.write("angular.json", TWO_PROJECTS);
        let config = resolve_workspace_config(&angular_json).unwrap().unwrap();
        assert_eq!(config.workspace_root, dir.0);
        // Only the app's root ('') contains `angular.json`.
        assert_eq!(config.ts_config, dir.0.join("tsconfig.app.json"));
    }

    #[test]
    fn the_most_specific_project_root_wins() {
        let dir = TempDir::new("specific");
        dir.write("angular.json", TWO_PROJECTS);
        let lib_dir = dir.0.join("projects/lib/src");
        std::fs::create_dir_all(&lib_dir).unwrap();
        let config = resolve_workspace_config(&lib_dir).unwrap().unwrap();
        assert_eq!(
            config.ts_config,
            dir.0.join("projects/lib/tsconfig.lib.json")
        );
    }

    #[test]
    fn falls_back_to_the_first_application_project() {
        let dir = TempDir::new("fallback");
        let angular_json = dir.write(
            "angular.json",
            r#"{"projects": {
                "lib": {"root": "a", "projectType": "library",
                        "architect": {"build": {"options": {"tsConfig": "a/tsconfig.json"}}}},
                "app": {"root": "b", "projectType": "application",
                        "targets": {"build": {"options": {"tsConfig": "b/tsconfig.json"}}}}
            }}"#,
        );
        let config = resolve_workspace_config(&angular_json).unwrap().unwrap();
        assert_eq!(config.ts_config, dir.0.join("b/tsconfig.json"));
    }

    #[test]
    fn unparsable_angular_json_is_none() {
        let dir = TempDir::new("unparsable");
        let angular_json = dir.write("angular.json", "{ not json");
        assert_eq!(resolve_workspace_config(&angular_json).unwrap(), None);
    }

    #[test]
    fn invalid_workspaces_are_errors() {
        let dir = TempDir::new("invalid");
        let angular_json = dir.write("angular.json", r#"{"projects": {}}"#);
        let err = resolve_workspace_config(&angular_json).unwrap_err();
        assert!(err.starts_with("No projects found in "), "{err}");

        dir.write("angular.json", r#"{"projects": {"app": {"root": ""}}}"#);
        let err = resolve_workspace_config(&angular_json).unwrap_err();
        assert!(
            err.starts_with("Project app does not have a build target in "),
            "{err}"
        );

        dir.write(
            "angular.json",
            r#"{"projects": {"app": {"root": "", "architect": {"build": {"options": {}}}}}}"#,
        );
        let err = resolve_workspace_config(&angular_json).unwrap_err();
        assert!(
            err.starts_with("Project app build target does not specify a tsConfig in "),
            "{err}"
        );
    }
}
