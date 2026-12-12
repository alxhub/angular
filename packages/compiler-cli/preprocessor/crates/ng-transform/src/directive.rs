//! Directive definition and declaration compilers.

use oxc_span::Span;

use crate::component::{ComponentInputInfo, ComponentOutputInfo};
use crate::host::{
    format_host_directives_feature_inner, format_host_directives_type, HostDirectiveInfo,
};

/// Information about a constructor parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstructorParamInfo {
    pub type_name: String,
    pub is_angular_core: bool,
    pub is_imported: bool,
    pub attribute_name: Option<String>,
    pub attribute_is_literal: bool,
    pub flags: u32,
    pub inject_token: Option<String>,
    pub decorator_entries: Vec<String>,
    pub has_decorators: bool,
}

/// Extracted metadata about a directive class required for transformation.
#[derive(Debug, Clone)]
pub struct DirectiveMetadata {
    pub class_name: String,
    pub decl_class_type: String,
    pub selector: Option<String>,
    pub standalone: bool,
    pub inputs: Vec<ComponentInputInfo>,
    pub outputs: Vec<ComponentOutputInfo>,
    /// The formatted `hostAttrs`, `hostVars` and `hostBindings` fields, compiled as a host
    /// binding job.
    pub host_fields: String,
    pub host_directives: Vec<HostDirectiveInfo>,
    pub providers: Option<String>,
    /// `usesInheritance`: the class extends another, so it inherits its definition.
    pub uses_inheritance: bool,
    pub export_as: Vec<String>,
    pub decorator_removal_span: Span,
    pub member_decorator_removal_spans: Vec<Span>,
    pub class_body_insert_pos: usize,
    pub class_after_pos: usize,
    pub line_number: u32,
    pub legacy_optional_chaining: bool,
    pub has_ng_on_changes: bool,
    /// Set for control directives (`ɵngControlCreate`), which get `ɵɵControlFeature`.
    pub control_create: Option<ng_analyze::ControlCreateMetadata>,
    pub signals: bool,
    pub content_queries: Vec<crate::component::QueryInfo>,
    pub view_queries: Vec<crate::component::QueryInfo>,
    pub signal_debug_name_edits: Vec<crate::transform::SourceEdit>,
    pub module_import_path: Option<String>,
}

/// Parses a selector string into an R3 selector array string, delegating to
/// `ng_template_parser::core::parse_selector_to_r3_selector` (upstream `parseSelectorToR3Selector`).
pub fn parse_directive_selector_to_r3(selector: &str) -> String {
    let Ok(r3_list) = ng_template_parser::core::parse_selector_to_r3_selector(Some(selector))
    else {
        return "[]".to_string();
    };
    let outer: Vec<String> = r3_list
        .iter()
        .map(|sel| {
            let tokens: Vec<String> = sel
                .iter()
                .map(|part| match part {
                    ng_template_parser::core::R3CssSelectorPart::String(s) => {
                        crate::abstract_emitter::escape_identifier(s, true, false)
                    }
                    ng_template_parser::core::R3CssSelectorPart::Flags(f) => f.to_string(),
                })
                .collect();
            format!("[{}]", tokens.join(", "))
        })
        .collect();
    format!("[{}]", outer.join(", "))
}

/// Returns the TypeScript directive declaration type for `static ɵdir`.
#[allow(clippy::too_many_arguments)]
pub fn compile_directive_declaration_type(
    core: &str,
    decl_class_type: &str,
    selector: Option<&str>,
    export_as: &[String],
    standalone: bool,
    inputs: &[ComponentInputInfo],
    outputs: &[ComponentOutputInfo],
    queries_type: &str,
    host_directives: &[HostDirectiveInfo],
    signals: bool,
) -> String {
    let selector_type = match selector {
        Some(s) => {
            let single_line = s.replace('\n', "");
            crate::abstract_emitter::escape_identifier(&single_line, true, false)
        }
        None => "never".to_string(),
    };

    let export_as_type = if export_as.is_empty() {
        "never".to_string()
    } else {
        let items: Vec<String> = export_as
            .iter()
            .map(|s| crate::abstract_emitter::escape_identifier(s, true, false))
            .collect();
        format!("[{}]", items.join(", "))
    };

    let inputs_type = crate::component::format_inputs_declaration_type(inputs);
    let outputs_type = crate::component::format_outputs_declaration_type(outputs);
    let host_directives_type = format_host_directives_type(host_directives);

    format!(
        "{core}.ɵɵDirectiveDeclaration<{}, {}, {}, {}, {}, {}, never, {}, {}{}>",
        decl_class_type,
        selector_type,
        export_as_type,
        inputs_type,
        outputs_type,
        queries_type,
        if standalone { "true" } else { "false" },
        host_directives_type,
        if signals { ", true" } else { "" }
    )
}

/// Formats the complete `static ɵdir: ...` class member (through `createStaticField`). The
/// `ngAcceptInputType_*` declarations follow it from the analyzer's `coercion_members`. `core`
/// is the file's namespace alias for `@angular/core`.
pub fn format_directive_member(
    core: &str,
    meta: &DirectiveMetadata,
    is_closure_compiler_enabled: bool,
) -> String {
    let queries_type = crate::component::format_queries_type(&meta.content_queries);
    let decl_type = compile_directive_declaration_type(
        core,
        &meta.decl_class_type,
        meta.selector.as_deref(),
        &meta.export_as,
        meta.standalone,
        &meta.inputs,
        &meta.outputs,
        &queries_type,
        &meta.host_directives,
        meta.signals,
    );

    let mut fields = vec![format!("type: {}", meta.class_name)];

    if let Some(sel) = &meta.selector {
        let r3_sel = parse_directive_selector_to_r3(sel);
        fields.push(format!("selectors: {r3_sel}"));
    }

    if !meta.content_queries.is_empty() {
        if let Some(cq) = crate::component::format_content_queries_function(
            core,
            &meta.class_name,
            &meta.content_queries,
        ) {
            fields.push(cq);
        }
    }

    if !meta.view_queries.is_empty() {
        if let Some(vq) =
            crate::component::format_view_query_function(core, &meta.class_name, &meta.view_queries)
        {
            fields.push(vq);
        }
    }

    crate::component::push_host_fields(&mut fields, &meta.host_fields);

    if !meta.inputs.is_empty() {
        fields.push(crate::component::format_inputs_object(&meta.inputs));
    }

    if !meta.outputs.is_empty() {
        fields.push(crate::component::format_outputs_object(&meta.outputs));
    }

    if !meta.export_as.is_empty() {
        let items: Vec<String> = meta
            .export_as
            .iter()
            .map(|s| crate::abstract_emitter::escape_identifier(s, true, false))
            .collect();
        fields.push(format!("exportAs: [{}]", items.join(", ")));
    }

    if !meta.standalone {
        fields.push("standalone: false".to_string());
    }

    if meta.signals {
        fields.push("signals: true".to_string());
    }

    // Same order as upstream `addFeatures`: the host directives feature must run before the
    // inheritance feature.
    // https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/compiler.ts#L109-L154
    let mut features = Vec::new();
    if let Some(p) = &meta.providers {
        features.push(format!("{core}.ɵɵProvidersFeature({p})"));
    }
    if !meta.host_directives.is_empty() {
        let host_dirs_str = format_host_directives_feature_inner(core, &meta.host_directives);
        if !host_dirs_str.is_empty() {
            features.push(host_dirs_str);
        }
    }
    if meta.uses_inheritance {
        features.push(format!("{core}.ɵɵInheritDefinitionFeature"));
    }
    if meta.has_ng_on_changes {
        features.push(format!("{core}.ɵɵNgOnChangesFeature"));
    }
    if let Some(control) = &meta.control_create {
        features.push(format_control_feature(core, control));
    }
    if !features.is_empty() {
        fields.push(format!("features: [{}]", features.join(", ")));
    }

    let definition = format!("{core}.ɵɵdefineDirective({{{}}})", fields.join(", "));

    crate::module::create_static_field(
        "ɵdir",
        &definition,
        Some(&decl_type),
        true,
        is_closure_compiler_enabled,
    )
}

/// Formats `ɵɵControlFeature(passThroughInput)` for a control directive.
pub fn format_control_feature(core: &str, control: &ng_analyze::ControlCreateMetadata) -> String {
    let arg = match &control.pass_through_input {
        Some(input) => crate::abstract_emitter::escape_identifier(input, true, false),
        None => "null".to_string(),
    };
    format!("{core}.ɵɵControlFeature({})", arg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_directive_declaration_and_definition_single_line() {
        let meta = DirectiveMetadata {
            class_name: "Dir".into(),
            decl_class_type: "Dir".into(),
            selector: Some("[dir]".into()),
            standalone: true,
            inputs: vec![ComponentInputInfo {
                class_prop: "value".into(),
                public_alias: "value".into(),
                required: false,
                is_signal: false,
                transform_fn: Some("toNumber".into()),
                transform_type: None,
            }],
            outputs: vec![ComponentOutputInfo {
                class_prop: "click".into(),
                public_alias: "click".into(),
                is_signal: true,
            }],
            host_fields: String::new(),
            host_directives: Vec::new(),
            providers: None,
            uses_inheritance: false,
            export_as: Vec::new(),
            decorator_removal_span: Span::default(),
            member_decorator_removal_spans: Vec::new(),
            class_body_insert_pos: 0,
            class_after_pos: 0,
            line_number: 1,
            legacy_optional_chaining: false,
            has_ng_on_changes: false,
            control_create: None,
            signals: false,
            content_queries: Vec::new(),
            view_queries: Vec::new(),
            signal_debug_name_edits: Vec::new(),
            module_import_path: None,
        };

        let member = format_directive_member("i0", &meta, false);
        assert!(member.contains(
            "static ɵdir: i0.ɵɵDirectiveDeclaration<Dir, '[dir]', never, { 'value': { 'alias': 'value'; 'required': false; }; }, { 'click': 'click'; }, never, never, true, never> ="
        ));
        assert!(member.contains(
            "/*@__PURE__*/ i0.ɵɵdefineDirective({type: Dir, selectors: [['', 'dir', '']], inputs: {value: [2, 'value', 'value', toNumber]}, outputs: {click: 'click'}});"
        ));
    }

    #[test]
    fn preserves_empty_selector_after_trailing_comma() {
        assert_eq!(
            parse_directive_selector_to_r3("a[mat-icon-button],\n"),
            "[['a', 'mat-icon-button', ''], ['']]"
        );
    }
}
