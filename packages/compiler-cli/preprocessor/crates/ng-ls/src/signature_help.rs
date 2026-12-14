//! Signature Help handler — faithful Rust port of
//! `packages/compiler-cli/preprocessor/language-service/src/signature_help.ts`.

use std::sync::OnceLock;

use ng_template_parser::expression_parser::ast::AST;
use regex::Regex;
use serde_json::Value;

use crate::compiler_session::CompilerSession;
use crate::lsp_types::{Position, SignatureHelp, SignatureHelpContext};
use crate::tcb_ast::{build_symbol_for_target, NgSymbol};
use crate::template_target::{
    get_target_at_host_position, get_target_at_position, TargetContext,
};
use crate::text::byte_offset_to_position;
use crate::tsgo_backend::TsGoBackend;

pub fn get_signature_help(
    session: &mut CompilerSession,
    backend: &dyn TsGoBackend,
    file_path: &str,
    position: Position,
    context: Option<&SignatureHelpContext>,
) -> Result<Option<SignatureHelp>, String> {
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

    if !matches!(
        target.context,
        TargetContext::RawExpression { .. } | TargetContext::CallExpressionInArgContext { .. }
    ) {
        return Ok(None);
    }

    let tpl_src = comp
        .template_source
        .as_deref()
        .unwrap_or(&setup.file_content);
    let ng_symbol = comp.adapted.as_ref().and_then(|adapted| {
        let binder = adapted.binder();
        let bound = binder.bind(adapted.target(&comp.template_nodes));
        build_symbol_for_target(&parsed_tcb, tcb_fn_idx, &target, &bound, tpl_src)
    });
    let Some(NgSymbol::Expression { tcb_location }) = ng_symbol else {
        return Ok(None);
    };

    let shim_byte_offset = match &target.context {
        TargetContext::RawExpression { parents, .. } => {
            let in_call = parents
                .iter()
                .rev()
                .any(|p| matches!(p, AST::Call(_) | AST::SafeCall(_)));
            if !in_call {
                return Ok(None);
            }
            tcb_location.position_in_file
        }
        TargetContext::CallExpressionInArgContext { .. } => {
            let Some(args_start) =
                parsed_tcb.find_enclosing_call_args_start(tcb_location.position_in_file)
            else {
                return Ok(None);
            };
            args_start
        }
        _ => return Ok(None),
    };

    backend.ensure_document(&setup.tcb_path, &parsed_tcb.code)?;
    let tcb_pos = byte_offset_to_position(&parsed_tcb.code, shim_byte_offset);
    let Some(res) = backend.get_signature_help_at_position(&setup.tcb_path, tcb_pos, context)?
    else {
        return Ok(None);
    };
    if res.signatures.is_empty() {
        return Ok(None);
    }

    Ok(Some(cleanup_signature_help(res)))
}

fn clean_tcb_text(text: &str) -> String {
    static RE_I: OnceLock<Regex> = OnceLock::new();
    static RE_TDOT: OnceLock<Regex> = OnceLock::new();
    static RE_T: OnceLock<Regex> = OnceLock::new();

    let re_i = RE_I.get_or_init(|| Regex::new(r"\bi[0-9]+\.").unwrap());
    let re_tdot = RE_TDOT.get_or_init(|| Regex::new(r"\b_t[0-9]+\.").unwrap());
    let re_t = RE_T.get_or_init(|| Regex::new(r"\b_t[0-9]+\b").unwrap());

    let s = re_i.replace_all(text, "");
    let s = re_tdot.replace_all(&s, "");
    re_t.replace_all(&s, "").into_owned()
}

fn clean_doc(doc: Option<Value>) -> Option<Value> {
    let doc = doc?;
    match doc {
        Value::String(s) => Some(Value::String(clean_tcb_text(&s))),
        Value::Object(mut obj) => {
            if let Some(Value::String(v)) = obj.get("value").cloned() {
                obj.insert("value".to_string(), Value::String(clean_tcb_text(&v)));
            }
            Some(Value::Object(obj))
        }
        other => Some(other),
    }
}

pub fn cleanup_signature_help(mut help: SignatureHelp) -> SignatureHelp {
    for sig in &mut help.signatures {
        let old_label = sig.label.clone();
        let new_label = clean_tcb_text(&old_label);
        if let Some(params) = &mut sig.parameters {
            let mut search_idx = 0usize;
            for param in params.iter_mut() {
                match &param.label {
                    Value::String(s) => {
                        param.label = Value::String(clean_tcb_text(s));
                    }
                    Value::Array(arr) if arr.len() == 2 => {
                        if let (Some(a), Some(b)) = (arr[0].as_u64(), arr[1].as_u64()) {
                            let (a, b) = (a as usize, b as usize);
                            if let Some(slice) = old_label.get(a..b) {
                                let cleaned = clean_tcb_text(slice);
                                if let Some(rel) = new_label[search_idx..].find(&cleaned) {
                                    let start = search_idx + rel;
                                    let end = start + cleaned.len();
                                    search_idx = end;
                                    param.label = serde_json::json!([start, end]);
                                } else {
                                    param.label = Value::String(cleaned);
                                }
                            }
                        }
                    }
                    _ => {}
                }
                param.documentation = clean_doc(param.documentation.take());
            }
        }
        sig.label = new_label;
        sig.documentation = clean_doc(sig.documentation.take());
    }

    let active_sig = help.active_signature.unwrap_or(0);
    help.active_signature = Some(active_sig);
    if help.active_parameter.is_none() {
        help.active_parameter = help
            .signatures
            .get(active_sig as usize)
            .and_then(|s| s.active_parameter);
    }
    help
}
