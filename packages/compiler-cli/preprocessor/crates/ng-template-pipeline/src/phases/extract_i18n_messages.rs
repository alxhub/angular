//! Phase: Extract i18n messages.
//!
//! Creates an `I18nMessage` op for each i18n context, formatting its param maps into output
//! expressions, associates ICU sub-messages with their root message, and removes the ICU ops.
//! Mirrors Angular's `extract_i18n_messages.ts`.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::Arc;

use ng_template_parser::i18n::Message;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{
    CreateOp, I18nContextKind, I18nMessageData, I18nParamValue, I18nParamValueFlags,
    I18nParamValueKind, OrderedMap, XrefId,
};
use crate::output::OutputExpr;

/// The escape sequence used to indicate message param values.
const ESCAPE: char = '\u{FFFD}';
/// Marker used to indicate an element tag.
const ELEMENT_MARKER: &str = "#";
/// Marker used to indicate a template tag.
const TEMPLATE_MARKER: &str = "*";
/// Marker used to indicate closing of an element or template tag.
const TAG_CLOSE_MARKER: &str = "/";
/// Marker used to indicate the sub-template context.
const CONTEXT_MARKER: &str = ":";
/// Marker used to indicate the start of a list of values.
const LIST_START_MARKER: &str = "[";
/// Marker used to indicate the end of a list of values.
const LIST_END_MARKER: &str = "]";
/// Delimiter used to separate multiple values in a list.
const LIST_DELIMITER: &str = "|";

struct ContextInfo {
    kind: I18nContextKind,
    i18n_block: Option<XrefId>,
}

struct BlockInfo {
    root: XrefId,
    context: Option<XrefId>,
}

pub fn phase_extract_i18n_messages(job: &mut ComponentCompilationJob) {
    // Create an i18n message for each context.
    let mut messages_by_context: HashMap<XrefId, XrefId> = HashMap::new();
    let mut contexts: HashMap<XrefId, ContextInfo> = HashMap::new();
    let mut blocks: HashMap<XrefId, BlockInfo> = HashMap::new();

    let unit_xrefs: Vec<XrefId> = job.units().map(|u| u.xref).collect();
    for &unit_xref in &unit_xrefs {
        let unit = job.get_view(unit_xref).unwrap();
        let mut new_messages = Vec::new();
        for op in unit.create.iter() {
            match op {
                CreateOp::I18nContext {
                    xref,
                    context_kind,
                    i18n_block,
                    message,
                    params,
                    postprocessing_params,
                } => {
                    new_messages.push((
                        *xref,
                        *i18n_block,
                        message.clone(),
                        params.clone(),
                        postprocessing_params.clone(),
                    ));
                    contexts.insert(
                        *xref,
                        ContextInfo {
                            kind: *context_kind,
                            i18n_block: *i18n_block,
                        },
                    );
                }
                CreateOp::I18nStart {
                    xref,
                    root,
                    context,
                    ..
                } => {
                    blocks.insert(
                        *xref,
                        BlockInfo {
                            root: *root,
                            context: *context,
                        },
                    );
                }
                _ => {}
            }
        }
        for (ctx_xref, i18n_block, message, params, postprocessing_params) in new_messages {
            let msg_xref = job.allocate_xref_id();
            let op = create_i18n_message(
                msg_xref,
                ctx_xref,
                i18n_block,
                message,
                &params,
                &postprocessing_params,
            );
            job.get_view_mut(unit_xref).unwrap().create.push_back(op);
            messages_by_context.insert(ctx_xref, msg_xref);
        }
    }

    // Associate sub-messages for ICUs with their root message, and remove the ICU ops.
    // (sub-message xref, placeholder, root message xref)
    let mut sub_message_links: Vec<(XrefId, String, XrefId)> = Vec::new();
    // (message xref, placeholder name, value)
    let mut icu_placeholder_params: Vec<(XrefId, String, String)> = Vec::new();
    let mut current_icu_context: Option<Option<XrefId>> = None;
    for &unit_xref in &unit_xrefs {
        let unit = job.get_view(unit_xref).unwrap();
        let ids = unit.create.ids();
        for id in ids {
            let Some(op) = job
                .get_view(unit_xref)
                .and_then(|u| u.create.get(id))
                .cloned()
            else {
                continue;
            };
            match op {
                CreateOp::IcuStart {
                    context,
                    message_placeholder,
                    ..
                } => {
                    current_icu_context = Some(context);
                    job.get_view_mut(unit_xref).unwrap().create.remove(id);
                    let Some(icu_ctx) = context.and_then(|c| contexts.get(&c).map(|i| (c, i)))
                    else {
                        continue;
                    };
                    // Skip any contexts not associated with an ICU.
                    if icu_ctx.1.kind != I18nContextKind::Icu {
                        continue;
                    }
                    // Skip ICUs that share a context with their i18n message: these are root-level
                    // ICUs, not sub-messages.
                    let Some(block) = icu_ctx.1.i18n_block.and_then(|b| blocks.get(&b)) else {
                        continue;
                    };
                    if block.context == Some(icu_ctx.0) {
                        continue;
                    }
                    // Find the root message and push this ICU's message as a sub-message.
                    let Some(root_msg) = blocks
                        .get(&block.root)
                        .and_then(|root| root.context)
                        .and_then(|ctx| messages_by_context.get(&ctx))
                    else {
                        continue;
                    };
                    let Some(sub_msg) = messages_by_context.get(&icu_ctx.0) else {
                        continue;
                    };
                    sub_message_links.push((*sub_msg, message_placeholder, *root_msg));
                }
                CreateOp::IcuEnd { .. } => {
                    current_icu_context = None;
                    job.get_view_mut(unit_xref).unwrap().create.remove(id);
                }
                CreateOp::IcuPlaceholder {
                    name,
                    strings,
                    expression_placeholders,
                    ..
                } => {
                    // Add ICU placeholders to the message, then remove the ICU placeholder ops.
                    if let Some(msg) = current_icu_context
                        .flatten()
                        .and_then(|ctx| messages_by_context.get(&ctx))
                    {
                        icu_placeholder_params.push((
                            *msg,
                            name,
                            format_icu_placeholder(&strings, &expression_placeholders),
                        ));
                    }
                    job.get_view_mut(unit_xref).unwrap().create.remove(id);
                }
                _ => {}
            }
        }
    }

    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| {
            let CreateOp::I18nMessage(data) = op else {
                return;
            };
            for (sub, placeholder, root) in &sub_message_links {
                if *sub == data.xref {
                    data.message_placeholder = Some(placeholder.clone());
                }
                if *root == data.xref {
                    data.sub_messages.push(*sub);
                }
            }
            for (msg, name, value) in &icu_placeholder_params {
                if *msg == data.xref {
                    data.postprocessing_params
                        .insert(name.clone(), OutputExpr::string(value));
                }
            }
        });
    }
}

/// Creates an i18n message op from an i18n context op (`createI18nMessage`).
fn create_i18n_message(
    xref: XrefId,
    context: XrefId,
    i18n_block: Option<XrefId>,
    message: Arc<Message>,
    params: &OrderedMap<Vec<I18nParamValue>>,
    postprocessing_params: &OrderedMap<Vec<I18nParamValue>>,
) -> CreateOp {
    let needs_postprocessing = params.values().any(|v| v.len() > 1);
    CreateOp::I18nMessage(Box::new(I18nMessageData {
        xref,
        i18n_context: context,
        i18n_block,
        message,
        message_placeholder: None,
        needs_postprocessing,
        params: format_params(params),
        postprocessing_params: format_params(postprocessing_params),
        sub_messages: Vec::new(),
    }))
}

/// Formats an ICU placeholder into a single string with expression placeholders.
fn format_icu_placeholder(
    strings: &[String],
    expression_placeholders: &[I18nParamValue],
) -> String {
    let values: Vec<String> = expression_placeholders.iter().map(format_value).collect();
    strings
        .iter()
        .enumerate()
        .map(|(i, s)| format!("{}{}", s, values.get(i).map(String::as_str).unwrap_or("")))
        .collect()
}

/// Formats a map of `I18nParamValue[]` values into a map of output expressions.
fn format_params(params: &OrderedMap<Vec<I18nParamValue>>) -> OrderedMap<OutputExpr> {
    let mut formatted = OrderedMap::new();
    for (placeholder, values) in params.iter() {
        if let Some(serialized) = format_param_values(values) {
            formatted.insert(placeholder.clone(), OutputExpr::string(&serialized));
        }
    }
    formatted
}

/// Formats an `I18nParamValue[]` into a string (or `None` for an empty array).
fn format_param_values(values: &[I18nParamValue]) -> Option<String> {
    if values.is_empty() {
        return None;
    }
    let serialized: Vec<String> = values.iter().map(format_value).collect();
    if serialized.len() == 1 {
        return serialized.into_iter().next();
    }
    Some(format!(
        "{}{}{}",
        LIST_START_MARKER,
        serialized.join(LIST_DELIMITER),
        LIST_END_MARKER
    ))
}

/// Formats a single `I18nParamValue` into a string.
fn format_value(value: &I18nParamValue) -> String {
    let flags = value.flags;
    // Element tags with a structural directive use a special form that concatenates the element
    // and template values.
    if flags.contains(I18nParamValueFlags::ELEMENT_TAG)
        && flags.contains(I18nParamValueFlags::TEMPLATE_TAG)
    {
        let I18nParamValueKind::ElementAndTemplate { element, template } = value.value else {
            return String::new();
        };
        let element_value = format_value(&I18nParamValue {
            value: I18nParamValueKind::Index(element),
            sub_template_index: value.sub_template_index,
            flags: flags.without(I18nParamValueFlags::TEMPLATE_TAG),
        });
        let template_value = format_value(&I18nParamValue {
            value: I18nParamValueKind::Index(template),
            sub_template_index: value.sub_template_index,
            flags: flags.without(I18nParamValueFlags::ELEMENT_TAG),
        });
        // Matches TemplateDefinitionBuilder output, which records the template value twice for
        // self-closing tags and flips the order for closing tags.
        if flags.contains(I18nParamValueFlags::OPEN_TAG)
            && flags.contains(I18nParamValueFlags::CLOSE_TAG)
        {
            return format!("{}{}{}", template_value, element_value, template_value);
        }
        if flags.contains(I18nParamValueFlags::CLOSE_TAG) {
            return format!("{}{}", element_value, template_value);
        }
        return format!("{}{}", template_value, element_value);
    }

    // Self-closing tags use a special form that concatenates the start and close tag values.
    if flags.contains(I18nParamValueFlags::OPEN_TAG)
        && flags.contains(I18nParamValueFlags::CLOSE_TAG)
    {
        let start = format_value(&I18nParamValue {
            flags: flags.without(I18nParamValueFlags::CLOSE_TAG),
            ..value.clone()
        });
        let close = format_value(&I18nParamValue {
            flags: flags.without(I18nParamValueFlags::OPEN_TAG),
            ..value.clone()
        });
        return format!("{}{}", start, close);
    }

    let raw = match value.value {
        I18nParamValueKind::Index(i) => i.to_string(),
        I18nParamValueKind::ElementAndTemplate { element, .. } => element.to_string(),
    };

    // If there are no special flags, just return the raw value.
    if flags == I18nParamValueFlags::NONE {
        return raw;
    }

    // Encode the remaining flags as part of the value.
    let tag_marker = if flags.contains(I18nParamValueFlags::ELEMENT_TAG) {
        ELEMENT_MARKER
    } else if flags.contains(I18nParamValueFlags::TEMPLATE_TAG) {
        TEMPLATE_MARKER
    } else {
        ""
    };
    let close_marker = if !tag_marker.is_empty() && flags.contains(I18nParamValueFlags::CLOSE_TAG) {
        TAG_CLOSE_MARKER
    } else {
        ""
    };
    let context = value
        .sub_template_index
        .map(|i| format!("{}{}", CONTEXT_MARKER, i))
        .unwrap_or_default();
    format!(
        "{}{}{}{}{}{}",
        ESCAPE, close_marker, tag_marker, raw, context, ESCAPE
    )
}
