//! Phase: Parse Extracted Styles (upstream `parse_extracted_styles.ts`).
//!
//! Parses extracted style and class attributes into separate `ExtractedAttributeOp`s per style or
//! class property.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/parse_extracted_styles.ts

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::dom_security_schema::SecurityContext;
use crate::ir::{
    is_string_literal, BindingKind, CreateOp, ExtractedAttribute, TemplateKind, XrefId,
};
use crate::output::OutputExpr;

const CHAR_OPEN_PAREN: u8 = 40;
const CHAR_CLOSE_PAREN: u8 = 41;
const CHAR_COLON: u8 = 58;
const CHAR_SEMICOLON: u8 = 59;
const CHAR_BACKSLASH: u8 = 92;
/// Indicating we are not inside a quote.
const CHAR_QUOTE_NONE: u8 = 0;
const CHAR_QUOTE_DOUBLE: u8 = 34;
const CHAR_QUOTE_SINGLE: u8 = 39;

/// Parses string representation of a style and converts it into property and value pairs
/// (upstream `parse`).
///
/// `value` is the string representation of style as used in the `style` attribute in HTML, e.g.
/// `color: red; height: auto`. Returns the style property name and value pairs, e.g.
/// `[('color', 'red'), ('height', 'auto')]`.
pub fn parse(value: &str) -> Vec<(String, String)> {
    let mut styles = Vec::new();

    let bytes = value.as_bytes();
    let mut i = 0;
    let mut paren_depth: i32 = 0;
    let mut quote = CHAR_QUOTE_NONE;
    let mut value_start = 0;
    let mut prop_start = 0;
    // `currentProp` is falsy when null or empty.
    let mut current_prop: Option<String> = None;
    let has_current_prop = |prop: &Option<String>| prop.as_deref().is_some_and(|p| !p.is_empty());
    while i < bytes.len() {
        let token = bytes[i];
        i += 1;
        match token {
            CHAR_OPEN_PAREN => paren_depth += 1,
            CHAR_CLOSE_PAREN => paren_depth -= 1,
            CHAR_QUOTE_SINGLE => {
                // valueStart needs to be there since prop values don't
                // have quotes in CSS
                if quote == CHAR_QUOTE_NONE {
                    quote = CHAR_QUOTE_SINGLE;
                } else if quote == CHAR_QUOTE_SINGLE && bytes[i - 1] != CHAR_BACKSLASH {
                    quote = CHAR_QUOTE_NONE;
                }
            }
            CHAR_QUOTE_DOUBLE => {
                // same logic as above
                if quote == CHAR_QUOTE_NONE {
                    quote = CHAR_QUOTE_DOUBLE;
                } else if quote == CHAR_QUOTE_DOUBLE && bytes[i - 1] != CHAR_BACKSLASH {
                    quote = CHAR_QUOTE_NONE;
                }
            }
            CHAR_COLON => {
                if !has_current_prop(&current_prop) && paren_depth == 0 && quote == CHAR_QUOTE_NONE
                {
                    // TODO: Do not hyphenate CSS custom property names like:
                    // `--intentionallyCamelCase`
                    current_prop = Some(hyphenate(value[prop_start..i - 1].trim()));
                    value_start = i;
                }
            }
            CHAR_SEMICOLON
                if has_current_prop(&current_prop)
                    && value_start > 0
                    && paren_depth == 0
                    && quote == CHAR_QUOTE_NONE =>
            {
                let style_val = value[value_start..i - 1].trim().to_string();
                styles.push((current_prop.take().unwrap(), style_val));
                prop_start = i;
                value_start = 0;
            }
            _ => {}
        }
    }

    if has_current_prop(&current_prop) && value_start > 0 {
        let style_val = value[value_start..].trim().to_string();
        styles.push((current_prop.unwrap(), style_val));
    }

    styles
}

/// Upstream `hyphenate`: `value.replace(/[a-z][A-Z]/g, v => v[0] + '-' + v[1]).toLowerCase()`.
pub fn hyphenate(value: &str) -> String {
    let mut result = String::with_capacity(value.len() + 4);
    let chars: Vec<char> = value.chars().collect();
    for i in 0..chars.len() {
        result.push(chars[i]);
        if i + 1 < chars.len() && chars[i].is_ascii_lowercase() && chars[i + 1].is_ascii_uppercase()
        {
            result.push('-');
        }
    }
    result.to_lowercase()
}

/// The facts about an element-like op that `parseExtractedStyles` needs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ElementKind {
    StructuralTemplate,
    Other,
}

pub fn phase_parse_extracted_styles(job: &mut ComponentCompilationJob) {
    let mut elements: HashMap<XrefId, ElementKind> = HashMap::new();

    for unit in job.units() {
        for op in unit.create.iter() {
            if !op.is_element_or_container_op() {
                continue;
            }
            let Some(xref) = op.xref() else {
                continue;
            };
            // Control flow ops (`ConditionalCreate`, `ConditionalBranchCreate`) are always
            // `TemplateKind.Block` templates.
            let kind = match op {
                CreateOp::DomTemplate {
                    template_kind: TemplateKind::Structural,
                    ..
                } => ElementKind::StructuralTemplate,
                _ => ElementKind::Other,
            };
            elements.insert(xref, kind);
        }
    }

    for unit in job.units_mut() {
        for id in unit.create.ids() {
            let Some(CreateOp::ExtractedAttribute(op)) = unit.create.get(id) else {
                continue;
            };
            if op.binding_kind != BindingKind::Attribute {
                continue;
            }
            let Some(value) = op.expression.as_ref().and_then(is_string_literal) else {
                continue;
            };
            let value = value.to_string();
            let (target, name) = (op.target, op.name.clone());

            if elements.get(&target) == Some(&ElementKind::StructuralTemplate) {
                // TemplateDefinitionBuilder will not apply class and style bindings to structural
                // directives; instead, it will leave them as attributes.
                // (It's not clear what that would mean, anyway -- classes and styles on a
                // structural element should probably be a parse error.)
                // TODO: We may be able to remove this once Template Pipeline is the default.
                continue;
            }

            if name == "style" {
                for (prop, style_value) in parse(&value) {
                    unit.create.insert_before(
                        id,
                        ExtractedAttribute::create(
                            target,
                            BindingKind::StyleProperty,
                            None,
                            prop,
                            Some(OutputExpr::single_quote_string(style_value)),
                            None,
                            None,
                            vec![SecurityContext::Style],
                        ),
                    );
                }
                unit.create.remove(id);
            } else if name == "class" {
                for parsed_class in split_classes(&value) {
                    unit.create.insert_before(
                        id,
                        ExtractedAttribute::create(
                            target,
                            BindingKind::ClassName,
                            None,
                            parsed_class,
                            None,
                            None,
                            None,
                            vec![SecurityContext::None],
                        ),
                    );
                }
                unit.create.remove(id);
            }
        }
    }
}

/// `value.trim().split(/\s+/g)`: a blank value is a single empty class name.
fn split_classes(value: &str) -> Vec<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return vec![String::new()];
    }
    trimmed.split_whitespace().map(str::to_string).collect()
}
