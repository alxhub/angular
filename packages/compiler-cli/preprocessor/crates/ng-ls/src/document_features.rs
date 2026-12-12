//! Pure-Rust, zero-TS7 document navigation features over `ng-template-parser::r3_ast::Node`:
//! - `textDocument/documentSymbol`
//! - `textDocument/foldingRange`
//! - `textDocument/selectionRange`
//! - `textDocument/linkedEditingRange`

use ng_template_parser::r3_ast::Node;

use crate::compiler_session::CompilerSession;
use crate::lsp_types::{
    symbol_kind, DocumentSymbol, FoldingRange, LinkedEditingRanges, Position, SelectionRange,
};
use crate::template_target::get_span_including_end_tag;
use crate::text::{
    byte_offset_to_position, byte_span_to_range, canonicalize_path, is_within,
    position_to_byte_offset,
};

fn get_template_nodes_for_file(
    session: &mut CompilerSession,
    file_path: &str,
) -> Result<Option<(String, Vec<Node>)>, String> {
    session.ensure_ready()?;
    let norm = canonicalize_path(file_path);
    let Ok(content) = session.get_file_content(&norm) else {
        return Ok(None);
    };

    if norm.ends_with(".html") {
        let Some(owner) = session.get_ts_file_for_template(&norm) else {
            return Ok(None);
        };
        let Some(comp) = session.get_component_inspection(&owner.ts_file_path, &owner.class_key)?
        else {
            return Ok(None);
        };
        return Ok(Some((content, comp.template_nodes.clone())));
    }

    let Some(insp) = session.get_inspection(&norm)? else {
        return Ok(None);
    };
    let mut all_nodes = Vec::new();
    for comp in &insp.components {
        if comp.template_url_path.is_none() && comp.template_source.is_none() {
            all_nodes.extend(comp.template_nodes.iter().cloned());
        }
    }
    Ok((!all_nodes.is_empty()).then_some((content, all_nodes)))
}

/// Pure-Rust `textDocument/documentSymbol` for Angular templates (elements, control-flow blocks,
/// `@let` declarations, `<ng-template>`).
pub fn get_document_symbols(
    session: &mut CompilerSession,
    file_path: &str,
) -> Result<Vec<DocumentSymbol>, String> {
    let Some((content, nodes)) = get_template_nodes_for_file(session, file_path)? else {
        return Ok(Vec::new());
    };
    Ok(collect_symbols(&nodes, &content))
}

fn collect_symbols(nodes: &[Node], content: &str) -> Vec<DocumentSymbol> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Element(el) => {
                let (s, e) = get_span_including_end_tag(node);
                let sel_s = el.source_span.start.offset;
                let sel_e = (sel_s + 1 + el.name.len()).min(el.source_span.end.offset);
                let children = collect_symbols(&el.children, content);
                out.push(DocumentSymbol {
                    name: format!("<{}>", el.name),
                    detail: None,
                    kind: symbol_kind::STRUCT,
                    range: byte_span_to_range(content, s, e),
                    selection_range: byte_span_to_range(content, sel_s, sel_e),
                    children: (!children.is_empty()).then_some(children),
                });
            }
            Node::Template(tpl) => {
                let (s, e) = get_span_including_end_tag(node);
                let name = tpl
                    .tag_name
                    .as_deref()
                    .map(|t| format!("<{t}>"))
                    .unwrap_or_else(|| "<ng-template>".to_string());
                let children = collect_symbols(&tpl.children, content);
                out.push(DocumentSymbol {
                    name,
                    detail: None,
                    kind: symbol_kind::STRUCT,
                    range: byte_span_to_range(content, s, e),
                    selection_range: byte_span_to_range(
                        content,
                        tpl.source_span.start.offset,
                        tpl.source_span.end.offset,
                    ),
                    children: (!children.is_empty()).then_some(children),
                });
            }
            Node::IfBlock(b) => {
                let mut children = Vec::new();
                for br in &b.branches {
                    let br_children = collect_symbols(&br.children, content);
                    let br_name = content
                        .get(br.name_span.start.offset..br.name_span.end.offset)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(if br.expression.is_some() { "@if" } else { "@else" })
                        .to_string();
                    children.push(DocumentSymbol {
                        name: br_name,
                        detail: None,
                        kind: symbol_kind::KEY,
                        range: byte_span_to_range(
                            content,
                            br.source_span.start.offset,
                            br.source_span.end.offset,
                        ),
                        selection_range: byte_span_to_range(
                            content,
                            br.name_span.start.offset,
                            br.name_span.end.offset,
                        ),
                        children: (!br_children.is_empty()).then_some(br_children),
                    });
                }
                out.push(DocumentSymbol {
                    name: "@if".to_string(),
                    detail: None,
                    kind: symbol_kind::KEY,
                    range: byte_span_to_range(
                        content,
                        b.source_span.start.offset,
                        b.source_span.end.offset,
                    ),
                    selection_range: byte_span_to_range(
                        content,
                        b.name_span.start.offset,
                        b.name_span.end.offset,
                    ),
                    children: (!children.is_empty()).then_some(children),
                });
            }
            Node::ForLoopBlock(b) => {
                let mut children = collect_symbols(&b.children, content);
                if let Some(empty) = &b.empty {
                    let ec = collect_symbols(&empty.children, content);
                    children.push(DocumentSymbol {
                        name: "@empty".to_string(),
                        detail: None,
                        kind: symbol_kind::KEY,
                        range: byte_span_to_range(
                            content,
                            empty.source_span.start.offset,
                            empty.source_span.end.offset,
                        ),
                        selection_range: byte_span_to_range(
                            content,
                            empty.name_span.start.offset,
                            empty.name_span.end.offset,
                        ),
                        children: (!ec.is_empty()).then_some(ec),
                    });
                }
                out.push(DocumentSymbol {
                    name: format!("@for ({})", b.item.name),
                    detail: None,
                    kind: symbol_kind::KEY,
                    range: byte_span_to_range(
                        content,
                        b.source_span.start.offset,
                        b.source_span.end.offset,
                    ),
                    selection_range: byte_span_to_range(
                        content,
                        b.name_span.start.offset,
                        b.name_span.end.offset,
                    ),
                    children: (!children.is_empty()).then_some(children),
                });
            }
            Node::SwitchBlock(b) => {
                let mut children = Vec::new();
                for g in &b.groups {
                    children.extend(collect_symbols(&g.children, content));
                }
                out.push(DocumentSymbol {
                    name: "@switch".to_string(),
                    detail: None,
                    kind: symbol_kind::KEY,
                    range: byte_span_to_range(
                        content,
                        b.source_span.start.offset,
                        b.source_span.end.offset,
                    ),
                    selection_range: byte_span_to_range(
                        content,
                        b.name_span.start.offset,
                        b.name_span.end.offset,
                    ),
                    children: (!children.is_empty()).then_some(children),
                });
            }
            Node::DeferredBlock(b) => {
                let children = collect_symbols(&b.children, content);
                out.push(DocumentSymbol {
                    name: "@defer".to_string(),
                    detail: None,
                    kind: symbol_kind::KEY,
                    range: byte_span_to_range(
                        content,
                        b.source_span.start.offset,
                        b.source_span.end.offset,
                    ),
                    selection_range: byte_span_to_range(
                        content,
                        b.name_span.start.offset,
                        b.name_span.end.offset,
                    ),
                    children: (!children.is_empty()).then_some(children),
                });
            }
            Node::LetDeclaration(l) => {
                out.push(DocumentSymbol {
                    name: format!("@let {}", l.name),
                    detail: None,
                    kind: symbol_kind::VARIABLE,
                    range: byte_span_to_range(
                        content,
                        l.source_span.start.offset,
                        l.source_span.end.offset,
                    ),
                    selection_range: byte_span_to_range(
                        content,
                        l.name_span.start.offset,
                        l.name_span.end.offset,
                    ),
                    children: None,
                });
            }
            _ => {}
        }
    }
    out
}

/// Pure-Rust `textDocument/foldingRange` for multiline elements and control-flow blocks.
pub fn get_folding_ranges(
    session: &mut CompilerSession,
    file_path: &str,
) -> Result<Vec<FoldingRange>, String> {
    let Some((content, nodes)) = get_template_nodes_for_file(session, file_path)? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    collect_folding(&nodes, &content, &mut out);
    Ok(out)
}

fn push_folding_span(
    out: &mut Vec<FoldingRange>,
    content: &str,
    start: usize,
    end: usize,
    kind: Option<&str>,
) {
    let sp = byte_offset_to_position(content, start);
    let ep = byte_offset_to_position(content, end);
    if ep.line > sp.line {
        out.push(FoldingRange {
            start_line: sp.line,
            start_character: Some(sp.character),
            end_line: ep.line,
            end_character: Some(ep.character),
            kind: kind.map(str::to_string),
        });
    }
}

fn collect_folding(nodes: &[Node], content: &str, out: &mut Vec<FoldingRange>) {
    for node in nodes {
        match node {
            Node::Element(el) => {
                let (s, e) = get_span_including_end_tag(node);
                push_folding_span(out, content, s, e, Some("region"));
                collect_folding(&el.children, content, out);
            }
            Node::Template(tpl) => {
                let (s, e) = get_span_including_end_tag(node);
                push_folding_span(out, content, s, e, Some("region"));
                collect_folding(&tpl.children, content, out);
            }
            Node::IfBlock(b) => {
                for br in &b.branches {
                    push_folding_span(
                        out,
                        content,
                        br.source_span.start.offset,
                        br.source_span.end.offset,
                        Some("region"),
                    );
                    collect_folding(&br.children, content, out);
                }
            }
            Node::ForLoopBlock(b) => {
                push_folding_span(
                    out,
                    content,
                    b.source_span.start.offset,
                    b.source_span.end.offset,
                    Some("region"),
                );
                collect_folding(&b.children, content, out);
                if let Some(empty) = &b.empty {
                    push_folding_span(
                        out,
                        content,
                        empty.source_span.start.offset,
                        empty.source_span.end.offset,
                        Some("region"),
                    );
                    collect_folding(&empty.children, content, out);
                }
            }
            Node::SwitchBlock(b) => {
                push_folding_span(
                    out,
                    content,
                    b.source_span.start.offset,
                    b.source_span.end.offset,
                    Some("region"),
                );
                for g in &b.groups {
                    push_folding_span(
                        out,
                        content,
                        g.source_span.start.offset,
                        g.source_span.end.offset,
                        Some("region"),
                    );
                    collect_folding(&g.children, content, out);
                }
            }
            Node::DeferredBlock(b) => {
                push_folding_span(
                    out,
                    content,
                    b.source_span.start.offset,
                    b.source_span.end.offset,
                    Some("region"),
                );
                collect_folding(&b.children, content, out);
                if let Some(p) = &b.placeholder {
                    push_folding_span(
                        out,
                        content,
                        p.source_span.start.offset,
                        p.source_span.end.offset,
                        Some("region"),
                    );
                    collect_folding(&p.children, content, out);
                }
                if let Some(l) = &b.loading {
                    push_folding_span(
                        out,
                        content,
                        l.source_span.start.offset,
                        l.source_span.end.offset,
                        Some("region"),
                    );
                    collect_folding(&l.children, content, out);
                }
                if let Some(e) = &b.error {
                    push_folding_span(
                        out,
                        content,
                        e.source_span.start.offset,
                        e.source_span.end.offset,
                        Some("region"),
                    );
                    collect_folding(&e.children, content, out);
                }
            }
            Node::Comment(c) => {
                push_folding_span(
                    out,
                    content,
                    c.source_span.start.offset,
                    c.source_span.end.offset,
                    Some("comment"),
                );
            }
            _ => {}
        }
    }
}

/// Pure-Rust `textDocument/selectionRange` expanding from inner node up through enclosing elements.
pub fn get_selection_ranges(
    session: &mut CompilerSession,
    file_path: &str,
    positions: &[Position],
) -> Result<Vec<SelectionRange>, String> {
    let Some((content, nodes)) = get_template_nodes_for_file(session, file_path)? else {
        return Ok(Vec::new());
    };
    let mut results = Vec::with_capacity(positions.len());
    for &pos in positions {
        let offset = position_to_byte_offset(&content, pos);
        let mut spans: Vec<(usize, usize)> = Vec::new();
        collect_enclosing_spans(&nodes, offset, &mut spans);
        spans.dedup();
        let mut current: Option<SelectionRange> = None;
        for (s, e) in spans {
            let range = byte_span_to_range(&content, s, e);
            current = Some(SelectionRange {
                range,
                parent: current.map(Box::new),
            });
        }
        results.push(current.unwrap_or(SelectionRange {
            range: crate::lsp_types::Range::new(pos, pos),
            parent: None,
        }));
    }
    Ok(results)
}

fn collect_enclosing_spans(nodes: &[Node], offset: usize, spans: &mut Vec<(usize, usize)>) {
    for node in nodes {
        let (s, e) = get_span_including_end_tag(node);
        if !is_within(offset, s, e) {
            continue;
        }
        spans.push((s, e));
        match node {
            Node::Element(el) => collect_enclosing_spans(&el.children, offset, spans),
            Node::Template(tpl) => collect_enclosing_spans(&tpl.children, offset, spans),
            Node::IfBlock(b) => {
                for br in &b.branches {
                    if is_within(offset, br.source_span.start.offset, br.source_span.end.offset) {
                        spans.push((br.source_span.start.offset, br.source_span.end.offset));
                        collect_enclosing_spans(&br.children, offset, spans);
                    }
                }
            }
            Node::ForLoopBlock(b) => {
                collect_enclosing_spans(&b.children, offset, spans);
                if let Some(empty) = &b.empty {
                    if is_within(
                        offset,
                        empty.source_span.start.offset,
                        empty.source_span.end.offset,
                    ) {
                        spans.push((
                            empty.source_span.start.offset,
                            empty.source_span.end.offset,
                        ));
                        collect_enclosing_spans(&empty.children, offset, spans);
                    }
                }
            }
            Node::SwitchBlock(b) => {
                for g in &b.groups {
                    if is_within(offset, g.source_span.start.offset, g.source_span.end.offset) {
                        spans.push((g.source_span.start.offset, g.source_span.end.offset));
                        collect_enclosing_spans(&g.children, offset, spans);
                    }
                }
            }
            Node::DeferredBlock(b) => {
                collect_enclosing_spans(&b.children, offset, spans);
                if let Some(p) = &b.placeholder {
                    collect_enclosing_spans(&p.children, offset, spans);
                }
                if let Some(l) = &b.loading {
                    collect_enclosing_spans(&l.children, offset, spans);
                }
                if let Some(e) = &b.error {
                    collect_enclosing_spans(&e.children, offset, spans);
                }
            }
            _ => {}
        }
    }
}

/// Pure-Rust `textDocument/linkedEditingRange` linking matching opening and closing HTML/component
/// tag names (`<my-tag>...</my-tag>`).
pub fn get_linked_editing_ranges(
    session: &mut CompilerSession,
    file_path: &str,
    position: Position,
) -> Result<Option<LinkedEditingRanges>, String> {
    let Some((content, nodes)) = get_template_nodes_for_file(session, file_path)? else {
        return Ok(None);
    };
    let offset = position_to_byte_offset(&content, position);
    Ok(find_linked_tag_ranges(&nodes, offset, &content))
}

fn find_linked_tag_ranges(
    nodes: &[Node],
    offset: usize,
    content: &str,
) -> Option<LinkedEditingRanges> {
    for node in nodes {
        let (s, e) = get_span_including_end_tag(node);
        if !is_within(offset, s, e) {
            continue;
        }
        if let Node::Element(el) = node {
            if let Some(end_span) = &el.end_source_span {
                let open_start = el.start_source_span.start.offset + 1;
                let open_end = open_start + el.name.len();
                let close_start = end_span.start.offset + 2; // skip `</`
                let close_end = close_start + el.name.len();
                if is_within(offset, open_start, open_end)
                    || is_within(offset, close_start, close_end)
                {
                    return Some(LinkedEditingRanges {
                        ranges: vec![
                            byte_span_to_range(content, open_start, open_end),
                            byte_span_to_range(content, close_start, close_end),
                        ],
                        word_pattern: None,
                    });
                }
            }
            if let Some(found) = find_linked_tag_ranges(&el.children, offset, content) {
                return Some(found);
            }
        } else if let Node::Template(tpl) = node {
            if let Some(found) = find_linked_tag_ranges(&tpl.children, offset, content) {
                return Some(found);
            }
        } else if let Node::IfBlock(b) = node {
            for br in &b.branches {
                if let Some(found) = find_linked_tag_ranges(&br.children, offset, content) {
                    return Some(found);
                }
            }
        } else if let Node::ForLoopBlock(b) = node {
            if let Some(found) = find_linked_tag_ranges(&b.children, offset, content) {
                return Some(found);
            }
        } else if let Node::DeferredBlock(b) = node {
            if let Some(found) = find_linked_tag_ranges(&b.children, offset, content) {
                return Some(found);
            }
        }
    }
    None
}
