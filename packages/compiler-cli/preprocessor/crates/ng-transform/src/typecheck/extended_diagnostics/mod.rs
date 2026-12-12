//! Extended template diagnostics (port of ngp's `src/extended_diagnostics/index.ts`, which mirrors
//! `ngtsc/typecheck/extended`), and the `unusedStandaloneImports` rule they run with.

pub mod api;
pub mod checks;
pub mod extended_template_checker;
pub mod unused_standalone_imports;

use ng_template_parser::render3::view::t2_api::BoundTarget;
use ng_typecheck::api::{DiagnosticCategoryLabel, TcbDirectiveMetadata};

use crate::compiler_options::ExtendedDiagnosticsOptions;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::tcb::TcbTargetInput;
use api::TemplateCheckFactory;
use extended_template_checker::{
    diagnostic_label_to_category, ExtendedTemplateChecker, ExtendedTemplateCheckerImpl,
};
use unused_standalone_imports::check_unused_standalone_imports;

// TODO: Add factories for `nullishCoalescingNotNullable` (NG8102), `optionalChainNotNullable`
// (NG8107), `uninvokedTrackFunction` (NG8115), and `uninvokedFunctionInTextInterpolation` (NG8117)
// when `ts.TypeChecker` integration is available.
pub const ALL_DIAGNOSTIC_FACTORIES: [TemplateCheckFactory; 13] = [
    checks::invalid_banana_in_box::FACTORY,
    checks::missing_control_flow_directive::FACTORY,
    checks::text_attribute_not_binding::FACTORY,
    checks::missing_ngforof_let::FACTORY,
    checks::missing_structural_directive::FACTORY,
    checks::suffix_not_supported::FACTORY,
    checks::interpolated_signal_not_invoked::FACTORY,
    checks::uninvoked_function_in_event_binding::FACTORY,
    checks::unused_let_declaration::FACTORY,
    checks::skip_hydration_not_static::FACTORY,
    checks::unparenthesized_nullish_coalescing::FACTORY,
    checks::defer_trigger_misconfiguration::FACTORY,
    checks::numeric_css_property_requires_unit::FACTORY,
];

/// Runs all extended template diagnostics (`ALL_DIAGNOSTIC_FACTORIES`) and
/// `unusedStandaloneImports` (`NG8113`) for a bound component target.
///
/// Mirrors `ExtendedTemplateCheckerImpl` and `UnusedStandaloneImportsRule` in
/// `@angular/compiler-cli`. `file_path` is the component's file, which `NG8113` is reported in.
#[allow(clippy::too_many_arguments)]
pub fn run_extended_diagnostics<'a>(
    type_check_id: &str,
    comp: &TcbTargetInput<'a>,
    bound_target: &dyn BoundTarget<'a, TcbDirectiveMetadata>,
    file_path: &str,
    options: Option<&'a ExtendedDiagnosticsOptions>,
    template_check_factories: &[TemplateCheckFactory],
    strict_templates: bool,
    unused_standalone_imports: DiagnosticCategoryLabel,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    if let Some(unused_standalone_imports_cat) =
        diagnostic_label_to_category(unused_standalone_imports)
    {
        diagnostics.extend(check_unused_standalone_imports(
            type_check_id,
            unused_standalone_imports_cat,
            comp,
            bound_target,
            file_path,
        ));
    }

    if strict_templates {
        let mut extended_template_checker =
            ExtendedTemplateCheckerImpl::new(template_check_factories, options);
        diagnostics.extend(extended_template_checker.get_diagnostics_for_component(
            type_check_id,
            comp,
            bound_target,
        ));
    }

    diagnostics
}
