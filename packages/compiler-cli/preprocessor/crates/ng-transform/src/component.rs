//! Component definition compiler.

use crate::host::{format_host_directives_type, HostDirectiveInfo};
use ng_template_pipeline::output::{
    ConstLiteral, ConstantPool, LiteralValue, OutputExpr, CORE_MODULE,
};
use ng_template_pipeline::TemplateCompilationResult;

/// Information about an input property of a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentInputInfo {
    pub class_prop: String,
    pub public_alias: String,
    pub required: bool,
    pub is_signal: bool,
    pub transform_fn: Option<String>,
    pub transform_type: Option<String>,
}

/// Information about an output property of a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentOutputInfo {
    pub class_prop: String,
    pub public_alias: String,
    pub is_signal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryType {
    ContentChild,
    ContentChildren,
    ViewChild,
    ViewChildren,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryInfo {
    pub prop_name: String,
    pub query_type: QueryType,
    pub is_signal: bool,
    pub predicate_token: String,
    pub is_string_locator: bool,
    pub flags: u32,
    pub read: Option<String>,
}

pub fn format_queries_type(content_queries: &[QueryInfo]) -> String {
    if content_queries.is_empty() {
        "never".to_string()
    } else {
        let mut signal_names: Vec<String> = content_queries
            .iter()
            .filter(|q| q.is_signal)
            .map(|q| crate::abstract_emitter::escape_identifier(&q.prop_name, true, false))
            .collect();
        let decorator_names: Vec<String> = content_queries
            .iter()
            .filter(|q| !q.is_signal)
            .map(|q| crate::abstract_emitter::escape_identifier(&q.prop_name, true, false))
            .collect();
        signal_names.extend(decorator_names);
        format!("[{}]", signal_names.join(", "))
    }
}

pub fn format_content_queries_function(
    core: &str,
    class_name: &str,
    queries: &[QueryInfo],
) -> Option<String> {
    if queries.is_empty() {
        return None;
    }
    let mut out = format!(
        "contentQueries: function {}_ContentQueries(rf: number, ctx: any, dirIndex: number): any {{\n",
        class_name
    );
    out.push_str("      if (rf & 1) {\n");
    let signal_queries: Vec<_> = queries.iter().filter(|q| q.is_signal).collect();
    let decorator_queries: Vec<_> = queries.iter().filter(|q| !q.is_signal).collect();

    if !signal_queries.is_empty() {
        out.push_str("        ");
        for (i, q) in signal_queries.iter().enumerate() {
            let read_part = match &q.read {
                Some(r) => format!(", {}", r),
                None => String::new(),
            };
            if i == 0 {
                out.push_str(&format!(
                    "{core}.ɵɵcontentQuerySignal(dirIndex, ctx.{}, {}, {}{})",
                    q.prop_name, q.predicate_token, q.flags, read_part
                ));
            } else {
                out.push_str(&format!(
                    "(dirIndex, ctx.{}, {}, {}{})",
                    q.prop_name, q.predicate_token, q.flags, read_part
                ));
            }
        }
        out.push_str(";\n");
    }

    if !decorator_queries.is_empty() {
        out.push_str("        ");
        for (i, q) in decorator_queries.iter().enumerate() {
            let read_part = match &q.read {
                Some(r) => format!(", {}", r),
                None => String::new(),
            };
            if i == 0 {
                out.push_str(&format!(
                    "{core}.ɵɵcontentQuery(dirIndex, {}, {}{})",
                    q.predicate_token, q.flags, read_part
                ));
            } else {
                out.push_str(&format!(
                    "(dirIndex, {}, {}{})",
                    q.predicate_token, q.flags, read_part
                ));
            }
        }
        out.push_str(";\n");
    }
    out.push_str("      }\n");
    out.push_str("      if (rf & 2) {\n");
    if !signal_queries.is_empty() {
        let count = signal_queries.len();
        if count == 1 {
            out.push_str(&format!("        {core}.ɵɵqueryAdvance();\n"));
        } else {
            out.push_str(&format!("        {core}.ɵɵqueryAdvance({});\n", count));
        }
    }
    if !decorator_queries.is_empty() {
        out.push_str("        let _t: any;\n");
        for q in decorator_queries {
            match q.query_type {
                QueryType::ContentChild => {
                    out.push_str(&format!(
                        "        {core}.ɵɵqueryRefresh((_t = {core}.ɵɵloadQuery())) && (ctx.{} = _t.first);\n",
                        q.prop_name
                    ));
                }
                QueryType::ContentChildren => {
                    out.push_str(&format!(
                        "        {core}.ɵɵqueryRefresh((_t = {core}.ɵɵloadQuery())) && (ctx.{} = _t);\n",
                        q.prop_name
                    ));
                }
                _ => {}
            }
        }
    }
    out.push_str("      }\n");
    out.push_str("    }");
    Some(out)
}

pub fn format_view_query_function(
    core: &str,
    class_name: &str,
    queries: &[QueryInfo],
) -> Option<String> {
    if queries.is_empty() {
        return None;
    }
    let mut out = format!(
        "viewQuery: function {}_Query(rf: number, ctx: any): any {{\n",
        class_name
    );
    out.push_str("      if (rf & 1) {\n");
    let signal_queries: Vec<_> = queries.iter().filter(|q| q.is_signal).collect();
    let decorator_queries: Vec<_> = queries.iter().filter(|q| !q.is_signal).collect();

    if !signal_queries.is_empty() {
        out.push_str("        ");
        for (i, q) in signal_queries.iter().enumerate() {
            let read_part = match &q.read {
                Some(r) => format!(", {}", r),
                None => String::new(),
            };
            if i == 0 {
                out.push_str(&format!(
                    "{core}.ɵɵviewQuerySignal(ctx.{}, {}, {}{})",
                    q.prop_name, q.predicate_token, q.flags, read_part
                ));
            } else {
                out.push_str(&format!(
                    "(ctx.{}, {}, {}{})",
                    q.prop_name, q.predicate_token, q.flags, read_part
                ));
            }
        }
        out.push_str(";\n");
    }

    if !decorator_queries.is_empty() {
        out.push_str("        ");
        for (i, q) in decorator_queries.iter().enumerate() {
            let read_part = match &q.read {
                Some(r) => format!(", {}", r),
                None => String::new(),
            };
            if i == 0 {
                out.push_str(&format!(
                    "{core}.ɵɵviewQuery({}, {}{})",
                    q.predicate_token, q.flags, read_part
                ));
            } else {
                out.push_str(&format!(
                    "({}, {}{})",
                    q.predicate_token, q.flags, read_part
                ));
            }
        }
        out.push_str(";\n");
    }
    out.push_str("      }\n");
    out.push_str("      if (rf & 2) {\n");
    if !signal_queries.is_empty() {
        let count = signal_queries.len();
        if count == 1 {
            out.push_str(&format!("        {core}.ɵɵqueryAdvance();\n"));
        } else {
            out.push_str(&format!("        {core}.ɵɵqueryAdvance({});\n", count));
        }
    }
    if !decorator_queries.is_empty() {
        out.push_str("        let _t: any;\n");
        for q in decorator_queries {
            match q.query_type {
                QueryType::ViewChild => {
                    out.push_str(&format!(
                        "        {core}.ɵɵqueryRefresh((_t = {core}.ɵɵloadQuery())) && (ctx.{} = _t.first);\n",
                        q.prop_name
                    ));
                }
                QueryType::ViewChildren => {
                    out.push_str(&format!(
                        "        {core}.ɵɵqueryRefresh((_t = {core}.ɵɵloadQuery())) && (ctx.{} = _t);\n",
                        q.prop_name
                    ));
                }
                _ => {}
            }
        }
    }
    out.push_str("      }\n");
    out.push_str("    }");
    Some(out)
}

/// Compiles an Angular component definition expression (`ɵɵdefineComponent(...)`). Its
/// `@angular/core` references use the pipeline's `CORE_MODULE` key, like the template function it
/// embeds, which the printer resolves to the file's alias.
pub fn compile_component_definition(
    class_name: &str,
    selector: &str,
    standalone: bool,
    template_result: &TemplateCompilationResult,
    inputs: &[ComponentInputInfo],
    outputs: &[ComponentOutputInfo],
    imports: &[String],
) -> OutputExpr {
    let mut map_entries = vec![
        ("type", OutputExpr::variable(class_name)),
        (
            "selectors",
            OutputExpr::array(vec![OutputExpr::array(vec![OutputExpr::string(selector)])]),
        ),
    ];

    if !standalone {
        map_entries.push(("standalone", OutputExpr::bool(false)));
    }

    if let Some(ref ng_content_selectors) = template_result.ng_content_selectors {
        map_entries.push(("ngContentSelectors", ng_content_selectors.clone()));
    }

    if !inputs.is_empty() {
        let input_entries: Vec<(&str, OutputExpr)> = inputs
            .iter()
            .map(|input| {
                let expr = if !input.is_signal {
                    if input.public_alias == input.class_prop {
                        OutputExpr::string(&input.class_prop)
                    } else {
                        OutputExpr::array(vec![
                            OutputExpr::number(0.0),
                            OutputExpr::string(&input.public_alias),
                            OutputExpr::string(&input.class_prop),
                        ])
                    }
                } else if input.public_alias == input.class_prop {
                    OutputExpr::array(vec![
                        OutputExpr::number(1.0),
                        OutputExpr::string(&input.class_prop),
                    ])
                } else {
                    OutputExpr::array(vec![
                        OutputExpr::number(1.0),
                        OutputExpr::string(&input.public_alias),
                        OutputExpr::string(&input.class_prop),
                    ])
                };
                (input.class_prop.as_str(), expr)
            })
            .collect();
        map_entries.push(("inputs", OutputExpr::map(input_entries)));
    }

    if !outputs.is_empty() {
        let output_entries: Vec<(&str, OutputExpr)> = outputs
            .iter()
            .map(|output| {
                (
                    output.class_prop.as_str(),
                    OutputExpr::string(&output.public_alias),
                )
            })
            .collect();
        map_entries.push(("outputs", OutputExpr::map(output_entries)));
    }

    map_entries.push(("decls", OutputExpr::number(template_result.decls as f64)));
    map_entries.push(("vars", OutputExpr::number(template_result.vars as f64)));

    if !template_result.consts.is_empty() {
        map_entries.push(("consts", OutputExpr::array(template_result.consts.clone())));
    }

    map_entries.push(("template", template_result.template_fn.clone()));

    if !imports.is_empty() {
        let deps_arr = OutputExpr::array(imports.iter().map(OutputExpr::variable).collect());
        let deps_call = OutputExpr::call(
            OutputExpr::external(Some(CORE_MODULE), "ɵɵgetComponentDepsFactory"),
            vec![OutputExpr::variable(class_name), deps_arr],
        );
        map_entries.push(("dependencies", deps_call));
    }

    map_entries.push(("encapsulation", OutputExpr::number(2.0)));

    OutputExpr::call(
        OutputExpr::external(Some(CORE_MODULE), "ɵɵdefineComponent"),
        vec![OutputExpr::map(map_entries)],
    )
}

/// An object literal key for `name`: bare when it is an identifier, quoted otherwise (e.g. an
/// ECMAScript private field such as `#value`), as the TS output printer writes map keys.
pub fn object_key(name: &str) -> std::borrow::Cow<'_, str> {
    if ng_template_parser::expression_parser::lexer::is_identifier(name) {
        std::borrow::Cow::Borrowed(name)
    } else {
        std::borrow::Cow::Owned(format!(
            "'{}'",
            name.replace('\\', "\\\\").replace('\'', "\\'")
        ))
    }
}

/// Splits the pre-formatted `hostAttrs` / `hostVars` / `hostBindings` lines produced by
/// `host_bindings::format_host_binding_fields` into bare `key: value` object entries (no leading
/// indentation, no trailing comma) for single-line definition map joining.
pub(crate) fn push_host_fields(fields: &mut Vec<String>, host_fields: &str) {
    let mut rest = host_fields;
    while !rest.is_empty() {
        let trimmed = rest.trim_start_matches([' ', '\t', '\n', '\r']);
        if trimmed.is_empty() {
            break;
        }
        if trimmed.starts_with("hostBindings:") {
            let entry = trimmed.trim_end().trim_end_matches(',');
            if !entry.is_empty() {
                fields.push(entry.to_string());
            }
            break;
        }
        match trimmed.find('\n') {
            Some(nl) => {
                let line = trimmed[..nl].trim().trim_end_matches(',');
                if !line.is_empty() {
                    fields.push(line.to_string());
                }
                rest = &trimmed[nl + 1..];
            }
            None => {
                let line = trimmed.trim().trim_end_matches(',');
                if !line.is_empty() {
                    fields.push(line.to_string());
                }
                break;
            }
        }
    }
}

/// Formats the `inputs: {...}` property for `ɵɵdefineComponent` / `ɵɵdefineDirective` on a single
/// line without trailing commas, matching TS `ngp`'s `OutputAstPrinter`.
pub fn format_inputs_object(inputs: &[ComponentInputInfo]) -> String {
    let entries: Vec<String> = inputs
        .iter()
        .map(|input| {
            let key = object_key(&input.class_prop);
            let alias =
                crate::abstract_emitter::escape_identifier(&input.public_alias, true, false);
            let prop = crate::abstract_emitter::escape_identifier(&input.class_prop, true, false);
            if let Some(transform_fn) = &input.transform_fn {
                format!("{key}: [2, {alias}, {prop}, {transform_fn}]")
            } else if !input.is_signal {
                if input.public_alias == input.class_prop {
                    format!("{key}: {prop}")
                } else {
                    format!("{key}: [0, {alias}, {prop}]")
                }
            } else if input.public_alias == input.class_prop {
                format!("{key}: [1, {prop}]")
            } else {
                format!("{key}: [1, {alias}, {prop}]")
            }
        })
        .collect();
    format!("inputs: {{{}}}", entries.join(", "))
}

/// Formats the `outputs: {...}` property for `ɵɵdefineComponent` / `ɵɵdefineDirective` on a single
/// line without trailing commas, matching TS `ngp`'s `OutputAstPrinter`.
pub fn format_outputs_object(outputs: &[ComponentOutputInfo]) -> String {
    let entries: Vec<String> = outputs
        .iter()
        .map(|output| {
            let key = object_key(&output.class_prop);
            let alias =
                crate::abstract_emitter::escape_identifier(&output.public_alias, true, false);
            format!("{key}: {alias}")
        })
        .collect();
    format!("outputs: {{{}}}", entries.join(", "))
}

/// Formats the `inputs` type argument for `ɵɵComponentDeclaration` / `ɵɵDirectiveDeclaration` on a
/// single line with trailing semicolons in non-empty type literals.
pub(crate) fn format_inputs_declaration_type(inputs: &[ComponentInputInfo]) -> String {
    if inputs.is_empty() {
        return "{}".to_string();
    }
    let entries: Vec<String> = inputs
        .iter()
        .map(|input| {
            let prop = crate::abstract_emitter::escape_identifier(&input.class_prop, true, false);
            let alias =
                crate::abstract_emitter::escape_identifier(&input.public_alias, true, false);
            let signal_part = if input.is_signal {
                " 'isSignal': true;"
            } else {
                ""
            };
            format!(
                "{prop}: {{ 'alias': {alias}; 'required': {};{signal_part} }};",
                if input.required { "true" } else { "false" }
            )
        })
        .collect();
    format!("{{ {} }}", entries.join(" "))
}

/// Formats the `outputs` type argument for `ɵɵComponentDeclaration` / `ɵɵDirectiveDeclaration` on
/// a single line with trailing semicolons in non-empty type literals.
pub(crate) fn format_outputs_declaration_type(outputs: &[ComponentOutputInfo]) -> String {
    if outputs.is_empty() {
        return "{}".to_string();
    }
    let entries: Vec<String> = outputs
        .iter()
        .map(|output| {
            let prop = crate::abstract_emitter::escape_identifier(&output.class_prop, true, false);
            let alias =
                crate::abstract_emitter::escape_identifier(&output.public_alias, true, false);
            format!("{prop}: {alias};")
        })
        .collect();
    format!("{{ {} }}", entries.join(" "))
}

/// Formats the `consts: [...]` array for `ɵɵdefineComponent`, printing `@angular/core` references
/// (e.g. `ɵɵtrustConstantHtml`) through `core` on a single line without trailing commas.
pub fn format_consts(core: &str, consts: &[OutputExpr]) -> String {
    let items: Vec<String> = consts.iter().map(|c| format_const_item(core, c)).collect();
    format!("[{}]", items.join(", "))
}

/// Formats the `return [...];` statement inside `consts: (): any => { ... }`.
pub fn format_consts_return(core: &str, consts: &[OutputExpr]) -> String {
    let items: Vec<String> = consts.iter().map(|c| format_const_item(core, c)).collect();
    format!("      return [{}];\n", items.join(", "))
}

fn format_const_item(core: &str, expr: &OutputExpr) -> String {
    match expr {
        OutputExpr::LiteralArray(items) => {
            let item_strs: Vec<String> = items.iter().map(|i| format_const_item(core, i)).collect();
            format!("[{}]", item_strs.join(", "))
        }
        other => other.to_js_single_quotes_with_core(core),
    }
}

/// Returns the TypeScript component declaration type for `static ɵcmp`.
#[allow(clippy::too_many_arguments)]
pub fn compile_component_declaration_type(
    core: &str,
    decl_class_type: &str,
    selector: &str,
    export_as: &[String],
    standalone: bool,
    inputs: &[ComponentInputInfo],
    outputs: &[ComponentOutputInfo],
    queries_type: &str,
    ng_content_selectors: Option<&[String]>,
    host_directives: &[HostDirectiveInfo],
    signals: bool,
) -> String {
    let inputs_type = format_inputs_declaration_type(inputs);
    let outputs_type = format_outputs_declaration_type(outputs);

    let ng_content_type = match ng_content_selectors {
        Some(selectors) => {
            let items: Vec<String> = selectors
                .iter()
                .map(|s| crate::abstract_emitter::escape_identifier(s, true, false))
                .collect();
            format!("[{}]", items.join(", "))
        }
        None => "never".to_string(),
    };

    let host_directives_type = format_host_directives_type(host_directives);
    let selector_single_line = selector.replace('\n', "");

    format!(
        "{core}.ɵɵComponentDeclaration<{}, {}, {}, {}, {}, {}, {}, {}, {}{}>",
        decl_class_type,
        crate::abstract_emitter::escape_identifier(&selector_single_line, true, false),
        if export_as.is_empty() {
            "never".to_string()
        } else {
            format!(
                "[{}]",
                export_as
                    .iter()
                    .map(|s| crate::abstract_emitter::escape_identifier(s, true, false))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
        inputs_type,
        outputs_type,
        queries_type,
        ng_content_type,
        if standalone { "true" } else { "false" },
        host_directives_type,
        if signals { ", true" } else { "" }
    )
}

/// `ChangeDetectionStrategy.OnPush`, the default strategy (`core.ChangeDetectionStrategy`).
const CHANGE_DETECTION_ON_PUSH: i32 = 0;

/// The `changeDetection` definition field of a component, as upstream `compileComponentFromMetadata`
/// sets it from `R3ComponentMetadata.changeDetection`:
/// - when the strategy was resolved during analysis (full compilation), its numeric value, and
///   only when it is not the default (`OnPush`);
/// - when it was not resolved (local compilation), the expression as written in the decorator.
///
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/compiler.ts#L312-L325
pub fn change_detection_field(
    resolved: Option<i32>,
    written: Option<&str>,
    local_compilation: bool,
) -> Option<String> {
    if local_compilation {
        return written.map(|text| text.trim().to_string());
    }
    resolved
        .filter(|cd| *cd != CHANGE_DETECTION_ON_PUSH)
        .map(|cd| cd.to_string())
}

/// Formats the complete `ɵɵdefineComponent({ ... })` expression (`createStaticField` adds its
/// pure annotation). `core` is the file's namespace alias for `@angular/core`, which the template
/// pipeline's output prints through too.
#[allow(clippy::too_many_arguments)]
pub fn format_component_definition(
    core: &str,
    class_name: &str,
    selector: &str,
    export_as: &[String],
    standalone: bool,
    signals: bool,
    content_queries: &[QueryInfo],
    view_queries: &[QueryInfo],
    template_result: &TemplateCompilationResult,
    inputs: &[ComponentInputInfo],
    outputs: &[ComponentOutputInfo],
    dependencies: Option<&OutputExpr>,
    template_stmts_code: &str,
    host_fields: &str,
    host_directives: &[HostDirectiveInfo],
    providers: Option<&str>,
    view_providers: Option<&str>,
    uses_inheritance: bool,
    has_ng_on_changes: bool,
    control_create: Option<&ng_analyze::ControlCreateMetadata>,
    external_styles: &[String],
    encapsulation: Option<u32>,
    animations: Option<&str>,
    change_detection: Option<&str>,
) -> ComponentDefinitionParts {
    format_component_definition_with_mappings(
        core,
        class_name,
        selector,
        export_as,
        standalone,
        signals,
        content_queries,
        view_queries,
        template_result,
        inputs,
        outputs,
        dependencies,
        template_stmts_code,
        &[],
        host_fields,
        host_directives,
        providers,
        view_providers,
        uses_inheritance,
        has_ng_on_changes,
        control_create,
        external_styles,
        encapsulation,
        animations,
        change_detection,
    )
}

/// Like [`format_component_definition`], also threading template and `consts` initializer
/// source-map points into [`ComponentDefinitionParts::head_mappings`].
#[allow(clippy::too_many_arguments)]
pub fn format_component_definition_with_mappings(
    core: &str,
    class_name: &str,
    selector: &str,
    export_as: &[String],
    standalone: bool,
    signals: bool,
    content_queries: &[QueryInfo],
    view_queries: &[QueryInfo],
    template_result: &TemplateCompilationResult,
    inputs: &[ComponentInputInfo],
    outputs: &[ComponentOutputInfo],
    dependencies: Option<&OutputExpr>,
    template_stmts_code: &str,
    template_mappings: &[ng_template_pipeline::output::PrintedMapping],
    host_fields: &str,
    host_directives: &[HostDirectiveInfo],
    providers: Option<&str>,
    view_providers: Option<&str>,
    uses_inheritance: bool,
    has_ng_on_changes: bool,
    control_create: Option<&ng_analyze::ControlCreateMetadata>,
    external_styles: &[String],
    encapsulation: Option<u32>,
    animations: Option<&str>,
    change_detection: Option<&str>,
) -> ComponentDefinitionParts {
    let r3_sel = crate::directive::parse_directive_selector_to_r3(selector);
    let mut head_fields = vec![
        format!("type: {class_name}"),
        format!("selectors: {r3_sel}"),
    ];

    if !content_queries.is_empty() {
        if let Some(cq) = format_content_queries_function(core, class_name, content_queries) {
            head_fields.push(cq);
        }
    }

    if !view_queries.is_empty() {
        if let Some(vq) = format_view_query_function(core, class_name, view_queries) {
            head_fields.push(vq);
        }
    }

    // `hostAttrs`, `hostVars` and `hostBindings`, compiled as a host binding job.
    push_host_fields(&mut head_fields, host_fields);

    if !inputs.is_empty() {
        head_fields.push(format_inputs_object(inputs));
    }

    if !outputs.is_empty() {
        head_fields.push(format_outputs_object(outputs));
    }

    if !export_as.is_empty() {
        let items: Vec<String> = export_as
            .iter()
            .map(|s| crate::abstract_emitter::escape_identifier(s, true, false))
            .collect();
        head_fields.push(format!("exportAs: [{}]", items.join(", ")));
    }

    if !standalone {
        head_fields.push("standalone: false".to_string());
    }

    // `baseDirectiveFields` sets `signals` after `standalone`.
    if signals {
        head_fields.push("signals: true".to_string());
    }

    // Same order as upstream `addFeatures`: the host directives feature must run before the
    // inheritance feature.
    let mut features = Vec::new();
    if providers.is_some() || view_providers.is_some() {
        let p_str = providers.unwrap_or("[]");
        let feature = if let Some(vp) = view_providers {
            format!("{core}.ɵɵProvidersFeature({p_str}, {vp})")
        } else {
            format!("{core}.ɵɵProvidersFeature({p_str})")
        };
        features.push(feature);
    }
    if !host_directives.is_empty() {
        features.push(crate::host::format_host_directives_feature_inner(
            core,
            host_directives,
        ));
    }
    if uses_inheritance {
        features.push(format!("{core}.ɵɵInheritDefinitionFeature"));
    }
    if has_ng_on_changes {
        features.push(format!("{core}.ɵɵNgOnChangesFeature"));
    }
    if let Some(control) = control_create {
        features.push(crate::directive::format_control_feature(core, control));
    }
    if !external_styles.is_empty() {
        let ext_formatted: Vec<String> = external_styles
            .iter()
            .map(|s| crate::abstract_emitter::escape_identifier(s, true, false))
            .collect();
        features.push(format!(
            "{core}.ɵɵExternalStylesFeature([{}])",
            ext_formatted.join(", ")
        ));
    }
    if !features.is_empty() {
        head_fields.push(format!("features: [{}]", features.join(", ")));
    }

    if let Some(ref ng_content_selectors) = template_result.ng_content_selectors {
        head_fields.push(format!(
            "ngContentSelectors: {}",
            ng_content_selectors.to_js_single_quotes()
        ));
    }

    head_fields.push(format!("decls: {}", template_result.decls));
    head_fields.push(format!("vars: {}", template_result.vars));

    let mut consts_field_index: Option<usize> = None;
    let mut consts_field_mappings: Vec<ng_template_pipeline::output::PrintedMapping> = Vec::new();
    if !template_result.consts_initializers.is_empty() {
        let mut consts_fn = String::from("consts: (): any => {\n");
        let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
            .with_indent_level(3)
            .with_single_quotes(true)
            .with_core_namespace(core);
        for stmt in &template_result.consts_initializers {
            printer.print_stmt(stmt);
        }
        let printed_consts = printer.finish_with_mappings();
        let consts_base = consts_fn.len();
        consts_fn.push_str(&printed_consts.text);
        consts_fn.push_str(&format_consts_return(core, &template_result.consts));
        consts_fn.push_str("    }");
        consts_field_index = Some(head_fields.len());
        consts_field_mappings = printed_consts
            .mappings
            .into_iter()
            .map(|mut m| {
                m.offset += consts_base;
                m
            })
            .collect();
        head_fields.push(consts_fn);
    } else if !template_result.consts.is_empty() {
        head_fields.push(format!(
            "consts: {}",
            format_consts(core, &template_result.consts)
        ));
    }

    let fn_name = match &template_result.template_fn {
        OutputExpr::FunctionExpr {
            name: Some(name), ..
        } => name.clone(),
        _ => format!("{}_Template", class_name),
    };
    let template_field_index = head_fields.len();
    let template_field_prefix = format!(
        "template: function {}(rf: number, ctx: any): any {{\n",
        fn_name
    );
    let template_field_mappings: Vec<ng_template_pipeline::output::PrintedMapping> =
        template_mappings
            .iter()
            .cloned()
            .map(|mut m| {
                m.offset += template_field_prefix.len();
                m
            })
            .collect();
    head_fields.push(format!(
        "{}{}    }}",
        template_field_prefix, template_stmts_code
    ));

    // The `dependencies` field (`compileComponentFromMetadata`), computed by
    // `component_dependencies::resolve_component_dependencies`.
    if let Some(dependencies) = dependencies {
        head_fields.push(format!(
            "dependencies: {}",
            dependencies.to_js_single_quotes_with_core(core)
        ));
    }

    // The `styles` field goes here: its entries are constant-pool literals (see
    // `format_styles_field`).
    let mut head = format!("{core}.ɵɵdefineComponent({{");
    let mut head_mappings = Vec::new();
    for (idx, field) in head_fields.iter().enumerate() {
        if idx > 0 {
            head.push_str(", ");
        }
        let field_start = head.len();
        head.push_str(field);
        if consts_field_index == Some(idx) {
            for mut m in std::mem::take(&mut consts_field_mappings) {
                m.offset += field_start;
                head_mappings.push(m);
            }
        }
        if idx == template_field_index {
            for mut m in template_field_mappings.iter().cloned() {
                m.offset += field_start;
                head_mappings.push(m);
            }
        }
    }

    let mut tail_fields = Vec::new();
    if let Some(encap) = encapsulation {
        if encap != 0 {
            tail_fields.push(format!("encapsulation: {encap}"));
        }
    }

    if let Some(anim) = animations {
        tail_fields.push(format!("data: {{animation: {anim}}}"));
    }

    // https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/compiler.ts#L312-L325
    if let Some(cd) = change_detection {
        tail_fields.push(format!("changeDetection: {cd}"));
    }

    let tail = if tail_fields.is_empty() {
        "})".to_string()
    } else {
        format!(", {}}})", tail_fields.join(", "))
    };
    ComponentDefinitionParts {
        head,
        tail,
        head_mappings,
    }
}

/// A component definition split around its `styles` field, whose entries are constant-pool
/// literals resolved against the pool when the class is emitted.
pub struct ComponentDefinitionParts {
    /// Everything before the `styles` field.
    pub head: String,
    /// Everything after the `styles` field.
    pub tail: String,
    /// Fine-grained source-map points (byte offsets into [`Self::head`]) for `consts`
    /// initializers and the `template` function body.
    pub head_mappings: Vec<ng_template_pipeline::output::PrintedMapping>,
}

/// Formats the `styles` field from its constant-pool literals (upstream
/// `constantPool.getConstLiteral(o.literal(style))` per non-blank style), resolved against the
/// pool's current state: once a style is shared, it prints as its constant.
pub fn format_styles_field(styles: &[ConstLiteral], pool: &ConstantPool) -> String {
    if styles.is_empty() {
        return String::new();
    }
    let entries: Vec<String> = styles
        .iter()
        .map(|style| match pool.resolve_const_literal(style) {
            OutputExpr::Literal(LiteralValue::SingleQuoteString(s))
            | OutputExpr::Literal(LiteralValue::String(s)) => {
                crate::abstract_emitter::escape_identifier(&s, true, false)
            }
            other => other.to_js_single_quotes(),
        })
        .collect();
    format!(", styles: [{}]", entries.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_component_definition() {
        let template_res = TemplateCompilationResult {
            template_fn: OutputExpr::variable("AppComponent_Template"),
            decls: 2,
            vars: 0,
            consts: vec![],
            consts_initializers: vec![],
            embedded_views: vec![],
            ng_content_selectors: None,
            ng_content_selectors_raw: None,
        };

        let expr = compile_component_definition(
            "AppComponent",
            "app-root",
            true,
            &template_res,
            &[],
            &[],
            &[],
        );
        let js = expr.to_js();
        assert!(js.contains("i0.ɵɵdefineComponent"));
        assert!(js.contains("type: AppComponent"));
        assert!(js.contains("selectors: [[\"app-root\"]]"));
        assert!(js.contains("decls: 2"));
        assert!(js.contains("vars: 0"));
        assert!(js.contains("template: AppComponent_Template"));
        assert!(js.contains("encapsulation: 2"));
    }

    #[test]
    fn test_format_inputs_object() {
        let inputs = vec![
            ComponentInputInfo {
                class_prop: "count".into(),
                public_alias: "count".into(),
                required: false,
                is_signal: false,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "displayName".into(),
                public_alias: "userName".into(),
                required: false,
                is_signal: false,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "title".into(),
                public_alias: "title".into(),
                required: true,
                is_signal: false,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "name".into(),
                public_alias: "name".into(),
                required: false,
                is_signal: true,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "greeting".into(),
                public_alias: "greetingText".into(),
                required: false,
                is_signal: true,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "id".into(),
                public_alias: "id".into(),
                required: true,
                is_signal: true,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "value".into(),
                public_alias: "value".into(),
                required: false,
                is_signal: true,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "checked".into(),
                public_alias: "isChecked".into(),
                required: false,
                is_signal: true,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "selectedId".into(),
                public_alias: "selectedId".into(),
                required: true,
                is_signal: true,
                transform_fn: None,
                transform_type: None,
            },
        ];

        let formatted = format_inputs_object(&inputs);
        let expected = "inputs: {count: 'count', displayName: [0, 'userName', 'displayName'], title: 'title', name: [1, 'name'], greeting: [1, 'greetingText', 'greeting'], id: [1, 'id'], value: [1, 'value'], checked: [1, 'isChecked', 'checked'], selectedId: [1, 'selectedId']}";
        assert_eq!(formatted, expected);
    }

    #[test]
    fn test_format_outputs_object() {
        let outputs = vec![
            ComponentOutputInfo {
                class_prop: "clicked".into(),
                public_alias: "clicked".into(),
                is_signal: false,
            },
            ComponentOutputInfo {
                class_prop: "change".into(),
                public_alias: "valueChanged".into(),
                is_signal: false,
            },
            ComponentOutputInfo {
                class_prop: "submitted".into(),
                public_alias: "submitted".into(),
                is_signal: true,
            },
            ComponentOutputInfo {
                class_prop: "cancelled".into(),
                public_alias: "onCancel".into(),
                is_signal: true,
            },
            ComponentOutputInfo {
                class_prop: "value".into(),
                public_alias: "valueChange".into(),
                is_signal: true,
            },
            ComponentOutputInfo {
                class_prop: "checked".into(),
                public_alias: "isCheckedChange".into(),
                is_signal: true,
            },
            ComponentOutputInfo {
                class_prop: "selectedId".into(),
                public_alias: "selectedIdChange".into(),
                is_signal: true,
            },
        ];

        let formatted = format_outputs_object(&outputs);
        let expected = "outputs: {clicked: 'clicked', change: 'valueChanged', submitted: 'submitted', cancelled: 'onCancel', value: 'valueChange', checked: 'isCheckedChange', selectedId: 'selectedIdChange'}";
        assert_eq!(formatted, expected);
    }

    #[test]
    fn test_compile_component_declaration_type() {
        let inputs = vec![
            ComponentInputInfo {
                class_prop: "count".into(),
                public_alias: "count".into(),
                required: false,
                is_signal: false,
                transform_fn: None,
                transform_type: None,
            },
            ComponentInputInfo {
                class_prop: "name".into(),
                public_alias: "name".into(),
                required: false,
                is_signal: true,
                transform_fn: None,
                transform_type: None,
            },
        ];
        let outputs = vec![ComponentOutputInfo {
            class_prop: "clicked".into(),
            public_alias: "clicked".into(),
            is_signal: false,
        }];

        let decl = compile_component_declaration_type(
            "i0_1",
            "GreetingComponent",
            "app-greeting",
            &[],
            true,
            &inputs,
            &outputs,
            "never",
            None,
            &[],
            false,
        );
        assert_eq!(
            decl,
            "i0_1.ɵɵComponentDeclaration<GreetingComponent, 'app-greeting', never, { 'count': { 'alias': 'count'; 'required': false; }; 'name': { 'alias': 'name'; 'required': false; 'isSignal': true; }; }, { 'clicked': 'clicked'; }, never, never, true, never>"
        );

        let decl_with_selectors = compile_component_declaration_type(
            "i0",
            "GreetingComponent",
            "app-greeting",
            &[],
            false,
            &[],
            &[],
            "never",
            Some(&["title".into(), "*".into()]),
            &[],
            false,
        );
        assert_eq!(
            decl_with_selectors,
            "i0.ɵɵComponentDeclaration<GreetingComponent, 'app-greeting', never, {}, {}, never, ['title', '*'], false, never>"
        );
    }

    #[test]
    fn test_format_styles_and_consts_single_line() {
        let mut pool = ConstantPool::new();
        let s1 = pool.get_const_literal(
            OutputExpr::single_quote_string("h2[_ngcontent-%COMP%] {width: 10px}"),
            false,
        );
        let s2 = pool.get_const_literal(
            OutputExpr::single_quote_string("h1[_ngcontent-%COMP%] {font-size: larger}"),
            false,
        );
        assert_eq!(
            format_styles_field(&[s1, s2], &pool),
            ", styles: ['h2[_ngcontent-%COMP%] {width: 10px}', 'h1[_ngcontent-%COMP%] {font-size: larger}']"
        );

        let consts = vec![OutputExpr::array(vec![
            OutputExpr::number(1.0),
            OutputExpr::single_quote_string("foo"),
        ])];
        assert_eq!(format_consts("i0", &consts), "[[1, 'foo']]");
    }
}
