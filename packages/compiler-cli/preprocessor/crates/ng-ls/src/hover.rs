//! Hover / QuickInfo handler — faithful Rust port of
//! `packages/compiler-cli/preprocessor/language-service/src/hover.ts`.

use std::sync::OnceLock;

use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher};
use ng_template_parser::r3_ast::{Element, Node, Template, TemplateAttr};
use regex::Regex;

use crate::compiler_session::CompilerSession;
use crate::lsp_types::{Hover, MarkupContent, Position};
use crate::quick_info_built_ins::{
    create_dollar_any_quick_info, create_ng_template_quick_info, get_quick_info_for_built_in,
    is_dollar_any, StructuralQuickInfo,
};
use crate::tcb_ast::{build_symbol_for_target, get_tcb_nodes_for_target, DirectiveSymbolInfo, NgSymbol};
use crate::template_target::{
    get_target_at_host_position, get_target_at_position, PathItem, TargetContext,
};
use crate::text::{byte_offset_to_position, byte_span_to_range, is_within};
use crate::tsgo_backend::TsGoBackend;

#[derive(Debug, Clone)]
pub struct HoverResult {
    pub text: String,
    pub span: Option<(usize, usize)>,
}

impl HoverResult {
    pub fn into_lsp(self, file_content: &str) -> Hover {
        Hover {
            contents: serde_json::to_value(MarkupContent::markdown(self.text)).unwrap_or_default(),
            range: self
                .span
                .map(|(s, e)| byte_span_to_range(file_content, s, e)),
        }
    }
}

pub fn get_hover(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
) -> Result<Option<HoverResult>, String> {
    let Some(setup) = session.resolve_setup(file_path, position)? else {
        return Ok(None);
    };
    let Some(parsed_tcb) = session.get_parsed_tcb(&setup.ts_file_path).cloned() else {
        return Ok(None);
    };
    let tcb_fn_idx = parsed_tcb
        .functions
        .iter()
        .position(|f| f.type_check_id == setup.type_check_id);

    let Some(comp) = session.get_component_inspection(&setup.ts_file_path, &setup.class_key)? else {
        return Ok(None);
    };

    let target = if setup.is_host_binding {
        comp.adapted
            .as_ref()
            .and_then(|a| a.host_element.as_ref())
            .and_then(|h| get_target_at_host_position(h, setup.byte_offset))
    } else {
        get_target_at_position(&comp.template_nodes, setup.byte_offset)
    };
    let Some(target) = target else {
        return Ok(None);
    };

    let text_span = target.context.text_span();

    // 1. `$any(...)` built-in check.
    if let TargetContext::RawExpression { node, .. }
    | TargetContext::CallExpressionInArgContext { node } = &target.context
    {
        if is_dollar_any(node) {
            return Ok(Some(HoverResult {
                text: create_dollar_any_quick_info().text,
                span: text_span,
            }));
        }
        if let Some(PathItem::Expr(parent_expr)) = &target.parent {
            if is_dollar_any(parent_expr) {
                return Ok(Some(HoverResult {
                    text: create_dollar_any_quick_info().text,
                    span: text_span,
                }));
            }
        }
    }

    // 2. `@defer` / `@empty` / `track` / trigger built-in checks.
    if let Some(builtin) = create_quick_info_for_built_in(&target.context, setup.byte_offset, &setup.file_content) {
        return Ok(Some(HoverResult {
            text: builtin.text,
            span: text_span,
        }));
    }

    let template_name = target.context.template_name().unwrap_or("").to_string();
    let tpl_src = comp
        .template_source
        .as_deref()
        .unwrap_or(&setup.file_content);

    let selections = get_tcb_nodes_for_target(&parsed_tcb, tcb_fn_idx, &target, tpl_src);
    let is_directive_fallback = selections.first().is_some_and(|(_, _, is_dir)| *is_dir);

    let ng_symbol = comp.adapted.as_ref().and_then(|adapted| {
        let binder = adapted.binder();
        let bound = binder.bind(adapted.target(&comp.template_nodes));
        build_symbol_for_target(&parsed_tcb, tcb_fn_idx, &target, &bound, tpl_src)
    });

    let Some(ng_symbol) = ng_symbol else {
        return Ok(None);
    };

    backend.ensure_document(&setup.tcb_path, &parsed_tcb.code)?;

    enum HoverPlan {
        Literal(StructuralQuickInfo),
        TcbQuery {
            byte_offset: usize,
            template_name: String,
            is_directive: bool,
            override_kind: Option<&'static str>,
        },
    }

    let plan = match &ng_symbol {
        NgSymbol::Variable {
            local_var_location: Some(loc),
            ..
        }
        | NgSymbol::LetDeclaration {
            local_var_location: Some(loc),
            ..
        } => Some(HoverPlan::TcbQuery {
            byte_offset: loc.position_in_file,
            template_name: template_name.clone(),
            is_directive: false,
            override_kind: Some("variable"),
        }),
        NgSymbol::Reference {
            reference_var_location,
            target_location,
        } => reference_var_location
            .as_ref()
            .or(target_location.as_ref())
            .map(|loc| HoverPlan::TcbQuery {
                byte_offset: loc.position_in_file,
                template_name: template_name.clone(),
                is_directive: true,
                override_kind: Some("reference"),
            }),
        NgSymbol::Input { bindings } => bindings.first().map(|b| HoverPlan::TcbQuery {
            byte_offset: b.tcb_location.position_in_file,
            template_name: template_name.clone(),
            is_directive: is_directive_fallback || b.target_directive.is_some(),
            override_kind: Some("property"),
        }),
        NgSymbol::Output { bindings } => bindings.first().map(|b| HoverPlan::TcbQuery {
            byte_offset: b.tcb_location.position_in_file,
            template_name: template_name.clone(),
            is_directive: is_directive_fallback || b.target_directive.is_some(),
            override_kind: Some("event"),
        }),
        NgSymbol::Directive {
            tcb_location,
            is_component,
            ..
        } => Some(HoverPlan::TcbQuery {
            byte_offset: tcb_location.position_in_file,
            template_name: template_name.clone(),
            is_directive: true,
            override_kind: Some(if *is_component { "component" } else { "directive" }),
        }),
        NgSymbol::Expression { tcb_location } => Some(HoverPlan::TcbQuery {
            byte_offset: tcb_location.position_in_file,
            template_name: template_name.clone(),
            is_directive: false,
            override_kind: None,
        }),
        NgSymbol::Template { directives } => {
            if let Some(dir) = directives.first() {
                Some(HoverPlan::TcbQuery {
                    byte_offset: dir.tcb_location.position_in_file,
                    template_name: template_name.clone(),
                    is_directive: true,
                    override_kind: Some(if dir.is_component {
                        "component"
                    } else {
                        "directive"
                    }),
                })
            } else {
                Some(HoverPlan::Literal(create_ng_template_quick_info()))
            }
        }
        NgSymbol::Pipe {
            tcb_location,
            class_tcb_location,
            ..
        } => tcb_location
            .as_ref()
            .or(class_tcb_location.as_ref())
            .map(|loc| HoverPlan::TcbQuery {
                byte_offset: loc.position_in_file,
                template_name: template_name.clone(),
                is_directive: false,
                override_kind: Some("pipe"),
            }),
        NgSymbol::Element {
            tcb_location,
            directives,
        } => {
            if let Some(dir) = directives.first() {
                Some(HoverPlan::TcbQuery {
                    byte_offset: dir.tcb_location.position_in_file,
                    template_name: template_name.clone(),
                    is_directive: true,
                    override_kind: Some(if dir.is_component {
                        "component"
                    } else {
                        "directive"
                    }),
                })
            } else {
                tcb_location.as_ref().map(|loc| HoverPlan::TcbQuery {
                    byte_offset: loc.position_in_file,
                    template_name: template_name.clone(),
                    is_directive: false,
                    override_kind: Some("element"),
                })
            }
        }
        NgSymbol::DomBinding { host_directives } => {
            let matched = match target.parent.as_ref() {
                Some(PathItem::Node(Node::Element(el))) => {
                    get_directive_matches_for_attribute_el(&template_name, el, host_directives)
                }
                Some(PathItem::Node(Node::Template(tpl))) => {
                    get_directive_matches_for_attribute_tpl(&template_name, tpl, host_directives)
                }
                _ => Vec::new(),
            };
            matched.first().map(|d| HoverPlan::TcbQuery {
                byte_offset: d.tcb_location.position_in_file,
                template_name: template_name.clone(),
                is_directive: true,
                override_kind: Some("directive"),
            })
        }
        _ => None,
    };

    let Some(plan) = plan else {
        return Ok(None);
    };

    match plan {
        HoverPlan::Literal(info) => Ok(Some(HoverResult {
            text: info.text,
            span: text_span,
        })),
        HoverPlan::TcbQuery {
            byte_offset,
            template_name,
            is_directive,
            override_kind,
        } => {
            let tcb_pos = byte_offset_to_position(&parsed_tcb.code, byte_offset);
            let mut info = backend.get_quick_info_at_position(&setup.tcb_path, tcb_pos)?;

            // Multi-hop for components & directives: resolve `typeDefinition` on the TCB variable,
            // then query hover on the class declaration itself.
            if matches!(override_kind, Some("component" | "directive")) {
                if let Ok(Some(defs)) =
                    backend.get_type_definition_at_position(&setup.tcb_path, tcb_pos)
                {
                    if let Some(def) = defs.first() {
                        if let Ok(Some(def_info)) =
                            backend.get_quick_info_at_position(&def.uri, def.range.start)
                        {
                            info = Some(def_info);
                        }
                    }
                }
            }

            let Some(info) = info else {
                return Ok(None);
            };
            let cleaned = cleanup_tcb_text(&info.text, &template_name, is_directive, override_kind);
            Ok(Some(HoverResult {
                text: cleaned,
                span: text_span,
            }))
        }
    }
}

/// Strips synthetic TCB prefixes (`i0.`, `_t1.`) and formats QuickInfo into Angular display style.
pub fn cleanup_tcb_text(
    text: &str,
    name: &str,
    is_directive: bool,
    override_kind: Option<&str>,
) -> String {
    static CODE_BLOCK_RE: OnceLock<Regex> = OnceLock::new();
    static IMPORT_PREFIX_RE: OnceLock<Regex> = OnceLock::new();
    static TEMP_DOT_RE: OnceLock<Regex> = OnceLock::new();
    static INTERNAL_VAR_RE: OnceLock<Regex> = OnceLock::new();
    static TEMP_VAR_RE: OnceLock<Regex> = OnceLock::new();
    static PROP_NAME_RE: OnceLock<Regex> = OnceLock::new();

    let code_block_re = CODE_BLOCK_RE
        .get_or_init(|| Regex::new(r"(?s)^```[a-z]*\r?\n(.*?)\r?\n```(.*)$").unwrap());
    let import_prefix_re = IMPORT_PREFIX_RE.get_or_init(|| Regex::new(r"\bi[0-9]+\.").unwrap());
    let temp_dot_re = TEMP_DOT_RE.get_or_init(|| Regex::new(r"_t[0-9]+\.").unwrap());
    let internal_var_re = INTERNAL_VAR_RE
        .get_or_init(|| Regex::new(r"(?:var|let|const)\s+(_t[0-9]+)\s*:\s*([^\n]+)").unwrap());
    let temp_var_re = TEMP_VAR_RE.get_or_init(|| Regex::new(r"_t[0-9]+").unwrap());
    let prop_name_re = PROP_NAME_RE.get_or_init(|| Regex::new(r"\.([a-zA-Z0-9_]+)").unwrap());

    let has_backticks = text.starts_with("```");
    let (mut code, doc) = if let Some(caps) = code_block_re.captures(text) {
        (caps[1].to_string(), caps[2].to_string())
    } else if has_backticks {
        let stripped = text
            .trim_start_matches("```")
            .trim_start_matches(|c: char| c.is_ascii_lowercase())
            .trim_start()
            .trim_end_matches("```")
            .trim_end()
            .to_string();
        (stripped, String::new())
    } else {
        (text.to_string(), String::new())
    };

    code = import_prefix_re.replace_all(&code, "").into_owned();
    code = temp_dot_re.replace_all(&code, "").into_owned();

    if let Some(caps) = internal_var_re.captures(&code) {
        let match_full = caps[0].to_string();
        let match_type = caps[2].to_string();
        let search_name = prop_name_re
            .captures(name)
            .map(|c| c[1].to_string())
            .unwrap_or_else(|| name.to_string());

        let replacement = if is_directive
            && !matches!(override_kind, Some("property" | "event"))
            && match_type
                .to_lowercase()
                .contains(&search_name.to_lowercase())
        {
            format!("(directive) {match_type}")
        } else {
            let display_kind = override_kind.unwrap_or(if is_directive {
                "directive"
            } else {
                "variable"
            });
            let formatted = match display_kind {
                "property" => format!("{match_type}.{name}"),
                "event" => format!("{match_type}.{name}: EventEmitter"),
                _ => format!("{name}: {match_type}"),
            };
            format!("({display_kind}) {formatted}")
        };
        code = code.replacen(&match_full, &replacement, 1);
    } else {
        code = temp_var_re.replace_all(&code, name).into_owned();
    }

    if let Some(rest) = code.strip_prefix("class ") {
        let display_kind = override_kind.unwrap_or(if is_directive {
            "directive"
        } else {
            "variable"
        });
        if display_kind == "event" {
            code = format!("({display_kind}) {rest}.{name}: EventEmitter");
        } else {
            code = format!("({display_kind}) {rest}");
        }
    }

    if has_backticks {
        format!("```tsx\n{code}\n```{doc}")
    } else {
        format!("{code}{doc}")
    }
}

fn create_quick_info_for_built_in(
    ctx: &TargetContext<'_>,
    offset: usize,
    file_content: &str,
) -> Option<StructuralQuickInfo> {
    let TargetContext::RawTemplateNode { node } = ctx else {
        return None;
    };
    let part_span = match node {
        PathItem::DeferredTrigger(trigger) => {
            let base = trigger.base();
            if let Some(ps) = &base.prefetch_span {
                if is_within(offset, ps.start.offset, ps.end.offset) {
                    Some((ps.start.offset, ps.end.offset))
                } else {
                    None
                }
            } else {
                None
            }
            .or_else(|| {
                base.hydrate_span.as_ref().and_then(|hs| {
                    is_within(offset, hs.start.offset, hs.end.offset)
                        .then_some((hs.start.offset, hs.end.offset))
                })
            })
            .or_else(|| {
                base.when_or_on_source_span.as_ref().and_then(|ws| {
                    is_within(offset, ws.start.offset, ws.end.offset)
                        .then_some((ws.start.offset, ws.end.offset))
                })
            })
            .or_else(|| {
                base.name_span.as_ref().and_then(|ns| {
                    is_within(offset, ns.start.offset, ns.end.offset)
                        .then_some((ns.start.offset, ns.end.offset))
                })
            })
        }
        PathItem::Node(Node::DeferredBlock(b)) => Some((b.name_span.start.offset, b.name_span.end.offset)),
        PathItem::DeferredPlaceholder(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
        PathItem::DeferredLoading(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
        PathItem::DeferredError(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
        PathItem::ForLoopEmpty(b) => is_within(offset, b.name_span.start.offset, b.name_span.end.offset)
            .then_some((b.name_span.start.offset, b.name_span.end.offset)),
        PathItem::Node(Node::ForLoopBlock(b)) => b.track_keyword_span.as_ref().and_then(|ts| {
            is_within(offset, ts.start.offset, ts.end.offset)
                .then_some((ts.start.offset, ts.end.offset))
        }),
        _ => None,
    }?;

    let slice = file_content.get(part_span.0..part_span.1)?.trim();
    get_quick_info_for_built_in(slice)
}

/// Finds directives on `el` that match ONLY when attribute `attr_name` is present.
pub fn get_directive_matches_for_attribute_el<'a>(
    attr_name: &str,
    el: &Element,
    directives: &'a [DirectiveSymbolInfo],
) -> Vec<&'a DirectiveSymbolInfo> {
    let mut attrs: Vec<(String, String)> = Vec::new();
    for a in &el.attributes {
        attrs.push((a.name.clone(), format_text_attr_selector(&a.name, &a.value, a.value_span.is_some())));
    }
    for i in &el.inputs {
        attrs.push((i.name.clone(), format!("[{}]", i.name.replace('$', "\\$"))));
    }
    for o in &el.outputs {
        attrs.push((o.name.clone(), format!("[{}]", o.name.replace('$', "\\$"))));
    }
    diff_directive_matches(&el.name, attr_name, &attrs, directives)
}

pub fn get_directive_matches_for_attribute_tpl<'a>(
    attr_name: &str,
    tpl: &Template,
    directives: &'a [DirectiveSymbolInfo],
) -> Vec<&'a DirectiveSymbolInfo> {
    let mut attrs: Vec<(String, String)> = Vec::new();
    for a in &tpl.attributes {
        attrs.push((a.name.clone(), format_text_attr_selector(&a.name, &a.value, a.value_span.is_some())));
    }
    for i in &tpl.inputs {
        attrs.push((i.name.clone(), format!("[{}]", i.name.replace('$', "\\$"))));
    }
    for o in &tpl.outputs {
        attrs.push((o.name.clone(), format!("[{}]", o.name.replace('$', "\\$"))));
    }
    for ta in &tpl.template_attrs {
        match ta {
            TemplateAttr::Text(a) => attrs.push((
                a.name.clone(),
                format_text_attr_selector(&a.name, &a.value, a.value_span.is_some()),
            )),
            TemplateAttr::Bound(b) => {
                attrs.push((b.name.clone(), format!("[{}]", b.name.replace('$', "\\$"))));
            }
        }
    }
    let tag = tpl.tag_name.as_deref().unwrap_or("ng-template");
    diff_directive_matches(tag, attr_name, &attrs, directives)
}

fn format_text_attr_selector(name: &str, value: &str, has_value: bool) -> String {
    let s = if has_value {
        format!("[{name}={value}]")
    } else {
        format!("[{name}]")
    };
    s.replace('$', "\\$")
}

fn diff_directive_matches<'a>(
    tag: &str,
    attr_name: &str,
    attrs: &[(String, String)],
    directives: &'a [DirectiveSymbolInfo],
) -> Vec<&'a DirectiveSymbolInfo> {
    let with_attr: String = std::iter::once(tag)
        .chain(attrs.iter().map(|(_, s)| s.as_str()))
        .collect();
    let without_attr: String = std::iter::once(tag)
        .chain(
            attrs
                .iter()
                .filter(|(n, _)| n != attr_name)
                .map(|(_, s)| s.as_str()),
        )
        .collect();

    let matches_selector = |dir: &DirectiveSymbolInfo, target_sel: &str| -> bool {
        let Some(dir_sel) = dir.selector.as_deref() else {
            return false;
        };
        let Ok(target_parsed) = CssSelector::parse(target_sel) else {
            return false;
        };
        let Ok(dir_parsed) = CssSelector::parse(dir_sel) else {
            return false;
        };
        let mut matcher = SelectorMatcher::<()>::new();
        matcher.add_selectables(&dir_parsed, ());
        target_parsed.iter().any(|s| matcher.match_selector(s, None))
    };

    directives
        .iter()
        .filter(|d| matches_selector(d, &with_attr) && !matches_selector(d, &without_attr))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_up_tcb_hover_text() {
        let raw = "```typescript\nvar _t1: i0.MyDirective\n```\nDocs";
        assert_eq!(
            cleanup_tcb_text(raw, "myDirective", true, Some("directive")),
            "```tsx\n(directive) MyDirective\n```\nDocs"
        );

        let raw_cls = "```typescript\nclass AppComponent\n```";
        assert_eq!(
            cleanup_tcb_text(raw_cls, "app-root", true, Some("component")),
            "```tsx\n(component) AppComponent\n```"
        );
    }
}
