//! Creation of the control flow blocks (`@if`, `@for`, `@switch`).
//!
//! Port of `@angular/compiler/src/render3/r3_control_flow.ts`
//! (https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_control_flow.ts).
//!
//! Upstream's regular expressions are written out as matchers with the same (backtracking)
//! semantics. The functions take the [`HtmlAstToIvyAst`] visitor, which owns the binding parser
//! upstream passes alongside it.

use super::r3_template_transform::{CreateResult, HtmlAstToIvyAst};
use super::util::{
    is_identifier_pattern, match_keyword_and_whitespace, match_let_pattern, parse_let_parameters,
};
use crate::binding_parser::BindingParser;
use crate::expression_parser::ast::{ASTWithSource, AstVisitor, BindingPipe};
use crate::ml_parser::ast as html;
use crate::parse_util::{ParseError, ParseSourceSpan};
use crate::render3::r3_ast as t;
use crate::util::{is_js_whitespace, js_trim};

/// Names of variables that are allowed to be used in the `let` expression of a `for` loop
/// (upstream `ALLOWED_FOR_LOOP_LET_VARIABLES`, in insertion order).
const ALLOWED_FOR_LOOP_LET_VARIABLES: [&str; 6] =
    ["$index", "$first", "$last", "$even", "$odd", "$count"];

/// Predicate function that determines if a block with a specific name can be connected to a
/// `for` block.
pub fn is_connected_for_loop_block(name: &str) -> bool {
    name == "empty"
}

/// Predicate function that determines if a block with a specific name can be connected to an
/// `if` block.
pub fn is_connected_if_loop_block(name: &str) -> bool {
    name == "else" || name == "else if"
}

/// Creates an `if` loop block from an HTML AST node.
pub fn create_if_block(
    ast: &html::Block,
    connected_blocks: &[&html::Block],
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> CreateResult<t::IfBlock> {
    let mut errors = validate_if_connected_blocks(connected_blocks);
    let mut branches: Vec<t::IfBlockBranch> = Vec::new();
    let main_block_params =
        parse_conditional_block_parameters(ast, &mut errors, visitor.binding_parser());

    if let Some(main_block_params) = main_block_params {
        branches.push(t::IfBlockBranch {
            expression: Some(main_block_params.expression),
            children: visitor.visit_all(&ast.children),
            expression_alias: main_block_params.expression_alias,
            source_span: ast.source_span.clone(),
            start_source_span: ast.start_source_span.clone(),
            end_source_span: ast.end_source_span.clone(),
            name_span: ast.name_span.clone(),
            i18n: ast.i18n.clone(),
        });
    }

    for block in connected_blocks {
        if block.name == "else if" {
            let params =
                parse_conditional_block_parameters(block, &mut errors, visitor.binding_parser());

            if let Some(params) = params {
                let children = visitor.visit_all(&block.children);
                branches.push(t::IfBlockBranch {
                    expression: Some(params.expression),
                    children,
                    expression_alias: params.expression_alias,
                    source_span: block.source_span.clone(),
                    start_source_span: block.start_source_span.clone(),
                    end_source_span: block.end_source_span.clone(),
                    name_span: block.name_span.clone(),
                    i18n: block.i18n.clone(),
                });
            }
        } else if block.name == "else" {
            let children = visitor.visit_all(&block.children);
            branches.push(t::IfBlockBranch {
                expression: None,
                children,
                expression_alias: None,
                source_span: block.source_span.clone(),
                start_source_span: block.start_source_span.clone(),
                end_source_span: block.end_source_span.clone(),
                name_span: block.name_span.clone(),
                i18n: block.i18n.clone(),
            });
        }
    }

    // The outer IfBlock should have a span that encapsulates all branches.
    let if_block_start_source_span = branches
        .first()
        .map_or(&ast.start_source_span, |b| &b.start_source_span)
        .clone();
    let if_block_end_source_span = match branches.last() {
        Some(last) => last.end_source_span.clone(),
        None => ast.end_source_span.clone(),
    };

    let mut whole_source_span = ast.source_span.clone();
    if let Some(last_branch) = branches.last() {
        whole_source_span = ParseSourceSpan::new(
            if_block_start_source_span.start.clone(),
            last_branch.source_span.end.clone(),
        );
    }

    CreateResult {
        node: Some(t::IfBlock {
            branches,
            source_span: whole_source_span,
            start_source_span: ast.start_source_span.clone(),
            end_source_span: if_block_end_source_span,
            name_span: ast.name_span.clone(),
        }),
        errors,
    }
}

/// Creates a `for` loop block from an HTML AST node.
pub fn create_for_loop(
    ast: &html::Block,
    connected_blocks: &[&html::Block],
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> CreateResult<t::ForLoopBlock> {
    let mut errors: Vec<ParseError> = Vec::new();
    let params = parse_for_loop_parameters(ast, &mut errors, visitor.binding_parser());
    let mut node: Option<t::ForLoopBlock> = None;
    let mut empty: Option<t::ForLoopBlockEmpty> = None;

    for block in connected_blocks {
        if block.name == "empty" {
            if empty.is_some() {
                errors.push(ParseError::new(
                    block.source_span.clone(),
                    "@for loop can only have one @empty block",
                ));
            } else if !block.parameters.is_empty() {
                errors.push(ParseError::new(
                    block.source_span.clone(),
                    "@empty block cannot have parameters",
                ));
            } else {
                empty = Some(t::ForLoopBlockEmpty {
                    children: visitor.visit_all(&block.children),
                    source_span: block.source_span.clone(),
                    start_source_span: block.start_source_span.clone(),
                    end_source_span: block.end_source_span.clone(),
                    name_span: block.name_span.clone(),
                    i18n: block.i18n.clone(),
                });
            }
        } else {
            errors.push(ParseError::new(
                block.source_span.clone(),
                format!("Unrecognized @for loop block \"{}\"", block.name),
            ));
        }
    }

    if let Some(params) = params {
        // The `for` block has a main span that includes the `empty` branch. For only the span of
        // the main `for` body, use `mainSourceSpan`.
        let end_span = match &empty {
            Some(empty) => empty.end_source_span.clone(),
            None => ast.end_source_span.clone(),
        }
        .or_else(|| ast.end_source_span.clone());
        let source_span = ParseSourceSpan::new(
            ast.source_span.start.clone(),
            end_span
                .as_ref()
                .map_or_else(|| ast.source_span.end.clone(), |s| s.end.clone()),
        );
        let track_expression: Option<ASTWithSource>;
        let track_keyword_span: Option<ParseSourceSpan>;

        match params.track_by {
            None => {
                track_expression = None;
                track_keyword_span = None;
                errors.push(ParseError::new(
                    ast.start_source_span.clone(),
                    "@for loop must have a \"track\" expression",
                ));
            }
            Some(track_by) => {
                validate_track_by_expression(
                    &track_by.expression,
                    &track_by.keyword_span,
                    &mut errors,
                );
                track_expression = Some(track_by.expression);
                track_keyword_span = Some(track_by.keyword_span);
            }
        }

        node = Some(t::ForLoopBlock {
            item: params.item_name,
            expression: params.expression,
            track_by: track_expression,
            track_keyword_span,
            context_variables: params.context,
            children: visitor.visit_all(&ast.children),
            empty,
            source_span,
            main_block_span: ast.source_span.clone(),
            start_source_span: ast.start_source_span.clone(),
            end_source_span: end_span,
            name_span: ast.name_span.clone(),
            i18n: ast.i18n.clone(),
        });
    }

    CreateResult { node, errors }
}

/// Creates a switch block from an HTML AST node.
pub fn create_switch_block(
    ast: &html::Block,
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> CreateResult<t::SwitchBlock> {
    let mut errors = validate_switch_block(ast);
    let primary_expression = match ast.parameters.first() {
        Some(param) => parse_block_parameter_to_binding(param, visitor.binding_parser(), None),
        None => visitor
            .binding_parser()
            .parse_binding("", false, &ast.source_span, 0),
    };
    let mut groups: Vec<t::SwitchBlockCaseGroup> = Vec::new();
    let mut unknown_blocks: Vec<t::UnknownBlock> = Vec::new();
    let mut collected_cases: Vec<t::SwitchBlockCase> = Vec::new();
    let mut first_case_start: Option<ParseSourceSpan> = None;
    let mut exhaustive_check: Option<t::SwitchExhaustiveCheck> = None;

    // Here we assume that all the blocks are valid given that we validated them above.
    for node in &ast.children {
        let html::Node::Block(node) = node else {
            continue;
        };

        if (node.name != "case" || node.parameters.is_empty())
            && node.name != "default"
            && node.name != "default never"
        {
            unknown_blocks.push(t::UnknownBlock {
                name: node.name.clone(),
                source_span: node.source_span.clone(),
                name_span: node.name_span.clone(),
            });
            continue;
        }

        if exhaustive_check.is_some() {
            errors.push(ParseError::new(
                node.source_span.clone(),
                "@default block with \"never\" parameter must be the last case in a switch",
            ));
        }

        let is_case = node.name == "case";
        let mut expression: Option<ASTWithSource> = None;

        if is_case {
            expression = Some(parse_block_parameter_to_binding(
                &node.parameters[0],
                visitor.binding_parser(),
                None,
            ));
        } else if node.name == "default never" {
            if let Some(param) = node.parameters.first() {
                expression = Some(parse_block_parameter_to_binding(
                    param,
                    visitor.binding_parser(),
                    None,
                ));
            }

            if !node.children.is_empty()
                || node
                    .end_source_span
                    .as_ref()
                    .is_some_and(|end| end.start.offset != end.end.offset)
            {
                errors.push(ParseError::new(
                    node.source_span.clone(),
                    "@default block with \"never\" parameter cannot have a body",
                ));
            }

            if !collected_cases.is_empty() {
                errors.push(ParseError::new(
                    node.source_span.clone(),
                    "A @case block with no body cannot be followed by a @default block with \"never\" parameter",
                ));
            }

            exhaustive_check = Some(t::SwitchExhaustiveCheck {
                expression,
                source_span: node.source_span.clone(),
                start_source_span: node.start_source_span.clone(),
                end_source_span: node.end_source_span.clone(),
                name_span: node.name_span.clone(),
            });
            continue;
        }

        let switch_case = t::SwitchBlockCase {
            expression,
            source_span: node.source_span.clone(),
            start_source_span: node.start_source_span.clone(),
            end_source_span: node.end_source_span.clone(),
            name_span: node.name_span.clone(),
        };
        collected_cases.push(switch_case);

        // We need to take into account that some cases might have an empty body. ({})
        let case_without_body = node.children.is_empty()
            && node
                .end_source_span
                .as_ref()
                .is_some_and(|end| end.start.offset == end.end.offset);

        if case_without_body {
            if first_case_start.is_none() {
                first_case_start = Some(node.source_span.clone());
            }
            // We'll collect the cases until we find a body.
            continue;
        }

        let mut source_span = node.source_span.clone();
        let mut start_source_span = node.start_source_span.clone();
        if let Some(first) = first_case_start.take() {
            // We need to create a new sourceSpan that represents all the cases that fallthrough
            // to a single block body.
            source_span = ParseSourceSpan::new(first.start.clone(), node.source_span.end.clone());
            start_source_span =
                ParseSourceSpan::new(first.start.clone(), node.start_source_span.end.clone());
        }

        let group = t::SwitchBlockCaseGroup {
            cases: std::mem::take(&mut collected_cases),
            children: visitor.visit_all(&node.children),
            source_span,
            start_source_span,
            end_source_span: node.end_source_span.clone(),
            name_span: node.name_span.clone(),
            i18n: node.i18n.clone(),
        };
        groups.push(group);
    }

    let node = t::SwitchBlock {
        expression: primary_expression,
        groups,
        unknown_blocks,
        exhaustive_check,
        source_span: ast.source_span.clone(),
        start_source_span: ast.start_source_span.clone(),
        end_source_span: ast.end_source_span.clone(),
        name_span: ast.name_span.clone(),
    };

    CreateResult {
        node: Some(node),
        errors,
    }
}

/// The `track` expression of a `for` loop and the span of its keyword.
struct TrackBy {
    expression: ASTWithSource,
    keyword_span: ParseSourceSpan,
}

/// The parsed parameters of a `for` loop block.
struct ForLoopParameters {
    item_name: t::Variable,
    track_by: Option<TrackBy>,
    expression: ASTWithSource,
    context: Vec<t::Variable>,
}

/// Parses the parameters of a `for` loop block.
fn parse_for_loop_parameters(
    block: &html::Block,
    errors: &mut Vec<ParseError>,
    binding_parser: &mut BindingParser<'_>,
) -> Option<ForLoopParameters> {
    let Some((expression_param, secondary_params)) = block.parameters.split_first() else {
        errors.push(ParseError::new(
            block.start_source_span.clone(),
            "@for loop does not have an expression",
        ));
        return None;
    };

    let matched = strip_optional_parentheses(expression_param, errors).and_then(|stripped| {
        match_for_loop_expression(&stripped).map(|(a, b)| (a.to_string(), b.to_string()))
    });

    let Some((item_name, raw_expression)) =
        matched.filter(|(_, raw_expression)| !js_trim(raw_expression).is_empty())
    else {
        errors.push(ParseError::new(
            expression_param.source_span.clone(),
            "Cannot parse expression. @for loop expression must match the pattern \"<identifier> of <expression>\"",
        ));
        return None;
    };

    if ALLOWED_FOR_LOOP_LET_VARIABLES.contains(&item_name.as_str()) {
        errors.push(ParseError::new(
            expression_param.source_span.clone(),
            format!(
                "@for loop item name cannot be one of {}.",
                ALLOWED_FOR_LOOP_LET_VARIABLES.join(", ")
            ),
        ));
    }

    // `expressionParam.expression` contains the variable declaration and the expression of the
    // for...of statement, i.e. 'user of users' The variable of a ForOfStatement is _only_ the
    // "const user" part and does not include "of x".
    let variable_name = expression_param.expression.split(' ').next().unwrap_or("");
    let variable_span = ParseSourceSpan::new(
        expression_param.source_span.start.clone(),
        expression_param
            .source_span
            .start
            .move_by(variable_name.len() as isize),
    );
    let mut result = ForLoopParameters {
        item_name: t::Variable {
            name: item_name.clone(),
            value: "$implicit".to_string(),
            source_span: variable_span.clone(),
            key_span: variable_span,
            value_span: None,
        },
        track_by: None,
        expression: parse_block_parameter_to_binding(
            expression_param,
            binding_parser,
            Some(&raw_expression),
        ),
        context: ALLOWED_FOR_LOOP_LET_VARIABLES
            .iter()
            .map(|variable_name| {
                // Give ambiently-available context variables empty spans at the end of
                // the start of the `for` block, since they are not explicitly defined.
                let empty_span_after_for_block_start = ParseSourceSpan::new(
                    block.start_source_span.end.clone(),
                    block.start_source_span.end.clone(),
                );
                t::Variable {
                    name: variable_name.to_string(),
                    value: variable_name.to_string(),
                    source_span: empty_span_after_for_block_start.clone(),
                    key_span: empty_span_after_for_block_start,
                    value_span: None,
                }
            })
            .collect(),
    };

    for param in secondary_params {
        if let Some((let_match_0, let_match_1)) = match_let_pattern(&param.expression) {
            let variables_span = ParseSourceSpan::new(
                param
                    .source_span
                    .start
                    .move_by((let_match_0.len() - let_match_1.len()) as isize),
                param.source_span.end.clone(),
            );
            parse_let_parameters(
                &param.source_span,
                let_match_1,
                &variables_span,
                &mut result.context,
                errors,
                |name, variable_name, source_span, context, errors| {
                    if !ALLOWED_FOR_LOOP_LET_VARIABLES.contains(&variable_name) {
                        errors.push(ParseError::new(
                            source_span.clone(),
                            format!(
                                "Unknown \"let\" parameter variable \"{variable_name}\". The allowed variables are: {}",
                                ALLOWED_FOR_LOOP_LET_VARIABLES.join(", ")
                            ),
                        ));
                    } else if name == item_name {
                        errors.push(ParseError::new(
                            source_span.clone(),
                            format!(
                                "Invalid @for loop \"let\" parameter. Variable cannot be called \"{item_name}\""
                            ),
                        ));
                    } else if context.iter().any(|v| v.name == name) {
                        errors.push(ParseError::new(
                            source_span.clone(),
                            format!("Duplicate \"let\" parameter variable \"{variable_name}\""),
                        ));
                    }
                },
                "@for loop",
                None,
            );
            continue;
        }

        if let Some(track_match_1) = match_keyword_and_whitespace(&param.expression, "track") {
            if result.track_by.is_some() {
                errors.push(ParseError::new(
                    param.source_span.clone(),
                    "@for loop can only have one \"track\" expression",
                ));
            } else {
                let expression =
                    parse_block_parameter_to_binding(param, binding_parser, Some(track_match_1));
                if expression.ast.is_empty_expr() {
                    errors.push(ParseError::new(
                        block.start_source_span.clone(),
                        "@for loop must have a \"track\" expression",
                    ));
                }
                let keyword_span = ParseSourceSpan::new(
                    param.source_span.start.clone(),
                    param.source_span.start.move_by("track".len() as isize),
                );
                result.track_by = Some(TrackBy {
                    expression,
                    keyword_span,
                });
            }
            continue;
        }

        errors.push(ParseError::new(
            param.source_span.clone(),
            format!("Unrecognized @for loop parameter \"{}\"", param.expression),
        ));
    }

    Some(result)
}

/// Upstream `PipeVisitor`.
#[derive(Default)]
struct PipeVisitor {
    has_pipe: bool,
}

impl AstVisitor for PipeVisitor {
    fn visit_pipe(&mut self, _ast: &BindingPipe) {
        self.has_pipe = true;
    }
}

fn validate_track_by_expression(
    expression: &ASTWithSource,
    parse_source_span: &ParseSourceSpan,
    errors: &mut Vec<ParseError>,
) {
    let mut visitor = PipeVisitor::default();
    visitor.visit(&expression.ast);
    if visitor.has_pipe {
        errors.push(ParseError::new(
            parse_source_span.clone(),
            "Cannot use pipes in track expressions",
        ));
    }
}

/// Checks that the shape of the blocks connected to an `@if` block is correct. Returns an array
/// of errors.
fn validate_if_connected_blocks(connected_blocks: &[&html::Block]) -> Vec<ParseError> {
    let mut errors: Vec<ParseError> = Vec::new();
    let mut has_else = false;

    for (i, block) in connected_blocks.iter().enumerate() {
        if block.name == "else" {
            if has_else {
                errors.push(ParseError::new(
                    block.start_source_span.clone(),
                    "Conditional can only have one @else block",
                ));
            } else if connected_blocks.len() > 1 && i < connected_blocks.len() - 1 {
                errors.push(ParseError::new(
                    block.start_source_span.clone(),
                    "@else block must be last inside the conditional",
                ));
            } else if !block.parameters.is_empty() {
                errors.push(ParseError::new(
                    block.start_source_span.clone(),
                    "@else block cannot have parameters",
                ));
            }
            has_else = true;
        } else if block.name != "else if" {
            errors.push(ParseError::new(
                block.start_source_span.clone(),
                format!("Unrecognized conditional block @{}", block.name),
            ));
        }
    }

    errors
}

/// Checks that the shape of a `switch` block is valid. Returns an array of errors.
fn validate_switch_block(ast: &html::Block) -> Vec<ParseError> {
    let mut errors: Vec<ParseError> = Vec::new();
    let mut has_default = false;

    if ast.parameters.len() != 1 {
        errors.push(ParseError::new(
            ast.start_source_span.clone(),
            "@switch block must have exactly one parameter",
        ));
        return errors;
    }

    for node in &ast.children {
        // Skip over comments and empty text nodes inside the switch block.
        // Empty text nodes can be used for formatting while comments don't affect the runtime.
        match node {
            html::Node::Comment(_) => continue,
            html::Node::Text(text) if js_trim(&text.value).is_empty() => continue,
            _ => {}
        }

        let Some(node) = node
            .filter_block(|b| b.name == "case" || b.name == "default" || b.name == "default never")
        else {
            errors.push(ParseError::new(
                node.source_span().clone(),
                "@switch block can only contain @case and @default blocks",
            ));
            continue;
        };

        if node.name == "default never" {
            if has_default {
                errors.push(ParseError::new(
                    node.start_source_span.clone(),
                    "@switch block can only have one @default block",
                ));
            }
            has_default = true;
        } else if node.name == "default" {
            if has_default {
                errors.push(ParseError::new(
                    node.start_source_span.clone(),
                    "@switch block can only have one @default block",
                ));
            } else if !node.parameters.is_empty() {
                errors.push(ParseError::new(
                    node.start_source_span.clone(),
                    "@default block cannot have parameters",
                ));
            }
            has_default = true;
        } else if node.name == "case" && node.parameters.len() != 1 {
            errors.push(ParseError::new(
                node.start_source_span.clone(),
                "@case block must have exactly one parameter",
            ));
        }
    }

    errors
}

/// Parses a block parameter into a binding AST.
///
/// * `ast` - block parameter that should be parsed.
/// * `binding_parser` - parser that the expression should be parsed with.
/// * `part` - specific part of the expression that should be parsed.
pub(crate) fn parse_block_parameter_to_binding(
    ast: &html::BlockParameter,
    binding_parser: &mut BindingParser<'_>,
    part: Option<&str>,
) -> ASTWithSource {
    let (start, end) = match part {
        Some(part) => {
            // Note: `lastIndexOf` here should be enough to know the start index of the
            // expression, because we know that it'll be at the end of the param.
            let start = ast.expression.rfind(part).unwrap_or(0);
            (start, start + part.len())
        }
        None => (0, ast.expression.len()),
    };

    binding_parser.parse_binding(
        &ast.expression[start..end],
        false,
        &ast.source_span,
        ast.source_span.start.offset + start,
    )
}

/// The parsed parameters of a conditional block.
struct ConditionalBlockParameters {
    expression: ASTWithSource,
    expression_alias: Option<t::Variable>,
}

/// Parses the parameter of a conditional block (`if` or `else if`).
fn parse_conditional_block_parameters(
    block: &html::Block,
    errors: &mut Vec<ParseError>,
    binding_parser: &mut BindingParser<'_>,
) -> Option<ConditionalBlockParameters> {
    let Some(first) = block.parameters.first() else {
        errors.push(ParseError::new(
            block.start_source_span.clone(),
            "Conditional block does not have an expression",
        ));
        return None;
    };

    let expression = parse_block_parameter_to_binding(first, binding_parser, None);
    let mut expression_alias: Option<t::Variable> = None;

    // Start from 1 since we processed the first parameter already.
    for param in &block.parameters[1..] {
        let alias_match = match_conditional_alias(&param.expression);

        // For now conditionals can only have an `as` parameter.
        // We may want to rework this later if we add more.
        let Some((alias_match_1, alias_match_2)) = alias_match else {
            errors.push(ParseError::new(
                param.source_span.clone(),
                format!(
                    "Unrecognized conditional parameter \"{}\"",
                    param.expression
                ),
            ));
            continue;
        };
        if block.name != "if" && block.name != "else if" {
            errors.push(ParseError::new(
                param.source_span.clone(),
                "\"as\" expression is only allowed on `@if` and `@else if` blocks",
            ));
        } else if expression_alias.is_some() {
            errors.push(ParseError::new(
                param.source_span.clone(),
                "Conditional can only have one \"as\" expression",
            ));
        } else {
            let name = js_trim(alias_match_2);

            if is_identifier_pattern(name) {
                let variable_start = param
                    .source_span
                    .start
                    .move_by(alias_match_1.len() as isize);
                let variable_span = ParseSourceSpan::new(
                    variable_start.clone(),
                    variable_start.move_by(name.len() as isize),
                );
                expression_alias = Some(t::Variable {
                    name: name.to_string(),
                    value: name.to_string(),
                    source_span: variable_span.clone(),
                    key_span: variable_span,
                    value_span: None,
                });
            } else {
                errors.push(ParseError::new(
                    param.source_span.clone(),
                    "\"as\" expression must be a valid JavaScript identifier",
                ));
            }
        }
    }

    Some(ConditionalBlockParameters {
        expression,
        expression_alias,
    })
}

/// Strips optional parentheses around from a control from expression parameter.
fn strip_optional_parentheses(
    param: &html::BlockParameter,
    errors: &mut Vec<ParseError>,
) -> Option<String> {
    let expression = param.expression.as_str();
    let mut open_parens = 0;
    let mut start = 0;
    let mut end = expression.len().saturating_sub(1);

    for (i, char) in expression.char_indices() {
        if char == '(' {
            start = i + 1;
            open_parens += 1;
        } else if is_js_whitespace(char) {
            continue;
        } else {
            break;
        }
    }

    if open_parens == 0 {
        return Some(expression.to_string());
    }

    for (i, char) in expression.char_indices().rev() {
        if char == ')' {
            end = i;
            open_parens -= 1;
            if open_parens == 0 {
                break;
            }
        } else if is_js_whitespace(char) {
            continue;
        } else {
            break;
        }
    }

    if open_parens != 0 {
        errors.push(ParseError::new(
            param.source_span.clone(),
            "Unclosed parentheses in expression",
        ));
        return None;
    }

    // `expression.slice(start, end)`, which is empty when `end` precedes `start`.
    Some(
        expression
            .get(start..end.max(start))
            .unwrap_or("")
            .to_string(),
    )
}

/// Upstream `FOR_LOOP_EXPRESSION_PATTERN` (`/^\s*([0-9A-Za-z_$]*)\s+of\s+([\S\s]*)/`):
/// `(itemName, rawExpression)`. The alternatives are tried in the regular expression's
/// backtracking order, so the first successful split is the one JavaScript reports.
fn match_for_loop_expression(expression: &str) -> Option<(&str, &str)> {
    fn is_item_char(c: char) -> bool {
        c.is_ascii_alphanumeric() || c == '_' || c == '$'
    }
    let leading_len = expression.len() - expression.trim_start_matches(is_js_whitespace).len();
    // `\s*` is greedy: try the longest leading whitespace first. Every whitespace character in
    // this pattern is a single byte or a multi-byte character; walk back by characters.
    let leading_ends: Vec<usize> = expression[..leading_len]
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(leading_len))
        .collect();
    for &ident_start in leading_ends.iter().rev() {
        let after_leading = &expression[ident_start..];
        let ident_len = after_leading.len() - after_leading.trim_start_matches(is_item_char).len();
        // `([0-9A-Za-z_$]*)` is greedy too (its characters are ASCII, one byte each).
        for len in (0..=ident_len).rev() {
            let item_name = &after_leading[..len];
            let rest = &after_leading[len..];
            if let Some(raw_expression) = match_of_keyword(rest) {
                return Some((item_name, raw_expression));
            }
        }
    }
    None
}

/// Matches `^\s+of\s+([\S\s]*)` and returns the captured remainder.
fn match_of_keyword(text: &str) -> Option<&str> {
    let after_ws = text.trim_start_matches(is_js_whitespace);
    if after_ws.len() == text.len() {
        return None;
    }
    match_keyword_and_whitespace(after_ws, "of")
}

/// Upstream `CONDITIONAL_ALIAS_PATTERN` (`/^(as\s+)(.*)/`): `(match[1], match[2])`. `.` stops at
/// the first line terminator.
fn match_conditional_alias(expression: &str) -> Option<(&str, &str)> {
    let rest = match_keyword_and_whitespace(expression, "as")?;
    let group_1 = &expression[..expression.len() - rest.len()];
    let end = rest
        .find(['\n', '\r', '\u{2028}', '\u{2029}'])
        .unwrap_or(rest.len());
    Some((group_1, &rest[..end]))
}

/// `node instanceof html.Block && predicate(node)`, as an `Option`.
trait FilterBlock {
    fn filter_block(&self, predicate: impl Fn(&html::Block) -> bool) -> Option<&html::Block>;
}

impl FilterBlock for html::Node {
    fn filter_block(&self, predicate: impl Fn(&html::Block) -> bool) -> Option<&html::Block> {
        match self {
            html::Node::Block(block) if predicate(block) => Some(block),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_loop_expression_backtracking() {
        assert_eq!(
            match_for_loop_expression("item of items"),
            Some(("item", "items"))
        );
        assert_eq!(
            match_for_loop_expression("  item  of   items "),
            Some(("item", "items "))
        );
        // The greedy leading whitespace gives one character back to match `\s+of`.
        assert_eq!(match_for_loop_expression(" of items"), Some(("", "items")));
        assert_eq!(match_for_loop_expression("item of"), None);
        assert_eq!(match_for_loop_expression("item in items"), None);
    }

    #[test]
    fn conditional_alias() {
        assert_eq!(match_conditional_alias("as  foo"), Some(("as  ", "foo")));
        assert_eq!(match_conditional_alias("asfoo"), None);
    }
}
