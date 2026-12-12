//! Template completions handler — faithful Rust port of
//! `packages/compiler-cli/preprocessor/language-service/src/completions.ts`.
//!
//! Handles:
//! - Pure-Rust completions: HTML/component tags, directive attributes/inputs/outputs/two-way/
//!   structural directives, DOM attributes & events, `@if`/`@else`/`@for`/`@switch`/`@defer`/
//!   `@let` control-flow blocks & `@defer` triggers, pipes, and local template entities.
//! - TS7-backed expression completions (`ctx.<cursor>`, `user.<cursor>`, pipe arguments, event
//!   handlers) with synthetic TCB identifier filtering and `completionItem/resolve`.

use std::collections::HashSet;

use ng_template_parser::directive_matching::CssSelector;
use ng_template_parser::expression_parser::ast::AST;
use ng_template_parser::r3_ast::Node;
use ng_template_parser::render3::view::t2_api::{BoundTarget, DirectiveOwner};
use ng_typecheck::api::TcbDirectiveMetadata;

use crate::attribute_completions::{
    build_attribute_completion_table, collect_element_attrs, collect_template_attrs,
    render_attribute_completions, AttributeCompletionMode,
};
use crate::compiler_session::CompilerSession;
use crate::lsp_types::{
    completion_item_kind, insert_text_format, CompletionItem, CompletionList, Position, TextEdit,
};
use crate::tcb_ast::{NodeFilter, ParsedTcb};
use crate::template_target::{
    expr_source_span, get_target_at_host_position, get_target_at_position, PathItem, TargetContext,
};
use crate::text::{byte_offset_to_position, byte_span_to_range, utf8_to_utf16_offset};
use crate::tsgo_backend::TsGoBackend;

pub fn get_completions_at_position(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
) -> Result<Option<CompletionList>, String> {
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

    let directives_in_scope: &[TcbDirectiveMetadata] = comp
        .adapted
        .as_ref()
        .map(|a| a.directives.as_slice())
        .unwrap_or(&[]);

    // Handle bare `@` control-flow block completion even if outside a node or in Text/UnknownBlock.
    if is_at_block_trigger(&setup.file_content, setup.byte_offset) {
        let items = build_control_flow_block_completions(&setup.file_content, setup.byte_offset);
        return Ok(Some(CompletionList {
            is_incomplete: false,
            items,
        }));
    }

    let Some(target) = target else {
        return Ok(None);
    };

    let tpl_src = comp
        .template_source
        .as_deref()
        .unwrap_or(&setup.file_content);

    match &target.context {
        TargetContext::ElementInTagContext { element } => {
            let items = build_element_tag_completions(
                directives_in_scope,
                &setup.file_content,
                element.source_span.start.offset + 1,
                element.source_span.start.offset + 1 + element.name.len(),
            );
            Ok(Some(CompletionList {
                is_incomplete: false,
                items,
            }))
        }
        TargetContext::ElementInBodyContext { element } => {
            let (present_attrs, present_sel) = collect_element_attrs(element);
            let matched: Vec<TcbDirectiveMetadata> = comp
                .adapted
                .as_ref()
                .map(|adapted| {
                    let binder = adapted.binder();
                    let bound = binder.bind(adapted.target(&comp.template_nodes));
                    bound
                        .get_directives_of_node(DirectiveOwner::Element(element))
                        .unwrap_or_default()
                        .into_iter()
                        .map(|d| (*d).clone())
                        .collect()
                })
                .unwrap_or_default();
            let matched_refs: Vec<&TcbDirectiveMetadata> = matched.iter().collect();
            let table = build_attribute_completion_table(
                &element.name,
                &present_attrs,
                &present_sel,
                directives_in_scope,
                &matched_refs,
                true,
            );
            let items = render_attribute_completions(&table, AttributeCompletionMode::All, None);
            Ok(Some(CompletionList {
                is_incomplete: false,
                items,
            }))
        }
        TargetContext::AttributeInKeyContext { .. }
        | TargetContext::TwoWayBindingContext { .. } => {
            let (mode, rep_span) = match &target.context {
                TargetContext::TwoWayBindingContext { input, .. } => (
                    AttributeCompletionMode::TwoWayBindingOnly,
                    Some((input.key_span.start.offset, input.key_span.end.offset)),
                ),
                TargetContext::AttributeInKeyContext { node } => match node {
                    PathItem::BoundAttribute(a) => (
                        AttributeCompletionMode::PropertyBindingOnly,
                        Some((a.key_span.start.offset, a.key_span.end.offset)),
                    ),
                    PathItem::BoundEvent(e) => (
                        AttributeCompletionMode::EventBindingOnly,
                        Some((e.key_span.start.offset, e.key_span.end.offset)),
                    ),
                    PathItem::TextAttribute(a) => {
                        let raw_prefix = setup
                            .file_content
                            .get(a.source_span.start.offset..setup.byte_offset)
                            .unwrap_or("");
                        let mode = if raw_prefix.starts_with('*') {
                            AttributeCompletionMode::StructuralOnly
                        } else {
                            AttributeCompletionMode::All
                        };
                        let sp = a.key_span.as_ref().unwrap_or(&a.source_span);
                        (mode, Some((sp.start.offset, sp.end.offset)))
                    }
                    _ => (AttributeCompletionMode::All, None),
                },
                _ => (AttributeCompletionMode::All, None),
            };

            let replacement_range =
                rep_span.map(|(s, e)| byte_span_to_range(&setup.file_content, s, e));

            let (el_name, present_attrs, present_sel, matched): (&str, HashSet<String>, String, Vec<TcbDirectiveMetadata>) = match target.parent.as_ref() {
                Some(PathItem::Node(Node::Element(el))) => {
                    let (pa, ps) = collect_element_attrs(el);
                    let m = comp
                        .adapted
                        .as_ref()
                        .map(|adapted| {
                            let binder = adapted.binder();
                            let bound = binder.bind(adapted.target(&comp.template_nodes));
                            bound
                                .get_directives_of_node(DirectiveOwner::Element(el))
                                .unwrap_or_default()
                                .into_iter()
                                .map(|d| (*d).clone())
                                .collect::<Vec<TcbDirectiveMetadata>>()
                        })
                        .unwrap_or_default();
                    (el.name.as_str(), pa, ps, m)
                }
                Some(PathItem::Node(Node::Template(tpl))) => {
                    let (pa, ps) = collect_template_attrs(tpl);
                    let m = comp
                        .adapted
                        .as_ref()
                        .map(|adapted| {
                            let binder = adapted.binder();
                            let bound = binder.bind(adapted.target(&comp.template_nodes));
                            bound
                                .get_directives_of_node(DirectiveOwner::Template(tpl))
                                .unwrap_or_default()
                                .into_iter()
                                .map(|d| (*d).clone())
                                .collect::<Vec<TcbDirectiveMetadata>>()
                        })
                        .unwrap_or_default();
                    (
                        tpl.tag_name.as_deref().unwrap_or("ng-template"),
                        pa,
                        ps,
                        m,
                    )
                }
                _ => return Ok(None),
            };

            let matched_refs: Vec<&TcbDirectiveMetadata> = matched.iter().collect();
            let table = build_attribute_completion_table(
                el_name,
                &present_attrs,
                &present_sel,
                directives_in_scope,
                &matched_refs,
                true,
            );
            let items = render_attribute_completions(&table, mode, replacement_range);
            Ok(Some(CompletionList {
                is_incomplete: false,
                items,
            }))
        }
        TargetContext::RawExpression { node, .. }
        | TargetContext::CallExpressionInArgContext { node } => {
            // Pipe name completions (`{{ val | <cursor> }}`).
            if let AST::BindingPipe(pipe) = node {
                if setup.byte_offset >= pipe.name_span.start
                    && setup.byte_offset <= pipe.name_span.end
                {
                    let range = byte_span_to_range(
                        &setup.file_content,
                        pipe.name_span.start,
                        pipe.name_span.end,
                    );
                    let items: Vec<CompletionItem> = comp
                        .pipes
                        .iter()
                        .map(|(pipe_name, pipe_meta)| CompletionItem {
                            label: pipe_name.clone(),
                            kind: Some(completion_item_kind::FUNCTION),
                            detail: Some(format!("(pipe) {}", pipe_meta.class_name)),
                            sort_text: Some(format!("!0_{pipe_name}")),
                            text_edit: Some(TextEdit {
                                range,
                                new_text: pipe_name.clone(),
                            }),
                            ..Default::default()
                        })
                        .collect();
                    return Ok(Some(CompletionList {
                        is_incomplete: false,
                        items,
                    }));
                }
            }

            // Expression completions via TS7 over the TCB.
            let mut items = get_expression_completions(
                &parsed_tcb,
                tcb_fn_idx,
                node,
                setup.byte_offset,
                tpl_src,
                &setup.tcb_path,
                backend,
            )?;

            // When completing a top-level identifier (ImplicitReceiver or EmptyExpr), also add
            // local template variables, `#ref`s, and `@let` declarations in scope.
            let is_top_level = match node {
                AST::EmptyExpr(_) | AST::Interpolation(_) => true,
                AST::PropertyRead(p) => matches!(p.receiver.as_ref(), AST::ImplicitReceiver(_)),
                _ => false,
            };
            if is_top_level {
                let mut seen: HashSet<String> = items.iter().map(|i| i.label.clone()).collect();
                for local in collect_local_template_entities(&comp.template_nodes) {
                    if seen.insert(local.0.clone()) {
                        items.push(CompletionItem {
                            label: local.0.clone(),
                            kind: Some(local.1),
                            sort_text: Some(format!("!0_{}", local.0)),
                            ..Default::default()
                        });
                    }
                }
            }

            Ok(Some(CompletionList {
                is_incomplete: false,
                items,
            }))
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Node(Node::UnknownBlock(_)),
        } => {
            let items = build_control_flow_block_completions(&setup.file_content, setup.byte_offset);
            Ok(Some(CompletionList {
                is_incomplete: false,
                items,
            }))
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Node(Node::DeferredBlock(_)) | PathItem::DeferredTrigger(_),
        } => {
            let items = build_defer_trigger_completions();
            Ok(Some(CompletionList {
                is_incomplete: false,
                items,
            }))
        }
        TargetContext::RawTemplateNode {
            node: PathItem::Node(Node::Text(_)),
        } => {
            // Inside `<tag` partial open tag: offer component/HTML tag completions.
            let before = setup.file_content.get(..setup.byte_offset).unwrap_or("");
            if let Some(lt) = before.rfind('<') {
                let after_lt = &before[lt + 1..];
                if !after_lt.contains('>') && !after_lt.contains(char::is_whitespace) {
                    let items = build_element_tag_completions(
                        directives_in_scope,
                        &setup.file_content,
                        lt + 1,
                        setup.byte_offset,
                    );
                    return Ok(Some(CompletionList {
                        is_incomplete: false,
                        items,
                    }));
                }
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}

pub fn resolve_completion_item(
    backend: &dyn TsGoBackend,
    item: &CompletionItem,
) -> Result<Option<CompletionItem>, String> {
    backend.resolve_completion_item(item)
}

fn get_expression_completions(
    parsed_tcb: &ParsedTcb,
    tcb_fn_idx: Option<usize>,
    expr: &AST,
    cursor_byte_offset: usize,
    tpl_src: &str,
    tcb_path: &str,
    backend: &dyn TsGoBackend,
) -> Result<Vec<CompletionItem>, String> {
    backend.ensure_document(tcb_path, &parsed_tcb.code)?;

    let to_utf16 = |s: usize, e: usize| {
        (
            utf8_to_utf16_offset(tpl_src, s),
            utf8_to_utf16_offset(tpl_src, e),
        )
    };

    // Determine exact TCB offset where TS7 should compute completions.
    let tcb_offset = match expr {
        AST::EmptyExpr(_) | AST::Interpolation(_) => {
            parsed_tcb.find_component_completion_offset(tcb_fn_idx)
        }
        AST::PropertyRead(p) if matches!(p.receiver.as_ref(), AST::ImplicitReceiver(_)) => {
            let sp = to_utf16(p.name_span.start, p.name_span.end);
            parsed_tcb
                .find_first_matching_node(
                    tcb_fn_idx,
                    Some(sp),
                    NodeFilter::IdentifierOrStringLiteral,
                    None,
                )
                .map(|n| n.start + cursor_byte_offset.saturating_sub(p.name_span.start).min(n.end - n.start))
                .or_else(|| parsed_tcb.find_component_completion_offset(tcb_fn_idx))
        }
        AST::PropertyRead(p) => {
            let sp = to_utf16(p.name_span.start, p.name_span.end);
            parsed_tcb
                .find_first_matching_node(
                    tcb_fn_idx,
                    Some(sp),
                    NodeFilter::IdentifierOrStringLiteral,
                    None,
                )
                .map(|n| n.start + cursor_byte_offset.saturating_sub(p.name_span.start).min(n.end - n.start))
                .or_else(|| {
                    let full = to_utf16(p.source_span.start, p.source_span.end);
                    parsed_tcb
                        .find_first_matching_node(tcb_fn_idx, Some(full), NodeFilter::Any, None)
                        .map(|n| n.end)
                })
        }
        AST::SafePropertyRead(p) => {
            let sp = to_utf16(p.name_span.start, p.name_span.end);
            parsed_tcb
                .find_first_matching_node(
                    tcb_fn_idx,
                    Some(sp),
                    NodeFilter::IdentifierOrStringLiteral,
                    None,
                )
                .map(|n| n.start + cursor_byte_offset.saturating_sub(p.name_span.start).min(n.end - n.start))
        }
        other => {
            let sp = expr_source_span(other);
            let utf16 = to_utf16(sp.start, sp.end);
            parsed_tcb
                .find_first_matching_node(tcb_fn_idx, Some(utf16), NodeFilter::Any, None)
                .map(|n| n.end)
        }
    };

    let Some(tcb_offset) = tcb_offset else {
        return Ok(Vec::new());
    };

    let tcb_pos = byte_offset_to_position(&parsed_tcb.code, tcb_offset);
    let Some(list) = backend.get_completions_at_position(tcb_path, tcb_pos)? else {
        return Ok(Vec::new());
    };

    // Filter out synthetic TCB variables (`_t1`, `_tcb1`, `i0`, `ctx`) so users never see internal
    // codegen identifiers.
    let items = list
        .items
        .into_iter()
        .filter(|item| !is_synthetic_tcb_identifier(&item.label))
        .map(|mut item| {
            // Strip TCB textEdit ranges since they reference `.ngtypecheck.ts` coordinates, not
            // template coordinates.
            item.text_edit = None;
            item
        })
        .collect();

    Ok(items)
}

fn is_synthetic_tcb_identifier(label: &str) -> bool {
    if label == "ctx" || label.starts_with("_tcb") {
        return true;
    }
    if let Some(rest) = label.strip_prefix("_t") {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            return true;
        }
    }
    if let Some(rest) = label.strip_prefix('i') {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            return true;
        }
    }
    false
}

fn build_element_tag_completions(
    directives: &[TcbDirectiveMetadata],
    content: &str,
    tag_start: usize,
    tag_end: usize,
) -> Vec<CompletionItem> {
    let range = byte_span_to_range(content, tag_start, tag_end);
    let mut seen = HashSet::new();
    let mut items = Vec::new();

    for dir in directives {
        let Some(sel_str) = dir.selector.as_deref() else {
            continue;
        };
        let Ok(selectors) = CssSelector::parse(sel_str) else {
            continue;
        };
        for sel in selectors {
            if let Some(el_name) = sel.element {
                if seen.insert(el_name.clone()) {
                    items.push(CompletionItem {
                        label: el_name.clone(),
                        kind: Some(completion_item_kind::CLASS),
                        detail: Some(format!(
                            "({}) {}",
                            if dir.is_component { "component" } else { "directive" },
                            dir.name
                        )),
                        sort_text: Some(format!("!0_{el_name}")),
                        text_edit: Some(TextEdit {
                            range,
                            new_text: el_name,
                        }),
                        ..Default::default()
                    });
                }
            }
        }
    }

    // Standard Angular virtual elements.
    for ng_tag in ["ng-container", "ng-template", "ng-content"] {
        if seen.insert(ng_tag.to_string()) {
            items.push(CompletionItem {
                label: ng_tag.to_string(),
                kind: Some(completion_item_kind::KEYWORD),
                sort_text: Some(format!("\"0_{ng_tag}")),
                text_edit: Some(TextEdit {
                    range,
                    new_text: ng_tag.to_string(),
                }),
                ..Default::default()
            });
        }
    }

    items
}

fn is_at_block_trigger(content: &str, byte_offset: usize) -> bool {
    let before = content.get(..byte_offset).unwrap_or("");
    let trimmed = before.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
    trimmed.ends_with('@')
}

fn build_control_flow_block_completions(content: &str, byte_offset: usize) -> Vec<CompletionItem> {
    let before = content.get(..byte_offset).unwrap_or("");
    let prefix_start = before
        .rfind('@')
        .map(|i| i + 1)
        .unwrap_or(byte_offset);
    let range = byte_span_to_range(content, prefix_start, byte_offset);

    let blocks: &[(&str, &str)] = &[
        ("if", "if ($1) {$2}"),
        ("else", "else {$1}"),
        ("else if", "else if ($1) {$2}"),
        ("for", "for (${1:item} of ${2:items}; track ${3:\\$index}) {$4}"),
        ("empty", "empty {$1}"),
        ("switch", "switch ($1) {$2}"),
        ("case", "case ($1) {$2}"),
        ("default", "default {$1}"),
        ("defer", "defer {$1}"),
        ("placeholder", "placeholder {$1}"),
        ("loading", "loading {$1}"),
        ("error", "error {$1}"),
        ("let", "let $1 = $2;"),
    ];

    blocks
        .iter()
        .map(|(label, snippet)| CompletionItem {
            label: (*label).to_string(),
            kind: Some(completion_item_kind::KEYWORD),
            insert_text_format: Some(insert_text_format::SNIPPET),
            text_edit: Some(TextEdit {
                range,
                new_text: (*snippet).to_string(),
            }),
            ..Default::default()
        })
        .collect()
}

fn build_defer_trigger_completions() -> Vec<CompletionItem> {
    let triggers = [
        "on idle",
        "on viewport",
        "on interaction",
        "on hover",
        "on immediate",
        "on timer($1)",
        "when $1",
        "prefetch on idle",
        "prefetch when $1",
        "hydrate on idle",
        "hydrate on viewport",
        "hydrate on interaction",
        "hydrate on hover",
        "hydrate on immediate",
        "hydrate never",
    ];
    triggers
        .iter()
        .map(|t| CompletionItem {
            label: t.replace("($1)", "").replace(" $1", ""),
            kind: Some(completion_item_kind::KEYWORD),
            insert_text: Some((*t).to_string()),
            insert_text_format: Some(if t.contains("$1") {
                insert_text_format::SNIPPET
            } else {
                insert_text_format::PLAIN_TEXT
            }),
            ..Default::default()
        })
        .collect()
}

fn collect_local_template_entities(nodes: &[Node]) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::LetDeclaration(l) => {
                out.push((l.name.clone(), completion_item_kind::VARIABLE));
            }
            Node::Element(el) => {
                for r in &el.references {
                    out.push((r.name.clone(), completion_item_kind::REFERENCE));
                }
                out.extend(collect_local_template_entities(&el.children));
            }
            Node::Template(tpl) => {
                for v in &tpl.variables {
                    out.push((v.name.clone(), completion_item_kind::VARIABLE));
                }
                for r in &tpl.references {
                    out.push((r.name.clone(), completion_item_kind::REFERENCE));
                }
                out.extend(collect_local_template_entities(&tpl.children));
            }
            Node::ForLoopBlock(fl) => {
                out.push((fl.item.name.clone(), completion_item_kind::VARIABLE));
                for v in &fl.context_variables {
                    out.push((v.name.clone(), completion_item_kind::VARIABLE));
                }
                out.extend(collect_local_template_entities(&fl.children));
                if let Some(e) = &fl.empty {
                    out.extend(collect_local_template_entities(&e.children));
                }
            }
            Node::IfBlock(ifb) => {
                for br in &ifb.branches {
                    if let Some(a) = &br.expression_alias {
                        out.push((a.name.clone(), completion_item_kind::VARIABLE));
                    }
                    out.extend(collect_local_template_entities(&br.children));
                }
            }
            Node::SwitchBlock(sw) => {
                for g in &sw.groups {
                    out.extend(collect_local_template_entities(&g.children));
                }
            }
            Node::DeferredBlock(d) => {
                out.extend(collect_local_template_entities(&d.children));
                if let Some(p) = &d.placeholder {
                    out.extend(collect_local_template_entities(&p.children));
                }
                if let Some(l) = &d.loading {
                    out.extend(collect_local_template_entities(&l.children));
                }
                if let Some(e) = &d.error {
                    out.extend(collect_local_template_entities(&e.children));
                }
            }
            _ => {}
        }
    }
    out
}
