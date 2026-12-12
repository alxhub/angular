//! Go-to-Definition handler — faithful Rust port of
//! `packages/compiler-cli/preprocessor/language-service/src/definitions.ts`.
//!
//! Handles both template expressions/directives/pipes/bindings/variables/refs AND pure-Rust
//! `templateUrl` / `styleUrls` navigation inside TypeScript component files.

use ng_template_parser::r3_ast::Node;

use crate::compiler_session::CompilerSession;
use crate::hover::{
    get_directive_matches_for_attribute_el, get_directive_matches_for_attribute_tpl,
};
use crate::lsp_types::{path_to_uri, DefinitionTarget, LocationLink, Position, Range};
use crate::tcb_ast::{build_symbol_for_target, NgSymbol};
use crate::template_target::{get_target_at_host_position, get_target_at_position, PathItem};
use crate::text::{
    byte_offset_to_position, byte_span_to_range, canonicalize_path,
    get_template_location_from_tcb_location, is_within, position_to_byte_offset,
    utf16_span_to_range,
};
use crate::tsgo_backend::TsGoBackend;

#[derive(Debug, Clone)]
pub enum DefinitionResponse {
    Locations(Vec<DefinitionTarget>),
    Links(Vec<LocationLink>),
}

pub fn get_definition(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
) -> Result<Option<DefinitionResponse>, String> {
    let setup = session.resolve_setup(file_path, position)?;
    let Some(setup) = setup else {
        if file_path.ends_with(".html") {
            return Ok(None);
        }
        return get_definition_for_ts_resource_url(session, file_path, position);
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

    let template_name = target.context.template_name().unwrap_or("").to_string();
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

    backend.ensure_document(&setup.tcb_path, &parsed_tcb.code)?;

    let targets: Option<Vec<DefinitionTarget>> = match &ng_symbol {
        NgSymbol::Directive { tcb_location, .. } => {
            let pos = byte_offset_to_position(&parsed_tcb.code, tcb_location.position_in_file);
            backend.get_type_definition_at_position(&setup.tcb_path, pos)?
        }
        NgSymbol::Element {
            tcb_location,
            directives,
        } => {
            let loc = directives
                .first()
                .map(|d| &d.tcb_location)
                .or(tcb_location.as_ref());
            match loc {
                Some(loc) => {
                    let pos = byte_offset_to_position(&parsed_tcb.code, loc.position_in_file);
                    backend.get_type_definition_at_position(&setup.tcb_path, pos)?
                }
                None => None,
            }
        }
        NgSymbol::Template { directives } => match directives.first() {
            Some(d) => {
                let pos =
                    byte_offset_to_position(&parsed_tcb.code, d.tcb_location.position_in_file);
                backend.get_type_definition_at_position(&setup.tcb_path, pos)?
            }
            None => None,
        },
        NgSymbol::Pipe {
            tcb_location,
            class_tcb_location,
            ..
        } => match tcb_location.as_ref().or(class_tcb_location.as_ref()) {
            Some(loc) => {
                let pos = byte_offset_to_position(&parsed_tcb.code, loc.position_in_file);
                backend.get_definition_at_position(&setup.tcb_path, pos)?
            }
            None => None,
        },
        NgSymbol::Input { bindings } | NgSymbol::Output { bindings } => {
            let mut defs = Vec::new();
            for b in bindings {
                let pos = byte_offset_to_position(&parsed_tcb.code, b.tcb_location.position_in_file);
                if let Ok(Some(d)) = backend.get_definition_at_position(&setup.tcb_path, pos) {
                    defs.extend(d);
                }
            }
            if !defs.is_empty() {
                Some(defs)
            } else {
                None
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
            let mut defs = Vec::new();
            for d in matched {
                let pos =
                    byte_offset_to_position(&parsed_tcb.code, d.tcb_location.position_in_file);
                if let Ok(Some(tdefs)) = backend.get_type_definition_at_position(&setup.tcb_path, pos)
                {
                    defs.extend(tdefs);
                }
            }
            if !defs.is_empty() {
                Some(defs)
            } else {
                None
            }
        }
        NgSymbol::Expression { tcb_location } => map_expression_definition(
            backend,
            &setup.tcb_path,
            &parsed_tcb.code,
            tcb_location.position_in_file,
            file_path,
            &setup.file_content,
        )?,
        NgSymbol::LetDeclaration {
            local_var_location,
            initializer_location,
        }
        | NgSymbol::Variable {
            local_var_location,
            initializer_location,
        } => match local_var_location.as_ref().or(initializer_location.as_ref()) {
            Some(loc) => map_expression_definition(
                backend,
                &setup.tcb_path,
                &parsed_tcb.code,
                loc.position_in_file,
                file_path,
                &setup.file_content,
            )?,
            None => None,
        },
        NgSymbol::Reference {
            reference_var_location,
            target_location,
        } => match reference_var_location.as_ref().or(target_location.as_ref()) {
            Some(loc) => map_expression_definition(
                backend,
                &setup.tcb_path,
                &parsed_tcb.code,
                loc.position_in_file,
                file_path,
                &setup.file_content,
            )?,
            None => None,
        },
    };

    Ok(targets.map(DefinitionResponse::Locations))
}

fn map_expression_definition(
    backend: &dyn TsGoBackend,
    tcb_path: &str,
    tcb_code: &str,
    tcb_byte_offset: usize,
    origin_file_path: &str,
    origin_content: &str,
) -> Result<Option<Vec<DefinitionTarget>>, String> {
    let pos = byte_offset_to_position(tcb_code, tcb_byte_offset);
    let result = backend.get_definition_at_position(tcb_path, pos)?;
    let origin_uri = path_to_uri(&canonicalize_path(origin_file_path));

    if let Some(locs) = result {
        let mut mapped = Vec::new();
        for loc in locs {
            if loc.uri.contains(".ngtypecheck.ts") {
                let target_byte = position_to_byte_offset(tcb_code, loc.range.start);
                if let Some((u16_start, u16_end)) =
                    get_template_location_from_tcb_location(tcb_code, target_byte)
                {
                    mapped.push(DefinitionTarget {
                        uri: origin_uri.clone(),
                        range: utf16_span_to_range(origin_content, u16_start, u16_end),
                    });
                }
            } else {
                mapped.push(loc);
            }
        }
        if !mapped.is_empty() {
            return Ok(Some(mapped));
        }
    }

    if let Some((u16_start, u16_end)) =
        get_template_location_from_tcb_location(tcb_code, tcb_byte_offset)
    {
        return Ok(Some(vec![DefinitionTarget {
            uri: origin_uri,
            range: utf16_span_to_range(origin_content, u16_start, u16_end),
        }]));
    }
    Ok(None)
}

/// Pure-Rust Go-to-Definition for `templateUrl` and `styleUrls` string literals inside `.ts` files.
fn get_definition_for_ts_resource_url(
    session: &mut CompilerSession,
    file_path: &str,
    position: Position,
) -> Result<Option<DefinitionResponse>, String> {
    session.ensure_ready()?;
    let norm = canonicalize_path(file_path);
    let Ok(content) = session.get_file_content(&norm) else {
        return Ok(None);
    };
    let byte_offset = position_to_byte_offset(&content, position);
    let Some(meta) = session.get_class_metadata(&norm) else {
        return Ok(None);
    };

    for cls in &meta.classes {
        let Some(comp) = &cls.component else {
            continue;
        };
        if let Some(tpl_url) = &comp.template_url {
            if let Some(sp) = &tpl_url.string_literal_span {
                if !tpl_url.resolved_path.is_empty()
                    && is_within(byte_offset, sp.start as usize, sp.end as usize)
                {
                    let inner_start = (sp.start as usize).saturating_add(1);
                    let inner_end = (sp.end as usize).saturating_sub(1).max(inner_start);
                    let target_uri = path_to_uri(&canonicalize_path(&tpl_url.resolved_path));
                    let zero = Range::default();
                    return Ok(Some(DefinitionResponse::Links(vec![LocationLink {
                        origin_selection_range: Some(byte_span_to_range(
                            &content,
                            inner_start,
                            inner_end,
                        )),
                        target_uri,
                        target_range: zero,
                        target_selection_range: zero,
                    }])));
                }
            }
        }
        if let Some(style_urls) = &comp.style_urls {
            for su in style_urls {
                if let Some(sp) = &su.string_literal_span {
                    if !su.resolved_path.is_empty()
                        && is_within(byte_offset, sp.start as usize, sp.end as usize)
                    {
                        let inner_start = (sp.start as usize).saturating_add(1);
                        let inner_end = (sp.end as usize).saturating_sub(1).max(inner_start);
                        let target_uri = path_to_uri(&canonicalize_path(&su.resolved_path));
                        let zero = Range::default();
                        return Ok(Some(DefinitionResponse::Links(vec![LocationLink {
                            origin_selection_range: Some(byte_span_to_range(
                                &content,
                                inner_start,
                                inner_end,
                            )),
                            target_uri,
                            target_range: zero,
                            target_selection_range: zero,
                        }])));
                    }
                }
            }
        }
    }

    Ok(None)
}
