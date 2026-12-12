//! End-to-end tests of the `ngrsc` CLI under the command line google3's `ngp_tsc` runs `ngp_bin`
//! with (`--tsconfig <tsconfig> --in-place [--optimize]`), compared with what the TS pipeline's
//! CLI (`main.ts`) writes for the same project.
//!
//! Each case extracts a golden's `source.md` into a temporary project, runs `main.ts` on it,
//! collects what it wrote, removes it, then runs `ngrsc` on the same project (so both record the
//! same absolute paths) and compares:
//!
//! - which files each writes: `ngrsc` writes what `ngp_tsc`'s `ngp` (google3's copy of the
//!   pipeline) writes in place, so it leaves out the outputs `main.ts` still writes for
//!   declaration files, and for a file that compiles to itself and has nothing to type-check;
//! - `.ng.ts` and `.ngtypecheck.ts`, token by token (`main.ts` writes the code printer's layout,
//!   `ngrsc` a Prettier-like one);
//! - `.ng.ts.map`: the same fields, and the same original positions in the same order (the
//!   generated positions differ with the layout of the generated code);
//! - `.ngdiag.json`, exactly.
//!
//! The TS pipeline needs the native analyzer (`pnpm install && pnpm run build:native`); without
//! it the comparison is skipped with a message.

mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::golden::{repo_root, source_files};
use support::tokens::{assert_tokens_match, block_comments};

/// Golden cases (`test/golden/<case>`) run end to end: inline and external templates and
/// styles, NgModule scopes across files (one compilation chunk) and remote scoping, `@defer`
/// import rewriting, diagnostics, declaration files, google3-style prefixed imports, a Bazel
/// layout (the tsconfig in the output tree, the sources under `rootDirs` outside it) under Closure,
/// and the type-checking stage's template semantics and extended template diagnostics, with their
/// related information and the compiler option diagnostics (`optionDiagnostics`) that disable them.
const CASES: &[&str] = &[
    "directive_host_directives",
    "component_complex_imports",
    "component_resource_inlining",
    "host_directive_scope",
    "ngmodule_remote_scoping_host_directive",
    "defer_type_only_references",
    "template_declaration_diagnostics",
    "dts_type_only_reexport",
    "prefix_import_generic_type_params",
    "advanced_signals",
    "closure_bazel_project_layout",
    "evaluated_io_aliases",
    "evaluated_io_local_constants",
    "initializer_api_diagnostics",
    "ngmodule_scope_diagnostics",
    "host_directive_validation_diagnostics",
    "decorator_arity_diagnostics",
    "strip_static_private_decorators",
    "ctor_rest_and_inject_metadata",
    "cross_file_transforms",
    "emit_declaration_only_ngmodule_public_typings",
    "compliance_pipes",
    "host_binding_accessors_and_constants",
    "chunk_transitive_static_cycle",
    "ngmodule_remote_scoping_cycle",
    "ngtsc_compliance/r3_compiler_compliance/ng_modules/no_aot",
    "jit_ctor_parameters",
    "jit_signal_transforms",
    "directive_metadata",
    "component_jit_skip",
    "foreign_imports_diagnostics",
    "defer_trigger_order_and_control_vars",
    "variables_let_and_refs",
    "nullish_coalescing_precedence",
    "utf16_tcb_spans_external",
    "type_parameters",
    "extended_diagnostics_options",
    "extended_diagnostics_categories",
    "namespace_alias_collisions",
    "signal_debug_names",
    "host_binding_diagnostics",
    "host_binding_decorator_event_names",
    "foreign_component_type_check",
    "foreign_component_template_diagnostics",
    "i18n_preserve_whitespace_legacy",
    "oob_diagnostic_codes",
    "oob_pipe_diagnostics_dedup",
    "strict_unknown_elements",
    "strict_unclaimed_event_names",
    "ngmodule_scope_not_a_reference",
    "component_animations_conflict",
    "injectable_duplicate_prov",
    "hmr_initializer",
    "component_external_runtime_styles",
    "dts_mixin_intersection_base_inputs",
    "host_listener_imported_args",
    "inherited_io_imported_names",
    "host_imported_object_dynamic_entries",
];

/// Whether the native analyzer the TS pipeline loads is built.
fn native_analyzer_built() -> bool {
    std::fs::read_dir(repo_root().join("ng-analyze")).is_ok_and(|entries| {
        entries
            .filter_map(Result::ok)
            .any(|entry| entry.path().extension().is_some_and(|ext| ext == "node"))
    })
}

fn temp_project(case: &str, mode: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ngrsc-cli-e2e-{}-{case}-{mode}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, content) in source_files(case) {
        let file = dir.join(&path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, content).unwrap();
    }
    // The canonical path, as both CLIs record it.
    dir.canonicalize().unwrap()
}

/// Every file under `dir`, by path relative to it.
fn snapshot(dir: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for entry in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if let Ok(content) = std::fs::read_to_string(&path) {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                out.insert(relative, content);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

fn run(command: &mut Command, what: &str) {
    let output = command.output().unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(
        output.status.success(),
        "{what} failed with {}:\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The files `run` wrote into the project: everything that was not there before.
fn outputs(
    before: &BTreeMap<String, String>,
    after: BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    after
        .into_iter()
        .filter(|(path, _)| !before.contains_key(path))
        .collect()
}

/// The decoded segments of a source map, and its other fields.
struct DecodedMap {
    json: serde_json::Value,
    /// `[generated column, source, original line, original column]` per generated line.
    lines: Vec<Vec<[i64; 4]>>,
}

fn decode_vlq(segment: &str) -> Vec<i64> {
    const CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut values = Vec::new();
    let (mut value, mut shift) = (0i64, 0);
    for c in segment.chars() {
        let digit = CHARS.find(c).expect("a Base64 digit") as i64;
        value |= (digit & 31) << shift;
        if digit & 32 != 0 {
            shift += 5;
            continue;
        }
        values.push(if value & 1 == 1 {
            -(value >> 1)
        } else {
            value >> 1
        });
        value = 0;
        shift = 0;
    }
    values
}

fn decode_map(map: &str) -> DecodedMap {
    let json: serde_json::Value = serde_json::from_str(map).expect("the map is JSON");
    let mappings = json["mappings"].as_str().expect("mappings");
    let mut state = [0i64; 4];
    let lines = mappings
        .split(';')
        .map(|line| {
            state[0] = 0;
            line.split(',')
                .filter(|segment| !segment.is_empty())
                .map(|segment| {
                    let fields = decode_vlq(segment);
                    assert_eq!(fields.len(), 4, "segment {segment}");
                    for (s, f) in state.iter_mut().zip(&fields) {
                        *s += f;
                    }
                    state
                })
                .collect()
        })
        .collect();
    DecodedMap { json, lines }
}

/// The original positions of a map's segments, in generated order.
fn original_positions(map: &DecodedMap) -> Vec<(i64, i64)> {
    map.lines
        .iter()
        .flatten()
        .map(|segment| (segment[2], segment[3]))
        .collect()
}

/// Whether `main.ts` wrote `output` (one of `ts_outputs`) only because it writes every file:
/// it is the output of a declaration file or of a file that compiles to itself, or an empty
/// type-checking file.
fn written_only_by_main_ts(
    output: &str,
    ts_outputs: &BTreeMap<String, String>,
    sources: &BTreeMap<String, String>,
) -> bool {
    if let Some(stem) = output.strip_suffix(".ng.ts.map") {
        return written_only_by_main_ts(&format!("{stem}.ng.ts"), ts_outputs, sources);
    }
    if let Some(stem) = output.strip_suffix(".ng.ts") {
        let source = format!("{stem}.ts");
        let basename = Path::new(output).file_name().unwrap().to_string_lossy();
        return source.ends_with(".d.ts")
            || sources.get(&source).is_some_and(|original| {
                ts_outputs.get(output)
                    == Some(&format!(
                        "{original}\n//# sourceMappingURL={basename}.map\n"
                    ))
            });
    }
    if output.ends_with(".ngtypecheck.ts") {
        return ts_outputs.get(output).map(String::as_str)
            == Some("// Empty TCB\nexport const empty = true;\n");
    }
    false
}

/// Compares the CLIs on `case`, each given the project's tsconfig, or `target` (a path relative
/// to the project, such as an Angular CLI workspace's `angular.json`) when there is one.
fn compare_case(case: &str, optimize: bool, target: Option<&str>) -> Result<(), String> {
    let mode = match (optimize, target) {
        (false, None) => "local".to_string(),
        (true, None) => "optimize".to_string(),
        (optimize, Some(target)) => format!(
            "{} {}",
            if optimize { "optimize" } else { "local" },
            target.replace('/', "_")
        ),
    };
    let mode = mode.as_str();
    let dir = temp_project(case, &mode.replace(' ', "-"));
    // The project's tsconfig, which (as in a Bazel build) need not sit at the project's root.
    let tsconfig = dir.join(
        source_files(case)
            .into_iter()
            .map(|(path, _)| path)
            .find(|path| path.ends_with("tsconfig.json"))
            .unwrap_or_else(|| panic!("{case}: no tsconfig.json")),
    );
    let target = target.map_or_else(|| tsconfig.clone(), |target| dir.join(target));
    let sources = snapshot(&dir);
    let mode_flag: &[&str] = if optimize { &["--optimize"] } else { &[] };

    run(
        Command::new("node")
            .current_dir(repo_root())
            .args(["--loader", "ts-node/esm", "main.ts"])
            .arg(&target)
            .arg("--in-place")
            .args(mode_flag),
        &format!("{case} ({mode}): main.ts"),
    );
    let ts_outputs = outputs(&sources, snapshot(&dir));
    for path in ts_outputs.keys() {
        std::fs::remove_file(dir.join(path)).unwrap();
    }

    run(
        Command::new(env!("CARGO_BIN_EXE_ngrsc"))
            .current_dir(&dir)
            // `ngp_bin`'s command line names the tsconfig with `--tsconfig`; a workspace target
            // is positional, as `main.ts` takes it.
            .args((target == tsconfig).then_some("--tsconfig"))
            .arg(&target)
            .arg("--in-place")
            .args(mode_flag),
        &format!("{case} ({mode}): ngrsc"),
    );
    let rust_outputs = outputs(&sources, snapshot(&dir));
    let _ = std::fs::remove_dir_all(&dir);

    let context = |path: &str| format!("{case} ({mode}) {path}");
    for path in ts_outputs.keys() {
        if !rust_outputs.contains_key(path) && !written_only_by_main_ts(path, &ts_outputs, &sources)
        {
            return Err(format!(
                "{}: written by main.ts, not by ngrsc",
                context(path)
            ));
        }
    }
    for (path, actual) in &rust_outputs {
        let Some(expected) = ts_outputs.get(path) else {
            return Err(format!(
                "{}: written by ngrsc, not by main.ts",
                context(path)
            ));
        };
        if path.ends_with(".ngdiag.json") {
            if actual != expected {
                return Err(format!(
                    "{}: differs\n--- ngrsc ---\n{actual}\n--- main.ts ---\n{expected}",
                    context(path)
                ));
            }
        } else if path.ends_with(".map") {
            let (actual_map, expected_map) = (decode_map(actual), decode_map(expected));
            for field in ["version", "file", "sources", "sourcesContent", "names"] {
                if actual_map.json[field] != expected_map.json[field] {
                    return Err(format!("{}: `{field}` differs", context(path)));
                }
            }
            if original_positions(&actual_map) != original_positions(&expected_map) {
                return Err(format!(
                    "{}: mapped original positions differ\n--- ngrsc ---\n{:?}\n--- main.ts ---\n{:?}",
                    context(path),
                    original_positions(&actual_map),
                    original_positions(&expected_map)
                ));
            }
        } else {
            let source_map_comment = |code: &str| code.lines().last().map(str::to_string);
            if path.ends_with(".ng.ts")
                && source_map_comment(actual) != source_map_comment(expected)
            {
                return Err(format!(
                    "{}: sourceMappingURL comment differs",
                    context(path)
                ));
            }
            std::panic::catch_unwind(|| assert_tokens_match(actual, expected, &context(path)))
                .map_err(|e| {
                    let message = e
                        .downcast_ref::<String>()
                        .cloned()
                        .unwrap_or_else(|| "tokens differ".to_string());
                    format!("{message}\n--- ngrsc ---\n{actual}\n--- main.ts ---\n{expected}")
                })?;
            // A type check block's comments are data (the template spans of its expressions).
            if path.ends_with(".ngtypecheck.ts")
                && block_comments(actual) != block_comments(expected)
            {
                return Err(format!(
                    "{}: comments differ\n--- ngrsc ---\n{actual}\n--- main.ts ---\n{expected}",
                    context(path)
                ));
            }
        }
    }
    if rust_outputs.keys().all(|path| !path.ends_with(".ng.ts")) {
        return Err(format!("{case} ({mode}): ngrsc compiled nothing"));
    }
    Ok(())
}

#[test]
fn cli_matches_main_ts() {
    if !native_analyzer_built() {
        eprintln!(
            "skipping: the TS pipeline needs the native analyzer (`pnpm install && pnpm run build:native`)"
        );
        return;
    }
    let jobs = std::sync::Mutex::new(
        CASES
            .iter()
            .flat_map(|&case| [false, true].map(|optimize| (case, optimize))),
    );
    let workers = std::thread::available_parallelism()
        .map(|n| n.get().min(16))
        .unwrap_or(4);
    let failures: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                let jobs = &jobs;
                scope.spawn(move || {
                    let mut errs = Vec::new();
                    loop {
                        let next = jobs.lock().unwrap().next();
                        let Some((case, optimize)) = next else {
                            break;
                        };
                        if let Err(err) = compare_case(case, optimize, None) {
                            errs.push(err);
                        }
                    }
                    errs
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("no panic"))
            .collect()
    });
    assert!(
        failures.is_empty(),
        "{} of {} runs differ:\n\n{}",
        failures.len(),
        CASES.len() * 2,
        failures.join("\n\n")
    );
}

/// An Angular CLI workspace target (`main.ts`'s `resolveWorkspaceConfig`): `angular.json`, which
/// resolves to the application project rooted at the workspace, and a directory of the library
/// project, whose more specific root wins over the application's. Each compiles the project's
/// build target tsconfig, with the workspace's directory as the root.
#[test]
fn cli_resolves_workspace_targets_as_main_ts() {
    if !native_analyzer_built() {
        eprintln!(
            "skipping: the TS pipeline needs the native analyzer (`pnpm install && pnpm run build:native`)"
        );
        return;
    }
    let case = "workspace_angular_json";
    let failures: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = ["angular.json", "projects/lib/src"]
            .into_iter()
            .flat_map(|target| [false, true].map(|optimize| (target, optimize)))
            .map(|(target, optimize)| {
                scope.spawn(move || compare_case(case, optimize, Some(target)))
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|handle| handle.join().expect("no panic").err())
            .collect()
    });
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn cli_without_a_target_prints_usage() {
    let output = Command::new(env!("CARGO_BIN_EXE_ngrsc"))
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("Usage: ngrsc"));
}

#[test]
fn cli_failure_is_fatal() {
    let output = Command::new(env!("CARGO_BIN_EXE_ngrsc"))
        .args(["--tsconfig", "/nonexistent/tsconfig.json", "--in-place"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Fatal Execution Error"));
}
