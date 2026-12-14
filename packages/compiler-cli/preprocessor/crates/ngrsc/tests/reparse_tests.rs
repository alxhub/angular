//! Re-parses everything the Rust pipeline emits for the golden corpus.
//!
//! The golden tests only cover registered cases and compare text. This sweep compiles every
//! TypeScript input of every `test/golden/**/source.md`, registered or not, in both pipeline
//! modes, and asserts each output parses as TypeScript with no syntax errors. A miscompile that
//! yields invalid code (a duplicate `const`, an unparenthesized `??` mixed with `&&`, a raw
//! newline inside a string literal) fails here even when no golden pins that case.

use std::fs;
use std::path::{Path, PathBuf};

/// Golden cases (directory relative to `test/golden`) whose Rust output is known not to
/// re-parse, each with the reason. An entry whose case starts passing fails the test, so the list
/// can't go stale.
const KNOWN_FAILURES: &[(&str, &str)] = &[];

fn golden_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/golden");
    if manifest.is_dir() {
        return manifest;
    }
    PathBuf::from("packages/compiler-cli/preprocessor/test/golden")
}

fn collect_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_sources(&path, out);
        } else if path.file_name().is_some_and(|n| n == "source.md") {
            out.push(path);
        }
    }
}

/// Splits a `source.md` into `(path, content)` pairs, one per `# /path` + fenced block.
fn source_files(md: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    let mut lines = md.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(path) = line.strip_prefix("# /") else {
            continue;
        };
        if !lines.peek().is_some_and(|l| l.starts_with("```")) {
            continue;
        }
        lines.next();
        let mut content = Vec::new();
        for body in lines.by_ref() {
            if body.starts_with("```") {
                break;
            }
            content.push(body);
        }
        files.push((path.trim().to_string(), content.join("\n")));
    }
    files
}

fn options_for(md: &str, files: &[(String, String)]) -> ng_transform::TransformOptions {
    let mut external_resources = std::collections::HashMap::new();
    for (path, content) in files {
        external_resources.insert(path.clone(), content.clone());
        external_resources.insert(format!("./{path}"), content.clone());
    }
    ng_transform::TransformOptions {
        enable_template_source_locations: md.contains("\"enableTemplateSourceLocations\": true"),
        legacy_optional_chaining: md.contains("\"legacyOptionalChaining\": true"),
        external_runtime_styles: md.contains("\"externalRuntimeStyles\": true"),
        external_resources,
        i18n_use_external_ids: None,
        enable_i18n_legacy_message_id_format: md
            .contains("\"enableI18nLegacyMessageIdFormat\": true"),
        i18n_normalize_line_endings_in_icus: md
            .contains("\"i18nNormalizeLineEndingsInICUs\": true"),
        ..Default::default()
    }
}

/// A pipeline entry point: `(source, file name, options) -> emitted file`.
type Transform = fn(&str, &str, ng_transform::TransformOptions) -> Result<String, String>;

fn syntax_errors(code: &str) -> Vec<String> {
    let allocator = oxc_allocator::Allocator::default();
    let ret = oxc_parser::Parser::new(&allocator, code, oxc_span::SourceType::ts()).parse();
    if !ret.diagnostics.has_errors() && !ret.panicked {
        return Vec::new();
    }
    ret.diagnostics.iter().map(|d| d.to_string()).collect()
}

#[test]
fn every_emitted_golden_output_reparses() {
    let mut sources = Vec::new();
    collect_sources(&golden_root(), &mut sources);
    assert!(!sources.is_empty(), "no golden sources found");

    let root = golden_root();
    let mut failures = Vec::new();
    let mut known_failing = std::collections::BTreeSet::new();
    let mut checked = 0;
    // Pipeline panics on unsupported inputs are expected here; keep them out of the log.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for source in &sources {
        let md = fs::read_to_string(source).expect("read source.md");
        let case = source
            .parent()
            .and_then(|dir| dir.strip_prefix(&root).ok())
            .map(|dir| dir.to_string_lossy().into_owned())
            .unwrap_or_default();
        let known = KNOWN_FAILURES.iter().any(|(name, _)| *name == case);
        let files = source_files(&md);
        let options = options_for(&md, &files);
        for (path, content) in &files {
            if !path.ends_with(".ts") || path.ends_with(".d.ts") {
                continue;
            }
            let file_name = Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(path);
            let transforms: [(&str, Transform); 2] = [
                (
                    "local",
                    ng_transform::transform_component_file_local_with_options,
                ),
                (
                    "optimized",
                    ng_transform::transform_component_file_with_options,
                ),
            ];
            for (mode, transform) in transforms {
                // Inputs the Rust pipeline rejects (an `Err` or, until the pipeline grows an error
                // channel, a panic) are not emitted; only emitted code is checked.
                let run = || transform(content, file_name, options.clone());
                let Ok(Ok(output)) = std::panic::catch_unwind(run) else {
                    continue;
                };
                checked += 1;
                let errors = syntax_errors(&output);
                if errors.is_empty() {
                    continue;
                }
                if known {
                    known_failing.insert(case.clone());
                } else {
                    failures.push(format!("{case} ({mode}) {path}: {errors:?}"));
                }
            }
        }
    }
    std::panic::set_hook(default_hook);
    assert!(checked > 0, "no outputs were checked");
    for (name, _) in KNOWN_FAILURES {
        if !known_failing.contains(*name) {
            failures.push(format!(
                "{name}: listed in KNOWN_FAILURES but re-parses now"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} re-parse failures across {checked} emitted outputs:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
