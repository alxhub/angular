//! Creation of `@defer` blocks.
//!
//! Port of `@angular/compiler/src/render3/r3_deferred_blocks.ts`
//! (https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_deferred_blocks.ts).
//!
//! Upstream's connected-block parsers throw an `Error` that `parseConnectedBlocks` catches and
//! reports at the block's start; here they return `Err(message)`.

use super::r3_deferred_triggers::{
    get_trigger_parameters_start, parse_deferred_time, parse_never_trigger, parse_on_trigger,
    parse_when_trigger,
};
use super::r3_template_transform::{CreateResult, HtmlAstToIvyAst};
use super::util::match_keyword_and_whitespace;
use crate::binding_parser::BindingParser;
use crate::ml_parser::ast as html;
use crate::parse_util::{ParseError, ParseSourceSpan};
use crate::render3::r3_ast as t;
use crate::render3::r3_ast::DeferredTriggerKind;
use crate::util::{is_js_whitespace, js_trim};

/// Matches `^<keyword>\s`: the keyword followed by (at least) one whitespace character.
fn starts_with_keyword_and_separator(value: &str, keyword: &str) -> bool {
    value
        .strip_prefix(keyword)
        .and_then(|rest| rest.chars().next())
        .is_some_and(is_js_whitespace)
}

/// Matches `^<first>\s+<second>\s` (e.g. upstream `PREFETCH_WHEN_PATTERN`,
/// `/^prefetch\s+when\s/`).
fn matches_two_keywords(value: &str, first: &str, second: &str) -> bool {
    match_keyword_and_whitespace(value, first)
        .is_some_and(|rest| starts_with_keyword_and_separator(rest, second))
}

/// Upstream `HYDRATE_NEVER_PATTERN` (`/^hydrate\s+never(\s*)$/`).
fn matches_hydrate_never(value: &str) -> bool {
    match_keyword_and_whitespace(value, "hydrate")
        .and_then(|rest| rest.strip_prefix("never"))
        .is_some_and(|rest| rest.chars().all(is_js_whitespace))
}

/// Predicate function that determines if a block with a specific name can be connected to a
/// `defer` block.
pub fn is_connected_defer_loop_block(name: &str) -> bool {
    name == "placeholder" || name == "loading" || name == "error"
}

/// Creates a deferred block from an HTML AST node.
pub fn create_deferred_block(
    ast: &html::Block,
    connected_blocks: &[&html::Block],
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> CreateResult<t::DeferredBlock> {
    let mut errors: Vec<ParseError> = Vec::new();
    let ConnectedBlocks {
        placeholder,
        loading,
        error,
    } = parse_connected_blocks(connected_blocks, &mut errors, visitor);
    let PrimaryTriggers {
        triggers,
        prefetch_triggers,
        hydrate_triggers,
        defined_name,
    } = parse_primary_triggers(
        ast,
        visitor.binding_parser(),
        &mut errors,
        placeholder.as_ref(),
    );

    // The `defer` block has a main span encompassing all of the connected branches as well.
    let mut last_end_source_span = ast.end_source_span.clone();
    let mut end_of_last_source_span = ast.source_span.end.clone();
    if let Some(last_connected_block) = connected_blocks.last() {
        last_end_source_span = last_connected_block.end_source_span.clone();
        end_of_last_source_span = last_connected_block.source_span.end.clone();
    }

    let source_span_with_connected_blocks =
        ParseSourceSpan::new(ast.source_span.start.clone(), end_of_last_source_span);

    let node = t::DeferredBlock {
        children: visitor.visit_all(&ast.children),
        triggers,
        prefetch_triggers,
        hydrate_triggers,
        placeholder,
        loading,
        error,
        name_span: ast.name_span.clone(),
        source_span: source_span_with_connected_blocks,
        main_block_span: ast.source_span.clone(),
        start_source_span: ast.start_source_span.clone(),
        end_source_span: last_end_source_span,
        defined_name,
        i18n: ast.i18n.clone(),
    };

    CreateResult {
        node: Some(node),
        errors,
    }
}

struct ConnectedBlocks {
    placeholder: Option<t::DeferredBlockPlaceholder>,
    loading: Option<t::DeferredBlockLoading>,
    error: Option<t::DeferredBlockError>,
}

fn parse_connected_blocks(
    connected_blocks: &[&html::Block],
    errors: &mut Vec<ParseError>,
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> ConnectedBlocks {
    let mut placeholder: Option<t::DeferredBlockPlaceholder> = None;
    let mut loading: Option<t::DeferredBlockLoading> = None;
    let mut error: Option<t::DeferredBlockError> = None;

    for block in connected_blocks {
        if !is_connected_defer_loop_block(&block.name) {
            errors.push(ParseError::new(
                block.start_source_span.clone(),
                format!("Unrecognized block \"@{}\"", block.name),
            ));
            break;
        }

        let result: Result<(), String> = match block.name.as_str() {
            "placeholder" => {
                if placeholder.is_some() {
                    errors.push(ParseError::new(
                        block.start_source_span.clone(),
                        "@defer block can only have one @placeholder block",
                    ));
                    Ok(())
                } else {
                    parse_placeholder_block(block, visitor).map(|p| placeholder = Some(p))
                }
            }

            "loading" => {
                if loading.is_some() {
                    errors.push(ParseError::new(
                        block.start_source_span.clone(),
                        "@defer block can only have one @loading block",
                    ));
                    Ok(())
                } else {
                    parse_loading_block(block, visitor).map(|l| loading = Some(l))
                }
            }

            "error" => {
                if error.is_some() {
                    errors.push(ParseError::new(
                        block.start_source_span.clone(),
                        "@defer block can only have one @error block",
                    ));
                    Ok(())
                } else {
                    parse_error_block(block, visitor).map(|e| error = Some(e))
                }
            }

            _ => Ok(()),
        };
        if let Err(message) = result {
            errors.push(ParseError::new(block.start_source_span.clone(), message));
        }
    }

    ConnectedBlocks {
        placeholder,
        loading,
        error,
    }
}

/// `param.expression.slice(getTriggerParametersStart(param.expression))`, parsed as a time.
fn parse_time_parameter(expression: &str) -> Option<f64> {
    let start = get_trigger_parameters_start(expression, 0);
    let value = if start < 0 {
        // `slice(-1)`: the last character.
        expression
            .char_indices()
            .next_back()
            .map_or("", |(i, _)| &expression[i..])
    } else {
        &expression[start as usize..]
    };
    parse_deferred_time(value)
}

fn parse_placeholder_block(
    ast: &html::Block,
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> Result<t::DeferredBlockPlaceholder, String> {
    let mut minimum_time: Option<f64> = None;

    for param in &ast.parameters {
        // Upstream `MINIMUM_PARAMETER_PATTERN` (`/^minimum\s/`).
        if starts_with_keyword_and_separator(&param.expression, "minimum") {
            if minimum_time.is_some() {
                return Err(
                    "@placeholder block can only have one \"minimum\" parameter".to_string()
                );
            }

            let Some(parsed_time) = parse_time_parameter(&param.expression) else {
                return Err("Could not parse time value of parameter \"minimum\"".to_string());
            };

            minimum_time = Some(parsed_time);
        } else {
            return Err(format!(
                "Unrecognized parameter in @placeholder block: \"{}\"",
                param.expression
            ));
        }
    }

    Ok(t::DeferredBlockPlaceholder {
        children: visitor.visit_all(&ast.children),
        minimum_time,
        name_span: ast.name_span.clone(),
        source_span: ast.source_span.clone(),
        start_source_span: ast.start_source_span.clone(),
        end_source_span: ast.end_source_span.clone(),
        i18n: ast.i18n.clone(),
    })
}

fn parse_loading_block(
    ast: &html::Block,
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> Result<t::DeferredBlockLoading, String> {
    let mut after_time: Option<f64> = None;
    let mut minimum_time: Option<f64> = None;

    for param in &ast.parameters {
        // Upstream `AFTER_PARAMETER_PATTERN` (`/^after\s/`).
        if starts_with_keyword_and_separator(&param.expression, "after") {
            if after_time.is_some() {
                return Err("@loading block can only have one \"after\" parameter".to_string());
            }

            let Some(parsed_time) = parse_time_parameter(&param.expression) else {
                return Err("Could not parse time value of parameter \"after\"".to_string());
            };

            after_time = Some(parsed_time);
        } else if starts_with_keyword_and_separator(&param.expression, "minimum") {
            if minimum_time.is_some() {
                return Err("@loading block can only have one \"minimum\" parameter".to_string());
            }

            let Some(parsed_time) = parse_time_parameter(&param.expression) else {
                return Err("Could not parse time value of parameter \"minimum\"".to_string());
            };

            minimum_time = Some(parsed_time);
        } else {
            return Err(format!(
                "Unrecognized parameter in @loading block: \"{}\"",
                param.expression
            ));
        }
    }

    Ok(t::DeferredBlockLoading {
        children: visitor.visit_all(&ast.children),
        after_time,
        minimum_time,
        name_span: ast.name_span.clone(),
        source_span: ast.source_span.clone(),
        start_source_span: ast.start_source_span.clone(),
        end_source_span: ast.end_source_span.clone(),
        i18n: ast.i18n.clone(),
    })
}

fn parse_error_block(
    ast: &html::Block,
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> Result<t::DeferredBlockError, String> {
    if !ast.parameters.is_empty() {
        return Err("@error block cannot have parameters".to_string());
    }

    Ok(t::DeferredBlockError {
        children: visitor.visit_all(&ast.children),
        name_span: ast.name_span.clone(),
        source_span: ast.source_span.clone(),
        start_source_span: ast.start_source_span.clone(),
        end_source_span: ast.end_source_span.clone(),
        i18n: ast.i18n.clone(),
    })
}

struct PrimaryTriggers {
    triggers: t::DeferredBlockTriggers,
    prefetch_triggers: t::DeferredBlockTriggers,
    hydrate_triggers: t::DeferredBlockTriggers,
    defined_name: Option<String>,
}

fn parse_primary_triggers(
    ast: &html::Block,
    binding_parser: &mut BindingParser<'_>,
    errors: &mut Vec<ParseError>,
    placeholder: Option<&t::DeferredBlockPlaceholder>,
) -> PrimaryTriggers {
    let mut triggers = t::DeferredBlockTriggers::default();
    let mut prefetch_triggers = t::DeferredBlockTriggers::default();
    let mut hydrate_triggers = t::DeferredBlockTriggers::default();
    let mut defined_name: Option<String> = None;

    for param in &ast.parameters {
        let expression = param.expression.as_str();
        // The lexer ignores the leading spaces so we can assume
        // that the expression starts with a keyword.
        if starts_with_keyword_and_separator(expression, "when") {
            parse_when_trigger(param, binding_parser, &mut triggers, errors);
        } else if starts_with_keyword_and_separator(expression, "on") {
            parse_on_trigger(param, binding_parser, &mut triggers, errors, placeholder);
        } else if matches_two_keywords(expression, "prefetch", "when") {
            parse_when_trigger(param, binding_parser, &mut prefetch_triggers, errors);
        } else if matches_two_keywords(expression, "prefetch", "on") {
            parse_on_trigger(
                param,
                binding_parser,
                &mut prefetch_triggers,
                errors,
                placeholder,
            );
        } else if matches_two_keywords(expression, "hydrate", "when") {
            parse_when_trigger(param, binding_parser, &mut hydrate_triggers, errors);
        } else if matches_two_keywords(expression, "hydrate", "on") {
            parse_on_trigger(
                param,
                binding_parser,
                &mut hydrate_triggers,
                errors,
                placeholder,
            );
        } else if matches_hydrate_never(expression) {
            parse_never_trigger(param, &mut hydrate_triggers, errors);
        } else if is_block_name_param(expression) {
            if defined_name.is_some() {
                errors.push(ParseError::new(
                    param.source_span.clone(),
                    "Cannot specify multiple name parameters",
                ));
            } else {
                // `expression.slice(5)`: `name` and the first whitespace character.
                let name = js_trim(
                    expression
                        .char_indices()
                        .nth(5)
                        .map_or("", |(i, _)| &expression[i..]),
                );
                if name.starts_with('\'')
                    || name.starts_with('"')
                    || name.ends_with('\'')
                    || name.ends_with('"')
                {
                    errors.push(ParseError::new(
                        param.source_span.clone(),
                        "Block names cannot be quoted in @defer blocks",
                    ));
                } else if !is_block_name(name) {
                    errors.push(ParseError::new(
                        param.source_span.clone(),
                        format!("Invalid block name \"{name}\""),
                    ));
                } else {
                    defined_name = Some(name.to_string());
                }
            }
        } else {
            errors.push(ParseError::new(
                param.source_span.clone(),
                "Unrecognized trigger",
            ));
        }
    }

    if hydrate_triggers.has(DeferredTriggerKind::Never) && hydrate_triggers.len() > 1 {
        errors.push(ParseError::new(
            ast.start_source_span.clone(),
            "Cannot specify additional `hydrate` triggers if `hydrate never` is present",
        ));
    }

    PrimaryTriggers {
        triggers,
        prefetch_triggers,
        hydrate_triggers,
        defined_name,
    }
}

/// Upstream `NAME_PARAMETER_PATTERN` (`/^name\s+/`).
fn is_block_name_param(value: &str) -> bool {
    match_keyword_and_whitespace(value, "name").is_some()
}

/// `/^[a-zA-Z_$][a-zA-Z0-9_$]*$/`.
fn is_block_name(name: &str) -> bool {
    super::util::is_identifier_pattern(name)
}
