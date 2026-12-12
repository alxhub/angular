//! The xi18n operation: extracting the i18n messages of a project's component templates into a
//! message file. Mirrors ngtsc's `NgtscProgram.emitXi18n` (`ngtsc/program.ts`), the traversal of
//! `NgCompiler.xi18n` / `TraitCompiler.xi18n` with the component handler's `xi18n` hook, and
//! `i18nExtract` / `i18nSerialize` (`transformers/i18n.ts`).

use std::path::{Component, Path, PathBuf};

use ng_template_parser::i18n::serializers::{Serializer, Xliff, Xliff2, Xmb};
use ng_template_parser::i18n::MessageBundle;

use crate::project::Project;

/// The compiler options of the xi18n operation (`i18nOutFormat`, `i18nOutFile`, `i18nOutLocale`,
/// `i18nPreserveWhitespaceForLegacyExtraction`) and the `outDir` the message file is written
/// relative to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Xi18nOptions {
    /// `i18nOutFormat`: `xlf`/`xlif`/`xliff`, `xlf2`/`xliff2` or `xmb` (default `xlf`).
    pub format: Option<String>,
    /// `i18nOutFile` (default `messages.<extension>`).
    pub out_file: Option<String>,
    /// `i18nOutLocale`: the locale of the application.
    pub locale: Option<String>,
    /// `i18nPreserveWhitespaceForLegacyExtraction` (default `true`).
    pub preserve_whitespace: Option<bool>,
    /// `outDir`, absolute.
    pub out_dir: Option<PathBuf>,
}

impl Xi18nOptions {
    /// Reads the options from compiler options (`compilerOptions` merged with
    /// `angularCompilerOptions`, `outDir` already absolute).
    pub fn from_compiler_options(options: &serde_json::Value) -> Self {
        let string = |key: &str| {
            options
                .get(key)
                .and_then(serde_json::Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        Xi18nOptions {
            format: string("i18nOutFormat"),
            out_file: string("i18nOutFile"),
            locale: string("i18nOutLocale"),
            preserve_whitespace: options
                .get("i18nPreserveWhitespaceForLegacyExtraction")
                .and_then(serde_json::Value::as_bool),
            out_dir: string("outDir").map(PathBuf::from),
        }
    }
}

/// `NgtscProgram.emitXi18n`'s message bundle filled with the messages of the project
/// (`compiler.xi18n(ctx)`).
pub fn xi18n_bundle(project: &Project, options: &Xi18nOptions) -> Result<MessageBundle, String> {
    let mut bundle = MessageBundle::new(
        Vec::new(),
        Vec::new(),
        options.locale.clone(),
        options.preserve_whitespace.unwrap_or(true),
    );
    xi18n(project, &mut bundle)?;
    Ok(bundle)
}

/// A component template, as the component handler's `xi18n` hook hands it to the bundle:
/// `analysis.template.content` and `analysis.template.declaration.resolvedTemplateUrl`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Xi18nTemplate {
    pub content: String,
    pub url: String,
}

/// The templates of the project's components, in the order ngtsc's trait compiler visits their
/// classes: the program's files in TypeScript's order, the classes of a file in source order.
pub fn xi18n_templates(project: &Project) -> Result<Vec<Xi18nTemplate>, String> {
    let chunks = project.chunks()?;
    let mut files: std::collections::HashMap<PathBuf, ng_analyze::AnalysisResult> =
        std::collections::HashMap::new();
    for chunk in chunks {
        for file in chunk.files {
            files.insert(PathBuf::from(&file.file_path), file);
        }
    }

    let file_names = TypeScriptFileNames::new(project);
    let mut templates = Vec::new();
    for path in project.analyzer().program_files_in_typescript_order() {
        let Some(file) = files.get(&path) else {
            continue;
        };
        if file.file_path.ends_with(".d.ts") {
            continue;
        }
        for class in &file.classes {
            let Some(component) = &class.component else {
                continue;
            };
            // `createEmptyTemplate`: a template that did not resolve is empty.
            let content = component.template.clone().unwrap_or_default();
            let url = match &component.template_url {
                Some(template_url) => {
                    file_names.resource(&file.file_path, &template_url.resolved_path)
                }
                // An inline template's `resolvedTemplateUrl` is its component's file.
                None => file_names.source(&file.file_path),
            };
            templates.push(Xi18nTemplate { content, url });
        }
    }
    Ok(templates)
}

/// The file names TypeScript, and so ngtsc, knows the program's files by. The analyzer
/// canonicalizes paths (resolving symlinks), whereas TypeScript keeps a root file's name as the
/// tsconfig spells it (resolved against the tsconfig's directory) and resolves a `templateUrl`
/// against that name's directory. The names only show in the message sources, which a google3
/// execroot (a tree of symlinks into the source tree) makes visibly different.
struct TypeScriptFileNames {
    /// Canonical path of each root file listed in the tsconfig's `files`, to its name there.
    roots: std::collections::HashMap<PathBuf, PathBuf>,
}

impl TypeScriptFileNames {
    fn new(project: &Project) -> Self {
        let tsconfig_path = project.tsconfig_path();
        let base = tsconfig_path.parent().unwrap_or(Path::new("/"));
        let files: Vec<String> = std::fs::read_to_string(tsconfig_path)
            .ok()
            .and_then(|mut content| {
                json_strip_comments::strip(&mut content).ok()?;
                serde_json::from_str::<serde_json::Value>(&content).ok()
            })
            .and_then(|raw| {
                Some(
                    raw.get("files")?
                        .as_array()?
                        .iter()
                        .filter_map(|f| f.as_str().map(str::to_string))
                        .collect(),
                )
            })
            .unwrap_or_default();
        let roots = files
            .iter()
            .filter(|file| !file.ends_with(".d.ts"))
            .filter_map(|file| {
                let name = normalize(&base.join(file));
                let canonical = std::fs::canonicalize(&name).ok()?;
                (canonical != name).then_some((canonical, name))
            })
            .collect();
        Self { roots }
    }

    /// The name of a source file.
    fn source(&self, path: &str) -> String {
        self.roots.get(Path::new(path)).map_or_else(
            || path.to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }

    /// The name of a resource of the source file `containing_file`: its path relative to the
    /// file, from the file's name.
    fn resource(&self, containing_file: &str, resolved_path: &str) -> String {
        let containing_file = Path::new(containing_file);
        let (Some(name), Some(dir)) = (self.roots.get(containing_file), containing_file.parent())
        else {
            return resolved_path.to_string();
        };
        let (Some(relative), Some(name_dir)) =
            (pathdiff::diff_paths(resolved_path, dir), name.parent())
        else {
            return resolved_path.to_string();
        };
        normalize(&name_dir.join(relative))
            .to_string_lossy()
            .into_owned()
    }
}

/// `NgCompiler.xi18n(ctx)`: captures the messages of every component template.
pub fn xi18n(project: &Project, bundle: &mut MessageBundle) -> Result<(), String> {
    for template in xi18n_templates(project)? {
        // Parse errors are reported as diagnostics by the compilation itself; the template
        // then contributes no message (`Xi18nContext.updateFromTemplate` returns `void`).
        bundle.update_from_template(&template.content, &template.url);
    }
    Ok(())
}

/// The extension of a message file format (`i18nGetExtension`).
pub fn i18n_get_extension(format_name: &str) -> Result<&'static str, String> {
    match format_name.to_lowercase().as_str() {
        "xmb" => Ok("xmb"),
        "xlf" | "xlif" | "xliff" | "xlf2" | "xliff2" => Ok("xlf"),
        _ => Err(format!("Unsupported format \"{format_name}\"")),
    }
}

/// Writes the message file of the bundle (`i18nExtract`), returning its path. The format
/// defaults to XLIFF 1.2, the file to `messages.<extension>` in `outDir`, else in `base_path`.
pub fn i18n_extract(
    options: &Xi18nOptions,
    base_path: &Path,
    bundle: &MessageBundle,
) -> Result<PathBuf, String> {
    let format_name = options
        .format
        .as_deref()
        .filter(|format| !format.is_empty())
        .unwrap_or("xlf");
    // Checks the format and returns the extension
    let ext = i18n_get_extension(format_name)?;
    let content = i18n_serialize(bundle, format_name, Some(base_path));
    let dst_file = options
        .out_file
        .clone()
        .unwrap_or_else(|| format!("messages.{ext}"));
    let dst_path = resolve(options.out_dir.as_deref().unwrap_or(base_path), &dst_file);
    if let Some(parent) = dst_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
    }
    std::fs::write(&dst_path, content)
        .map_err(|e| format!("Cannot write {}: {e}", dst_path.display()))?;
    Ok(dst_path)
}

/// Serializes the bundle in the given format (`i18nSerialize`), with source paths relative to
/// `base_path` and `/`-separated. An unknown format serializes as XLIFF 1.2.
pub fn i18n_serialize(
    bundle: &MessageBundle,
    format_name: &str,
    base_path: Option<&Path>,
) -> String {
    let serializer: Box<dyn Serializer> = match format_name.to_lowercase().as_str() {
        "xmb" => Box::new(Xmb),
        "xliff2" | "xlf2" => Box::new(Xliff2),
        _ => Box::new(Xliff),
    };
    let base_path = base_path.map(Path::to_path_buf);
    let normalize = move |source_path: &str| path_normalizer(base_path.as_deref(), source_path);
    bundle.write(serializer.as_ref(), Some(&normalize))
}

/// `getPathNormalizer(basePath)`: removes the base path and always uses `/` as a separator.
fn path_normalizer(base_path: Option<&Path>, source_path: &str) -> String {
    let source_path = match base_path {
        Some(base_path) => relative(base_path, Path::new(source_path)),
        None => source_path.to_string(),
    };
    source_path
        .split(std::path::MAIN_SEPARATOR)
        .collect::<Vec<_>>()
        .join("/")
}

/// Node's `path.resolve(base, path)` for an absolute `base`.
fn resolve(base: &Path, path: &str) -> PathBuf {
    normalize(&base.join(path))
}

/// Node's `path.relative(from, to)`: both paths resolved (against the working directory when
/// relative) and normalized, then the shortest relative path between them; `""` when equal.
fn relative(from: &Path, to: &Path) -> String {
    let absolute = |p: &Path| {
        let p = if p.is_absolute() {
            p.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(p)
        };
        normalize(&p)
    };
    let (from, to) = (absolute(from), absolute(to));
    pathdiff::diff_paths(&to, &from)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| to.to_string_lossy().into_owned())
}

/// Lexically normalizes `.` and `..` segments, as Node's path functions do.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_extension_matches_upstream() {
        assert_eq!(i18n_get_extension("xmb"), Ok("xmb"));
        assert_eq!(i18n_get_extension("XLF"), Ok("xlf"));
        assert_eq!(i18n_get_extension("xliff2"), Ok("xlf"));
        assert_eq!(
            i18n_get_extension("json"),
            Err("Unsupported format \"json\"".to_string())
        );
    }

    #[test]
    fn normalizes_source_paths_against_the_base_path() {
        assert_eq!(
            path_normalizer(Some(Path::new("/a/b")), "/a/b/c/d.html"),
            "c/d.html"
        );
        assert_eq!(
            path_normalizer(Some(Path::new("/a/b/out")), "/a/b/c/d.html"),
            "../c/d.html"
        );
        assert_eq!(path_normalizer(None, "/a/b/c.ts"), "/a/b/c.ts");
    }
}
