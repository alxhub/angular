//! The source maps (`.ng.ts.map`) of the golden cases' compiled files:
//!
//! - every character of the original text the emit carries over unedited maps back to itself,
//!   when the map is decoded and looked up the way `ng_vfs_plugin` remaps a diagnostic
//!   (the segment at or before the position, offset by the column distance);
//! - the map is the one MagicString generates (`generateMap({file, source, includeContent:
//!   true})`, as `ngp.ts` calls it) for the same edits, byte for byte.

mod support;

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use ng_transform::source_map::{generate_map, SourceMapOptions};
use ng_transform::transform::SourceEdit;
use support::golden::{project_cases, repo_root, source_files};

/// A compiled `.ts` file of a golden case.
struct Compiled {
    name: String,
    original: String,
    code: String,
    edits: Vec<SourceEdit>,
}

/// Compiles every `.ts` source (not `.d.ts`) of every golden project case, in local
/// compilation mode with the case's files as its resources (as the golden harness does). Files
/// the compiler rejects are left out.
fn compiled_files() -> Vec<Compiled> {
    let mut compiled = Vec::new();
    for case in project_cases() {
        let files = source_files(&case);
        let resources: HashMap<String, String> = files
            .iter()
            .map(|(path, content)| (format!("/{path}"), content.clone()))
            .collect();
        for (path, content) in &files {
            if !path.ends_with(".ts") || path.ends_with(".d.ts") {
                continue;
            }
            let options = ng_transform::TransformOptions {
                external_resources: resources.clone(),
                ..Default::default()
            };
            let Ok(Ok(output)) = std::panic::catch_unwind(|| {
                ng_transform::transform_component_file_with_diagnostics(
                    content, path, options, true,
                )
            }) else {
                continue;
            };
            compiled.push(Compiled {
                name: format!("{case}/{path}"),
                original: content.clone(),
                code: output.code,
                edits: output.edits,
            });
        }
    }
    compiled
}

fn map_options(name: &str) -> (String, String) {
    let base = Path::new(name)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let output = format!("{}.ng.ts", base.strip_suffix(".ts").unwrap());
    (output, base)
}

/// Decodes a `mappings` string into `[generated column, original line, original column]`
/// segments per generated line.
fn decode_mappings(mappings: &str) -> Vec<Vec<[i64; 3]>> {
    const CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut state = [0i64; 4];
    mappings
        .split(';')
        .map(|line| {
            state[0] = 0;
            line.split(',')
                .filter(|segment| !segment.is_empty())
                .map(|segment| {
                    let mut fields = Vec::new();
                    let (mut value, mut shift) = (0i64, 0);
                    for c in segment.chars() {
                        let digit = CHARS.find(c).unwrap() as i64;
                        value |= (digit & 31) << shift;
                        if digit & 32 != 0 {
                            shift += 5;
                            continue;
                        }
                        fields.push(if value & 1 == 1 {
                            -(value >> 1)
                        } else {
                            value >> 1
                        });
                        (value, shift) = (0, 0);
                    }
                    for (s, f) in state.iter_mut().zip(&fields) {
                        *s += f;
                    }
                    [state[0], state[2], state[3]]
                })
                .collect()
        })
        .collect()
}

/// The zero-based line and UTF-16 column of every byte offset of `text` that starts a
/// character.
fn positions(text: &str) -> Vec<(i64, i64)> {
    let mut out = vec![(0, 0); text.len() + 1];
    let (mut line, mut column) = (0, 0);
    for (offset, c) in text.char_indices() {
        out[offset] = (line, column);
        if c == '\n' {
            line += 1;
            column = 0;
        } else {
            column += c.len_utf16() as i64;
        }
    }
    out[text.len()] = (line, column);
    out
}

/// The ranges of the original text the emit carried over unedited, as `(start, end)` in the
/// original and the offset each starts at in the code (replaying the edits as the emit applies
/// them).
fn unedited_ranges(original: &str, edits: &[SourceEdit]) -> Vec<(usize, usize, usize)> {
    let mut ranges = Vec::new();
    let (mut cursor, mut generated) = (0, 0);
    for edit in edits {
        if edit.start > cursor {
            ranges.push((cursor, edit.start, generated));
            generated += edit.start - cursor;
        }
        generated += edit.replacement.len();
        cursor = cursor.max(edit.end);
    }
    if cursor < original.len() {
        ranges.push((cursor, original.len(), generated));
    }
    ranges
}

#[test]
fn source_maps_map_unedited_code_exactly() {
    let compiled = compiled_files();
    assert!(
        compiled.len() > 300,
        "only {} files compiled",
        compiled.len()
    );
    let mut checked = 0usize;
    for file in &compiled {
        let (output, source) = map_options(&file.name);
        let map = generate_map(
            &file.original,
            &file.edits,
            SourceMapOptions {
                file: Some(&output),
                source: Some(&source),
                include_content: true,
            },
        );
        let lines = decode_mappings(&map.encoded_mappings());
        let original_positions = positions(&file.original);
        let generated_positions = positions(&file.code);
        for (start, end, generated_start) in unedited_ranges(&file.original, &file.edits) {
            for (index, c) in file.original[start..end].char_indices() {
                if c == '\n' {
                    continue;
                }
                let (line, column) = generated_positions[generated_start + index];
                let expected = original_positions[start + index];
                let segment = lines
                    .get(line as usize)
                    .and_then(|segments| segments.iter().rev().find(|s| s[0] <= column))
                    .unwrap_or_else(|| {
                        panic!("{}: no segment at or before {line}:{column}", file.name)
                    });
                let mapped = (segment[1], segment[2] + (column - segment[0]));
                assert_eq!(
                    mapped, expected,
                    "{}: generated {line}:{column} ({c:?}) maps to {mapped:?}",
                    file.name
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 100_000, "only {checked} characters checked");
}

/// UTF-16 offsets of the UTF-8 byte offsets of `text`.
fn utf16_offsets(text: &str) -> Vec<usize> {
    let mut out = vec![0; text.len() + 1];
    let mut offset = 0;
    for (index, c) in text.char_indices() {
        out[index] = offset;
        offset += c.len_utf16();
    }
    out[text.len()] = offset;
    out
}

#[test]
fn source_maps_match_magic_string() {
    let magic_string = repo_root().join("node_modules/magic-string");
    if !magic_string.exists() {
        eprintln!("skipping: magic-string is not installed (`pnpm install`)");
        return;
    }
    let compiled = compiled_files();
    let input: Vec<serde_json::Value> = compiled
        .iter()
        .map(|file| {
            let utf16 = utf16_offsets(&file.original);
            let (output, source) = map_options(&file.name);
            serde_json::json!({
                "original": file.original,
                "file": output,
                "source": source,
                "edits": file.edits.iter().map(|edit| serde_json::json!({
                    "start": utf16[edit.start],
                    "end": utf16[edit.end],
                    "replacement": edit.replacement,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let input_path = std::env::temp_dir().join(format!("ngrsc-maps-{}.json", std::process::id()));
    std::fs::write(&input_path, serde_json::to_string(&input).unwrap()).unwrap();
    // The edits replayed as the TS pipeline performs them: insertions with `appendLeft`,
    // removals with `remove`, replacements with `overwrite`; a removal of nothing is a no-op.
    let script = r#"
const MagicString = require('magic-string');
const M = MagicString.default ?? MagicString;
const files = JSON.parse(require('fs').readFileSync(process.argv[1], 'utf8'));
process.stdout.write(JSON.stringify(files.map((f) => {
  const s = new M(f.original);
  for (const e of f.edits) {
    if (e.start === e.end) {
      if (e.replacement !== '') s.appendLeft(e.start, e.replacement);
    } else if (e.replacement === '') {
      s.remove(e.start, e.end);
    } else {
      s.overwrite(e.start, e.end, e.replacement);
    }
  }
  return {
    code: s.toString(),
    map: s.generateMap({source: f.source, file: f.file, includeContent: true}).toString(),
  };
})));
"#;
    let output = Command::new("node")
        .arg("-e")
        .arg(script)
        .arg(&input_path)
        .current_dir(repo_root())
        .output()
        .expect("node runs");
    let _ = std::fs::remove_file(&input_path);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(expected.len(), compiled.len());
    let mut mismatches = Vec::new();
    for (file, expected) in compiled.iter().zip(&expected) {
        assert_eq!(
            expected["code"].as_str(),
            Some(file.code.as_str()),
            "{}: MagicString applies the edits differently",
            file.name
        );
        let (output, source) = map_options(&file.name);
        let bare_edits: Vec<SourceEdit> = file
            .edits
            .iter()
            .map(|edit| SourceEdit {
                start: edit.start,
                end: edit.end,
                replacement: edit.replacement.clone(),
                mappings: Vec::new(),
            })
            .collect();
        let map = generate_map(
            &file.original,
            &bare_edits,
            SourceMapOptions {
                file: Some(&output),
                source: Some(&source),
                include_content: true,
            },
        );
        if Some(map.to_json().as_str()) != expected["map"].as_str() {
            mismatches.push(file.name.clone());
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} of {} maps differ from MagicString's: {mismatches:?}",
        mismatches.len(),
        compiled.len()
    );
}
