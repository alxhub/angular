//! The project's diagnostics file, `<tsconfig without .json>.ngdiag.json`
//! (`getDiagnosticPath` and `serializeDiagnostics` in `src/hybrid_compiler.ts`), which
//! `ng_vfs_plugin` reports the diagnostics from.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use ng_analyze::NgDiagnostic;

/// `getDiagnosticPath`: the tsconfig's path with `.json` replaced by `.ngdiag.json` (or
/// `.ngdiag.json` appended).
pub(crate) fn diagnostic_path(tsconfig_path: &Path) -> PathBuf {
    let path = tsconfig_path.to_string_lossy();
    PathBuf::from(match path.strip_suffix(".json") {
        Some(stem) => format!("{stem}.ngdiag.json"),
        None => format!("{path}.ngdiag.json"),
    })
}

/// The diagnostics of a run, by the file each was recorded for (`HybridCompiler.diagnosticsMap`),
/// in the order the files were first recorded.
#[derive(Default)]
pub(crate) struct DiagnosticsMap {
    entries: Vec<(String, Vec<NgDiagnostic>)>,
}

impl DiagnosticsMap {
    /// `diagnosticsMap.set(path, diagnostics)`.
    pub(crate) fn set(&mut self, path: &str, diagnostics: Vec<NgDiagnostic>) {
        match self.entries.iter_mut().find(|(p, _)| p == path) {
            Some((_, existing)) => *existing = diagnostics,
            None => self.entries.push((path.to_string(), diagnostics)),
        }
    }

    /// Appends `diagnostic` to the diagnostics of `path`, as `HybridCompiler.processFile` records
    /// a processed file's diagnostics.
    pub(crate) fn push(&mut self, path: &str, diagnostic: NgDiagnostic) {
        match self.entries.iter_mut().find(|(p, _)| p == path) {
            Some((_, existing)) => existing.push(diagnostic),
            None => self.entries.push((path.to_string(), vec![diagnostic])),
        }
    }

    /// `HybridCompiler.getDiagnostics()`: every diagnostic except those anchored on a `.d.ts`
    /// (a build asking for the diagnostics of each of its source files never sees those),
    /// ordered by file path, then span start (no span first), keeping recording order for ties.
    pub(crate) fn diagnostics(&self) -> Vec<&NgDiagnostic> {
        let mut all: Vec<&NgDiagnostic> = self
            .entries
            .iter()
            .flat_map(|(analyzed_path, diagnostics)| {
                diagnostics.iter().filter(move |diag| {
                    !diag
                        .file_path
                        .as_deref()
                        .unwrap_or(analyzed_path)
                        .ends_with(".d.ts")
                })
            })
            .collect();
        all.sort_by(|a, b| {
            locale_compare(
                a.file_path.as_deref().unwrap_or(""),
                b.file_path.as_deref().unwrap_or(""),
            )
            .then_with(|| span_start(a).cmp(&span_start(b)))
        });
        all
    }
}

fn span_start(diag: &NgDiagnostic) -> i64 {
    diag.span.as_ref().map_or(-1, |span| i64::from(span.start))
}

/// A diagnostic as `.ngdiag.json` records it. Fields serialize in declaration order, as
/// `JSON.stringify` writes the object literal `serializeDiagnostics` builds.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SerializedDiagnostic<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    file_path: Option<&'a str>,
    category: &'static str,
    code: u32,
    message_text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    span: Option<SerializedSpan>,
    /// Left out when empty (`formatSerializedDiagnostic`).
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    related_information: &'a [ng_analyze::NgRelatedInformation],
}

/// `flattenNgDiagnosticMessage`: the message followed by its `next` chain, each on its own line
/// indented by two spaces.
fn flatten_message(diag: &NgDiagnostic) -> String {
    std::iter::once(diag.message_text.as_str())
        .chain(diag.next.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("\n  ")
}

#[derive(serde::Serialize)]
struct SerializedSpan {
    start: u32,
    end: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SerializedDiagnostics<'a> {
    tsconfig_path: &'a str,
    /// Left out when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    option_diagnostics: Vec<SerializedDiagnostic<'a>>,
    diagnostics: Vec<SerializedDiagnostic<'a>>,
}

/// `formatSerializedDiagnostic`.
fn format_serialized_diagnostic(diag: &NgDiagnostic) -> SerializedDiagnostic<'_> {
    SerializedDiagnostic {
        file_path: diag.file_path.as_deref(),
        category: if diag.category == 1 {
            "error"
        } else {
            "warning"
        },
        code: diag.code,
        message_text: flatten_message(diag),
        span: diag.span.as_ref().map(|span| SerializedSpan {
            start: span.start,
            end: span.end,
        }),
        related_information: &diag.related_information,
    }
}

/// `serializeDiagnostics`: the `.ngdiag.json` content, `JSON.stringify(..., null, 2)` with a
/// trailing newline. A diagnostic without a file path or span leaves the field out, as
/// `JSON.stringify` leaves out `undefined`.
///
/// `diagnostics` are `HybridCompiler.getDiagnostics()`. The compiler option diagnostics
/// (`verifyCompilerOptions`) are serialized separately, under `optionDiagnostics` (before
/// `diagnostics`, and only when there are any), so downstream consumers reading `diagnostics` for
/// per-file reporting do not mix option diagnostics into file diagnostics.
pub(crate) fn serialize(
    tsconfig_path: &Path,
    diagnostics: &[&NgDiagnostic],
    option_diagnostics: &[NgDiagnostic],
) -> String {
    let tsconfig_path = tsconfig_path.to_string_lossy();
    let file = SerializedDiagnostics {
        tsconfig_path: &tsconfig_path,
        option_diagnostics: option_diagnostics
            .iter()
            .map(format_serialized_diagnostic)
            .collect(),
        diagnostics: diagnostics
            .iter()
            .map(|diag| format_serialized_diagnostic(diag))
            .collect(),
    };
    let mut out = serde_json::to_string_pretty(&file).expect("JSON serializes");
    out.push('\n');
    out
}

/// The primary collation weight of an ASCII character in the root collation of ICU, which
/// `String.prototype.localeCompare` sorts by in Node: whitespace, then punctuation and symbols,
/// then digits, then letters (case-insensitively).
fn primary_weight(c: char) -> u32 {
    const ORDER: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz";
    let lower = c.to_ascii_lowercase();
    match ORDER.find(lower) {
        Some(index) if c.is_ascii() => index as u32,
        // TODO(parity): characters outside ASCII sort after it, by code point, rather than by
        // their ICU collation weights.
        _ => ORDER.len() as u32 + c as u32,
    }
}

/// `a.localeCompare(b)` for the paths diagnostics are recorded under: compares the primary
/// weights of the characters, then their case (lowercase first), then their code points.
pub(crate) fn locale_compare(a: &str, b: &str) -> Ordering {
    let primary = |s: &str| s.chars().map(primary_weight).collect::<Vec<_>>();
    let case = |s: &str| {
        s.chars()
            .map(|c| c.is_ascii_uppercase())
            .collect::<Vec<_>>()
    };
    primary(a)
        .cmp(&primary(b))
        .then_with(|| case(a).cmp(&case(b)))
        .then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_path_replaces_the_json_extension() {
        assert_eq!(
            diagnostic_path(Path::new("/a/b_tsconfig.ngp_pre.json")),
            PathBuf::from("/a/b_tsconfig.ngp_pre.ngdiag.json")
        );
        assert_eq!(
            diagnostic_path(Path::new("/a/tsconfig")),
            PathBuf::from("/a/tsconfig.ngdiag.json")
        );
    }

    #[test]
    fn locale_compare_orders_like_node() {
        // `[...].sort((a, b) => a.localeCompare(b))` in Node 22 (ICU 78).
        let mut paths = vec![
            "ab.ts", "a1.ts", "A/b.ts", "a/b.ts", "a.b.ts", "a-b.ts", "a_b.ts", "a b.ts",
        ];
        paths.sort_by(|a, b| locale_compare(a, b));
        assert_eq!(
            paths,
            vec!["a b.ts", "a_b.ts", "a-b.ts", "a.b.ts", "a/b.ts", "A/b.ts", "a1.ts", "ab.ts"]
        );
        assert_eq!(locale_compare("ab", "Aa"), Ordering::Greater);
        assert_eq!(locale_compare("a", "A"), Ordering::Less);
    }

    #[test]
    fn serializes_like_json_stringify() {
        let diag = NgDiagnostic {
            category: 1,
            code: 2008,
            message_text: "Could not find \"x\".".into(),
            file_path: Some("/p/a.ts".into()),
            span: Some(ng_analyze::SpanMetadata { start: 1, end: 4 }),
            next: Vec::new(),
            related_information: Vec::new(),
        };
        let no_location = NgDiagnostic {
            category: 0,
            code: 8000,
            message_text: "m".into(),
            file_path: None,
            span: None,
            next: Vec::new(),
            related_information: Vec::new(),
        };
        assert_eq!(
            serialize(Path::new("/p/tsconfig.json"), &[&diag, &no_location], &[]),
            r#"{
  "tsconfigPath": "/p/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/p/a.ts",
      "category": "error",
      "code": 2008,
      "messageText": "Could not find \"x\".",
      "span": {
        "start": 1,
        "end": 4
      }
    },
    {
      "category": "warning",
      "code": 8000,
      "messageText": "m"
    }
  ]
}
"#
        );
    }

    #[test]
    fn leaves_out_declaration_file_diagnostics() {
        let diag = |file_path: Option<&str>| NgDiagnostic {
            category: 1,
            code: 1010,
            message_text: String::new(),
            file_path: file_path.map(str::to_string),
            span: None,
            next: Vec::new(),
            related_information: Vec::new(),
        };
        let mut map = DiagnosticsMap::default();
        map.set("/p/lib.d.ts", vec![diag(None), diag(Some("/p/a.ts"))]);
        map.push("/p/a.ts", diag(Some("/p/dep.d.ts")));
        let kept = map.diagnostics();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].file_path.as_deref(), Some("/p/a.ts"));
    }
}
