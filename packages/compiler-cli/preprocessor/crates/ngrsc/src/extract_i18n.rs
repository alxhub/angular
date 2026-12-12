//! `ngrsc extract-i18n` / `ng-xi18n`: extracts i18n messages from a project's component templates
//! into a message file. The Rust port of `ng-xi18n` (`extract_i18n.ts`, running `main` with
//! `EmitFlags.I18nBundle`):
//!
//! ```text
//! ng-xi18n --tsconfig <tsconfig.json> [--format xlf|xlf2|xmb] [--out <file>]
//!          [--locale <locale>] [--root <dir>]
//! ```
//!
//! `--format`, `--out` and `--locale` (also spelled `--i18nFormat`/`--i18n-format`,
//! `--outFile`/`--out-file`, and `--locale`, as `ng-xi18n` names them) override the tsconfig's
//! `i18nOutFormat`, `i18nOutFile` and `i18nOutLocale`. The message file is written at `--out`
//! resolved against the tsconfig's `outDir`, else against the tsconfig's directory
//! (`messages.<extension>` by default), and its source paths are relative to the tsconfig's
//! directory.

use std::path::{Path, PathBuf};

pub const USAGE: &str = "Usage: ng-xi18n --tsconfig <tsconfig.json> [--format xlf|xlf2|xmb] [--out <file>] [--locale <locale>] [--root <dir>]";

/// The command line of `extract-i18n` / `ng-xi18n`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ExtractArgs {
    pub tsconfig: Option<PathBuf>,
    pub format: Option<String>,
    pub out_file: Option<String>,
    pub locale: Option<String>,
    pub root: Option<PathBuf>,
    pub help: bool,
    pub version: bool,
}

/// Parses the arguments of `ng-xi18n` (or `ngrsc extract-i18n`).
pub fn parse_args(args: &[String]) -> Result<ExtractArgs, String> {
    let mut parsed = ExtractArgs::default();
    let mut i = 0;
    while i < args.len() {
        let raw = args[i].as_str();
        let (flag, inline_val) = match raw.split_once('=') {
            Some((k, v)) if k.starts_with('-') => (k, Some(v.to_string())),
            _ => (raw, None),
        };
        let mut take_value = |opt: &str| -> Result<String, String> {
            if let Some(v) = inline_val.clone() {
                return Ok(v);
            }
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("Missing argument for {opt}"))
        };
        match flag {
            "-h" | "--help" => parsed.help = true,
            "-V" | "--version" => parsed.version = true,
            "--tsconfig" | "-p" | "--project" => {
                parsed.tsconfig = Some(PathBuf::from(take_value(flag)?));
            }
            "--format" | "--i18nFormat" | "--i18n-format" => {
                parsed.format = Some(take_value(flag)?);
            }
            "--out" | "--outFile" | "--out-file" => {
                parsed.out_file = Some(take_value(flag)?);
            }
            "--locale" => {
                parsed.locale = Some(take_value(flag)?);
            }
            "--root" => {
                parsed.root = Some(PathBuf::from(take_value(flag)?));
            }
            _ if raw.starts_with('-') => return Err(format!("Unknown option {raw}")),
            _ => {
                if parsed.tsconfig.is_some() {
                    return Err(format!("Unexpected argument {raw}"));
                }
                parsed.tsconfig = Some(PathBuf::from(raw));
            }
        }
        i += 1;
    }
    Ok(parsed)
}

/// Runs the xi18n operation, returning the path of the message file written.
pub fn run(args: ExtractArgs) -> Result<PathBuf, String> {
    let Some(tsconfig) = args.tsconfig.as_deref() else {
        return Err(USAGE.to_string());
    };
    let tsconfig_path = std::path::absolute(tsconfig).map_err(|e| e.to_string())?;
    // `calcProjectFileAndBasePath`: the base path is the tsconfig's directory.
    let base_path = tsconfig_path
        .parent()
        .unwrap_or(Path::new("/"))
        .to_path_buf();
    let root_dir = match &args.root {
        Some(root) => std::path::absolute(root).map_err(|e| e.to_string())?,
        None => base_path.clone(),
    };

    let mut config = ng_transform::project::ProjectConfig::read(&tsconfig_path, false)?;
    config.allowed_sources = bazel_allowed_inputs(&tsconfig_path);
    let options = &mut config.xi18n;
    if args.format.is_some() {
        options.format = args.format;
    }
    if args.out_file.is_some() {
        options.out_file = args.out_file;
    }
    if args.locale.is_some() {
        options.locale = args.locale;
    }
    let options = options.clone();

    // ngtsc analyzes the whole program (full compilation) before it extracts.
    let project = ng_transform::project::Project::open(
        &tsconfig_path,
        config,
        /* optimize */ true,
        &root_dir,
    )?;
    let bundle = ng_transform::xi18n::xi18n_bundle(&project, &options)?;
    ng_transform::xi18n::i18n_extract(&options, &base_path, &bundle)
}

/// google3's `bazelOptions.allowedInputs`: the files a `ts_library` action's inputs hold
/// (execroot-relative), the only sources its compiler host lets the program read. Running outside
/// the action's sandbox, the analyzer must not see the other files of the source tree, or a
/// relative import of a file of another target would resolve to its source rather than to its
/// `.d.ts`.
fn bazel_allowed_inputs(tsconfig_path: &Path) -> Option<Vec<String>> {
    let mut content = std::fs::read_to_string(tsconfig_path).ok()?;
    json_strip_comments::strip(&mut content).ok()?;
    let raw: serde_json::Value = serde_json::from_str(&content).ok()?;
    let inputs = raw
        .get("bazelOptions")
        .or_else(|| raw.get("bazelOpts"))?
        .get("allowedInputs")?
        .as_array()?;
    let cwd = std::env::current_dir().ok()?;
    Some(
        inputs
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(|input| cwd.join(input).to_string_lossy().into_owned())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<ExtractArgs, String> {
        parse_args(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn parses_the_extract_command_line() {
        assert_eq!(
            args(&[
                "--tsconfig",
                "t.json",
                "--format",
                "xmb",
                "--out",
                "m.xmb",
                "--locale",
                "fr"
            ]),
            Ok(ExtractArgs {
                tsconfig: Some(PathBuf::from("t.json")),
                format: Some("xmb".to_string()),
                out_file: Some("m.xmb".to_string()),
                locale: Some("fr".to_string()),
                root: None,
                help: false,
                version: false,
            })
        );
    }

    #[test]
    fn accepts_the_ng_xi18n_spellings_and_equals_syntax() {
        let parsed = args(&["-p", "t.json", "--i18nFormat", "xlf2", "--outFile", "x.xlf"]).unwrap();
        assert_eq!(parsed.tsconfig, Some(PathBuf::from("t.json")));
        assert_eq!(parsed.format.as_deref(), Some("xlf2"));
        assert_eq!(parsed.out_file.as_deref(), Some("x.xlf"));

        let eq = args(&[
            "--project=t.json",
            "--i18n-format=xmb",
            "--out-file=out.xmb",
            "--locale=en",
        ])
        .unwrap();
        assert_eq!(eq.tsconfig, Some(PathBuf::from("t.json")));
        assert_eq!(eq.format.as_deref(), Some("xmb"));
        assert_eq!(eq.out_file.as_deref(), Some("out.xmb"));
        assert_eq!(eq.locale.as_deref(), Some("en"));
    }

    #[test]
    fn rejects_unknown_options_and_missing_values() {
        assert!(args(&["--bogus"]).is_err());
        assert!(args(&["--format"]).is_err());
        assert!(args(&["a.json", "b.json"]).is_err());
    }
}
