//! Port of ngp's `src/extended_diagnostics/unused_standalone_imports.ts`.

use ng_analyze::{ComponentImportEntryMetadata, SpanMetadata};
use ng_template_parser::render3::view::t2_api::BoundTarget;
use ng_typecheck::api::{TcbDirectiveMetadata, TcbSpanFile};
use ng_typecheck::oob::OutOfBandDiagnosticCategory;

use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::tcb::TcbTargetInput;

/// Rule that flags unused symbols inside of the `imports` array of a standalone component.
///
/// Mirrors `UnusedStandaloneImportsRule` in
/// `ngtsc/validation/src/rules/unused_standalone_imports_rule.ts`. Its diagnostics are reported
/// in the component's file (`file_path`), on spans of the component's metadata.
pub fn check_unused_standalone_imports<'a>(
    type_check_id: &str,
    category: OutOfBandDiagnosticCategory,
    comp: &TcbTargetInput<'_>,
    bound_target: &dyn BoundTarget<'a, TcbDirectiveMetadata>,
    file_path: &str,
) -> Vec<Diagnostic> {
    let Some(component) = comp.class_meta.component.as_ref() else {
        return Vec::new();
    };
    let Some(import_entries) = component
        .resolved_import_entries
        .as_ref()
        .filter(|entries| !entries.is_empty())
    else {
        return Vec::new();
    };
    if !comp.is_standalone {
        return Vec::new();
    }
    let used_directives = bound_target.get_used_directives();
    let used_pipes = bound_target.get_used_pipes();

    let is_used_directive = |entry: &ComponentImportEntryMetadata| -> bool {
        used_directives.iter().any(|dir| {
            let r#ref = &dir.r#ref;
            if let (Some(entry_file_path), Some(node_file_path)) =
                (&entry.file_path, &r#ref.node_file_path)
            {
                return node_file_path == entry_file_path && dir.name == entry.name;
            }
            dir.name == entry.name
        })
    };

    let mut unused: Vec<&ComponentImportEntryMetadata> = Vec::new();
    for entry in import_entries {
        let is_declaration =
            entry.declaration_type == "component" || entry.declaration_type == "directive";
        let is_unused_declaration = is_declaration
            && entry.is_standalone != Some(false)
            && !is_used_directive(entry)
            && !entry.is_potential_shared;
        let is_unused_pipe = entry.declaration_type == "pipe"
            && entry.is_standalone != Some(false)
            && entry
                .pipe_name
                .as_ref()
                .is_some_and(|pipe_name| !used_pipes.contains(pipe_name))
            && !entry.is_potential_shared;
        if is_unused_declaration || is_unused_pipe {
            unused.push(entry);
        }
    }

    if unused.is_empty() {
        return Vec::new();
    }

    let make_diagnostic = |message: String, span: &SpanMetadata| Diagnostic {
        type_check_id: type_check_id.to_string(),
        category,
        code: Some(ErrorCode::UnusedStandaloneImports as u32),
        message,
        start: span.start as usize,
        end: span.end as usize,
        file: TcbSpanFile::Class,
        source_file_path: Some(file_path.to_string()),
        related_information: Vec::new(),
    };

    if unused.len() == import_entries.len() {
        if let Some(imports_key_span) = &component.imports_key_span {
            return vec![make_diagnostic(
                "All imports are unused".to_string(),
                imports_key_span,
            )];
        }
    }

    let fallback_span = component
        .imports_factory_span
        .as_ref()
        .or(component.raw_imports_span.as_ref())
        .unwrap_or(&comp.class_meta.span);
    unused
        .into_iter()
        .map(|entry| {
            let span = entry.usage_span.as_ref().unwrap_or(fallback_span);
            make_diagnostic(
                format!(
                    "{} is not used within the template of {}",
                    entry.name, comp.class_name
                ),
                span,
            )
        })
        .collect()
}
