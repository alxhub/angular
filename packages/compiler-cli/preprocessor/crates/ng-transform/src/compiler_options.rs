//! The compiler options ngp reads and their validation (port of ngp's `src/compiler_options.ts`).
//!
//! Options are read from the tsconfig as JSON values: the validation reports the values as a
//! tsconfig spells them, whatever their type.

use ng_analyze::NgDiagnostic;
use ng_typecheck::api::DiagnosticCategoryLabel;
use serde_json::{Map, Value};

use crate::diagnostics::{DiagnosticCategory, ErrorCode};

/// Effective Angular compilation mode, matching `CompilationMode` in `src/compiler_options.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompilationMode {
    #[default]
    Full,
    Partial,
    Local,
}

/// Resolves the effective compilation mode from merged Angular compiler options, matching
/// `resolveCompilationMode` in `src/compiler_options.ts`.
pub fn resolve_compilation_mode(options: &Value, optimize: Option<bool>) -> CompilationMode {
    if options.get("emitDeclarationOnly").and_then(Value::as_bool) == Some(true)
        && options
            .get("_experimentalAllowEmitDeclarationOnly")
            .and_then(Value::as_bool)
            == Some(true)
    {
        return CompilationMode::Local;
    }
    if options
        .get("_isAngularCoreCompilation")
        .and_then(Value::as_bool)
        == Some(true)
    {
        return CompilationMode::Full;
    }
    match options.get("compilationMode").and_then(Value::as_str) {
        Some("partial") => CompilationMode::Partial,
        Some("experimental-local" | "local") => CompilationMode::Local,
        Some("full") => CompilationMode::Full,
        _ => {
            if optimize == Some(false) {
                CompilationMode::Local
            } else {
                CompilationMode::Full
            }
        }
    }
}

/// Validates option combinations that `HybridCompiler`'s constructor rejects eagerly.
pub fn validate_compilation_mode_options(
    compilation_mode: CompilationMode,
    support_test_bed: Option<bool>,
    support_jit_mode: Option<bool>,
    forbid_orphan_components: bool,
) -> Result<(), String> {
    if compilation_mode == CompilationMode::Partial && support_test_bed == Some(false) {
        return Err(
            "TestBed support (\"supportTestBed\" option) cannot be disabled in partial compilation mode."
                .to_string(),
        );
    }
    if compilation_mode == CompilationMode::Partial && support_jit_mode == Some(false) {
        return Err(
            "JIT mode support (\"supportJitMode\" option) cannot be disabled in partial compilation mode."
                .to_string(),
        );
    }
    if support_jit_mode == Some(false) && forbid_orphan_components {
        return Err(
            "JIT mode support (\"supportJitMode\" option) cannot be disabled when forbidOrphanComponents is set to true"
                .to_string(),
        );
    }
    Ok(())
}

/// The values of `DiagnosticCategoryLabel` (`ngtsc/core/api/src/public_options.ts`), in the order
/// it declares its members, which the diagnostics list.
const DIAGNOSTIC_CATEGORY_LABELS: [&str; 3] = ["warning", "error", "suppress"];

/// The `DiagnosticCategoryLabel` a tsconfig spells as `value`, if it is one.
pub fn diagnostic_category_label(value: &Value) -> Option<DiagnosticCategoryLabel> {
    match value.as_str()? {
        "warning" => Some(DiagnosticCategoryLabel::Warning),
        "error" => Some(DiagnosticCategoryLabel::Error),
        "suppress" => Some(DiagnosticCategoryLabel::Suppress),
        _ => None,
    }
}

/// Mirrors `ExtendedTemplateDiagnosticName` in
/// `ngtsc/diagnostics/src/extended_template_diagnostic_name.ts`.
pub mod extended_template_diagnostic_name {
    pub const CONTROL_FLOW_PREVENTING_CONTENT_PROJECTION: &str =
        "controlFlowPreventingContentProjection";
    pub const UNUSED_STANDALONE_IMPORTS: &str = "unusedStandaloneImports";
    pub const INVALID_BANANA_IN_BOX: &str = "invalidBananaInBox";
    pub const NULLISH_COALESCING_NOT_NULLABLE: &str = "nullishCoalescingNotNullable";
    pub const NUMERIC_CSS_PROPERTY_REQUIRES_UNIT: &str = "numericCssPropertyRequiresUnit";
    pub const OPTIONAL_CHAIN_NOT_NULLABLE: &str = "optionalChainNotNullable";
    pub const MISSING_CONTROL_FLOW_DIRECTIVE: &str = "missingControlFlowDirective";
    pub const TEXT_ATTRIBUTE_NOT_BINDING: &str = "textAttributeNotBinding";
    pub const MISSING_NGFOROF_LET: &str = "missingNgForOfLet";
    pub const MISSING_STRUCTURAL_DIRECTIVE: &str = "missingStructuralDirective";
    pub const SUFFIX_NOT_SUPPORTED: &str = "suffixNotSupported";
    pub const INTERPOLATED_SIGNAL_NOT_INVOKED: &str = "interpolatedSignalNotInvoked";
    pub const UNINVOKED_FUNCTION_IN_EVENT_BINDING: &str = "uninvokedFunctionInEventBinding";
    pub const UNUSED_LET_DECLARATION: &str = "unusedLetDeclaration";
    pub const SKIP_HYDRATION_NOT_STATIC: &str = "skipHydrationNotStatic";
    pub const UNPARENTHESIZED_NULLISH_COALESCING: &str = "unparenthesizedNullishCoalescing";
    pub const UNINVOKED_TRACK_FUNCTION: &str = "uninvokedTrackFunction";
    pub const UNINVOKED_FUNCTION_IN_TEXT_INTERPOLATION: &str =
        "uninvokedFunctionInTextInterpolation";
    pub const DEFER_TRIGGER_MISCONFIGURATION: &str = "deferTriggerMisconfiguration";
}

/// Mirrors `SUPPORTED_DIAGNOSTIC_NAMES` in `ngtsc/typecheck/extended/index.ts`, in its iteration
/// order (the two option-only checks, then `ALL_DIAGNOSTIC_FACTORIES`), since the diagnostic
/// lists them. Keep in sync when a check is added upstream.
pub const SUPPORTED_DIAGNOSTIC_NAMES: [&str; 19] = {
    use extended_template_diagnostic_name::*;
    [
        CONTROL_FLOW_PREVENTING_CONTENT_PROJECTION,
        UNUSED_STANDALONE_IMPORTS,
        INVALID_BANANA_IN_BOX,
        NULLISH_COALESCING_NOT_NULLABLE,
        NUMERIC_CSS_PROPERTY_REQUIRES_UNIT,
        OPTIONAL_CHAIN_NOT_NULLABLE,
        MISSING_CONTROL_FLOW_DIRECTIVE,
        TEXT_ATTRIBUTE_NOT_BINDING,
        MISSING_NGFOROF_LET,
        MISSING_STRUCTURAL_DIRECTIVE,
        SUFFIX_NOT_SUPPORTED,
        INTERPOLATED_SIGNAL_NOT_INVOKED,
        UNINVOKED_FUNCTION_IN_EVENT_BINDING,
        UNUSED_LET_DECLARATION,
        SKIP_HYDRATION_NOT_STATIC,
        UNPARENTHESIZED_NULLISH_COALESCING,
        UNINVOKED_TRACK_FUNCTION,
        UNINVOKED_FUNCTION_IN_TEXT_INTERPOLATION,
        DEFER_TRIGGER_MISCONFIGURATION,
    ]
};

/// Mirrors `DiagnosticOptions['extendedDiagnostics']`, the values as the tsconfig spells them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExtendedDiagnosticsOptions {
    pub default_category: Option<Value>,
    /// `checks`, in the order the tsconfig lists them.
    pub checks: Option<Map<String, Value>>,
}

impl ExtendedDiagnosticsOptions {
    /// The `extendedDiagnostics` option of the Angular compiler options `ng`, if it is set
    /// (truthy, as `if (!options.extendedDiagnostics)` tests it).
    pub fn from_angular_compiler_options(ng: &Value) -> Option<Self> {
        let value = ng.get("extendedDiagnostics")?;
        if !is_truthy(value) {
            return None;
        }
        Some(ExtendedDiagnosticsOptions {
            default_category: value.get("defaultCategory").cloned(),
            checks: value.get("checks").and_then(Value::as_object).cloned(),
        })
    }

    /// `checks?.[name] ?? defaultCategory ?? 'warning'`, the category a check is configured
    /// with.
    pub fn category_of(options: Option<&Self>, name: &str) -> Value {
        options
            .and_then(|o| {
                o.checks
                    .as_ref()
                    .and_then(|checks| checks.get(name))
                    .filter(|v| !v.is_null())
                    .or(o.default_category.as_ref().filter(|v| !v.is_null()))
            })
            .cloned()
            .unwrap_or_else(|| Value::String("warning".to_string()))
    }
}

/// JavaScript truthiness of a JSON value.
fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// The text a JavaScript template literal interpolates a JSON value as (`${value}`).
fn js_template_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.as_f64().map_or_else(
            || n.to_string(),
            ng_template_parser::expression_parser::lexer::js_number_to_string,
        ),
        Value::String(s) => s.clone(),
        // `Array.prototype.toString`: the elements joined by commas, `null` as empty.
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::Null => String::new(),
                item => js_template_string(item),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// A compiler option diagnostic: an error without a file or span.
fn config_error(code: ErrorCode, message_text: String) -> NgDiagnostic {
    NgDiagnostic {
        category: DiagnosticCategory::Error as u8,
        code: code as u32,
        message_text,
        file_path: None,
        span: None,
        next: Vec::new(),
        related_information: Vec::new(),
    }
}

/// Validates `extendedDiagnostics` compiler options, mirroring `verifyCompatibleTypeCheckOptions`
/// in `ngtsc/core/src/compiler.ts`.
///
/// `strict_templates` is the `strictTemplates` option (only `false` is checked, as
/// `strictTemplates === false`).
pub fn verify_extended_diagnostics_options(
    strict_templates: Option<bool>,
    extended_diagnostics: Option<&ExtendedDiagnosticsOptions>,
) -> Vec<NgDiagnostic> {
    let Some(extended_diagnostics) = extended_diagnostics else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();

    if strict_templates == Some(false) {
        diagnostics.push(config_error(
            ErrorCode::ConfigExtendedDiagnosticsImpliesStrictTemplates,
            "Angular compiler option \"extendedDiagnostics\" is configured, however \"strictTemplates\" is disabled.\n\
             \n\
             Using \"extendedDiagnostics\" requires that \"strictTemplates\" is also enabled.\n\
             \n\
             One of the following actions is required:\n\
             1. Remove \"strictTemplates: false\" to enable it.\n\
             2. Remove \"extendedDiagnostics\" configuration to disable them."
                .to_string(),
        ));
    }

    let category_labels = DIAGNOSTIC_CATEGORY_LABELS.join("\n");
    let is_category_label = |value: &Value| {
        value
            .as_str()
            .is_some_and(|v| DIAGNOSTIC_CATEGORY_LABELS.contains(&v))
    };

    if let Some(default_category) = &extended_diagnostics.default_category {
        if !is_category_label(default_category) {
            diagnostics.push(config_error(
                ErrorCode::ConfigExtendedDiagnosticsUnknownCategoryLabel,
                format!(
                    "Angular compiler option \"extendedDiagnostics.defaultCategory\" has an unknown diagnostic category: \"{}\".\n\
                     \n\
                     Allowed diagnostic categories are:\n\
                     {category_labels}",
                    js_template_string(default_category)
                ),
            ));
        }
    }

    for (check_name, category) in extended_diagnostics.checks.iter().flatten() {
        if !SUPPORTED_DIAGNOSTIC_NAMES.contains(&check_name.as_str()) {
            diagnostics.push(config_error(
                ErrorCode::ConfigExtendedDiagnosticsUnknownCheck,
                format!(
                    "Angular compiler option \"extendedDiagnostics.checks\" has an unknown check: \"{check_name}\".\n\
                     \n\
                     Allowed check names are:\n\
                     {}",
                    SUPPORTED_DIAGNOSTIC_NAMES.join("\n")
                ),
            ));
        }

        if !is_category_label(category) {
            diagnostics.push(config_error(
                ErrorCode::ConfigExtendedDiagnosticsUnknownCategoryLabel,
                format!(
                    "Angular compiler option \"extendedDiagnostics.checks['{check_name}']\" has an unknown diagnostic category: \"{}\".\n\
                     \n\
                     Allowed diagnostic categories are:\n\
                     {category_labels}",
                    js_template_string(category)
                ),
            ));
        }
    }

    diagnostics
}

/// Validates the compiler options up front, the way `NgCompiler`'s constructor does
/// (`constructionDiagnostics`), from the merged compiler options `options` (`readConfiguration`'s
/// `options`). These diagnostics have no file: they describe the tsconfig, not a source location.
/// ngtsc reports them before any other diagnostic and, if any is an error, skips the rest of the
/// compilation, so callers should check them first.
/// https://github.com/angular/angular/blob/e3ac727/packages/compiler-cli/src/ngtsc/core/src/compiler.ts#L1800-L1874
pub fn verify_compiler_options(options: &Value) -> Vec<NgDiagnostic> {
    let flag = |key: &str| options.get(key).and_then(Value::as_bool);
    let mut diagnostics = verify_extended_diagnostics_options(
        flag("strictTemplates"),
        ExtendedDiagnosticsOptions::from_angular_compiler_options(options).as_ref(),
    );

    // `verifyEmitDeclarationOnly`
    if options.get("emitDeclarationOnly").is_some_and(is_truthy)
        && !options
            .get("_experimentalAllowEmitDeclarationOnly")
            .is_some_and(is_truthy)
    {
        diagnostics.push(config_error(
            ErrorCode::ConfigEmitDeclarationOnlyUnsupported,
            "TS compiler option \"emitDeclarationOnly\" is not supported.".to_string(),
        ));
    }

    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn no_extended_diagnostics_option_is_valid() {
        assert!(verify_compiler_options(&json!({"strictTemplates": false})).is_empty());
        assert!(verify_compiler_options(&json!({"extendedDiagnostics": null})).is_empty());
    }

    #[test]
    fn reports_unknown_checks_and_categories_in_order() {
        let diagnostics = verify_compiler_options(&json!({
            "strictTemplates": false,
            "extendedDiagnostics": {
                "defaultCategory": "info",
                "checks": {"notACheck": "error", "invalidBananaInBox": 3},
            },
        }));
        let codes: Vec<u32> = diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![4003, 4004, 4005, 4004]);
        assert!(diagnostics[1].message_text.starts_with(
            "Angular compiler option \"extendedDiagnostics.defaultCategory\" has an unknown diagnostic category: \"info\".\n\nAllowed diagnostic categories are:\nwarning\nerror\nsuppress"
        ));
        assert!(diagnostics[2]
            .message_text
            .contains("unknown check: \"notACheck\".\n\nAllowed check names are:\ncontrolFlowPreventingContentProjection\nunusedStandaloneImports\n"));
        assert!(diagnostics[3].message_text.starts_with(
            "Angular compiler option \"extendedDiagnostics.checks['invalidBananaInBox']\" has an unknown diagnostic category: \"3\"."
        ));
        assert!(diagnostics
            .iter()
            .all(|d| d.file_path.is_none() && d.span.is_none()));
    }

    #[test]
    fn emit_declaration_only_needs_the_experimental_flag() {
        let codes = |options: Value| {
            verify_compiler_options(&options)
                .iter()
                .map(|d| d.code)
                .collect::<Vec<_>>()
        };
        assert_eq!(codes(json!({"emitDeclarationOnly": true})), vec![4006]);
        assert!(codes(json!({
            "emitDeclarationOnly": true,
            "_experimentalAllowEmitDeclarationOnly": true,
        }))
        .is_empty());
    }

    #[test]
    fn category_of_falls_back_to_the_default_category_then_warning() {
        let options = ExtendedDiagnosticsOptions::from_angular_compiler_options(&json!({
            "extendedDiagnostics": {"defaultCategory": "error", "checks": {"a": "suppress", "b": null}},
        }));
        assert_eq!(
            ExtendedDiagnosticsOptions::category_of(options.as_ref(), "a"),
            json!("suppress")
        );
        assert_eq!(
            ExtendedDiagnosticsOptions::category_of(options.as_ref(), "b"),
            json!("error")
        );
        assert_eq!(
            ExtendedDiagnosticsOptions::category_of(None, "a"),
            json!("warning")
        );
    }
}
