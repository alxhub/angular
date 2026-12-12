//! `run` (`ngp.ts`): compiles the project chunk by chunk and writes the outputs.

use std::path::{Path, PathBuf};

use ng_transform::project::Project;
use ng_transform::source_map::{generate_map, SourceMapOptions};

use crate::diagnostics_file::{self, DiagnosticsMap};

/// `RunOptions` (`ngp.ts`).
pub(crate) struct RunOptions<'a> {
    pub out_dir: Option<&'a Path>,
    pub root_dir: &'a Path,
    pub in_place: bool,
    /// Where `<tsconfig>.ngdiag.json` goes, and the `tsconfigPath` it records.
    pub tsconfig_path: &'a Path,
}

/// The placeholder `.ngtypecheck.ts` written for a file without type-checking code.
const EMPTY_TCB: &str = "// Empty TCB\nexport const empty = true;\n";

/// A file of a chunk, compiled: its text and its compilation.
struct CompiledFile {
    file_path: String,
    content: String,
    processed: ng_transform::TransformOutput,
}

/// `prepareChunk` and `processFile` of every file of a chunk, except declaration files, which
/// are program inputs rather than compilation outputs.
fn compile_chunk(
    project: &Project,
    chunk: &ng_analyze::CompilationChunk,
) -> Result<Vec<CompiledFile>, String> {
    let chunk_context = project.prepare_chunk(chunk);
    chunk
        .files
        .iter()
        .filter(|file| !file.file_path.ends_with(".d.ts"))
        .map(|file| {
            let path = Path::new(&file.file_path);
            let content = project.read_file(path)?;
            let processed = project.compile_file(path, &content, &chunk_context)?;
            Ok(CompiledFile {
                file_path: file.file_path.clone(),
                content,
                processed,
            })
        })
        .collect()
}

/// Compiles every chunk, on as many threads as there are cores: a chunk's compilation reads
/// nothing of another's. The results are in chunk order.
fn compile_chunks(
    project: &Project,
    chunks: &[ng_analyze::CompilationChunk],
) -> Vec<Result<Vec<CompiledFile>, String>> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(chunks.len().max(1));
    let mut results: Vec<(usize, Result<Vec<CompiledFile>, String>)> =
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    scope.spawn(|| {
                        let mut done = Vec::new();
                        loop {
                            let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(chunk) = chunks.get(index) else {
                                return done;
                            };
                            done.push((index, compile_chunk(project, chunk)));
                        }
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|worker| worker.join().expect("a compile thread panicked"))
                .collect()
        });
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// Compiles every chunk of the project's analysis (preparing each with `prepareChunk`, then
/// compiling its files), writes the outputs chunk by chunk, then writes the diagnostics file.
/// Any failure to compile or write a file is fatal; the diagnostics the compilation reports are
/// not (they go to the diagnostics file).
pub(crate) fn run(project: &Project, options: &RunOptions) -> Result<(), String> {
    let chunks = project.chunks()?;
    let compiled = compile_chunks(project, &chunks);
    let mut diagnostics = DiagnosticsMap::default();
    let option_diagnostics = project.option_diagnostics();
    // `NgCompiler` skips the `SourceFileValidator` (NG8110, NG8118) when it has construction
    // diagnostics; otherwise its diagnostics follow the file's decorator diagnostics.
    let skip_source_file_validator = !option_diagnostics.is_empty();
    for (chunk, files) in chunks.iter().zip(compiled) {
        // `prepareChunk` records the analyzer's diagnostics of every file of the chunk.
        for file in &chunk.files {
            let source_file_validator_diagnostics: &[ng_analyze::NgDiagnostic] =
                if skip_source_file_validator {
                    &[]
                } else {
                    &file.source_file_validator_diagnostics
                };
            let file_diagnostics = file
                .diagnostics
                .iter()
                .chain(source_file_validator_diagnostics)
                .cloned()
                .map(ng_transform::diagnostics::with_error_guide)
                .collect();
            diagnostics.set(&file.file_path, file_diagnostics);
        }
        for file in files? {
            emit_file(project, &file, options, &mut diagnostics)?;
        }
    }
    // Written even when the analysis produced no chunk.
    let diagnostics_path = diagnostics_file::diagnostic_path(options.tsconfig_path);
    let content = diagnostics_file::serialize(
        options.tsconfig_path,
        &diagnostics.diagnostics(),
        &option_diagnostics,
    );
    write(&diagnostics_path, &content)
}

fn write(path: &Path, content: &str) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

/// Where a compiled file's outputs go: the compiled code, and the source path its map records.
struct OutputPaths {
    output: PathBuf,
    relative_source: String,
}

fn output_paths(file_path: &str, options: &RunOptions) -> Result<OutputPaths, String> {
    match options.out_dir {
        Some(out_dir) => {
            // `path.relative(rootDir, filePath)`, case-insensitively where the file system is.
            let fold = |p: &str| {
                if cfg!(any(target_os = "macos", target_os = "windows")) {
                    p.to_lowercase()
                } else {
                    p.to_string()
                }
            };
            let relative =
                pathdiff::diff_paths(fold(file_path), fold(&options.root_dir.to_string_lossy()))
                    .ok_or_else(|| format!("{file_path} has no path relative to the root"))?;
            Ok(OutputPaths {
                output: out_dir.join(&relative),
                relative_source: relative.to_string_lossy().into_owned(),
            })
        }
        None => {
            let Some(stem) = file_path.strip_suffix(".ts") else {
                return Err(format!(
                    "Refusing to overwrite {file_path} with its compiled code (unexpected source extension)."
                ));
            };
            Ok(OutputPaths {
                output: PathBuf::from(format!("{stem}.ng.ts")),
                relative_source: base_name(Path::new(file_path)),
            })
        }
    }
}

fn base_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What `processFile` and `emitFile` (`ngp.ts`) do with a compiled file: record its diagnostics
/// and write its outputs.
fn emit_file(
    project: &Project,
    file: &CompiledFile,
    options: &RunOptions,
    diagnostics: &mut DiagnosticsMap,
) -> Result<(), String> {
    let CompiledFile {
        file_path,
        content,
        processed,
    } = file;
    let file_path = file_path.as_str();
    // `HybridCompiler.processFile` records the emit's diagnostics, each under its own file.
    for diag in &processed.diagnostics[processed.analyzer_diagnostic_count..] {
        let target = diag.file_path.as_deref().unwrap_or(file_path).to_string();
        diagnostics.push(&target, diag.clone());
    }

    let has_changed = processed.code != *content;
    let tcb_code = processed
        .tcb
        .as_ref()
        .map(|tcb| tcb.code.as_str())
        .filter(|code| !code.is_empty());
    if !options.in_place && options.out_dir.is_none() {
        println!("--- {file_path} ---");
        println!("{}", processed.code);
        println!("-------------------");
        return Ok(());
    }
    // In place, a file that compiles to itself and has nothing to type-check is left alone:
    // `ng_vfs_plugin` reads the source itself when it finds no `.ng.ts`.
    if options.in_place && options.out_dir.is_none() && !has_changed && tcb_code.is_none() {
        return Ok(());
    }

    let OutputPaths {
        output,
        relative_source,
    } = output_paths(file_path, options)?;
    let map_path = PathBuf::from(format!("{}.map", output.display()));
    if options.out_dir.is_some() {
        if let Some(dir) = output.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
        }
    }

    let output_base = base_name(&output);
    let map = generate_map(
        content,
        &processed.edits,
        SourceMapOptions {
            file: Some(&output_base),
            source: Some(&relative_source),
            include_content: true,
        },
    );
    let code_with_map = format!(
        "{}\n//# sourceMappingURL={}\n",
        processed.code,
        base_name(&map_path)
    );
    write(&output, &code_with_map)?;
    write(&map_path, &map.to_json())?;

    // A file without type-checking code only gets the placeholder with `--out`.
    if project.emits_tcb() && (tcb_code.is_some() || options.out_dir.is_some()) {
        let output_str = output.to_string_lossy();
        let stem = output_str
            .strip_suffix(".ng.ts")
            .or_else(|| output_str.strip_suffix(".ts"))
            .ok_or_else(|| {
                format!(
                    "Refusing to overwrite {output_str} with its type-check block (unexpected output extension)."
                )
            })?;
        write(
            Path::new(&format!("{stem}.ngtypecheck.ts")),
            tcb_code.unwrap_or(EMPTY_TCB),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_analyzer_diagnostics_include_error_guide_links() {
        let dir = std::env::temp_dir().join(format!(
            "ngrsc-emit-error-guide-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let tsconfig_path = dir.join("tsconfig.json");
        std::fs::write(
            &tsconfig_path,
            r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ES2022",
    "experimentalDecorators": true
  },
  "angularCompilerOptions": {
    "strictInjectionParameters": true
  },
  "files": ["test.ts"]
}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("test.ts"),
            r#"import {Component, Injectable, ViewEncapsulation} from '@angular/core';

@Injectable()
export class TestService {
  constructor(private notInjectable: string) {}
}

@Component({
  template: '',
  selector: 'cmp',
  encapsulation: ViewEncapsulation.ShadowDom,
})
export class TestCmp {}
"#,
        )
        .unwrap();

        let config = ng_transform::project::ProjectConfig::read(&tsconfig_path, false).unwrap();
        let project = Project::open(&tsconfig_path, config, true, &dir).unwrap();
        run(
            &project,
            &RunOptions {
                out_dir: None,
                root_dir: &dir,
                in_place: true,
                tsconfig_path: &tsconfig_path,
            },
        )
        .unwrap();

        let diag_path = diagnostics_file::diagnostic_path(&tsconfig_path);
        let diag_json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&diag_path).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        let diags = diag_json["diagnostics"].as_array().unwrap();
        let ng2003 = diags
            .iter()
            .find(|d| d["code"].as_u64() == Some(2003))
            .expect("expected NG2003 diagnostic");
        assert_eq!(
            ng2003["messageText"].as_str().unwrap(),
            format!(
                "No suitable injection token for parameter 'notInjectable' of class 'TestService'. Find more at {}/NG2003\n  Consider using the @Inject decorator to specify an injection token.",
                ng_transform::diagnostics::ERROR_DETAILS_PAGE_BASE_URL
            )
        );

        let ng2009 = diags
            .iter()
            .find(|d| d["code"].as_u64() == Some(2009))
            .expect("expected NG2009 diagnostic");
        assert_eq!(
            ng2009["messageText"].as_str().unwrap(),
            format!(
                "Selector of a component that uses ViewEncapsulation.ShadowDom must contain a hyphen. Find more at {}/NG2009",
                ng_transform::diagnostics::ERROR_DETAILS_PAGE_BASE_URL
            )
        );
    }
}
