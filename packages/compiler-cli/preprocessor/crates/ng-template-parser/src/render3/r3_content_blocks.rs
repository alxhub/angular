//! Creation of `@content` blocks.
//!
//! Port of `@angular/compiler/src/render3/r3_content_blocks.ts`
//! (https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_content_blocks.ts).

use super::r3_template_transform::{CreateResult, HtmlAstToIvyAst};
use super::util::{is_identifier_pattern, match_let_pattern};
use crate::ml_parser::ast as html;
use crate::parse_util::{ParseError, ParseSourceSpan};
use crate::render3::r3_ast as t;
use crate::util::js_trim;

/// Creates a content block from an HTML AST node.
pub fn create_content_block(
    ast: &html::Block,
    visitor: &mut HtmlAstToIvyAst<'_, '_>,
) -> CreateResult<t::ContentBlock> {
    let mut errors: Vec<ParseError> = Vec::new();
    if ast.parameters.is_empty() || ast.parameters.len() > 2 {
        errors.push(ParseError::new(
            ast.start_source_span.clone(),
            "@content block must have one or two parameters, e.g. \"@content(header)\" or \"@content(items; let item, index)\"",
        ));
        return CreateResult { node: None, errors };
    }

    let name_param = &ast.parameters[0];
    let name = js_trim(&name_param.expression);
    if name.contains(',') {
        errors.push(ParseError::new(
            ast.start_source_span.clone(),
            "@content block must have exactly one name parameter",
        ));
        return CreateResult { node: None, errors };
    }

    if !is_identifier_pattern(name) {
        errors.push(ParseError::new(
            name_param.source_span.clone(),
            "@content name must be a valid JavaScript identifier",
        ));
        return CreateResult { node: None, errors };
    }

    let Some(variables) = parse_content_block_variables(ast, &mut errors) else {
        return CreateResult { node: None, errors };
    };

    let node = t::ContentBlock {
        name: name.to_string(),
        variables,
        children: visitor.visit_all(&ast.children),
        name_span: ast.name_span.clone(),
        source_span: ast.source_span.clone(),
        start_source_span: ast.start_source_span.clone(),
        end_source_span: ast.end_source_span.clone(),
        i18n: ast.i18n.clone(),
    };
    CreateResult {
        node: Some(node),
        errors,
    }
}

/// Parses the variables of a content block.
fn parse_content_block_variables(
    ast: &html::Block,
    errors: &mut Vec<ParseError>,
) -> Option<Vec<t::Variable>> {
    let mut variables: Vec<t::Variable> = Vec::new();
    if ast.parameters.len() < 2 {
        return Some(variables);
    }

    let vars_param = &ast.parameters[1];
    let vars_expr = js_trim(&vars_param.expression);
    let Some((_, let_match_1)) = match_let_pattern(vars_expr) else {
        errors.push(ParseError::new(
            vars_param.source_span.clone(),
            "@content block variables must start with \"let\", e.g. \"let item, index\"",
        ));
        return None;
    };

    let var_names: Vec<&str> = let_match_1.split(',').map(js_trim).collect();
    let variables_raw_string = let_match_1;
    let variables_start_offset = vars_param
        .expression
        .find(variables_raw_string)
        .map_or(-1, |i| i as isize);
    let variables_start_location = vars_param.source_span.start.move_by(variables_start_offset);

    let mut search_index = 0;
    for var_name in var_names {
        let mut var_name = var_name;
        if var_name.is_empty() {
            errors.push(ParseError::new(
                vars_param.source_span.clone(),
                "Invalid variable name in @content block",
            ));
            continue;
        }

        let var_span: ParseSourceSpan;
        let index = variables_raw_string
            .get(search_index..)
            .and_then(|rest| rest.find(var_name))
            .map_or(-1, |i| (i + search_index) as isize);
        let var_start = variables_start_location.move_by(index);

        if let Some(eq_index) = var_name.find('=') {
            let name_part = js_trim(&var_name[..eq_index]);
            let full_var_span = ParseSourceSpan::new(
                var_start.clone(),
                var_start.move_by(var_name.len() as isize),
            );

            errors.push(ParseError::new(
                full_var_span,
                "@content block variables cannot be assigned a value",
            ));

            var_name = name_part;
            var_span = ParseSourceSpan::new(
                var_start.clone(),
                var_start.move_by(var_name.len() as isize),
            );
        } else {
            var_span = ParseSourceSpan::new(
                var_start.clone(),
                var_start.move_by(var_name.len() as isize),
            );
        }

        let next_search_index = (index + var_name.len() as isize).max(0) as usize;
        if !is_identifier_pattern(var_name) {
            errors.push(ParseError::new(
                var_span,
                format!("Variable name \"{var_name}\" must be a valid JavaScript identifier"),
            ));
            search_index = next_search_index;
            continue;
        }

        if variables.iter().any(|v| v.name == var_name) {
            errors.push(ParseError::new(
                var_span,
                format!("Duplicate variable name \"{var_name}\" in @content block"),
            ));
            search_index = next_search_index;
            continue;
        }

        // @content block variables cannot be assigned an explicit value in the template
        // (e.g. "let item = value"). Instead, they are assigned an argument of the calling render
        // function based on their positional index. For example if we have a @content block like
        // "@content(items; let item, index)" the render function for that block will be called
        // like "render(items, ctx[0], ctx[1])".
        variables.push(t::Variable {
            name: var_name.to_string(),
            value: String::new(),
            source_span: var_span.clone(),
            key_span: var_span,
            value_span: None,
        });
        search_index = next_search_index;
    }
    Some(variables)
}
