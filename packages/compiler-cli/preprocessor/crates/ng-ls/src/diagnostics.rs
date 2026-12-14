//! Diagnostics mapping & Angular diagnostic conversion — port of
//! `packages/compiler-cli/preprocessor/language-service/src/{diagnostics.ts,diagnostic_mapping.ts}`.

use std::collections::HashMap;

use ng_analyze::NgDiagnostic;
use serde_json::Value;

use crate::compiler_session::CompilerSession;
use crate::lsp_types::{diagnostic_severity, Diagnostic, Position, Range};
use crate::tcb_ast::ParsedTcb;
use crate::text::{
    canonicalize_path, position_to_byte_offset, tcb_path_to_ts_path, utf16_span_to_range,
};
use crate::tsgo_backend::TsGoBackend;

/// TS diagnostics synthesized by TCB codegen that should never be surfaced as template errors.
const IGNORED_TS_CODES: &[i64] = &[
    6133, // '$var' is declared but its value is never read.
    6199, // All variables are unused.
    2695, // Left side of comma operator is unused and has no side effects.
    7006, // Parameter '$event' implicitly has an 'any' type.
];

pub fn should_report_tcb_diagnostic(diag: &Diagnostic) -> bool {
    if let Some(code) = &diag.code {
        if let Some(n) = code.as_i64() {
            if IGNORED_TS_CODES.contains(&n) {
                return false;
            }
        } else if let Some(s) = code.as_str() {
            if let Ok(n) = s.parse::<i64>() {
                if IGNORED_TS_CODES.contains(&n) {
                    return false;
                }
            }
        }
    }
    true
}

/// Translates a TCB diagnostic position into its originating template file path and UTF-16 span.
pub fn translate_tcb_position(
    position: Position,
    parsed_tcb: &ParsedTcb,
    ts_file_path: &str,
    type_check_id_to_template: &HashMap<String, String>,
) -> Option<(String, usize, usize)> {
    let byte_offset = position_to_byte_offset(&parsed_tcb.code, position);
    let loc = parsed_tcb.find_source_location(byte_offset, true)?;
    let target_path = if loc.in_host_binding {
        canonicalize_path(ts_file_path)
    } else {
        type_check_id_to_template
            .get(&loc.type_check_id)
            .cloned()
            .unwrap_or_else(|| canonicalize_path(ts_file_path))
    };
    Some((target_path, loc.utf16_start, loc.utf16_end))
}

/// Maps raw TS7 diagnostics from a `.ngtypecheck.ts` file back to originating `.html`/`.ts` files.
pub fn map_tcb_diagnostics(
    session: &mut CompilerSession,
    tcb_file_path: &str,
    diagnostics: &[Diagnostic],
) -> Result<HashMap<String, Vec<Diagnostic>>, String> {
    session.ensure_ready()?;
    let mut results: HashMap<String, Vec<Diagnostic>> = HashMap::new();
    if diagnostics.is_empty() {
        return Ok(results);
    }

    let ts_file_path = tcb_path_to_ts_path(tcb_file_path)
        .unwrap_or_else(|| tcb_file_path.to_string());
    let norm_ts = canonicalize_path(&ts_file_path);
    let id_to_template = session.get_type_check_id_to_template_map(&norm_ts);
    let Some(parsed_tcb) = session.get_parsed_tcb(&norm_ts).cloned() else {
        return Ok(results);
    };

    for diag in diagnostics {
        if !should_report_tcb_diagnostic(diag) {
            continue;
        }
        let Some((target_file, utf16_start, utf16_end)) =
            translate_tcb_position(diag.range.start, &parsed_tcb, &norm_ts, &id_to_template)
        else {
            continue;
        };
        let Ok(target_text) = session.get_file_content(&target_file) else {
            continue;
        };
        let mapped_range = utf16_span_to_range(&target_text, utf16_start, utf16_end);
        let mut mapped = diag.clone();
        mapped.range = mapped_range;
        mapped.source = Some("ngtsc".to_string());
        results.entry(target_file).or_default().push(mapped);
    }

    Ok(results)
}

/// Converts an [`NgDiagnostic`] (whose `span` is UTF-16 code-unit offsets) to an LSP
/// [`Diagnostic`].
pub fn ng_diagnostic_to_lsp(diag: &NgDiagnostic, file_content: &str) -> Diagnostic {
    let range = match &diag.span {
        Some(sp) => utf16_span_to_range(file_content, sp.start as usize, sp.end as usize),
        None => Range::default(),
    };
    let severity = match diag.category {
        0 => diagnostic_severity::WARNING,
        1 => diagnostic_severity::ERROR,
        2 => diagnostic_severity::HINT,
        3 => diagnostic_severity::INFORMATION,
        _ => diagnostic_severity::ERROR,
    };
    Diagnostic {
        range,
        severity: Some(severity),
        code: Some(Value::from(diag.code)),
        source: Some("ngtsc".to_string()),
        message: diag.message_text.clone(),
        related_information: None,
    }
}

/// Collects all diagnostics for `file_path`: pure-Rust Angular diagnostics (template parse,
/// analyzer, OOB, DOM schema, 13 AST extended diagnostics, `NG8113`) PLUS TS7 TCB diagnostics.
pub fn get_diagnostics_for_file(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
) -> Result<Vec<Diagnostic>, String> {
    session.ensure_ready()?;
    let norm_file = canonicalize_path(file_path);
    let mut out = Vec::new();

    // 1. Pure-Rust Angular diagnostics targeting `norm_file`.
    let diag_map = session.get_angular_diagnostics_map();
    if let Ok(content) = session.get_file_content(&norm_file) {
        for (target, diags) in &diag_map {
            if canonicalize_path(target) == norm_file {
                for d in diags {
                    out.push(ng_diagnostic_to_lsp(d, &content));
                }
            }
        }
    }

    // 2. TS7 TCB diagnostics for the owning `.ts` file (or `norm_file` itself if `.ts`).
    let owning_ts = if norm_file.ends_with(".html") {
        session
            .get_ts_file_for_template(&norm_file)
            .map(|o| o.ts_file_path)
    } else if norm_file.ends_with(".ts") && !norm_file.ends_with(".ngtypecheck.ts") {
        Some(norm_file.clone())
    } else {
        None
    };

    if let Some(ts_path) = owning_ts {
        if let Some(tcb_code) = session.get_tcb_for_file(&ts_path).map(str::to_string) {
            let tcb_path = crate::text::get_tcb_path(&ts_path);
            let _ = backend.ensure_document(&tcb_path, &tcb_code);
            if let Ok(raw_tcb_diags) = backend.get_diagnostics(&tcb_path) {
                let mapped = map_tcb_diagnostics(session, &tcb_path, &raw_tcb_diags)?;
                if let Some(for_file) = mapped.get(&norm_file) {
                    out.extend(for_file.iter().cloned());
                }
            }
        }
    }

    Ok(out)
}
