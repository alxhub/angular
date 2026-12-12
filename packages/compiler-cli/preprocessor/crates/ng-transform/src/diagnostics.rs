//! Diagnostics the transform reports, as ngtsc does through compiler-cli's diagnostics.
//!
//! The codes mirror `ErrorCode` in `@angular/compiler-cli/src/ngtsc/diagnostics/src/
//! error_code.ts`; the diagnostics take the shape of the TS pipeline's `NgDiagnostic` (and the
//! analyzer's), which `.ngdiag.json` serializes.

use std::collections::HashMap;

use ng_analyze::{NgDiagnostic, SpanMetadata};

/// Upstream `ErrorCode`: the codes this transform reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ErrorCode {
    ValueHasWrongType = 1010,
    ComponentMissingTemplate = 2001,
    ComponentResourceNotFound = 2008,
    ComponentAnimationsConflict = 2027,
    ImportCycleDetected = 3003,
    ImportGenerationFailure = 3004,
    ConfigExtendedDiagnosticsImpliesStrictTemplates = 4003,
    ConfigExtendedDiagnosticsUnknownCategoryLabel = 4004,
    ConfigExtendedDiagnosticsUnknownCheck = 4005,
    ConfigEmitDeclarationOnlyUnsupported = 4006,
    HostBindingParseError = 5001,
    TemplateParseError = 5002,
    WriteToReadOnlyVariable = 8005,
    DeferredDependencyImportedEagerly = 8014,
    DeferTriggerMisconfiguration = 8021,
    ForeignComponentUnsupportedBinding = 8025,
    InvalidContentPlacement = 8026,
    ForeignComponentContentUnnecessaryForChildren = 8027,
    ConflictingContentDeclaration = 8028,
    ConflictingContentAndProperty = 8029,
    InvalidBananaInBox = 8101,
    MissingControlFlowDirective = 8103,
    TextAttributeNotBinding = 8104,
    MissingNgforofLet = 8105,
    SuffixNotSupported = 8106,
    SkipHydrationNotStatic = 8108,
    InterpolatedSignalNotInvoked = 8109,
    UninvokedFunctionInEventBinding = 8111,
    UnusedLetDeclaration = 8112,
    UnusedStandaloneImports = 8113,
    UnparenthesizedNullishCoalescing = 8114,
    MissingStructuralDirective = 8116,
    NumericCssPropertyRequiresUnit = 8119,
    LocalCompilationUnsupportedExpression = 11003,
    DeferBlockMissingNameParameter = 11100,
    DeferBlockUnknownNameParameter = 11101,
    DeferBlockInvalidNameParameter = 11102,
}

/// `ts.DiagnosticCategory`, as `NgDiagnostic.category` carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DiagnosticCategory {
    Warning = 0,
    Error = 1,
}

/// Base URL of the error guides for `0.0.0-PLACEHOLDER` (`src/diagnostic.ts`).
pub const ERROR_DETAILS_PAGE_BASE_URL: &str = "https://next.angular.dev/errors";

/// Appends the `Find more at <url>` link to a diagnostic whose Angular error code has an error
/// guide on `angular.dev`, mirroring `withErrorGuide` in `src/diagnostic.ts`.
pub fn with_error_guide(mut diag: NgDiagnostic) -> NgDiagnostic {
    let has_guide = ng_analyze::ErrorCode::ALL
        .iter()
        .any(|c| c.code() == diag.code && c.has_guide());
    if !has_guide {
        return diag;
    }
    let details = format!("Find more at {ERROR_DETAILS_PAGE_BASE_URL}/NG{}", diag.code);
    if diag.message_text.is_empty() {
        diag.message_text = details;
    } else {
        let separator = if diag.message_text.ends_with(['.', ',', ';', '!', '?', '\n']) {
            " "
        } else {
            ". "
        };
        diag.message_text = format!("{}{separator}{details}", diag.message_text);
    }
    diag
}

/// An error diagnostic with `code` at `span` (UTF-8 byte offsets into the file's source) of
/// `file_path`.
pub fn make_diagnostic(
    code: ErrorCode,
    message_text: impl Into<String>,
    file_path: &str,
    span: Option<oxc_span::Span>,
) -> NgDiagnostic {
    NgDiagnostic {
        category: DiagnosticCategory::Error as u8,
        code: code as u32,
        message_text: message_text.into(),
        file_path: Some(file_path.to_string()),
        span: span.map(|s| SpanMetadata {
            start: s.start,
            end: s.end,
        }),
        next: Vec::new(),
        related_information: Vec::new(),
    }
}

/// Converts the UTF-8 byte spans of `diagnostics` (and of their related information) into the
/// UTF-16 offsets diagnostics carry (as the TS pipeline reports them), each against the text of
/// the file it is reported in, which `text_of` returns for a diagnostic's `file_path`.
pub fn convert_spans_to_utf16<'t>(
    diagnostics: &mut [NgDiagnostic],
    text_of: impl Fn(Option<&str>) -> &'t str,
) {
    let mut tables: HashMap<&str, ng_analyze::utils::Utf8ToUtf16> = HashMap::new();
    let mut convert = |file_path: Option<&str>, span: &mut SpanMetadata| {
        let text = text_of(file_path);
        let table = tables
            .entry(text)
            .or_insert_with(|| ng_analyze::utils::Utf8ToUtf16::new(text));
        // A fresh converter per span: the diagnostics are not in offset order.
        let Some(mut converter) = table.converter() else {
            return;
        };
        converter.convert_offset(&mut span.start);
        converter.convert_offset(&mut span.end);
    };
    for diagnostic in diagnostics.iter_mut() {
        if let Some(span) = diagnostic.span.as_mut() {
            convert(diagnostic.file_path.as_deref(), span);
        }
        for related in &mut diagnostic.related_information {
            convert(Some(&related.file_path), &mut related.span);
        }
    }
}

/// Where the emit reports diagnostics: the file being compiled, and the sink.
pub struct DiagnosticSink<'a> {
    pub file_path: &'a str,
    pub diagnostics: &'a mut Vec<NgDiagnostic>,
}

impl DiagnosticSink<'_> {
    /// Reports an error diagnostic with `code` at `span` (UTF-8 offsets) of the file.
    pub fn report(
        &mut self,
        code: ErrorCode,
        message_text: impl Into<String>,
        span: Option<oxc_span::Span>,
    ) {
        self.diagnostics
            .push(make_diagnostic(code, message_text, self.file_path, span));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diag(code: u32, message_text: &str, next: Vec<&str>) -> NgDiagnostic {
        NgDiagnostic {
            category: DiagnosticCategory::Error as u8,
            code,
            message_text: message_text.to_string(),
            file_path: Some("/test.ts".to_string()),
            span: Some(SpanMetadata { start: 0, end: 1 }),
            next: next.into_iter().map(str::to_string).collect(),
            related_information: Vec::new(),
        }
    }

    #[test]
    fn with_error_guide_appends_to_root_message_and_preserves_next_for_ng2003() {
        let d = with_error_guide(diag(
            ng_analyze::ErrorCode::PARAM_MISSING_TOKEN.code(),
            "No suitable injection token for parameter 'notInjectable' of class 'Test'.",
            vec!["Consider using the @Inject decorator to specify an injection token."],
        ));
        assert_eq!(
            d.message_text,
            format!(
                "No suitable injection token for parameter 'notInjectable' of class 'Test'. Find more at {ERROR_DETAILS_PAGE_BASE_URL}/NG2003"
            )
        );
        assert_eq!(
            d.next,
            vec!["Consider using the @Inject decorator to specify an injection token."]
        );
    }

    #[test]
    fn with_error_guide_appends_link_for_shadow_dom_selector_ng2009() {
        let d = with_error_guide(diag(
            ng_analyze::ErrorCode::COMPONENT_INVALID_SHADOW_DOM_SELECTOR.code(),
            "Selector of a component that uses ViewEncapsulation.ShadowDom must contain a hyphen.",
            Vec::new(),
        ));
        assert_eq!(
            d.message_text,
            format!(
                "Selector of a component that uses ViewEncapsulation.ShadowDom must contain a hyphen. Find more at {ERROR_DETAILS_PAGE_BASE_URL}/NG2009"
            )
        );
    }

    #[test]
    fn with_error_guide_skips_codes_without_guides() {
        let original = diag(
            ng_analyze::ErrorCode::VALUE_HAS_WRONG_TYPE.code(),
            "Value must be a string.",
            Vec::new(),
        );
        let result = with_error_guide(original.clone());
        assert_eq!(result.message_text, original.message_text);
        assert_eq!(result.next, original.next);
    }

    #[test]
    fn with_error_guide_handles_separators_and_multiline_messages() {
        let code = ng_analyze::ErrorCode::PARAM_MISSING_TOKEN.code();
        let expected_link = format!("Find more at {ERROR_DETAILS_PAGE_BASE_URL}/NG{code}");

        let no_punct = with_error_guide(diag(code, "Missing token", Vec::new()));
        assert_eq!(
            no_punct.message_text,
            format!("Missing token. {expected_link}")
        );

        let trailing_newline = with_error_guide(diag(code, "Line one\n", Vec::new()));
        assert_eq!(
            trailing_newline.message_text,
            format!("Line one\n {expected_link}")
        );

        let empty = with_error_guide(diag(code, "", Vec::new()));
        assert_eq!(empty.message_text, expected_link);
    }
}
