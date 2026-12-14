//! Phase: Collect i18n consts.
//!
//! Lifts i18n messages into the consts array: serializes each extracted message (and its ICU
//! sub-messages) into `goog.getMsg` / `$localize` initialization statements, records the
//! message variables for i18n attributes, builds the `i18nAttributes` configuration arrays, and
//! propagates the message const indices into the i18n ops. Mirrors Angular's
//! `i18n_const_collection.ts`.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, I18nExpressionFor, I18nMessageData, OrderedMap, UpdateOp, XrefId};
use crate::output::{
    BinaryOperator, LeadingComment, OutputExpr, OutputLiteralMapEntry, OutputStmt, SourceSpan,
    UnaryOperator, VarModifier,
};

use super::i18n_serializers::{
    format_i18n_placeholder_name, get_i18n_message_source_span, i18n_meta_to_jsdoc,
    serialize_i18n_head, serialize_i18n_message_for_get_msg, serialize_i18n_message_for_localize,
    serialize_i18n_template_part,
};

/// Name of the global variable used to determine whether Closure translations are used.
const NG_I18N_CLOSURE_MODE: &str = "ngI18nClosureMode";
/// Prefix for non-`goog.getMsg` i18n-related vars. Lowercase on purpose: Closure considers
/// variables like `I18N_0` constants and throws when their value changes.
const TRANSLATION_VAR_PREFIX: &str = "i18n_";
/// Prefix of ICU expressions for post processing.
const I18N_ICU_MAPPING_PREFIX: &str = "I18N_EXP_";
/// The escape sequence used for message param values.
const ESCAPE: char = '\u{FFFD}';
/// Closure variables holding messages must be named `MSG_[A-Z0-9]+`.
const CLOSURE_TRANSLATION_VAR_PREFIX: &str = "MSG_";
/// Amount of messages per template after which the i18n generation code is pulled into separate
/// functions, to avoid hitting TypeScript's control flow analysis limit.
const MESSAGE_EXTRACTION_LIMIT: usize = 250;

pub fn phase_collect_i18n_consts(job: &mut ComponentCompilationJob) {
    let file_based_i18n_suffix = file_based_i18n_suffix(job);

    // Step one: collect the messages and the i18n attribute expressions.
    let mut messages: HashMap<XrefId, I18nMessageData> = HashMap::new();
    let mut message_order: Vec<(XrefId, XrefId)> = Vec::new(); // (unit, message)
    let mut requires_extraction: HashMap<XrefId, bool> = HashMap::new();
    // Element xref -> I18nAttributes op xref
    let mut i18n_attributes_by_element: HashMap<XrefId, XrefId> = HashMap::new();
    // Element xref -> (attribute name, context) of i18n attribute expressions
    let mut i18n_expressions_by_element: HashMap<XrefId, Vec<(String, XrefId)>> = HashMap::new();

    let unit_xrefs: Vec<XrefId> = job.units().map(|u| u.xref).collect();
    for &unit_xref in &unit_xrefs {
        let unit = job.get_view(unit_xref).unwrap();
        for op in unit.create.iter() {
            match op {
                CreateOp::I18nAttributes { xref, target, .. } => {
                    i18n_attributes_by_element.insert(*target, *xref);
                }
                CreateOp::I18nMessage(data) => {
                    requires_extraction
                        .insert(data.xref, messages.len() >= MESSAGE_EXTRACTION_LIMIT);
                    message_order.push((unit_xref, data.xref));
                    messages.insert(data.xref, (**data).clone());
                }
                _ => {}
            }
        }
        for op in unit.update.iter() {
            if let UpdateOp::I18nExpression {
                usage: I18nExpressionFor::Attribute,
                target,
                name,
                context,
                ..
            } = op
            {
                i18n_expressions_by_element
                    .entry(*target)
                    .or_default()
                    .push((name.clone(), *context));
            }
        }
    }

    // Step two: serialize the extracted messages for root i18n blocks and i18n attributes into
    // the const array, recording the variable expression for each message.
    let mut i18n_values_by_context: HashMap<XrefId, OutputExpr> = HashMap::new();
    let mut message_const_indices: HashMap<XrefId, usize> = HashMap::new();
    for (_, msg_xref) in &message_order {
        let Some(message) = messages.get(msg_xref) else {
            continue;
        };
        if message.message_placeholder.is_some() {
            continue;
        }
        let collected = collect_message(
            job,
            &file_based_i18n_suffix,
            &mut messages,
            &requires_extraction,
            *msg_xref,
        );
        let message = &messages[msg_xref];
        match message.i18n_block {
            Some(block) => {
                // A regular i18n message with a corresponding i18n block.
                let const_index = add_const(job, collected.value, collected.statements);
                message_const_indices.insert(block, const_index);
            }
            None => {
                // An i18n attribute: extract the initializers into the consts initializers.
                job.consts_initializers.extend(collected.statements);

                // This i18n message may correspond to individual extracted attributes. If so, the
                // value of each such attribute is updated to read the extracted i18n variable.
                let i18n_context = message.i18n_context;
                for unit in job.units_mut() {
                    unit.create.for_each_mut(|_id, op| {
                        if let CreateOp::ExtractedAttribute(attr) = op {
                            if attr.i18n_context == Some(i18n_context) {
                                attr.expression = Some(collected.value.clone());
                            }
                        }
                    });
                }

                // Save the i18n variable value for later.
                i18n_values_by_context.insert(i18n_context, collected.value);
            }
        }
    }
    // Remove the message ops.
    for unit in job.units_mut() {
        let ids: Vec<_> = unit
            .create
            .iter_with_ids()
            .filter_map(|(id, op)| matches!(op, CreateOp::I18nMessage(_)).then_some(id))
            .collect();
        for id in ids {
            unit.create.remove(id);
        }
    }

    // Step three: serialize the I18nAttributes configurations into the const array. Each config
    // contains pairs of binding name and the i18n variable providing its value.
    let mut attribute_configs: Vec<(XrefId, usize)> = Vec::new();
    for &unit_xref in &unit_xrefs {
        let unit = job.get_view(unit_xref).unwrap();
        let element_xrefs: Vec<XrefId> = unit
            .create
            .iter()
            .filter(|op| is_element_or_container_op(op))
            .filter_map(|op| op.xref())
            .collect();
        for elem in element_xrefs {
            let Some(&i18n_attributes) = i18n_attributes_by_element.get(&elem) else {
                continue;
            };
            let Some(expressions) = i18n_expressions_by_element.get(&elem) else {
                continue;
            };
            let mut seen = HashSet::new();
            let mut config = Vec::new();
            for (name, context) in expressions {
                if !seen.insert(name.clone()) {
                    continue;
                }
                let Some(value) = i18n_values_by_context.get(context) else {
                    continue;
                };
                config.push(OutputExpr::single_quote_string(name));
                config.push(value.clone());
            }
            let index = add_const(job, OutputExpr::array(config), Vec::new());
            attribute_configs.push((i18n_attributes, index));
        }
    }
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| {
            if let CreateOp::I18nAttributes {
                xref,
                config_const_index,
                ..
            } = op
            {
                if let Some((_, index)) = attribute_configs.iter().find(|(x, _)| x == xref) {
                    *config_const_index = *index;
                }
            }
        });
    }

    // Step four: propagate the extracted const index into the i18n ops messages were extracted
    // from.
    for unit in job.units_mut() {
        unit.create.for_each_mut(|_id, op| {
            if let CreateOp::I18nStart {
                root, const_index, ..
            }
            | CreateOp::I18n {
                root, const_index, ..
            } = op
            {
                if let Some(index) = message_const_indices.get(root) {
                    *const_index = *index;
                }
            }
        });
    }
}

/// Adds a const (deduplicating equivalent ones); initializers are only added for new consts
/// (`job.addConst`).
fn add_const(
    job: &mut ComponentCompilationJob,
    value: OutputExpr,
    initializers: Vec<OutputStmt>,
) -> usize {
    if let Some(index) = job.consts.iter().position(|c| *c == value) {
        return index;
    }
    let index = job.consts.len();
    job.consts.push(value);
    job.consts_initializers.extend(initializers);
    index
}

fn is_element_or_container_op(op: &CreateOp) -> bool {
    matches!(
        op,
        CreateOp::ElementStart { .. }
            | CreateOp::Element { .. }
            | CreateOp::ContainerStart { .. }
            | CreateOp::Container { .. }
            | CreateOp::DomTemplate { .. }
            | CreateOp::ConditionalCreate { .. }
            | CreateOp::ConditionalBranchCreate { .. }
            | CreateOp::RepeaterCreate { .. }
    )
}

/// The file-based suffix of Closure translation variable names
/// (`relativeContextFilePath.replace(/[^A-Za-z0-9]/g, '_').toUpperCase() + '_'`).
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/i18n_const_collection.ts#L79-L80
fn file_based_i18n_suffix(job: &ComponentCompilationJob) -> String {
    // `relativeContextFilePath`, which the caller computes against the project's root
    // directories. The entry points that leave it unset address the component by its name.
    let relative_context_file_path = job
        .template_path
        .clone()
        .unwrap_or_else(|| format!("{}.ts", job.component_name));
    // The regular expression replaces UTF-16 code units: a character outside the BMP becomes `__`.
    let mut suffix = String::with_capacity(relative_context_file_path.len() + 1);
    for c in relative_context_file_path.chars() {
        if c.is_ascii_alphanumeric() {
            suffix.push(c.to_ascii_uppercase());
        } else {
            suffix.extend(std::iter::repeat_n('_', c.len_utf16()));
        }
    }
    suffix.push('_');
    suffix
}

struct CollectedMessage {
    value: OutputExpr,
    statements: Vec<OutputStmt>,
}

/// Collects the given message into statements to be added to the consts initializers,
/// recursively collecting its sub-messages (`collectMessage`).
fn collect_message(
    job: &mut ComponentCompilationJob,
    file_based_i18n_suffix: &str,
    messages: &mut HashMap<XrefId, I18nMessageData>,
    requires_extraction: &HashMap<XrefId, bool>,
    msg_xref: XrefId,
) -> CollectedMessage {
    // Recursively collect sub-messages, recording each sub-message's variable under its
    // placeholder. Multiple sub-messages may share a placeholder.
    let mut statements = Vec::new();
    let mut sub_message_placeholders: OrderedMap<Vec<OutputExpr>> = OrderedMap::new();
    let sub_messages = messages[&msg_xref].sub_messages.clone();
    for sub_xref in sub_messages {
        let collected = collect_message(
            job,
            file_based_i18n_suffix,
            messages,
            requires_extraction,
            sub_xref,
        );
        statements.extend(collected.statements);
        let placeholder = messages[&sub_xref]
            .message_placeholder
            .clone()
            .unwrap_or_default();
        sub_message_placeholders
            .entry_or_insert_with(&placeholder, Vec::new)
            .push(collected.value);
    }

    let message_op = messages.get_mut(&msg_xref).unwrap();
    add_sub_message_params(message_op, &sub_message_placeholders);
    // Sort the params for consistency with TemplateDefinitionBuilder output.
    message_op.params.sort_by_key();
    let message_op = message_op.clone();

    // Closure Compiler requires const names to start with `MSG_` but disallows any other const to
    // start with `MSG_`, so a variable starting with `MSG_` is defined just for `goog.getMsg`.
    let closure_var = i18n_generate_closure_var(
        job,
        &message_op.message.id,
        file_based_i18n_suffix,
        job.i18n_use_external_ids,
    );

    // If necessary, add a post-processing step resolving the params set in post-processing.
    let transform =
        if message_op.needs_postprocessing || !message_op.postprocessing_params.is_empty() {
            let mut postprocessing_params = message_op.postprocessing_params.clone();
            postprocessing_params.sort_by_key();
            let mut extra_args = Vec::new();
            if !postprocessing_params.is_empty() {
                extra_args.push(OutputExpr::map(postprocessing_params.iter().map(
                    |(k, v)| {
                        OutputLiteralMapEntry::quoted_property(
                            format_i18n_placeholder_name(k, false),
                            v.clone(),
                        )
                    },
                )));
            }
            Some(extra_args)
        } else {
            None
        };

    let requires_extraction = requires_extraction.get(&msg_xref).copied().unwrap_or(false);
    let value = if requires_extraction {
        // Wrap the message in a function returning it. A generic `msg` variable name suffices
        // since there are no collisions inside the function.
        let fn_name = job.pool.unique_name(TRANSLATION_VAR_PREFIX);
        let mut body = translation_decl_stmts(&message_op, "msg", &closure_var, transform);
        body.push(OutputStmt::return_expr(OutputExpr::variable("msg")));
        job.pool.statements.push(OutputStmt::DeclareFnStmt {
            name: fn_name.clone(),
            params: Vec::new(),
            body,
            return_type: Some("any".to_string()),
        });
        OutputExpr::call(OutputExpr::variable(&fn_name), Vec::new())
    } else {
        let main_var = job.pool.unique_name(TRANSLATION_VAR_PREFIX);
        statements.extend(translation_decl_stmts(
            &message_op,
            &main_var,
            &closure_var,
            transform,
        ));
        OutputExpr::variable(&main_var)
    };

    CollectedMessage { value, statements }
}

/// Adds sub-message placeholders to the message params (`addSubMessageParams`). A placeholder
/// referencing a single sub-message uses its variable directly; one referencing multiple
/// sub-messages uses a special value resolved during post-processing.
fn add_sub_message_params(
    message_op: &mut I18nMessageData,
    sub_message_placeholders: &OrderedMap<Vec<OutputExpr>>,
) {
    for (placeholder, sub_messages) in sub_message_placeholders.iter() {
        if sub_messages.len() == 1 {
            message_op
                .params
                .insert(placeholder.clone(), sub_messages[0].clone());
        } else {
            message_op.params.insert(
                placeholder.clone(),
                OutputExpr::string(format!(
                    "{}{}{}{}",
                    ESCAPE, I18N_ICU_MAPPING_PREFIX, placeholder, ESCAPE
                )),
            );
            message_op
                .postprocessing_params
                .insert(placeholder.clone(), OutputExpr::array(sub_messages.clone()));
        }
    }
}

/// Generates the Closure-specific variable name for a message (`i18nGenerateClosureVar`).
fn i18n_generate_closure_var(
    job: &mut ComponentCompilationJob,
    message_id: &str,
    file_based_i18n_suffix: &str,
    use_external_ids: bool,
) -> String {
    if use_external_ids {
        let prefix = format!("{}EXTERNAL_", CLOSURE_TRANSLATION_VAR_PREFIX).to_uppercase();
        let unique_suffix = job.pool.unique_name(file_based_i18n_suffix);
        return format!(
            "{}{}$${}",
            prefix,
            sanitize_identifier(message_id),
            unique_suffix
        );
    }
    let prefix = format!(
        "{}{}",
        CLOSURE_TRANSLATION_VAR_PREFIX, file_based_i18n_suffix
    )
    .to_uppercase();
    job.pool.unique_name(&prefix)
}

/// Replaces non-word characters with `_` (`sanitizeIdentifier`).
fn sanitize_identifier(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Generates the statements defining a translation (`getTranslationDeclStmts`):
///
/// ```ts
/// let i18n_1;
/// if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
///   const MSG_EXTERNAL_XXX = goog.getMsg('...', {...}, {original_code: {...}});
///   i18n_1 = MSG_EXTERNAL_XXX;
/// } else {
///   i18n_1 = $localize`...`;
/// }
/// i18n_1 = i0.ɵɵi18nPostprocess(i18n_1, {...});
/// ```
fn translation_decl_stmts(
    message_op: &I18nMessageData,
    variable: &str,
    closure_var: &str,
    transform: Option<Vec<OutputExpr>>,
) -> Vec<OutputStmt> {
    let mut statements = vec![
        OutputStmt::DeclareVarStmt {
            name: variable.to_string(),
            value: None,
            modifier: VarModifier::Let,
            type_name: None,
        },
        OutputStmt::IfStmt {
            condition: closure_mode_guard(),
            true_case: google_get_msg_statements(variable, message_op, closure_var),
            false_case: localize_statements(variable, message_op),
        },
    ];
    if let Some(extra_args) = transform {
        let mut args = vec![OutputExpr::variable(variable)];
        args.extend(extra_args);
        statements.push(OutputStmt::ExpressionStmt(OutputExpr::binary(
            BinaryOperator::Assign,
            OutputExpr::variable(variable),
            OutputExpr::call(OutputExpr::external(Some("i0"), "ɵɵi18nPostprocess"), args),
        )));
    }
    statements
}

/// `typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode`
fn closure_mode_guard() -> OutputExpr {
    OutputExpr::binary(
        BinaryOperator::And,
        OutputExpr::binary(
            BinaryOperator::NotIdentical,
            OutputExpr::unary(
                UnaryOperator::Typeof,
                OutputExpr::variable(NG_I18N_CLOSURE_MODE),
            ),
            OutputExpr::single_quote_string("undefined"),
        ),
        OutputExpr::variable(NG_I18N_CLOSURE_MODE),
    )
}

/// Generates a `goog.getMsg()` statement and reassignment (`createGoogleGetMsgStatements`).
fn google_get_msg_statements(
    variable: &str,
    message_op: &I18nMessageData,
    closure_var: &str,
) -> Vec<OutputStmt> {
    let message = &message_op.message;
    let message_string = serialize_i18n_message_for_get_msg(message);
    let mut args = vec![OutputExpr::single_quote_string(&message_string)];
    if !message_op.params.is_empty() {
        // Message template parameters containing the magic strings replaced by the Angular
        // runtime with real data.
        args.push(OutputExpr::map(message_op.params.iter().map(|(k, v)| {
            OutputLiteralMapEntry::quoted_property(format_i18n_placeholder_name(k, true), v.clone())
        })));
        // Message options object, containing the original source code of placeholders.
        let original_code = message_op.params.iter().map(|(param, _)| {
            let source = match message.placeholders.get(param) {
                Some(ph) => ph.source.clone(),
                // Otherwise it must be an ICU expression: use its source.
                None => message
                    .placeholder_to_message
                    .get(param)
                    .map(|m| m.nodes_source.clone())
                    .unwrap_or_default(),
            };
            OutputLiteralMapEntry::quoted_property(
                format_i18n_placeholder_name(param, true),
                OutputExpr::single_quote_string(&source),
            )
        });
        args.push(OutputExpr::map(vec![OutputLiteralMapEntry::property(
            "original_code",
            OutputExpr::map(original_code),
        )]));
    }

    vec![
        OutputStmt::Comment(i18n_meta_to_jsdoc(message)),
        OutputStmt::DeclareVarStmt {
            name: closure_var.to_string(),
            value: Some(OutputExpr::WithLeadingComments {
                expr: Box::new(OutputExpr::call(OutputExpr::variable("goog.getMsg"), args)),
                comments: vec![LeadingComment::ts_ignore()],
            }),
            modifier: VarModifier::Const,
            type_name: None,
        },
        OutputStmt::ExpressionStmt(OutputExpr::binary(
            BinaryOperator::Assign,
            OutputExpr::variable(variable),
            OutputExpr::variable(closure_var),
        )),
    ]
}

/// Generates the `$localize` assignment (`createLocalizeStatements`).
fn localize_statements(variable: &str, message_op: &I18nMessageData) -> Vec<OutputStmt> {
    let message = &message_op.message;
    let (message_parts, placeholders) = serialize_i18n_message_for_localize(message);
    let source_span = SourceSpan::from_opt(get_i18n_message_source_span(message));
    // Params keyed by public placeholder names.
    let params: HashMap<String, OutputExpr> = message_op
        .params
        .iter()
        .map(|(k, v)| (format_i18n_placeholder_name(k, false), v.clone()))
        .collect();

    let head = serialize_i18n_head(message, message_parts.first(), &source_span);
    let mut parts = Vec::with_capacity(placeholders.len());
    let mut expressions = Vec::with_capacity(placeholders.len());
    let mut placeholder_spans = Vec::with_capacity(placeholders.len());
    for (i, placeholder) in placeholders.iter().enumerate() {
        let expr = params
            .get(&placeholder.text)
            .cloned()
            .unwrap_or(OutputExpr::Literal(crate::output::LiteralValue::Undefined));
        let ph_span = placeholder
            .source_span
            .clone()
            .map(SourceSpan::new)
            .or_else(|| expr.source_span().cloned().map(SourceSpan::new))
            .unwrap_or_else(|| source_span.clone());
        expressions.push(expr);
        placeholder_spans.push(ph_span);
        parts.push(serialize_i18n_template_part(
            placeholder,
            message_parts.get(i + 1),
            &source_span,
        ));
    }

    vec![
        OutputStmt::Comment("/* @ts-ignore */".to_string()),
        OutputStmt::ExpressionStmt(OutputExpr::binary(
            BinaryOperator::Assign,
            OutputExpr::variable(variable),
            OutputExpr::LocalizedString(Box::new(crate::output::LocalizedStringExpr {
                head,
                parts,
                expressions,
                placeholder_spans,
                source_span,
            })),
        )),
    ]
}
