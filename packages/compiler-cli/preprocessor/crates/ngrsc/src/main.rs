//! `ngrsc` CLI: The Angular Rust Compiler.
//!
//! A port of the TS pipeline's CLI (`main.ts`, driving `run` in `ngp.ts`) with the command-line
//! contract of `ngp_bin`, the binary google3's `ngp_tsc` runs before `tsc_wrapped`:
//!
//! ```text
//! ngrsc --tsconfig <tsconfig.json> --in-place [--optimize]
//! ```
//!
//! compiles every file the tsconfig lists and writes, next to each compiled source `foo.ts`,
//! `foo.ng.ts` (the compiled code), `foo.ng.ts.map` (its source map back to `foo.ts`) and
//! `foo.ngtypecheck.ts` (its type-checking code), and the project's diagnostics to
//! `<tsconfig without .json>.ngdiag.json`.
//!
//! `ngrsc extract-i18n …` extracts the project's i18n messages instead (see [`extract_i18n`]).

// Security policy: `unsafe` is disallowed by default. AI agents and contributors
// MUST NOT introduce new `unsafe` usage without receiving explicit human approval.
#![forbid(unsafe_code)]

mod diagnostics_file;
mod emit;
mod workspace;

use ngrsc_lib::extract_i18n;

use std::path::{Path, PathBuf};
use std::process;

const USAGE: &str = "Usage: ngrsc <project-dir|angular.json|tsconfig.json> [--tsconfig <tsconfig.json>] [--optimize] [--out <dir>] [--in-place] [--root <dir>] [--enable-template-type-checker]\n       ngrsc extract-i18n --tsconfig <tsconfig.json> [--format xlf|xlf2|xmb] [--out <file>] [--locale <locale>] [--root <dir>]";

/// The command line, as `main.ts` parses it.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    /// `--optimize`: analyze and compile in optimized (full) compilation mode, emitting
    /// type-checking files; otherwise in local compilation mode.
    pub optimize: bool,
    /// `--in-place`: write each compiled file next to its source as `<name>.ng.ts`.
    pub in_place: bool,
    /// `--out <dir>`: write each compiled file to `<dir>`, at its path relative to the root.
    pub out_dir: Option<PathBuf>,
    /// `--root <dir>`: the project root (default: the directory of the workspace's
    /// `angular.json`, else of the tsconfig).
    pub root: Option<PathBuf>,
    /// `--enable-template-type-checker`.
    pub enable_template_type_checker: bool,
    /// The target (a tsconfig, or an Angular CLI workspace's `angular.json` or project
    /// directory): the first argument that is not an option, or `--tsconfig <path>`.
    pub target: Option<PathBuf>,
    pub help: bool,
    pub version: bool,
}

/// Parses the arguments as `main.ts` does: options are matched anywhere on the command line, the
/// options taking a value consume the argument after them, and the first other argument names
/// the project. Options of `ngp_bin` that have no effect here are accepted and ignored:
/// `--sidecar <path>` (the analyzer runs in process), `--wasm`, and google3's
/// `--perf-trace <path>`, `--perf-summary <path>` and `--perf-trace-detail`. Other unknown
/// options are ignored as `main.ts` ignores them.
pub(crate) fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args::default();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = || {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("Missing argument for {arg}"))
        };
        match arg {
            "-h" | "--help" => parsed.help = true,
            "-V" | "--version" => parsed.version = true,
            "--optimize" => parsed.optimize = true,
            "--in-place" => parsed.in_place = true,
            "--enable-template-type-checker" => parsed.enable_template_type_checker = true,
            "--out" => parsed.out_dir = Some(PathBuf::from(value()?)),
            "--root" => parsed.root = Some(PathBuf::from(value()?)),
            "--tsconfig" => {
                let tsconfig = PathBuf::from(value()?);
                parsed.target.get_or_insert(tsconfig);
            }
            "--sidecar" | "--perf-trace" | "--perf-summary" => {
                value()?;
            }
            _ if arg.starts_with("--") => {}
            _ => {
                if parsed.target.is_none() {
                    parsed.target = Some(PathBuf::from(arg));
                }
            }
        }
        i += 1;
    }
    Ok(parsed)
}

/// The tsconfig and project root `main.ts` resolves the target to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ResolvedTarget {
    pub tsconfig_path: PathBuf,
    pub root_dir: PathBuf,
}

/// Resolves the target to its tsconfig and the project root, as `main.ts` does: a tsconfig (a
/// `.json` file whose name contains `tsconfig`) is compiled as is, with the enclosing Angular CLI
/// workspace's root (if any) as the root; any other target (a project directory, `angular.json`)
/// inside a workspace compiles the build target tsconfig of the workspace project containing it
/// (`resolveWorkspaceConfig`), and outside one is read as the tsconfig itself. `--root`
/// overrides the root.
pub(crate) fn resolve_target(target: &Path, root: Option<&Path>) -> Result<ResolvedTarget, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let target_path = workspace::resolve(&cwd, target);
    let parent_of = |path: &Path| path.parent().unwrap_or(Path::new("/")).to_path_buf();
    let is_tsconfig = target_path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().contains("tsconfig"))
        && target_path.to_string_lossy().ends_with(".json");
    // `main.ts` consults the workspace for a tsconfig too, for its root: that keeps sibling
    // library files from escaping the output directory.
    let workspace_config = workspace::resolve_workspace_config(&target_path)?;
    let (tsconfig_path, root_dir) = if is_tsconfig {
        let root_dir = workspace_config
            .map(|config| config.workspace_root)
            .unwrap_or_else(|| parent_of(&target_path));
        (target_path, root_dir)
    } else {
        match workspace_config {
            Some(config) => (config.ts_config, config.workspace_root),
            None => {
                let root_dir = parent_of(&target_path);
                (target_path, root_dir)
            }
        }
    };
    let root_dir = match root {
        Some(root) => workspace::resolve(&cwd, root),
        None => root_dir,
    };
    Ok(ResolvedTarget {
        tsconfig_path,
        root_dir,
    })
}

fn run(args: Args) -> Result<(), String> {
    let Some(target) = args.target.as_deref() else {
        eprintln!("{USAGE}");
        process::exit(1);
    };
    let ResolvedTarget {
        tsconfig_path,
        root_dir,
    } = resolve_target(target, args.root.as_deref())?;

    println!(
        "Running ngrsc...{}{} (root: {})",
        if args.optimize {
            " (optimize mode)"
        } else {
            ""
        },
        args.out_dir
            .as_ref()
            .map(|out| format!(" (output: {})", out.display()))
            .unwrap_or_default(),
        root_dir.display()
    );

    let config = ng_transform::project::ProjectConfig::read(
        &tsconfig_path,
        args.enable_template_type_checker,
    )?;
    let project =
        ng_transform::project::Project::open(&tsconfig_path, config, args.optimize, &root_dir)?;

    println!("Processing files...");
    emit::run(
        &project,
        &emit::RunOptions {
            out_dir: args.out_dir.as_deref(),
            root_dir: &root_dir,
            in_place: args.in_place,
            tsconfig_path: &tsconfig_path,
        },
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("extract-i18n") {
        let parsed = match extract_i18n::parse_args(&args[1..]) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Error: {e}");
                eprintln!("{}", extract_i18n::USAGE);
                process::exit(1);
            }
        };
        if parsed.help {
            println!("{}", extract_i18n::USAGE);
            return;
        }
        if parsed.version {
            println!("ngrsc {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        match extract_i18n::run(parsed) {
            Ok(path) => println!("Wrote {}", path.display()),
            Err(e) => {
                eprintln!("Error: {e}");
                eprintln!("{}", extract_i18n::USAGE);
                process::exit(1);
            }
        }
        return;
    }
    let args = match parse_args(&args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("Error: {e}");
            eprintln!("{USAGE}");
            process::exit(1);
        }
    };
    if args.help {
        println!("{USAGE}");
        return;
    }
    if args.version {
        println!("ngrsc {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if let Err(e) = run(args) {
        eprintln!("Fatal Execution Error: {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Args {
        parse_args(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn parses_the_ngp_tsc_command_line() {
        let parsed = args(&["--tsconfig", "a/b.ngp_pre.json", "--in-place", "--optimize"]);
        assert_eq!(
            parsed,
            Args {
                optimize: true,
                in_place: true,
                target: Some(PathBuf::from("a/b.ngp_pre.json")),
                ..Args::default()
            }
        );
    }

    #[test]
    fn parses_ngp_bin_options_it_ignores() {
        let parsed = args(&[
            "--sidecar",
            "path/to/ng-analyze",
            "--perf-trace",
            "t.json",
            "--wasm",
            "tsconfig.json",
            "--out",
            "out",
            "--root",
            "r",
        ]);
        assert_eq!(parsed.target, Some(PathBuf::from("tsconfig.json")));
        assert_eq!(parsed.out_dir, Some(PathBuf::from("out")));
        assert_eq!(parsed.root, Some(PathBuf::from("r")));
        assert!(!parsed.optimize && !parsed.in_place);
    }

    #[test]
    fn missing_option_value_is_an_error() {
        assert!(parse_args(&["--out".to_string()]).is_err());
    }
}
