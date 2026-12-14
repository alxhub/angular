//! Transformation phases for the Angular template compiler pipeline.
//!
//! Mirrors the 70+ sequential transformation phases of Angular's template pipeline.

pub mod allocate_slots;
pub mod apply_i18n_expressions;
pub mod assign_i18n_slot_dependencies;
pub mod attach_source_locations;
pub mod chain;
pub mod collapse_empty_instructions;
pub mod collapse_singleton_interpolations;
pub mod collect_const_expressions;
pub mod collect_element_consts;
pub mod collect_i18n_consts;
pub mod configure_defer_instructions;
pub mod convert_animations;
pub mod convert_i18n_bindings;
pub mod convert_i18n_text;
pub mod count_variables;
pub mod create_i18n_contexts;
pub mod create_pipes;
pub mod create_variadic_pipes;
pub mod deduplicate_text_bindings;
pub mod delete_any_casts;
pub mod disable_bindings;
pub mod emit_namespace_changes;
pub mod expand_safe_reads;
pub mod extract_attributes;
pub mod extract_i18n_messages;
pub mod extract_pure_functions;
pub mod generate_advance;
pub mod generate_arrow_functions;
pub mod generate_boundary_conditions;
pub mod generate_conditional_expressions;
pub mod generate_local_let_references;
pub mod generate_ng_container_ops;
pub mod generate_projection_defs;
pub mod generate_temporary_variables;
pub mod generate_track_variables;
pub mod generate_variables;
pub mod i18n_serializers;
pub mod insert_incremental_hydration_runtime;
pub mod lift_local_refs;
pub mod naming;
pub mod optimize_regular_expressions;
pub mod optimize_store_let;
pub mod optimize_track_fns;
pub mod optimize_variables;
pub mod order_ops;
pub mod parse_extracted_styles;
pub mod parse_host_style_properties;
pub mod propagate_i18n_blocks;
pub mod pure_literal_structures;
pub mod reify;
pub mod remove_content_selectors;
pub mod remove_empty_bindings;
pub mod remove_i18n_contexts;
pub mod remove_illegal_let_references;
pub mod remove_illegal_track_references;
pub mod remove_safe_navigation_migration;
pub mod remove_unused_i18n_attributes_ops;
pub mod resolve_boundaries;
pub mod resolve_contexts;
pub mod resolve_defer_deps_fns;
pub mod resolve_defer_target_names;
pub mod resolve_dollar_event;
pub mod resolve_foreign_content;
pub mod resolve_i18n_attr_sanitizers;
pub mod resolve_i18n_element_placeholders;
pub mod resolve_i18n_expression_placeholders;
pub mod resolve_names;
pub mod resolve_sanitizers;
pub mod save_and_restore_view;
pub mod specialize_bindings;
pub mod specialize_control_properties;
pub mod specialize_style_bindings;
pub mod strip_nonrequired_parentheses;
pub mod transform_two_way_binding_set;
pub mod wrap_i18n_icus;

pub use allocate_slots::phase_allocate_slots;
pub use attach_source_locations::phase_attach_source_locations;
pub use chain::phase_chain;
pub use collapse_empty_instructions::phase_collapse_empty_instructions;
pub use collapse_singleton_interpolations::phase_collapse_singleton_interpolations;
pub use collect_const_expressions::phase_collect_const_expressions;
pub use collect_element_consts::phase_collect_element_consts;
pub use configure_defer_instructions::phase_configure_defer_instructions;
pub use convert_animations::phase_convert_animations;
pub use count_variables::phase_count_variables;
pub use create_pipes::phase_create_pipes;
pub use create_variadic_pipes::phase_create_variadic_pipes;
pub use deduplicate_text_bindings::phase_deduplicate_text_bindings;
pub use delete_any_casts::phase_delete_any_casts;
pub use disable_bindings::phase_disable_bindings;
pub use emit_namespace_changes::phase_emit_namespace_changes;
pub use expand_safe_reads::phase_expand_safe_reads;
pub use extract_attributes::phase_extract_attributes;
pub use extract_pure_functions::phase_extract_pure_functions;
pub use generate_advance::phase_generate_advance;
pub use generate_arrow_functions::phase_generate_arrow_functions;
pub use generate_boundary_conditions::phase_generate_boundary_conditions;
pub use generate_conditional_expressions::phase_generate_conditional_expressions;
pub use generate_local_let_references::phase_generate_local_let_references;
pub use generate_ng_container_ops::phase_generate_ng_container_ops;
pub use generate_projection_defs::phase_generate_projection_defs;
pub use generate_temporary_variables::phase_generate_temporary_variables;
pub use generate_track_variables::phase_generate_track_variables;
pub use generate_variables::phase_generate_variables;
pub use insert_incremental_hydration_runtime::phase_insert_incremental_hydration_runtime;
pub use lift_local_refs::phase_lift_local_refs;
pub use merge_next_context_expressions::phase_merge_next_context_expressions;
pub use naming::phase_naming;
pub use naming::phase_naming as phase_name_functions_and_variables;
pub use optimize_regular_expressions::phase_optimize_regular_expressions;
pub use optimize_store_let::phase_optimize_store_let;
pub use optimize_track_fns::phase_optimize_track_fns;
pub use optimize_variables::phase_optimize_variables;
pub use order_ops::phase_order_ops;
pub use parse_extracted_styles::phase_parse_extracted_styles;
pub use parse_host_style_properties::phase_parse_host_style_properties;
pub use pure_literal_structures::phase_generate_pure_literal_structures;
pub use reify::phase_reify;
pub use remove_content_selectors::phase_remove_content_selectors;
pub use remove_empty_bindings::phase_remove_empty_bindings;
pub use remove_illegal_let_references::phase_remove_illegal_let_references;
pub use remove_illegal_track_references::phase_remove_illegal_track_references;
pub use remove_safe_navigation_migration::phase_remove_safe_navigation_migration;
pub use resolve_boundaries::phase_resolve_boundaries;
pub use resolve_contexts::phase_resolve_contexts;
pub use resolve_defer_deps_fns::phase_resolve_defer_deps_fns;
pub use resolve_defer_target_names::phase_resolve_defer_target_names;
pub use resolve_dollar_event::phase_resolve_dollar_event;
pub use resolve_foreign_content::phase_resolve_foreign_content;
pub use resolve_names::phase_resolve_names;
pub use resolve_sanitizers::phase_resolve_sanitizers;
pub use save_and_restore_view::phase_save_and_restore_view;
pub use specialize_bindings::phase_specialize_bindings;
pub use specialize_control_properties::phase_specialize_control_properties;
pub use specialize_style_bindings::phase_specialize_style_bindings;
pub use strip_nonrequired_parentheses::phase_strip_nonrequired_parentheses;
pub use transform_two_way_binding_set::phase_transform_two_way_binding_set;

mod merge_next_context_expressions;

use crate::compilation::ComponentCompilationJob;

pub type PhaseFn = fn(&mut ComponentCompilationJob);

pub use apply_i18n_expressions::phase_apply_i18n_expressions;
pub use assign_i18n_slot_dependencies::phase_assign_i18n_slot_dependencies;
pub use collect_i18n_consts::phase_collect_i18n_consts;
pub use convert_i18n_bindings::phase_convert_i18n_bindings;
pub use convert_i18n_text::phase_convert_i18n_text;
pub use create_i18n_contexts::phase_create_i18n_contexts;
pub use extract_i18n_messages::phase_extract_i18n_messages;
pub use propagate_i18n_blocks::phase_propagate_i18n_blocks;
pub use remove_i18n_contexts::phase_remove_i18n_contexts;
pub use remove_unused_i18n_attributes_ops::phase_remove_unused_i18n_attributes_ops;
pub use resolve_i18n_attr_sanitizers::phase_resolve_i18n_attr_sanitizers;
pub use resolve_i18n_element_placeholders::phase_resolve_i18n_element_placeholders;
pub use resolve_i18n_expression_placeholders::phase_resolve_i18n_expression_placeholders;
pub use wrap_i18n_icus::phase_wrap_i18n_icus;

/// Which jobs a phase runs on (upstream `Kind` in emit.ts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseKind {
    /// Component templates only.
    Tmpl,
    /// Host binding jobs only.
    Host,
    /// Both kinds of job.
    Both,
}

impl PhaseKind {
    /// Whether a phase of this kind runs on a job of `kind` (upstream `transform`).
    pub fn applies_to(self, kind: crate::compilation::CompilationJobKind) -> bool {
        use crate::compilation::CompilationJobKind;
        matches!(
            (self, kind),
            (PhaseKind::Both, _)
                | (PhaseKind::Tmpl, CompilationJobKind::Tmpl)
                | (PhaseKind::Host, CompilationJobKind::Host)
        )
    }
}

/// Complete sequence of template pipeline transformation phases, each with the kind of job it
/// applies to (upstream `phases` in emit.ts).
pub const PHASES: &[(PhaseKind, PhaseFn)] = &[
    (PhaseKind::Tmpl, phase_resolve_foreign_content),
    (PhaseKind::Tmpl, phase_remove_content_selectors),
    (PhaseKind::Both, phase_optimize_regular_expressions),
    (PhaseKind::Host, phase_parse_host_style_properties),
    (PhaseKind::Tmpl, phase_emit_namespace_changes),
    (PhaseKind::Tmpl, phase_propagate_i18n_blocks),
    (PhaseKind::Tmpl, phase_wrap_i18n_icus),
    (PhaseKind::Both, phase_deduplicate_text_bindings),
    (PhaseKind::Both, phase_specialize_style_bindings),
    (PhaseKind::Both, phase_specialize_bindings),
    (PhaseKind::Tmpl, phase_specialize_control_properties),
    (PhaseKind::Both, phase_convert_animations),
    (PhaseKind::Both, phase_extract_attributes),
    (PhaseKind::Tmpl, phase_create_i18n_contexts),
    (PhaseKind::Both, phase_parse_extracted_styles),
    (PhaseKind::Tmpl, phase_remove_empty_bindings),
    (PhaseKind::Both, phase_collapse_singleton_interpolations),
    (PhaseKind::Both, phase_order_ops),
    (PhaseKind::Tmpl, phase_generate_conditional_expressions),
    (PhaseKind::Tmpl, phase_generate_boundary_conditions),
    (PhaseKind::Tmpl, phase_create_pipes),
    (PhaseKind::Tmpl, phase_configure_defer_instructions),
    (PhaseKind::Tmpl, phase_insert_incremental_hydration_runtime),
    (PhaseKind::Tmpl, phase_create_variadic_pipes),
    (PhaseKind::Both, phase_generate_arrow_functions),
    (PhaseKind::Both, phase_generate_pure_literal_structures),
    (PhaseKind::Tmpl, phase_generate_projection_defs),
    (PhaseKind::Tmpl, phase_generate_local_let_references),
    (PhaseKind::Tmpl, phase_generate_variables),
    (PhaseKind::Tmpl, phase_resolve_boundaries),
    (PhaseKind::Tmpl, phase_save_and_restore_view),
    (PhaseKind::Both, phase_delete_any_casts),
    (PhaseKind::Both, phase_remove_safe_navigation_migration),
    (PhaseKind::Both, phase_resolve_dollar_event),
    (PhaseKind::Tmpl, phase_generate_track_variables),
    (PhaseKind::Tmpl, phase_remove_illegal_let_references),
    (PhaseKind::Both, phase_resolve_names),
    (PhaseKind::Tmpl, phase_remove_illegal_track_references),
    (PhaseKind::Tmpl, phase_resolve_defer_target_names),
    (PhaseKind::Tmpl, phase_transform_two_way_binding_set),
    (PhaseKind::Tmpl, phase_optimize_track_fns),
    (PhaseKind::Both, phase_resolve_contexts),
    (PhaseKind::Both, phase_resolve_sanitizers),
    (PhaseKind::Tmpl, phase_lift_local_refs),
    (PhaseKind::Both, phase_expand_safe_reads),
    (PhaseKind::Both, phase_strip_nonrequired_parentheses),
    (PhaseKind::Both, phase_generate_temporary_variables),
    (PhaseKind::Both, phase_optimize_variables),
    (PhaseKind::Both, phase_optimize_store_let),
    (PhaseKind::Tmpl, phase_convert_i18n_text),
    (PhaseKind::Tmpl, phase_convert_i18n_bindings),
    (PhaseKind::Tmpl, phase_remove_unused_i18n_attributes_ops),
    (PhaseKind::Tmpl, phase_assign_i18n_slot_dependencies),
    (PhaseKind::Tmpl, phase_apply_i18n_expressions),
    (PhaseKind::Tmpl, phase_allocate_slots),
    (PhaseKind::Tmpl, phase_resolve_i18n_element_placeholders),
    (PhaseKind::Tmpl, phase_resolve_i18n_expression_placeholders),
    (PhaseKind::Tmpl, phase_extract_i18n_messages),
    (PhaseKind::Tmpl, phase_collect_i18n_consts),
    (PhaseKind::Tmpl, phase_resolve_i18n_attr_sanitizers),
    (PhaseKind::Tmpl, phase_collect_const_expressions),
    (PhaseKind::Both, phase_collect_element_consts),
    (PhaseKind::Tmpl, phase_remove_i18n_contexts),
    (PhaseKind::Both, phase_count_variables),
    (PhaseKind::Tmpl, phase_generate_advance),
    (PhaseKind::Both, phase_naming),
    (PhaseKind::Tmpl, phase_resolve_defer_deps_fns),
    (PhaseKind::Tmpl, phase_merge_next_context_expressions),
    (PhaseKind::Tmpl, phase_generate_ng_container_ops),
    (PhaseKind::Tmpl, phase_collapse_empty_instructions),
    (PhaseKind::Tmpl, phase_attach_source_locations),
    (PhaseKind::Tmpl, phase_disable_bindings),
    (PhaseKind::Both, phase_extract_pure_functions),
    (PhaseKind::Both, phase_reify),
    (PhaseKind::Both, phase_chain),
];

/// Runs all compilation phases on the provided component compilation job.
pub fn run_phases(job: &mut ComponentCompilationJob) {
    let kind = job.kind;
    for (phase_kind, phase) in PHASES {
        if !job.errors.is_empty() {
            break;
        }
        if phase_kind.applies_to(kind) {
            phase(job);
        }
    }
}
