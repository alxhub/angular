//! `angular/getTcb` handler — returns generated Type Check Block code and cursor selections.

use crate::compiler_session::CompilerSession;
use crate::lsp_types::{Position, TcbResult, TcbSelection};
use crate::tcb_ast::get_tcb_nodes_for_target;
use crate::template_target::{get_target_at_host_position, get_target_at_position};
use crate::text::byte_offset_to_position;

pub fn get_tcb(
    session: &mut CompilerSession,
    file_path: &str,
    position: Position,
) -> Result<Option<TcbResult>, String> {
    let Some(setup) = session.resolve_setup(file_path, position)? else {
        return Ok(None);
    };

    let Some(parsed_tcb) = session.get_parsed_tcb(&setup.ts_file_path).cloned() else {
        return Ok(None);
    };
    let tcb_fn_idx = parsed_tcb
        .find_tcb_function(&setup.type_check_id)
        .map(|_| {
            parsed_tcb
                .functions
                .iter()
                .position(|f| f.type_check_id == setup.type_check_id)
                .unwrap_or(0)
        });

    let Some(comp) = session.get_component_inspection(&setup.ts_file_path, &setup.class_key)? else {
        return Ok(Some(TcbResult {
            code: parsed_tcb.code,
            selections: Vec::new(),
            file_path: setup.tcb_path,
            ts_file_path: Some(setup.ts_file_path),
        }));
    };

    let target = if setup.is_host_binding {
        comp.adapted
            .as_ref()
            .and_then(|a| a.host_element.as_ref())
            .and_then(|h| get_target_at_host_position(h, setup.byte_offset))
    } else {
        get_target_at_position(&comp.template_nodes, setup.byte_offset)
    };

    let selections = match target {
        Some(ref t) => {
            let tpl_src = comp
                .template_source
                .as_deref()
                .unwrap_or(&setup.file_content);
            get_tcb_nodes_for_target(&parsed_tcb, tcb_fn_idx, t, tpl_src)
                .into_iter()
                .map(|(s, e, is_dir)| TcbSelection {
                    start: byte_offset_to_position(&parsed_tcb.code, s),
                    end: byte_offset_to_position(&parsed_tcb.code, e),
                    is_directive: Some(is_dir),
                })
                .collect()
        }
        None => Vec::new(),
    };

    Ok(Some(TcbResult {
        code: parsed_tcb.code,
        selections,
        file_path: setup.tcb_path,
        ts_file_path: Some(setup.ts_file_path),
    }))
}
