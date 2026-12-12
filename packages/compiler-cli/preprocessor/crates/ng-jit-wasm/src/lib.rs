// Security policy: `unsafe` is disallowed by default. AI agents and contributors
// MUST NOT introduce new `unsafe` usage without receiving explicit human approval.
#![forbid(unsafe_code)]

//! Lightweight Rust→WASM compiler backend for `@angular/compiler/jit`.
//!
//! Exposes template compilation, host-binding compilation, CSS selector parsing, and
//! `ShadowCss` view-encapsulation shimming with zero dependency on `ng-analyze` or `oxc_*`.

use ng_template_parser::core::{parse_selector_to_r3_selector, R3CssSelectorPart};
use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile, ParseSourceSpan};
use ng_template_parser::r3_ast::{DeferredBlock, Visitor};
use ng_template_parser::{parse_template, ParseTemplateOptions};
use ng_template_pipeline::ingest_host::{verify_host_bindings, R3HostMetadata};
use ng_template_pipeline::output::{ConstantPool, OutputAstPrinter, OutputExpr, OutputStmt};
use ng_template_pipeline::{
    compile_component_template_full_with_defer_deps_and_i18n, compile_host_bindings,
    defer_block_key, DeferMetadata,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

fn default_true() -> bool {
    true
}

fn default_core_namespace() -> String {
    "i0".to_string()
}

/// Request payload for [`compile_jit_template_json`].
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JitTemplateRequest {
    pub component_name: String,
    pub template: String,
    #[serde(default)]
    pub source_map_url: String,
    #[serde(default)]
    pub preserve_whitespaces: bool,
    #[serde(default)]
    pub legacy_optional_chaining: bool,
    /// `true` for Full compilation mode, `false` for DomOnly (`isStandalone && !hasDirectiveDependencies`).
    #[serde(default = "default_true")]
    pub has_directive_dependencies: bool,
    #[serde(default)]
    pub styles: Vec<String>,
    /// Whether to append `<style>` tags parsed from the template to `styles`
    /// (`true` for `compileComponent`, `false` for `compileComponentDeclaration`).
    #[serde(default = "default_true")]
    pub include_template_styles: bool,
    /// Whether external styles are present (prevents downgrading `Emulated` to `None`).
    #[serde(default)]
    pub has_external_styles: bool,
    /// `ViewEncapsulation` numeric enum (0 = Emulated, 2 = None, 3 = ShadowDom, 4 = ExperimentalIsolatedShadowDom).
    /// `None` defaults to `Emulated` (0).
    #[serde(default)]
    pub encapsulation: Option<u32>,
    /// Optional opaque JS identifier per `@defer` block in document order, used to inject
    /// `deferBlockDependencies` functions as JIT closure parameters.
    #[serde(default)]
    pub defer_block_ref_names: Vec<Option<String>>,
    #[serde(default = "default_true")]
    pub i18n_use_external_ids: bool,
    #[serde(default)]
    pub enable_i18n_legacy_message_id_format: bool,
    #[serde(default)]
    pub i18n_normalize_line_endings_in_icus: bool,
    #[serde(default = "default_core_namespace")]
    pub core_namespace: String,
}

/// Response payload from [`compile_jit_template_json`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JitTemplateResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub js: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decls: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vars: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub style_urls: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encapsulation: Option<u32>,
}

impl JitTemplateResponse {
    fn err(msg: impl Into<String>) -> Self {
        Self {
            error: Some(msg.into()),
            js: None,
            decls: None,
            vars: None,
            styles: Vec::new(),
            style_urls: Vec::new(),
            encapsulation: None,
        }
    }
}

/// Static host attribute entry (either a string literal or an opaque JIT variable name).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JitHostAttribute {
    pub name: String,
    #[serde(default)]
    pub string_value: Option<String>,
    #[serde(default)]
    pub ref_var: Option<String>,
}

/// Request payload for [`compile_jit_host_bindings_json`].
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JitHostBindingsRequest {
    pub component_name: String,
    #[serde(default)]
    pub selector: String,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub legacy_optional_chaining: bool,
    /// When `true`, runs `verify_host_bindings` before compiling (matches `extractHostBindings`).
    #[serde(default)]
    pub verify: bool,
    #[serde(default)]
    pub properties: Vec<(String, String)>,
    #[serde(default)]
    pub listeners: Vec<(String, String)>,
    #[serde(default)]
    pub attributes: Vec<JitHostAttribute>,
    #[serde(default)]
    pub class_attribute: Option<String>,
    #[serde(default)]
    pub style_attribute: Option<String>,
    #[serde(default = "default_core_namespace")]
    pub core_namespace: String,
}

/// Response payload from [`compile_jit_host_bindings_json`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JitHostBindingsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub js: Option<String>,
    pub host_vars: usize,
}

impl JitHostBindingsResponse {
    fn err(msg: impl Into<String>) -> Self {
        Self {
            error: Some(msg.into()),
            js: None,
            host_vars: 0,
        }
    }
}

/// Response payload from [`parse_selector_to_r3_json`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseSelectorResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selectors: Option<Vec<Vec<Value>>>,
}

/// Collects `@defer` block keys in document pre-order, matching upstream
/// `R3TargetBinder.getDeferBlocks()`.
struct DeferBlockCollector<'a> {
    ref_names: &'a [Option<String>],
    index: usize,
    meta: DeferMetadata,
}

impl Visitor for DeferBlockCollector<'_> {
    fn visit_deferred_block(&mut self, deferred: &DeferredBlock) {
        let expr = self
            .ref_names
            .get(self.index)
            .and_then(|opt| opt.as_deref())
            .map(OutputExpr::variable);
        self.index += 1;
        if let DeferMetadata::PerBlock { blocks } = &mut self.meta {
            blocks.push((defer_block_key(deferred), expr));
        }
        self.visit_all(&deferred.children);
        if let Some(placeholder) = &deferred.placeholder {
            self.visit_deferred_block_placeholder(placeholder);
        }
        if let Some(loading) = &deferred.loading {
            self.visit_deferred_block_loading(loading);
        }
        if let Some(error) = &deferred.error {
            self.visit_deferred_block_error(error);
        }
    }
}

fn embedded_view_to_stmt(view: OutputExpr) -> OutputStmt {
    match view {
        OutputExpr::FunctionExpr {
            name: Some(name),
            params,
            body,
            return_type,
        } => OutputStmt::DeclareFnStmt {
            name,
            params,
            body,
            return_type,
        },
        other => other.to_stmt(),
    }
}

fn new_jit_printer(core_namespace: &str) -> OutputAstPrinter {
    OutputAstPrinter::new()
        .with_types(false)
        .with_single_quotes(true)
        .with_core_namespace(core_namespace)
}

/// Compiles an Angular component template and its styles for JIT execution.
pub fn compile_jit_template_impl(req: JitTemplateRequest) -> JitTemplateResponse {
    let parse_opts = ParseTemplateOptions {
        preserve_whitespaces: req.preserve_whitespaces,
        enable_i18n_legacy_message_id_format: req.enable_i18n_legacy_message_id_format,
        i18n_normalize_line_endings_in_icus: req.i18n_normalize_line_endings_in_icus,
        ..ParseTemplateOptions::default()
    };

    let parsed = parse_template(&req.template, &req.source_map_url, &parse_opts);
    if !parsed.errors.is_empty() {
        let errors = parsed
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        return JitTemplateResponse::err(format!(
            "Errors during JIT compilation of template for {}: {}",
            req.component_name, errors
        ));
    }

    let mut defer_collector = DeferBlockCollector {
        ref_names: &req.defer_block_ref_names,
        index: 0,
        meta: DeferMetadata::default(),
    };
    defer_collector.visit_all(&parsed.nodes);
    let defer_meta = defer_collector.meta;

    let mut pool = ConstantPool::new();
    let template_res = match compile_component_template_full_with_defer_deps_and_i18n(
        &req.component_name,
        &parsed.nodes,
        &mut pool,
        "Template",
        req.legacy_optional_chaining,
        req.has_directive_dependencies,
        defer_meta,
        None,
        req.i18n_use_external_ids,
        req.preserve_whitespaces,
        req.enable_i18n_legacy_message_id_format,
        None,
    ) {
        Ok(res) => res,
        Err(err) => {
            return JitTemplateResponse::err(format!(
                "Errors during JIT compilation of template for {}: {}",
                req.component_name, err
            ));
        }
    };

    // Styles: combine decorator styles with parsed `<style>` elements (when enabled),
    // namespace CSS variables in all encapsulation modes, and shim when Emulated (0).
    let mut combined_styles = req.styles;
    if req.include_template_styles {
        combined_styles.extend(parsed.styles);
    }

    let mut effective_encapsulation = req.encapsulation.unwrap_or(0);
    let final_styles: Vec<String> = if combined_styles.is_empty() {
        Vec::new()
    } else {
        let namespaced: Vec<String> = combined_styles
            .iter()
            .map(|s| ng_shadow_css::namespace_css_variables(s))
            .collect();
        let processed = if effective_encapsulation == 0 {
            ng_shadow_css::compile_styles(
                &namespaced,
                ng_shadow_css::CONTENT_ATTR,
                ng_shadow_css::HOST_ATTR,
            )
        } else {
            namespaced
        };
        processed
            .into_iter()
            .filter(|s| !s.trim().is_empty())
            .collect()
    };

    let has_styles = !final_styles.is_empty() || req.has_external_styles;
    if !has_styles && effective_encapsulation == 0 {
        effective_encapsulation = 2; // ViewEncapsulation.None
    }

    // Emit the JS body to be evaluated inside `new Function(coreNamespace, ...deferRefNames, js)`.
    let mut printer = new_jit_printer(&req.core_namespace);
    printer.print_stmts(&pool.statements);
    for view in template_res.embedded_views {
        printer.print_stmt(&embedded_view_to_stmt(view));
    }

    let mut js = printer.finish();
    js.push_str("return {\n  template: ");
    {
        let mut expr_printer = new_jit_printer(&req.core_namespace);
        expr_printer.print_expr(&template_res.template_fn);
        js.push_str(&expr_printer.finish());
    }
    if !template_res.consts.is_empty() {
        js.push_str(",\n  consts: ");
        if !template_res.consts_initializers.is_empty() {
            js.push_str("function() {\n");
            let mut init_printer = new_jit_printer(&req.core_namespace).with_indent_level(2);
            init_printer.print_stmts(&template_res.consts_initializers);
            js.push_str(&init_printer.finish());
            js.push_str("    return ");
            let mut arr_printer = new_jit_printer(&req.core_namespace);
            arr_printer.print_expr(&OutputExpr::array(template_res.consts));
            js.push_str(&arr_printer.finish());
            js.push_str(";\n  }");
        } else {
            let mut arr_printer = new_jit_printer(&req.core_namespace);
            arr_printer.print_expr(&OutputExpr::array(template_res.consts));
            js.push_str(&arr_printer.finish());
        }
    }
    if let Some(selectors_expr) = template_res.ng_content_selectors {
        js.push_str(",\n  ngContentSelectors: ");
        let mut sel_printer = new_jit_printer(&req.core_namespace);
        sel_printer.print_expr(&selectors_expr);
        js.push_str(&sel_printer.finish());
    }
    js.push_str("\n};\n");

    JitTemplateResponse {
        error: None,
        js: Some(js),
        decls: Some(template_res.decls),
        vars: Some(template_res.vars),
        styles: final_styles,
        style_urls: parsed.style_urls,
        encapsulation: Some(effective_encapsulation),
    }
}

/// Compiles directive/component host bindings for JIT execution.
pub fn compile_jit_host_bindings_impl(req: JitHostBindingsRequest) -> JitHostBindingsResponse {
    let mut attributes: Vec<(String, OutputExpr)> = req
        .attributes
        .into_iter()
        .map(|attr| {
            let expr = if let Some(ref_var) = attr.ref_var {
                OutputExpr::variable(ref_var)
            } else {
                OutputExpr::single_quote_string(attr.string_value.unwrap_or_default())
            };
            (attr.name, expr)
        })
        .collect();

    // Upstream `createHostBindingsFunction` merges `style` then `class` into `attributes`.
    if let Some(style) = req.style_attribute.filter(|s| !s.is_empty()) {
        set_host_attr(&mut attributes, "style", style);
    }
    if let Some(class) = req.class_attribute.filter(|s| !s.is_empty()) {
        set_host_attr(&mut attributes, "class", class);
    }

    let meta = R3HostMetadata {
        attributes,
        listeners: req.listeners,
        properties: req.properties,
    };

    let start = ParseLocation::new(ParseSourceFile::new("", &req.source_url), 0, 0, 0);
    let type_source_span = ParseSourceSpan::new(start.clone(), start);

    if req.verify {
        let errors = verify_host_bindings(&meta, &type_source_span);
        if !errors.is_empty() {
            return JitHostBindingsResponse::err(
                errors
                    .into_iter()
                    .map(|e| e.msg)
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
    }

    let mut pool = ConstantPool::new();
    let result = match compile_host_bindings(
        &meta,
        &type_source_span,
        &req.selector,
        &req.component_name,
        &mut pool,
        req.legacy_optional_chaining,
    ) {
        Ok(res) => res,
        Err(err) => return JitHostBindingsResponse::err(err),
    };

    if result.host_attrs.is_none() && result.host_bindings_fn.is_none() {
        return JitHostBindingsResponse {
            error: None,
            js: None,
            host_vars: result.host_vars,
        };
    }

    let mut printer = new_jit_printer(&req.core_namespace);
    printer.print_stmts(&pool.statements);
    let mut js = printer.finish();
    js.push_str("return {\n");
    let mut first = true;
    if let Some(host_attrs) = &result.host_attrs {
        js.push_str("  hostAttrs: ");
        let mut p = new_jit_printer(&req.core_namespace);
        p.print_expr(host_attrs);
        js.push_str(&p.finish());
        first = false;
    }
    if let Some(host_bindings_fn) = &result.host_bindings_fn {
        if !first {
            js.push_str(",\n");
        }
        js.push_str("  hostBindings: ");
        let mut p = new_jit_printer(&req.core_namespace);
        p.print_expr(host_bindings_fn);
        js.push_str(&p.finish());
    }
    js.push_str("\n};\n");

    JitHostBindingsResponse {
        error: None,
        js: Some(js),
        host_vars: result.host_vars,
    }
}

fn set_host_attr(attributes: &mut Vec<(String, OutputExpr)>, name: &str, value: String) {
    let expr = OutputExpr::single_quote_string(value);
    match attributes.iter_mut().find(|(k, _)| k == name) {
        Some(entry) => entry.1 = expr,
        None => attributes.push((name.to_string(), expr)),
    }
}

/// Parses a CSS selector string into an `R3CssSelectorList` JSON payload.
pub fn parse_selector_to_r3_impl(selector: &str) -> ParseSelectorResponse {
    match parse_selector_to_r3_selector(Some(selector)) {
        Ok(list) => {
            let selectors = list
                .into_iter()
                .map(|sel| {
                    sel.into_iter()
                        .map(|part| match part {
                            R3CssSelectorPart::String(s) => Value::String(s),
                            R3CssSelectorPart::Flags(n) => Value::from(n),
                        })
                        .collect()
                })
                .collect();
            ParseSelectorResponse {
                error: None,
                selectors: Some(selectors),
            }
        }
        Err(err) => ParseSelectorResponse {
            error: Some(err),
            selectors: None,
        },
    }
}

/// JSON wrapper around [`compile_jit_template_impl`].
pub fn compile_jit_template_json(request_json: &str) -> String {
    let response = match serde_json::from_str::<JitTemplateRequest>(request_json) {
        Ok(req) => compile_jit_template_impl(req),
        Err(err) => JitTemplateResponse::err(format!("Invalid template compile request: {err}")),
    };
    serde_json::to_string(&response).unwrap_or_else(|e| {
        format!(r#"{{"error":"Failed to serialize template response: {e}"}}"#)
    })
}

/// JSON wrapper around [`compile_jit_host_bindings_impl`].
pub fn compile_jit_host_bindings_json(request_json: &str) -> String {
    let response = match serde_json::from_str::<JitHostBindingsRequest>(request_json) {
        Ok(req) => compile_jit_host_bindings_impl(req),
        Err(err) => {
            JitHostBindingsResponse::err(format!("Invalid host bindings compile request: {err}"))
        }
    };
    serde_json::to_string(&response).unwrap_or_else(|e| {
        format!(r#"{{"error":"Failed to serialize host bindings response: {e}"}}"#)
    })
}

/// JSON wrapper around [`parse_selector_to_r3_impl`].
pub fn parse_selector_to_r3_json(selector: &str) -> String {
    let response = parse_selector_to_r3_impl(selector);
    serde_json::to_string(&response).unwrap_or_else(|e| {
        format!(r#"{{"error":"Failed to serialize selector response: {e}"}}"#)
    })
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn compile_jit_template(request_json: &str) -> String {
    compile_jit_template_json(request_json)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn compile_jit_host_bindings(request_json: &str) -> String {
    compile_jit_host_bindings_json(request_json)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn parse_selector_to_r3(selector: &str) -> String {
    parse_selector_to_r3_json(selector)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_basic_template_with_interpolation_and_styles() {
        let req = serde_json::json!({
            "componentName": "AppComponent",
            "template": "<h1>Hello {{ name }}!</h1>",
            "sourceMapUrl": "ng:///AppComponent/template.html",
            "styles": ["h1 { color: red; }"],
            "encapsulation": 0,
        });
        let resp_str = compile_jit_template_json(&req.to_string());
        let resp: Value = serde_json::from_str(&resp_str).unwrap();
        assert!(resp.get("error").is_none(), "unexpected error: {resp}");
        let js = resp["js"].as_str().unwrap();
        assert!(js.contains("function AppComponent_Template(rf, ctx)"), "{js}");
        assert!(js.contains("i0.ɵɵelementStart(0, 'h1')"), "{js}");
        assert!(js.contains("i0.ɵɵtextInterpolate1('Hello ', ctx.name, '!')"), "{js}");
        assert_eq!(resp["decls"], 2);
        assert_eq!(resp["vars"], 1);
        assert_eq!(resp["encapsulation"], 0);
        let styles = resp["styles"].as_array().unwrap();
        assert_eq!(styles.len(), 1);
        assert!(styles[0].as_str().unwrap().contains("[_ngcontent-%COMP%]"));
    }

    #[test]
    fn downgrades_emulated_encapsulation_to_none_when_no_styles() {
        let req = serde_json::json!({
            "componentName": "EmptyStylesComp",
            "template": "<div>hi</div>",
            "styles": ["   "],
            "encapsulation": 0,
        });
        let resp: Value = serde_json::from_str(&compile_jit_template_json(&req.to_string())).unwrap();
        assert!(resp.get("error").is_none());
        assert_eq!(resp["encapsulation"], 2);
        assert!(resp.get("styles").is_none());
    }

    #[test]
    fn reports_template_parse_errors_with_upstream_prefix() {
        let req = serde_json::json!({
            "componentName": "BrokenComp",
            "template": "<div><span></div>",
            "sourceMapUrl": "ng:///BrokenComp/template.html",
        });
        let resp: Value = serde_json::from_str(&compile_jit_template_json(&req.to_string())).unwrap();
        let err = resp["error"].as_str().unwrap();
        assert!(
            err.starts_with("Errors during JIT compilation of template for BrokenComp: "),
            "got: {err}"
        );
    }

    #[test]
    fn wires_defer_block_dependency_refs_in_document_order() {
        let req = serde_json::json!({
            "componentName": "DeferComp",
            "template": "@defer { <p>one</p> } @defer { <p>two</p> }",
            "deferBlockRefNames": ["jit_defer_0", null],
        });
        let resp: Value = serde_json::from_str(&compile_jit_template_json(&req.to_string())).unwrap();
        assert!(resp.get("error").is_none(), "unexpected error: {resp}");
        let js = resp["js"].as_str().unwrap();
        assert!(js.contains("jit_defer_0"), "expected defer ref in JS:\n{js}");
    }

    #[test]
    fn compiles_host_bindings_and_attrs() {
        let req = serde_json::json!({
            "componentName": "HostDir",
            "selector": "[hostDir]",
            "verify": true,
            "properties": [["title", "myTitle"], ["class.active", "isActive"]],
            "listeners": [["click", "onClick($event)"]],
            "attributes": [{"name": "role", "stringValue": "button"}],
            "classAttribute": "foo bar",
            "styleAttribute": "color: red",
        });
        let resp: Value =
            serde_json::from_str(&compile_jit_host_bindings_json(&req.to_string())).unwrap();
        assert!(resp.get("error").is_none(), "unexpected error: {resp}");
        let js = resp["js"].as_str().unwrap();
        assert!(js.contains("hostAttrs:"), "{js}");
        assert!(js.contains("hostBindings: function HostDir_HostBindings(rf, ctx)"), "{js}");
        assert!(resp["hostVars"].as_u64().unwrap() > 0);
    }

    #[test]
    fn rejects_disallowed_host_event_attribute_binding() {
        let req = serde_json::json!({
            "componentName": "BadHostDir",
            "selector": "[bad]",
            "verify": true,
            "properties": [["attr.onclick", "evil()"]],
        });
        let resp: Value =
            serde_json::from_str(&compile_jit_host_bindings_json(&req.to_string())).unwrap();
        let err = resp["error"].as_str().unwrap();
        assert!(err.contains("disallowed for security reasons"), "{err}");
    }

    #[test]
    fn parses_selector_to_r3_json_format() {
        let resp: Value = serde_json::from_str(&parse_selector_to_r3_json("div.a[x=y], :not(.b)")).unwrap();
        assert!(resp.get("error").is_none());
        assert_eq!(
            resp["selectors"],
            serde_json::json!([
                ["div", "x", "y", 8, "a"],
                ["", 9, "b"]
            ])
        );
    }

    #[test]
    fn reports_ambiguous_unary_exponentiation_error_without_panicking() {
        let req = serde_json::json!({
            "componentName": "TestComponent",
            "template": "{{1 + -10 ** -2 * 3}}",
            "sourceMapUrl": "ng:///TestComponent/template.html",
        });
        let resp: Value = serde_json::from_str(&compile_jit_template_json(&req.to_string())).unwrap();
        let err = resp["error"].as_str().unwrap();
        assert!(
            err.contains("Unary operator used immediately before exponentiation expression"),
            "got: {err}"
        );
    }

    #[test]
    fn parenthesizes_optional_chain_tagged_template_literal() {
        let req = serde_json::json!({
            "componentName": "TestComponent",
            "template": "{{ (excited?.caps(3))`Uncomfortably excited` }}",
            "sourceMapUrl": "ng:///TestComponent/template.html",
        });
        let resp: Value = serde_json::from_str(&compile_jit_template_json(&req.to_string())).unwrap();
        assert!(resp.get("error").is_none(), "unexpected error: {resp}");
        let js = resp["js"].as_str().unwrap();
        assert!(
            js.contains("(ctx.excited?.caps(3))`Uncomfortably excited`"),
            "expected parenthesized optional chain tag, got:\n{js}"
        );
    }
}
