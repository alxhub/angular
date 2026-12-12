//! Ports of upstream `packages/compiler/test/i18n/*_spec.ts`.

mod digest_spec;
mod extractor_merger_spec;
mod i18n_ast_spec;
mod i18n_parser_spec;
mod message_bundle_spec;
mod serializers;
mod whitespace_sensitivity_spec;

// Not an upstream spec: the invariant ngtsc relies on between the two.
mod compile_extraction_consistency;
