//! Creation of `@boundary` blocks.
//!
//! Port of `@angular/compiler/src/render3/r3_boundaries.ts`
//! (https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_boundaries.ts).

use super::r3_template_transform::{CreateResult, HtmlAstToIvyAst};
use super::util::{match_keyword_and_whitespace, match_let_pattern, parse_let_parameters};
use crate::expression_parser::ast::AST;
use crate::ml_parser::ast as html;
use crate::parse_util::{ParseError, ParseSourceSpan};
use crate::render3::r3_ast as t;
use crate::util::is_js_whitespace;

/// Upstream `WHEN_PATTERN` (`/^(when\s+)(.*)/`): `(match[1], match[2])`. `.` stops at the first
/// line terminator.
fn match_when_pattern(expression: &str) -> Option<(&str, &str)> {
    let rest = match_keyword_and_whitespace(expression, "when")?;
    let group_1 = &expression[..expression.len() - rest.len()];
    let end = rest
        .find(['\n', '\r', '\u{2028}', '\u{2029}'])
        .unwrap_or(rest.len());
    Some((group_1, &rest[..end]))
}

/// `/^\s*[$A-Z_][0-9A-Z_$]*\s*=/i`.
fn is_alias_match(expression: &str) -> bool {
    let rest = expression.trim_start_matches(is_js_whitespace);
    let mut chars = rest.char_indices();
    let Some((_, first)) = chars.next() else {
        return false;
    };
    if !(first == '$' || first == '_' || first.is_ascii_alphabetic()) {
        return false;
    }
    let ident_end = chars
        .find(|(_, c)| !(*c == '$' || *c == '_' || c.is_ascii_alphanumeric()))
        .map_or(rest.len(), |(i, _)| i);
    rest[ident_end..]
        .trim_start_matches(is_js_whitespace)
        .starts_with('=')
}

pub fn is_connected_boundary_error_block(name: &str) -> bool {
    name == "error"
}

pub fn create_boundary_block(
    ast: &html::Block,
    connected_blocks: &[&html::Block],
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> CreateResult<t::BoundaryBlock> {
    let mut errors: Vec<ParseError> = Vec::new();
    let mut error_blocks: Vec<t::BoundaryErrorBlock> = Vec::new();

    if !ast.parameters.is_empty() {
        errors.push(ParseError::new(
            ast.source_span.clone(),
            "@boundary block cannot have parameters",
        ));
    }

    for block in connected_blocks {
        if block.name != "error" {
            errors.push(ParseError::new(
                block.source_span.clone(),
                format!("Unrecognized @boundary connected block @{}", block.name),
            ));
            continue;
        }
        let empty_span = ParseSourceSpan::new(
            block.start_source_span.end.clone(),
            block.start_source_span.end.clone(),
        );
        let mut context_variables: Vec<t::Variable> = ["$error", "$reset"]
            .iter()
            .map(|name| t::Variable {
                name: name.to_string(),
                value: name.to_string(),
                source_span: empty_span.clone(),
                key_span: empty_span.clone(),
                value_span: Some(empty_span.clone()),
            })
            .collect();
        let mut expression: Option<AST> = None;

        for param in &block.parameters {
            let let_match = match_let_pattern(&param.expression);
            let is_alias = is_alias_match(&param.expression);

            if let_match.is_some() || is_alias {
                let expression_to_parse = let_match.map_or(param.expression.as_str(), |m| m.1);
                let variables_span = match let_match {
                    Some((let_match_0, let_match_1)) => ParseSourceSpan::new(
                        param
                            .source_span
                            .start
                            .move_by((let_match_0.len() - let_match_1.len()) as isize),
                        param.source_span.end.clone(),
                    ),
                    None => param.source_span.clone(),
                };

                parse_let_parameters(
                    &param.source_span,
                    expression_to_parse,
                    &variables_span,
                    &mut context_variables,
                    &mut errors,
                    |name, variable_name, source_span, context, errors| {
                        if variable_name != "$error" && variable_name != "$reset" {
                            errors.push(ParseError::new(
                                source_span.clone(),
                                format!(
                                    "Unknown context variable \"{variable_name}\". Only \"$error\" and \"$reset\" are allowed"
                                ),
                            ));
                        } else if context.iter().any(|v| v.name == name) {
                            errors.push(ParseError::new(
                                source_span.clone(),
                                format!("Duplicate \"let\" parameter variable \"{name}\""),
                            ));
                        }
                    },
                    "@error block",
                    Some("$error"),
                );
                continue;
            }

            if let Some((_, when_match_2)) = match_when_pattern(&param.expression) {
                if expression.is_some() {
                    errors.push(ParseError::new(
                        param.source_span.clone(),
                        "@error block can only have one \"when\" expression",
                    ));
                } else {
                    let start = param.expression.find(when_match_2).unwrap_or(0);
                    let end = start + when_match_2.len();
                    let expression_ast = visitor.binding_parser().parse_binding(
                        &param.expression[start..end],
                        false,
                        &param.source_span,
                        param.source_span.start.offset + start,
                    );
                    expression = Some(expression_ast.ast);
                }
                continue;
            }

            errors.push(ParseError::new(
                param.source_span.clone(),
                format!(
                    "Unrecognized @error block parameter \"{}\"",
                    param.expression
                ),
            ));
        }

        error_blocks.push(t::BoundaryErrorBlock {
            children: visitor.visit_all(&block.children),
            context_variables,
            expression,
            name_span: block.name_span.clone(),
            source_span: block.source_span.clone(),
            start_source_span: block.start_source_span.clone(),
            end_source_span: block.end_source_span.clone(),
            i18n: block.i18n.clone(),
        });
    }

    let mut has_unconditional_error_block = false;
    for (i, error_block) in error_blocks.iter().enumerate() {
        if error_block.expression.is_none() {
            if has_unconditional_error_block {
                errors.push(ParseError::new(
                    error_block.source_span.clone(),
                    "@boundary block can only have one unconditional @error block",
                ));
            } else if i != error_blocks.len() - 1 {
                errors.push(ParseError::new(
                    error_block.source_span.clone(),
                    "Unconditional @error block must be the last @error block in the boundary chain",
                ));
            }
            has_unconditional_error_block = true;
        }
    }

    let mut whole_source_span = ast.source_span.clone();
    if let Some(last_error_block) = error_blocks.last() {
        whole_source_span = ParseSourceSpan::new(
            ast.start_source_span.start.clone(),
            last_error_block.source_span.end.clone(),
        );
    }
    let end_source_span = match error_blocks.last() {
        Some(last) => last.end_source_span.clone(),
        None => ast.end_source_span.clone(),
    };

    let node = t::BoundaryBlock {
        children: visitor.visit_all(&ast.children),
        error_blocks,
        name_span: ast.name_span.clone(),
        source_span: whole_source_span,
        main_block_span: ast.source_span.clone(),
        start_source_span: ast.start_source_span.clone(),
        end_source_span,
        i18n: ast.i18n.clone(),
    };

    CreateResult {
        node: Some(node),
        errors,
    }
}
