//! Host bindings of a directive or component, compiled through the template pipeline.
//!
//! Mirrors how ngtsc and the TS pipeline (`buildHostMetadata` in `src/compiler-utils.ts`) build
//! the `host` object (the decorator's `host` entries, then `@HostBinding` and `@HostListener`
//! members), split it with `parseHostBindings`, and hand it to `createHostBindingsFunction`,
//! which compiles it as a host binding job.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/compiler.ts

use ng_analyze::analyzer::class_data::{DirectiveData, ExpressionValueKind};
use ng_analyze::evaluator::HostMetadataValue;
use ng_template_parser::parse_util::{ParseError, ParseLocation, ParseSourceFile, ParseSourceSpan};
use ng_template_pipeline::ingest_host::R3HostMetadata;
use ng_template_pipeline::output::{ConstantPool, OutputExpr};
use ng_template_pipeline::HostBindingCompilationResult;

use crate::diagnostics::{make_diagnostic, ErrorCode};

/// Where host binding problems are reported (the TS pipeline's `HostBindingDiagnosticsContext`):
/// the file, and the sink to report into.
pub struct HostBindingDiagnosticsContext<'a> {
    pub file_path: &'a str,
    pub diagnostics: &'a mut Vec<ng_analyze::NgDiagnostic>,
}

/// The TS pipeline's `createDummySourceSpan`: an empty span at the start of an empty file named
/// `file_path`, which ngtsc hands `verifyHostBindings`.
fn create_dummy_source_span(file_path: &str) -> ParseSourceSpan {
    let start = ParseLocation::new(ParseSourceFile::new("", file_path), 0, 0, 0);
    ParseSourceSpan::new(start.clone(), start)
}

/// The TS pipeline's `createHostSourceSpan`: the span of the `host` object in the component's
/// source, which `verifyHostBindings` reports its errors at (upstream 876c9f52f8), or the dummy
/// span when there is no `host` object.
fn create_host_source_span(
    file_path: &str,
    source_text: &str,
    host_span: Option<oxc_span::Span>,
) -> ParseSourceSpan {
    let Some(host_span) = host_span else {
        return create_dummy_source_span(file_path);
    };
    let (start_line, start_col) =
        crate::transform::offset_to_position(source_text, host_span.start as usize);
    let (end_line, end_col) =
        crate::transform::offset_to_position(source_text, host_span.end as usize);
    let parse_sf = ParseSourceFile::new(source_text, file_path);
    ParseSourceSpan::new(
        ParseLocation::new(
            parse_sf.clone(),
            host_span.start as usize,
            start_line + 1,
            start_col + 1,
        ),
        ParseLocation::new(parse_sf, host_span.end as usize, end_line + 1, end_col + 1),
    )
}

/// The span ngtsc anchors a host binding verification error on: the string literal whose text
/// the parser failed on when it can be identified, the whole `host` object otherwise (the TS
/// pipeline's `getHostBindingErrorSpan`).
fn get_host_binding_error_span(
    error: &ParseError,
    dir_data: &DirectiveData,
) -> Option<oxc_span::Span> {
    for prop in &dir_data.host_properties {
        let Some(text) = prop.value.text.as_deref() else {
            continue;
        };
        if prop.value.kind == ExpressionValueKind::String
            && error.msg.contains(&format!("[{text}]"))
        {
            // `extract_host_object` narrows string-literal spans by 1 on each side for TCB
            // binding offsets; restore the surrounding quote characters to match ngtsc's
            // `prop.initializer`.
            return Some(oxc_span::Span::new(
                prop.value.span.start - 1,
                prop.value.span.end + 1,
            ));
        }
    }
    dir_data.host_span
}

/// A value of the `host` object: a string, or an expression the evaluator could not fold
/// (ngtsc's `WrappedNodeExpr`), kept as its source text.
#[derive(Debug, Clone, PartialEq)]
enum HostValue {
    String(String),
    Expression(String),
}

/// The `host` object, with JavaScript object key order: integer-like keys first in ascending
/// order, then the others in insertion order; assigning an existing key keeps its position.
#[derive(Debug, Default)]
struct HostObject(Vec<(String, HostValue)>);

impl HostObject {
    fn set(&mut self, key: String, value: HostValue) {
        match self.0.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => self.0.push((key, value)),
        }
    }

    fn keys_in_order(&self) -> Vec<&(String, HostValue)> {
        let index_of = |k: &str| -> Option<u32> {
            let canonical = k.parse::<u32>().ok()?;
            (canonical.to_string() == k && canonical != u32::MAX).then_some(canonical)
        };
        let mut indices: Vec<&(String, HostValue)> = self
            .0
            .iter()
            .filter(|(k, _)| index_of(k).is_some())
            .collect();
        indices.sort_by_key(|(k, _)| index_of(k));
        indices.extend(self.0.iter().filter(|(k, _)| index_of(k).is_none()));
        indices
    }
}

/// Host bindings split into partial declaration buckets (`R3HostMetadata` before merging
/// `style` and `class` back into `attributes`).
#[derive(Debug, Default, Clone)]
pub struct PartialHostMetadata {
    pub attributes: Vec<(String, OutputExpr)>,
    pub listeners: Vec<(String, String)>,
    pub properties: Vec<(String, String)>,
    pub style_attribute: Option<String>,
    pub class_attribute: Option<String>,
}

impl PartialHostMetadata {
    pub fn is_empty(&self) -> bool {
        self.attributes.is_empty()
            && self.listeners.is_empty()
            && self.properties.is_empty()
            && self.style_attribute.is_none()
            && self.class_attribute.is_none()
    }
}

/// Extracts and verifies host metadata for partial compilation without touching a `ConstantPool`.
pub fn extract_partial_host_metadata(
    dir_data: &DirectiveData,
    source_text: &str,
    diag_ctx: &mut HostBindingDiagnosticsContext<'_>,
) -> Result<PartialHostMetadata, String> {
    let host = build_host_object(dir_data, source_text, diag_ctx);
    let mut out = PartialHostMetadata::default();
    let expect_string = |value: &HostValue, what: &str| match value {
        HostValue::String(s) => Ok(s.clone()),
        HostValue::Expression(_) => Err(format!("{} binding must be string", what)),
    };
    for (key, value) in host.keys_in_order() {
        match match_host_key(key) {
            HostKey::Property(name) => {
                out.properties
                    .push((name.to_string(), expect_string(value, "Property")?));
            }
            HostKey::Event(name) => {
                out.listeners
                    .push((name.to_string(), expect_string(value, "Event")?));
            }
            HostKey::Attribute => match key.as_str() {
                "class" => {
                    let s = expect_string(value, "Class")?;
                    if !s.is_empty() {
                        out.class_attribute = Some(s);
                    }
                }
                "style" => {
                    let s = expect_string(value, "Style")?;
                    if !s.is_empty() {
                        out.style_attribute = Some(s);
                    }
                }
                _ => {
                    let value = match value {
                        HostValue::String(s) => OutputExpr::single_quote_string(s.clone()),
                        HostValue::Expression(raw) => OutputExpr::wrapped(raw.clone()),
                    };
                    out.attributes.push((key.clone(), value));
                }
            },
        }
    }
    Ok(out)
}

/// Compiles the host bindings of a directive or component: its `hostAttrs`, `hostVars` and
/// `hostBindings` function.
pub fn compile_directive_host_bindings(
    dir_data: &DirectiveData,
    class_name: &str,
    selector: &str,
    source_text: &str,
    pool: &mut ConstantPool,
    legacy_optional_chaining: bool,
    diag_ctx: &mut HostBindingDiagnosticsContext<'_>,
) -> Result<HostBindingCompilationResult, String> {
    let host = build_host_object(dir_data, source_text, diag_ctx);
    let meta = parse_host_bindings(&host)?;
    // ngtsc's `typeSourceSpan` for the binding parser; its errors were reported by
    // `verifyHostBindings` against the same dummy span.
    ng_template_pipeline::compile_host_bindings(
        &meta,
        &create_dummy_source_span(diag_ctx.file_path),
        selector,
        class_name,
        pool,
        legacy_optional_chaining,
    )
}

/// The combined `host` object: the decorator's `host` entries as the evaluator reduced them,
/// then `@HostBinding` and `@HostListener` members (TS pipeline `buildHostMetadata`).
fn build_host_object(
    dir_data: &DirectiveData,
    source_text: &str,
    diag_ctx: &mut HostBindingDiagnosticsContext<'_>,
) -> HostObject {
    let mut host = HostObject::default();

    match dir_data.host_expr.as_deref().and_then(|h| h.get_optional()) {
        Some(metadata) => {
            for (key, value) in metadata.0 {
                let value = match value {
                    HostMetadataValue::Static(text) => HostValue::String(text),
                    HostMetadataValue::Dynamic(span) => {
                        match source_text.get(span.start as usize..span.end as usize) {
                            Some(text) if !text.is_empty() => {
                                HostValue::Expression(text.to_string())
                            }
                            _ => continue,
                        }
                    }
                    HostMetadataValue::ForeignDynamic { file, span } => {
                        match dir_data.foreign_host_expression(file, span) {
                            Some(text) => HostValue::Expression(text.to_string()),
                            None => continue,
                        }
                    }
                };
                host.set(key, value);
            }
        }
        // The `host` object did not evaluate as a whole: fall back to its literal entries.
        None => {
            for hp in &dir_data.host_properties {
                let (Some(key), Some(value)) = (hp.key.text.clone(), hp.value.text.clone()) else {
                    continue;
                };
                let value = match hp.value.kind {
                    ExpressionValueKind::String => HostValue::String(value),
                    _ => HostValue::Expression(value),
                };
                host.set(key, value);
            }
        }
    }

    // Parse and verify the `host` object on its own first, as ngtsc's
    // `evaluateHostExpressionBindings` does before the decorator-based bindings are merged in:
    // a binding/listener/class/style key holding a value that did not fold to a string, or a
    // binding that does not parse (`verifyHostBindings`), is NG5001. Like the TS pipeline, the
    // broken `host` object is dropped and compilation continues with the decorator-sourced
    // bindings alone.
    let host_object_fails = match parse_host_bindings(&host) {
        Ok(meta) => {
            let errors = ng_template_pipeline::ingest_host::verify_host_bindings(
                &meta,
                &create_host_source_span(diag_ctx.file_path, source_text, dir_data.host_span),
            );
            if let Some(first) = errors.first() {
                let span = get_host_binding_error_span(first, dir_data);
                diag_ctx.diagnostics.push(make_diagnostic(
                    ErrorCode::HostBindingParseError,
                    errors
                        .iter()
                        .map(|error| error.msg.as_str())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    diag_ctx.file_path,
                    span,
                ));
            }
            !errors.is_empty()
        }
        Err(message) => {
            diag_ctx.diagnostics.push(make_diagnostic(
                ErrorCode::HostBindingParseError,
                message,
                diag_ctx.file_path,
                dir_data.host_span,
            ));
            true
        }
    };
    if host_object_fails {
        host = HostObject::default();
    }

    // `@HostBinding('class.active') isActive` -> `'[class.active]': 'this.isActive'`.
    for binding in &dir_data.host_bindings {
        let Some(member) = binding.member_name.text.as_deref() else {
            continue;
        };
        let mut binding_name = member.to_string();
        if !binding.arguments.is_empty() {
            let Some(name) = binding
                .host_property_name
                .as_ref()
                .and_then(|r| r.get_optional())
            else {
                continue;
            };
            binding_name = name;
        }
        let key = if binding_name.starts_with('[') || binding_name.starts_with('(') {
            binding_name.clone()
        } else {
            format!("[{}]", binding_name)
        };
        let host_property_value = safe_property_access("this", member);
        // ngtsc verifies each `@HostBinding` on its own as it extracts it (NG5001 on the
        // decorator), so that e.g. `@HostBinding('attr.onclick')` cannot bypass the event binding
        // check.
        // https://github.com/angular/angular/blob/225d600/packages/compiler-cli/src/ngtsc/annotations/directive/src/shared.ts#L700-L717
        let property_key = if key.starts_with('[') && key.ends_with(']') {
            key[1..key.len() - 1].to_string()
        } else {
            binding_name
        };
        let errors = ng_template_pipeline::ingest_host::verify_host_bindings(
            &R3HostMetadata {
                properties: vec![(property_key, host_property_value.clone())],
                ..Default::default()
            },
            &create_host_source_span(diag_ctx.file_path, source_text, dir_data.host_span),
        );
        if !errors.is_empty() {
            diag_ctx.diagnostics.push(make_diagnostic(
                ErrorCode::HostBindingParseError,
                errors
                    .iter()
                    .map(|error| error.msg.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
                diag_ctx.file_path,
                Some(binding.decorator_span),
            ));
            continue;
        }
        host.set(key, HostValue::String(host_property_value));
    }

    // `@HostListener('click', ['$event']) onClick(e)` -> `'(click)': 'onClick($event)'`.
    for listener in &dir_data.host_listeners {
        let Some(event_name) = listener.resolved_event_name.get_optional() else {
            continue;
        };
        let Some(method) = listener.method_name.text.as_deref() else {
            continue;
        };
        // A second argument that is not a string array was reported as NG1010.
        let Some(args) = listener.runtime_args() else {
            continue;
        };
        let args = args.join(", ");
        host.set(
            format!("({})", event_name),
            HostValue::String(format!("{}({})", method, args)),
        );
    }
    host
}

/// Upstream `getSafePropertyAccessString`: `accessor.name`, or `accessor['name']` when `name`
/// is not a valid identifier.
fn safe_property_access(accessor: &str, name: &str) -> String {
    let mut chars = name.chars();
    let is_identifier = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    if is_identifier {
        format!("{}.{}", accessor, name)
    } else {
        format!(
            "{}[{}]",
            accessor,
            crate::abstract_emitter::escape_identifier(name, true, false)
        )
    }
}

/// Upstream `parseHostBindings` followed by the special-attribute handling of
/// `createHostBindingsFunction`.
fn parse_host_bindings(host: &HostObject) -> Result<R3HostMetadata, String> {
    let mut input = R3HostMetadata::default();
    let mut style_attr = None;
    let mut class_attr = None;
    let expect_string = |value: &HostValue, what: &str| match value {
        HostValue::String(s) => Ok(s.clone()),
        HostValue::Expression(_) => Err(format!("{} binding must be string", what)),
    };
    for (key, value) in host.keys_in_order() {
        match match_host_key(key) {
            HostKey::Property(name) => {
                input
                    .properties
                    .push((name.to_string(), expect_string(value, "Property")?));
            }
            HostKey::Event(name) => {
                input
                    .listeners
                    .push((name.to_string(), expect_string(value, "Event")?));
            }
            HostKey::Attribute => match key.as_str() {
                "class" => class_attr = Some(expect_string(value, "Class")?),
                "style" => style_attr = Some(expect_string(value, "Style")?),
                _ => {
                    let value = match value {
                        HostValue::String(s) => OutputExpr::single_quote_string(s.clone()),
                        HostValue::Expression(raw) => OutputExpr::wrapped(raw.clone()),
                    };
                    input.attributes.push((key.clone(), value));
                }
            },
        }
    }
    // The binding parser extracts `style` and `class` into separate fields; the pipeline
    // handles them as ordinary attributes (`createHostBindingsFunction`).
    if let Some(style) = style_attr.filter(|s| !s.is_empty()) {
        set_attribute(&mut input.attributes, "style", style);
    }
    if let Some(class) = class_attr.filter(|s| !s.is_empty()) {
        set_attribute(&mut input.attributes, "class", class);
    }
    Ok(input)
}

fn set_attribute(attributes: &mut Vec<(String, OutputExpr)>, name: &str, value: String) {
    let value = OutputExpr::single_quote_string(value);
    match attributes.iter_mut().find(|(k, _)| k == name) {
        Some(entry) => entry.1 = value,
        None => attributes.push((name.to_string(), value)),
    }
}

/// How upstream `parseHostBindings` classifies a `host` key.
enum HostKey<'a> {
    Property(&'a str),
    Event(&'a str),
    Attribute,
}

fn match_host_key(key: &str) -> HostKey<'_> {
    if let Some(name) = key.strip_prefix('(').and_then(|k| k.strip_suffix(')')) {
        return HostKey::Event(name);
    }
    if let Some(name) = key.strip_prefix('[').and_then(|k| k.strip_suffix(']')) {
        return HostKey::Property(name);
    }
    HostKey::Attribute
}

/// Formats the `hostAttrs`, `hostVars` and `hostBindings` fields of a directive definition,
/// printing `@angular/core` references through `core`, the file's alias for it.
pub fn format_host_binding_fields(
    core: &str,
    result: &HostBindingCompilationResult,
) -> Result<String, String> {
    let mut out = String::new();
    if let Some(attrs) = &result.host_attrs {
        out.push_str(&format!(
            "    hostAttrs: {},\n",
            attrs.to_js_single_quotes_with_core(core)
        ));
    }
    if result.host_vars > 0 {
        out.push_str(&format!("    hostVars: {},\n", result.host_vars));
    }
    if let Some(function) = &result.host_bindings_fn {
        let OutputExpr::FunctionExpr { name, .. } = function else {
            return Err("Expected the host bindings function".to_string());
        };
        out.push_str(&format!(
            "    hostBindings: function {}(rf: number, ctx: any): any {{\n{}    }},\n",
            name.as_deref().unwrap_or_default(),
            crate::transform::format_template_statements(core, function)?
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_host_keys_like_host_reg_exp() {
        assert!(matches!(
            match_host_key("[title]"),
            HostKey::Property("title")
        ));
        assert!(matches!(match_host_key("[a]b"), HostKey::Attribute));
        assert!(matches!(
            match_host_key("[class.data-[size='large']:p-8]"),
            HostKey::Property("class.data-[size='large']:p-8")
        ));
        assert!(matches!(match_host_key("(click)"), HostKey::Event("click")));
        assert!(matches!(
            match_host_key("(window:resize)"),
            HostKey::Event("window:resize")
        ));
        assert!(matches!(match_host_key("role"), HostKey::Attribute));
        assert!(matches!(match_host_key("()"), HostKey::Event("")));
    }

    #[test]
    fn host_object_orders_integer_keys_first() {
        let mut host = HostObject::default();
        host.set("b".into(), HostValue::String("1".into()));
        host.set("2".into(), HostValue::String("2".into()));
        host.set("1".into(), HostValue::String("3".into()));
        host.set("b".into(), HostValue::String("4".into()));
        let keys: Vec<&str> = host
            .keys_in_order()
            .iter()
            .map(|(k, _)| k.as_str())
            .collect();
        assert_eq!(keys, vec!["1", "2", "b"]);
    }

    #[test]
    fn quotes_non_identifier_members() {
        assert_eq!(safe_property_access("this", "isActive"), "this.isActive");
        assert_eq!(safe_property_access("this", "is-a"), "this['is-a']");
    }
}
