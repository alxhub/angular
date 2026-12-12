//! The extended template check API (port of ngp's `src/extended_diagnostics/api.ts`, which
//! mirrors `ngtsc/typecheck/extended/api`).

use ng_template_parser::combined_visitor::{
    walk_combined_node, CombinedNode, CombinedRecursiveAstVisitor,
};
use ng_template_parser::expression_parser::ast::{AbsoluteSourceSpan, AST};
use ng_template_parser::ml_parser::tags::is_ng_template;
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{Node, Template};
use ng_template_parser::render3::view::t2_api::BoundTarget;
use ng_typecheck::api::{TcbDirectiveMetadata, TcbSpanFile};
use ng_typecheck::oob::OutOfBandDiagnosticCategory;

use crate::compiler_options::ExtendedDiagnosticsOptions;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::{Diagnostic, DiagnosticRelatedInformation};
use crate::typecheck::tcb::TcbTargetInput;

/// `https://${versionSubDomain}angular.dev/extended-diagnostics`, where `versionSubDomain` is
/// empty for `0.0.0-PLACEHOLDER` in the Angular monorepo (`src/extended_diagnostics/api.ts`).
pub const EXTENDED_ERROR_DETAILS_PAGE_BASE_URL: &str = "https://angular.dev/extended-diagnostics";

/// Mirrors `formatExtendedError` in `ngtsc/typecheck/extended/api/format-extended-error.ts`.
pub fn format_extended_error(code: ErrorCode, message: Option<&str>) -> String {
    let full_code = format!("NG{}", code as u32);
    let details = format!("Find more at {EXTENDED_ERROR_DETAILS_PAGE_BASE_URL}/{full_code}");

    // The code isn't repeated in the message, because tools already print it from `Diagnostic.code`.
    let Some(message) = message.filter(|m| !m.is_empty()) else {
        return details;
    };

    let separator = if message.ends_with(['.', ',', ';', '!', '?', '\n']) {
        ""
    } else {
        "."
    };
    format!("{message}{separator} {details}")
}

/// A span a template diagnostic is reported on (`ParseSourceSpan | AbsoluteSourceSpan |
/// {start: number; end: number}`), as UTF-8 byte offsets into the template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemplateDiagnosticSpan {
    pub start: usize,
    pub end: usize,
}

impl From<&ParseSourceSpan> for TemplateDiagnosticSpan {
    fn from(span: &ParseSourceSpan) -> Self {
        TemplateDiagnosticSpan {
            start: span.start.offset,
            end: span.end.offset,
        }
    }
}

impl From<AbsoluteSourceSpan> for TemplateDiagnosticSpan {
    fn from(span: AbsoluteSourceSpan) -> Self {
        TemplateDiagnosticSpan {
            start: span.start,
            end: span.end,
        }
    }
}

/// A Template Check receives information about the template it's checking and returns
/// information about the diagnostics to be generated.
///
/// Mirrors `TemplateCheck` in `ngtsc/typecheck/extended/api/api.ts`. A check is created for the
/// template nodes of one bound target, borrowed for `'a`.
pub trait TemplateCheck<'a> {
    /// Unique template check code, used for configuration and searching the error.
    fn code(&self) -> ErrorCode;

    /// Runs check and returns information about the diagnostics to be generated.
    fn run(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        template: &'a [Node],
    ) -> Vec<Diagnostic>;
}

/// The TemplateContext provided to a Template Check to get diagnostic information.
///
/// Mirrors `TemplateContext` in `ngtsc/typecheck/extended/api/api.ts`.
pub struct TemplateContext<'c, 'a> {
    /// Bound template target providing directive/pipe/expression target bindings for the
    /// template.
    pub bound_target: &'c dyn BoundTarget<'a, TcbDirectiveMetadata>,
    pub(crate) type_check_id: &'c str,
    pub(crate) code: ErrorCode,
    pub(crate) category: OutOfBandDiagnosticCategory,
}

impl TemplateContext<'_, '_> {
    /// Creates a template diagnostic with the given information for the template being processed
    /// and using the diagnostic category configured for the extended template diagnostic.
    pub fn make_template_diagnostic(
        &self,
        source_span: impl Into<TemplateDiagnosticSpan>,
        message: String,
        related_information: Option<Vec<DiagnosticRelatedInformation>>,
    ) -> Diagnostic {
        let span = source_span.into();
        Diagnostic {
            type_check_id: self.type_check_id.to_string(),
            category: self.category,
            code: Some(self.code as u32),
            message,
            start: span.start,
            end: span.end,
            file: TcbSpanFile::Template,
            source_file_path: None,
            related_information: related_information.unwrap_or_default(),
        }
    }
}

/// A factory which creates a template check for a particular code and name. This binds the two
/// together and associates them with a specific `TemplateCheck`.
///
/// Mirrors `TemplateCheckFactory` in `ngtsc/typecheck/extended/api/api.ts`.
pub struct TemplateCheckFactory {
    pub code: ErrorCode,
    pub name: &'static str,
    /// Creates the check for template nodes borrowed for `'a` (which the options outlive).
    pub create: for<'a> fn(
        Option<&'a ExtendedDiagnosticsOptions>,
    ) -> Option<Box<dyn TemplateCheck<'a> + 'a>>,
}

/// The checks that visit every node of the template (upstream's abstract class
/// `TemplateCheckWithVisitor`): [`template_check_with_visitor_run`] is its base implementation of
/// `run`, which a check's [`TemplateCheck::run`] calls (as `super.run`).
///
/// Mirrors `TemplateCheckWithVisitor` in `ngtsc/typecheck/extended/api/api.ts`.
pub trait TemplateCheckWithVisitor<'a> {
    /// Visit a TmplAstNode or AST node of the template. Authors should override this method to
    /// implement the check and return diagnostics.
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic>;
}

/// Base implementation for run function, visits all nodes in template and calls `visit_node()`
/// for each one (`TemplateCheckWithVisitor.run`).
pub fn template_check_with_visitor_run<'a, C: TemplateCheckWithVisitor<'a> + ?Sized>(
    check: &mut C,
    ctx: &TemplateContext<'_, 'a>,
    component: &TcbTargetInput<'a>,
    template: &'a [Node],
) -> Vec<Diagnostic> {
    let mut visitor = TemplateVisitor {
        ctx,
        component,
        check,
        diagnostics: Vec::new(),
    };
    visitor.get_diagnostics(template)
}

/// Visits all nodes in a template (TmplAstNode and AST) and calls `visit_node` for each one.
///
/// Mirrors `TemplateVisitor` in `ngtsc/typecheck/extended/api/api.ts`.
struct TemplateVisitor<'v, 'c, 'a, C: ?Sized> {
    ctx: &'v TemplateContext<'c, 'a>,
    component: &'v TcbTargetInput<'a>,
    check: &'v mut C,
    diagnostics: Vec<Diagnostic>,
}

impl<'a, C: TemplateCheckWithVisitor<'a> + ?Sized> TemplateVisitor<'_, '_, 'a, C> {
    fn get_diagnostics(&mut self, template: &'a [Node]) -> Vec<Diagnostic> {
        self.diagnostics = Vec::new();
        self.visit_all_template_nodes(template);
        std::mem::take(&mut self.diagnostics)
    }
}

impl<'a, C: TemplateCheckWithVisitor<'a> + ?Sized> CombinedRecursiveAstVisitor<'a>
    for TemplateVisitor<'_, '_, 'a, C>
{
    fn visit(&mut self, node: CombinedNode<'a>) {
        let diagnostics = self.check.visit_node(self.ctx, self.component, node);
        self.diagnostics.extend(diagnostics);
        walk_combined_node(self, node);
    }

    fn visit_template(&mut self, template: &'a Template) {
        let is_inline_template = template.tag_name.as_deref().is_some_and(is_ng_template);
        self.visit_all_template_nodes(&template.attributes);

        if is_inline_template {
            // Only visit input/outputs if this isn't an inline template node generated for a
            // structural directive (like `<div *ngIf></div>`). These nodes would be visited when
            // the underlying element of an inline template node is processed.
            self.visit_all_template_nodes(&template.inputs);
            self.visit_all_template_nodes(&template.outputs);
        }

        // `templateAttrs` aren't transferred over to the inner element so we always have to visit
        // them.
        self.visit_all_template_nodes(&template.template_attrs);

        self.visit_all_template_nodes(&template.variables);
        self.visit_all_template_nodes(&template.references);
        self.visit_all_template_nodes(&template.children);
    }
}

/// Checks if the given AST node originates from a KeyedRead (indexed access) by unwrapping
/// parentheses, non-null assertions, and traversing the receivers of safe navigation operations
/// (?. property access, ?.[] keyed access, ?.() calls).
///
/// Mirrors `isAccessFromUncheckedIndex` in `ngtsc/typecheck/extended/api/api.ts`.
pub fn is_access_from_unchecked_index(node: &AST) -> bool {
    match node {
        AST::KeyedRead(_) => true,
        AST::SafePropertyRead(n) => is_access_from_unchecked_index(&n.receiver),
        AST::SafeKeyedRead(n) => is_access_from_unchecked_index(&n.receiver),
        AST::SafeCall(n) => is_access_from_unchecked_index(&n.receiver),
        AST::ParenthesizedExpression(n) => is_access_from_unchecked_index(&n.expression),
        AST::NonNullAssert(n) => is_access_from_unchecked_index(&n.expression),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_extended_error_adds_a_period_unless_the_message_ends_with_punctuation() {
        assert_eq!(
            format_extended_error(ErrorCode::UnusedLetDeclaration, Some("x is unused")),
            "x is unused. Find more at https://angular.dev/extended-diagnostics/NG8112"
        );
        assert_eq!(
            format_extended_error(ErrorCode::InvalidBananaInBox, Some("Really?")),
            "Really? Find more at https://angular.dev/extended-diagnostics/NG8101"
        );
        assert_eq!(
            format_extended_error(ErrorCode::InvalidBananaInBox, None),
            "Find more at https://angular.dev/extended-diagnostics/NG8101"
        );
    }
}
