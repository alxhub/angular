//! Reading the golden cases (`test/golden/<case>/source.md`).

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// The preprocessor package root directory (`packages/compiler-cli/preprocessor`).
pub fn repo_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if manifest.join("test/golden").is_dir() {
        return manifest;
    }
    PathBuf::from("packages/compiler-cli/preprocessor")
}

/// The top-level golden cases (`test/golden/<case>`) whose project has a `tsconfig.json`.
pub fn project_cases() -> Vec<String> {
    let mut cases: Vec<String> = std::fs::read_dir(repo_root().join("test/golden"))
        .expect("test/golden")
        .filter_map(Result::ok)
        .filter(|entry| {
            std::fs::read_to_string(entry.path().join("source.md"))
                .is_ok_and(|md| md.lines().any(|line| line.trim() == "# /tsconfig.json"))
        })
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    cases.sort();
    cases
}

/// The files of a golden's `source.md`: each `# /<path>` heading followed by a code fence, by
/// path relative to the project root.
pub fn source_files(case: &str) -> Vec<(String, String)> {
    let md = std::fs::read_to_string(repo_root().join("test/golden").join(case).join("source.md"))
        .unwrap_or_else(|e| panic!("{case}: {e}"));
    let mut files = Vec::new();
    let mut lines = md.lines();
    while let Some(line) = lines.next() {
        let Some(path) = line.strip_prefix("# /") else {
            continue;
        };
        // Like the TS parser, allow blank lines between the heading and its fence.
        let fence = lines.by_ref().find(|line| !line.trim().is_empty());
        if !fence.is_some_and(|fence| fence.starts_with("```")) {
            continue;
        }
        let mut content = String::new();
        for line in lines.by_ref() {
            if line.starts_with("```") {
                break;
            }
            content.push_str(line);
            content.push('\n');
        }
        files.push((path.trim().to_string(), content));
    }
    files
}
