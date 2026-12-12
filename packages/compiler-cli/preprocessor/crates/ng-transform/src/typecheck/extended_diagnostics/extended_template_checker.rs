//! Port of ngp's `src/extended_diagnostics/extended_template_checker.ts`, which mirrors
//! `ngtsc/typecheck/extended/src/extended_template_checker.ts`.

use std::collections::HashSet;

use ng_template_parser::render3::view::t2_api::BoundTarget;
use ng_typecheck::api::{DiagnosticCategoryLabel, TcbDirectiveMetadata};
use ng_typecheck::oob::OutOfBandDiagnosticCategory;
use serde_json::Value;

use crate::compiler_options::{diagnostic_category_label, ExtendedDiagnosticsOptions};
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    TemplateCheck, TemplateCheckFactory, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

/// Interface to generate extended template diagnostics from the component templates.
///
/// Mirrors `ExtendedTemplateChecker` in
/// `ngtsc/typecheck/extended/api/extended_template_checker.ts`.
pub trait ExtendedTemplateChecker<'a> {
    /// Run `TemplateCheck`s for a component and return the generated `Diagnostic`s.
    fn get_diagnostics_for_component(
        &mut self,
        type_check_id: &str,
        component: &TcbTargetInput<'a>,
        bound_target: &dyn BoundTarget<'a, TcbDirectiveMetadata>,
    ) -> Vec<Diagnostic>;
}

/// Mirrors `ExtendedTemplateCheckerImpl` in
/// `ngtsc/typecheck/extended/src/extended_template_checker.ts`.
pub struct ExtendedTemplateCheckerImpl<'a> {
    /// The checks and their categories, in the order of their factories.
    template_checks: Vec<(Box<dyn TemplateCheck<'a> + 'a>, OutOfBandDiagnosticCategory)>,
}

impl<'a> ExtendedTemplateCheckerImpl<'a> {
    pub fn new(
        template_check_factories: &[TemplateCheckFactory],
        options: Option<&'a ExtendedDiagnosticsOptions>,
    ) -> Self {
        let mut template_checks = Vec::new();

        for factory in template_check_factories {
            // Read the diagnostic category from compiler options.
            let category = diagnostic_label_to_category(category_label(
                &ExtendedDiagnosticsOptions::category_of(options, factory.name),
            ));

            // Skip the diagnostic if suppressed via compiler options.
            let Some(category) = category else {
                continue;
            };

            // Try to create the check.
            let check = (factory.create)(options);

            // Skip the diagnostic if it was disabled due to unsupported options.
            let Some(check) = check else {
                continue;
            };

            // Use the check.
            template_checks.push((check, category));
        }

        ExtendedTemplateCheckerImpl { template_checks }
    }
}

impl<'a> ExtendedTemplateChecker<'a> for ExtendedTemplateCheckerImpl<'a> {
    fn get_diagnostics_for_component(
        &mut self,
        type_check_id: &str,
        component: &TcbTargetInput<'a>,
        bound_target: &dyn BoundTarget<'a, TcbDirectiveMetadata>,
    ) -> Vec<Diagnostic> {
        let template = component.template_nodes;
        let mut diagnostics = Vec::new();

        for (check, category) in &mut self.template_checks {
            let ctx = TemplateContext {
                bound_target,
                type_check_id,
                code: check.code(),
                category: *category,
            };

            diagnostics.extend(deduplicate_diagnostics(
                check.run(&ctx, component, template),
            ));
        }

        diagnostics
    }
}

/// The `DiagnosticCategoryLabel` a check is configured with. ngp types the option as one, and
/// `verifyExtendedDiagnosticsOptions` reports any other value, which disables the checks
/// (`disabledExtendedDiagnostics`), so another value cannot reach the checker.
fn category_label(value: &Value) -> DiagnosticCategoryLabel {
    diagnostic_category_label(value).unwrap_or_else(|| {
        panic!("Unexpected call to 'assertNever()' with value:\n{value}");
    })
}

/// Filter out duplicated diagnostics, this is possible due to the way the compiler handles
/// structural directives (like `*ngIf`), where the compiler creates two nodes (`TmplAstTemplate`
/// and `TmplAstElement`) for the host element and binds the directive inputs to both of them.
fn deduplicate_diagnostics(diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut seen = HashSet::new();
    diagnostics
        .into_iter()
        .filter(|diag| {
            seen.insert((
                diag.type_check_id.clone(),
                diag.source_file_path.clone(),
                diag.start,
                diag.end,
                diag.code,
                diag.category == OutOfBandDiagnosticCategory::Error,
                diag.message.clone(),
            ))
        })
        .collect()
}

/// Converts a `DiagnosticCategoryLabel` to its equivalent `OutOfBandDiagnosticCategory` or `None`
/// if the label is `'suppress'`.
pub fn diagnostic_label_to_category(
    label: DiagnosticCategoryLabel,
) -> Option<OutOfBandDiagnosticCategory> {
    match label {
        DiagnosticCategoryLabel::Warning => Some(OutOfBandDiagnosticCategory::Warning),
        DiagnosticCategoryLabel::Error => Some(OutOfBandDiagnosticCategory::Error),
        DiagnosticCategoryLabel::Suppress => None,
    }
}
