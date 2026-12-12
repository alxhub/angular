//! References and Rename handlers — faithful Rust port of
//! `packages/compiler-cli/preprocessor/language-service/src/{references_and_rename.ts,references_and_rename_utils.ts}`.
//!
//! Uses OXC (`inspect_ts_file_at_offset`) instead of TS6 `ts.createSourceFile` and maps all
//! `.ngtypecheck.ts` reference/rename hits back to originating `.html`/`.ts` templates.

use std::collections::{HashMap, HashSet};

use crate::compiler_session::CompilerSession;
use crate::lsp_types::{
    path_to_uri, uri_to_path, Location, Position, RenameInfo, TextEdit, TextSpan, WorkspaceEdit,
};
use crate::tcb_ast::{build_symbol_for_target, inspect_ts_file_at_offset, NgSymbol};
use crate::template_target::{get_target_at_host_position, get_target_at_position};
use crate::text::{
    byte_offset_to_position, byte_span_to_range, canonicalize_path, get_tcb_path,
    position_to_byte_offset, tcb_path_to_ts_path, utf16_span_to_range,
};
use crate::tsgo_backend::TsGoBackend;

/// Ensures all known `.ngtypecheck.ts` files are pushed to `backend` so cross-file references and
/// renames initiated from `.ts` find template usages too.
pub fn ensure_all_tcbs(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    current_file_path: Option<&str>,
) -> Result<(), String> {
    session.ensure_ready()?;
    let mut ts_files: HashSet<String> = HashSet::new();
    if let Some(fp) = current_file_path {
        let norm = canonicalize_path(fp);
        if norm.ends_with(".html") {
            if let Some(owner) = session.get_ts_file_for_template(&norm) {
                ts_files.insert(owner.ts_file_path);
            }
        } else if norm.ends_with(".ts") && !norm.ends_with(".ngtypecheck.ts") {
            ts_files.insert(norm);
        }
    }
    for ts_path in session.all_ts_files() {
        ts_files.insert(ts_path);
    }
    for ts_path in ts_files {
        if let Some(tcb_code) = session.get_tcb_for_file(&ts_path).map(str::to_string) {
            let tcb_path = get_tcb_path(&ts_path);
            let _ = backend.ensure_document(&tcb_path, &tcb_code);
        }
    }
    Ok(())
}

/// Finds all references for a symbol at `(file_path, position)`, spanning `.ts` and `.html`.
pub fn get_references_at_position(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
) -> Result<Option<Vec<Location>>, String> {
    ensure_all_tcbs(session, backend, Some(file_path))?;

    if let Some(setup) = session.resolve_setup(file_path, position)? {
        return get_references_at_template_position(session, backend, &setup);
    }
    get_references_at_ts_position(session, backend, file_path, position)
}

fn get_references_at_template_position(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    setup: &crate::compiler_session::QuerySetup,
) -> Result<Option<Vec<Location>>, String> {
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

    let tpl_src = comp
        .template_source
        .as_deref()
        .unwrap_or(&setup.file_content);

    let ng_symbol = comp.adapted.as_ref().and_then(|adapted| {
        let binder = adapted.binder();
        let bound = binder.bind(adapted.target(&comp.template_nodes));
        build_symbol_for_target(&parsed_tcb, tcb_fn_idx, &target, &bound, tpl_src)
    });
    let Some(ng_symbol) = ng_symbol else {
        return Ok(None);
    };

    let tcb_offsets = collect_tcb_offsets_for_symbol(&ng_symbol);
    if tcb_offsets.is_empty() {
        return Ok(None);
    }

    let mut all_locations = Vec::new();
    let mut seen = HashSet::new();

    for offset in tcb_offsets {
        let pos = byte_offset_to_position(&parsed_tcb.code, offset);
        let Ok(Some(refs)) = backend.get_references_at_position(&setup.tcb_path, pos, true) else {
            continue;
        };
        for r in refs {
            if let Some(mapped) = map_location_from_ts7(session, &r) {
                let key = location_key(&mapped);
                if seen.insert(key) {
                    all_locations.push(mapped);
                }
            }
        }
    }

    Ok((!all_locations.is_empty()).then_some(all_locations))
}

fn get_references_at_ts_position(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
) -> Result<Option<Vec<Location>>, String> {
    let norm = canonicalize_path(file_path);
    let Ok(content) = session.get_file_content(&norm) else {
        return Ok(None);
    };
    let byte_offset = position_to_byte_offset(&content, position);
    let cursor_info = inspect_ts_file_at_offset(&content, byte_offset);

    // Special case: `@Pipe({ name: 'myPipe' })` — redirect references to the pipe's `transform`
    // method so TS7 finds every TCB pipe call (`_t1.transform(...)`).
    let query_pos = if cursor_info.is_pipe_name_property {
        cursor_info
            .enclosing_class_member_spans
            .iter()
            .find(|(name, _, _)| name == "transform")
            .map(|(_, start, _)| byte_offset_to_position(&content, *start))
            .unwrap_or(position)
    } else {
        position
    };

    let Some(raw_refs) = backend.get_references_at_position(&norm, query_pos, true)? else {
        return Ok(None);
    };

    let mut all_locations = Vec::new();
    let mut seen = HashSet::new();
    if cursor_info.is_pipe_name_property {
        if let Some((s, e)) = cursor_info.string_literal_span {
            let loc = Location {
                uri: path_to_uri(&norm),
                range: byte_span_to_range(&content, s + 1, e.saturating_sub(1)),
            };
            seen.insert(location_key(&loc));
            all_locations.push(loc);
        }
    }

    for r in raw_refs {
        if let Some(mapped) = map_location_from_ts7(session, &r) {
            let key = location_key(&mapped);
            if seen.insert(key) {
                all_locations.push(mapped);
            }
        }
    }

    Ok((!all_locations.is_empty()).then_some(all_locations))
}

/// Checks whether the symbol at `(file_path, position)` can be renamed (`textDocument/prepareRename`).
pub fn get_rename_info(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
) -> Result<Option<RenameInfo>, String> {
    ensure_all_tcbs(session, backend, Some(file_path))?;

    let Some(setup) = session.resolve_setup(file_path, position)? else {
        let norm = canonicalize_path(file_path);
        let range = backend.prepare_rename(&norm, position)?;
        return Ok(range.map(|r| RenameInfo {
            can_rename: true,
            display_name: None,
            full_display_name: None,
            trigger_span: None,
            range: Some(r),
            localized_error_message: None,
        }));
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

    let Some((span_start, span_end)) = target.context.text_span() else {
        return Ok(None);
    };
    let tpl_src = comp
        .template_source
        .as_deref()
        .unwrap_or(&setup.file_content);
    let ng_symbol = comp.adapted.as_ref().and_then(|adapted| {
        let binder = adapted.binder();
        let bound = binder.bind(adapted.target(&comp.template_nodes));
        build_symbol_for_target(&parsed_tcb, tcb_fn_idx, &target, &bound, tpl_src)
    });
    let Some(ng_symbol) = ng_symbol else {
        return Ok(None);
    };
    let offsets = collect_tcb_offsets_for_symbol(&ng_symbol);
    let Some(&first_offset) = offsets.first() else {
        return Ok(None);
    };

    let tcb_pos = byte_offset_to_position(&parsed_tcb.code, first_offset);
    if backend.prepare_rename(&setup.tcb_path, tcb_pos)?.is_none() {
        return Ok(None);
    }

    let range = byte_span_to_range(&setup.file_content, span_start, span_end);
    let name = target
        .context
        .template_name()
        .map(str::to_string)
        .or_else(|| setup.file_content.get(span_start..span_end).map(str::to_string));
    Ok(Some(RenameInfo {
        can_rename: true,
        display_name: name.clone(),
        full_display_name: name,
        trigger_span: Some(TextSpan {
            start: span_start,
            length: span_end.saturating_sub(span_start),
        }),
        range: Some(range),
        localized_error_message: None,
    }))
}

/// Computes a cross-file `WorkspaceEdit` renaming the symbol at `(file_path, position)` to
/// `new_name` across `.ts` and `.html`/`.ng.html` templates (`textDocument/rename`).
pub fn rename_symbol(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
    new_name: &str,
) -> Result<Option<WorkspaceEdit>, String> {
    ensure_all_tcbs(session, backend, Some(file_path))?;

    let raw_edit = if let Some(setup) = session.resolve_setup(file_path, position)? {
        let Some(parsed_tcb) = session.get_parsed_tcb(&setup.ts_file_path).cloned() else {
            return Ok(None);
        };
        let tcb_fn_idx = parsed_tcb
            .functions
            .iter()
            .position(|f| f.type_check_id == setup.type_check_id);
        let Some(comp) =
            session.get_component_inspection(&setup.ts_file_path, &setup.class_key)?
        else {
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
        let tpl_src = comp
            .template_source
            .as_deref()
            .unwrap_or(&setup.file_content);
        let ng_symbol = comp.adapted.as_ref().and_then(|adapted| {
            let binder = adapted.binder();
            let bound = binder.bind(adapted.target(&comp.template_nodes));
            build_symbol_for_target(&parsed_tcb, tcb_fn_idx, &target, &bound, tpl_src)
        });
        let Some(ng_symbol) = ng_symbol else {
            return Ok(None);
        };
        let offsets = collect_tcb_offsets_for_symbol(&ng_symbol);
        let Some(&first_offset) = offsets.first() else {
            return Ok(None);
        };
        let tcb_pos = byte_offset_to_position(&parsed_tcb.code, first_offset);
        backend.rename(&setup.tcb_path, tcb_pos, new_name)?
    } else {
        let norm = canonicalize_path(file_path);
        backend.rename(&norm, position, new_name)?
    };

    let Some(raw_edit) = raw_edit else {
        return Ok(None);
    };
    let Some(raw_changes) = raw_edit.changes else {
        return Ok(None);
    };

    let mut mapped_changes: HashMap<String, Vec<TextEdit>> = HashMap::new();
    let mut seen = HashSet::new();

    for (uri, edits) in raw_changes {
        for edit in edits {
            let loc = Location {
                uri: uri.clone(),
                range: edit.range,
            };
            if let Some(mapped) = map_location_from_ts7(session, &loc) {
                let key = location_key(&mapped);
                if seen.insert(key) {
                    mapped_changes
                        .entry(mapped.uri)
                        .or_default()
                        .push(TextEdit {
                            range: mapped.range,
                            new_text: edit.new_text,
                        });
                }
            }
        }
    }

    Ok((!mapped_changes.is_empty()).then_some(WorkspaceEdit {
        changes: Some(mapped_changes),
    }))
}

fn collect_tcb_offsets_for_symbol(sym: &NgSymbol) -> Vec<usize> {
    match sym {
        NgSymbol::Expression { tcb_location } => vec![tcb_location.position_in_file],
        NgSymbol::Directive { tcb_location, .. } => vec![tcb_location.position_in_file],
        NgSymbol::Element { directives, tcb_location } => {
            if !directives.is_empty() {
                directives
                    .iter()
                    .map(|d| d.tcb_location.position_in_file)
                    .collect()
            } else {
                tcb_location
                    .iter()
                    .map(|l| l.position_in_file)
                    .collect()
            }
        }
        NgSymbol::Template { directives } => directives
            .iter()
            .map(|d| d.tcb_location.position_in_file)
            .collect(),
        NgSymbol::Input { bindings } | NgSymbol::Output { bindings } => bindings
            .iter()
            .map(|b| b.tcb_location.position_in_file)
            .collect(),
        NgSymbol::Pipe {
            tcb_location,
            class_tcb_location,
            ..
        } => tcb_location
            .as_ref()
            .or(class_tcb_location.as_ref())
            .map(|l| vec![l.position_in_file])
            .unwrap_or_default(),
        NgSymbol::Variable {
            local_var_location,
            initializer_location,
        }
        | NgSymbol::LetDeclaration {
            local_var_location,
            initializer_location,
        } => local_var_location
            .as_ref()
            .or(initializer_location.as_ref())
            .map(|l| vec![l.position_in_file])
            .unwrap_or_default(),
        NgSymbol::Reference {
            reference_var_location,
            target_location,
        } => reference_var_location
            .as_ref()
            .or(target_location.as_ref())
            .map(|l| vec![l.position_in_file])
            .unwrap_or_default(),
        NgSymbol::DomBinding { host_directives } => host_directives
            .iter()
            .map(|d| d.tcb_location.position_in_file)
            .collect(),
    }
}

/// Maps a TS7 [`Location`] in a `.ngtypecheck.ts` file back to its originating `.html`/`.ts`
/// template span, leaving ordinary `.ts` locations untouched.
pub fn map_location_from_ts7(
    session: &mut CompilerSession,
    loc: &Location,
) -> Option<Location> {
    if !loc.uri.contains(".ngtypecheck.ts") {
        return Some(loc.clone());
    }
    let tcb_path = uri_to_path(&loc.uri);
    let ts_path = tcb_path_to_ts_path(&tcb_path)?;
    let norm_ts = canonicalize_path(&ts_path);
    let id_to_template = session.get_type_check_id_to_template_map(&norm_ts);
    let parsed_tcb = session.get_parsed_tcb(&norm_ts)?.clone();

    let byte_offset = position_to_byte_offset(&parsed_tcb.code, loc.range.start);
    let src_loc = parsed_tcb.find_source_location(byte_offset, false)?;

    let target_file = if src_loc.in_host_binding {
        norm_ts
    } else {
        id_to_template
            .get(&src_loc.type_check_id)
            .cloned()
            .unwrap_or(norm_ts)
    };
    let target_text = session.get_file_content(&target_file).ok()?;
    let range = utf16_span_to_range(&target_text, src_loc.utf16_start, src_loc.utf16_end);
    Some(Location {
        uri: path_to_uri(&target_file),
        range,
    })
}

fn location_key(loc: &Location) -> String {
    format!(
        "{}:{}:{}-{}:{}",
        loc.uri,
        loc.range.start.line,
        loc.range.start.character,
        loc.range.end.line,
        loc.range.end.character
    )
}
