//! Port of ngp's `src/extended_diagnostics/checks/numeric_css_property_requires_unit.ts`.

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::expression_parser::ast::{BindingType, LiteralValue, AST};
use ng_template_parser::expression_parser::lexer::js_number_to_string;
use ng_template_parser::r3_ast::Node;

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

/// CSS properties that require length units for numeric values.
/// This is a subset of the most commonly used length properties.
const CSS_LENGTH_PROPERTIES: &[&str] = &[
    // Box model & spacing
    "width",
    "height",
    "min-width",
    "min-height",
    "max-width",
    "max-height",
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    // dimensions
    "block-size",
    "inline-size",
    "min-block-size",
    "min-inline-size",
    "max-block-size",
    "max-inline-size",
    // margin & padding
    "margin-block",
    "margin-block-start",
    "margin-block-end",
    "margin-inline",
    "margin-inline-start",
    "margin-inline-end",
    "padding-block",
    "padding-block-start",
    "padding-block-end",
    "padding-inline",
    "padding-inline-start",
    "padding-inline-end",
    // Borders
    "border-width",
    "border-top-width",
    "border-right-width",
    "border-bottom-width",
    "border-left-width",
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-right-radius",
    "border-bottom-left-radius",
    "border-start-start-radius",
    "border-start-end-radius",
    "border-end-start-radius",
    "border-end-end-radius",
    "border-block-start-width",
    "border-block-end-width",
    "border-block-width",
    "border-inline-start-width",
    "border-inline-end-width",
    "border-inline-width",
    "border-spacing",
    "outline-width",
    "outline-offset",
    // Positioning
    "top",
    "right",
    "bottom",
    "left",
    "inset",
    "inset-block-start",
    "inset-block-end",
    "inset-inline-start",
    "inset-inline-end",
    // Typography & text spacing
    "font-size",
    "letter-spacing",
    "word-spacing",
    "text-indent",
    "text-decoration-thickness",
    "text-underline-offset",
    "vertical-align",
    // Gaps & columns
    "gap",
    "row-gap",
    "column-gap",
    "column-width",
    "column-rule-width",
    // Flex layout
    "flex-basis",
    // Grid layout
    "grid-template-columns",
    "grid-template-rows",
    "grid-auto-columns",
    "grid-auto-rows",
    "grid-gap",
    // Background & positioning
    "background-size",
    "background-position",
    "background-position-x",
    "background-position-y",
    "object-position",
    // Transform & visual
    "transform-origin",
    "perspective",
    "perspective-origin",
    "translate",
    // Scroll margin & padding (all variants)
    "scroll-margin",
    "scroll-margin-top",
    "scroll-margin-right",
    "scroll-margin-bottom",
    "scroll-margin-left",
    "scroll-margin-block",
    "scroll-margin-block-start",
    "scroll-margin-block-end",
    "scroll-margin-inline",
    "scroll-margin-inline-start",
    "scroll-margin-inline-end",
    "scroll-padding",
    "scroll-padding-top",
    "scroll-padding-right",
    "scroll-padding-bottom",
    "scroll-padding-left",
    "scroll-padding-block",
    "scroll-padding-block-start",
    "scroll-padding-block-end",
    "scroll-padding-inline",
    "scroll-padding-inline-start",
    "scroll-padding-inline-end",
    // Motion path & scroll animations
    "offset-anchor",
    "offset-distance",
    "offset-position",
    "view-timeline-inset",
    // Other layout helpers
    "shape-margin",
];

/// A check which detects when numeric values are bound to CSS properties that require units.
///
/// Mirrors `NumericCssPropertyRequiresUnitCheck` in
/// `ngtsc/typecheck/extended/checks/numeric_css_property_requires_unit/index.ts`.
struct NumericCssPropertyRequiresUnitCheck;

impl<'a> TemplateCheck<'a> for NumericCssPropertyRequiresUnitCheck {
    fn code(&self) -> ErrorCode {
        ErrorCode::NumericCssPropertyRequiresUnit
    }

    fn run(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        template: &'a [Node],
    ) -> Vec<Diagnostic> {
        template_check_with_visitor_run(self, ctx, component, template)
    }
}

impl<'a> TemplateCheckWithVisitor<'a> for NumericCssPropertyRequiresUnitCheck {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::BoundAttribute(node) = node else {
            return Vec::new();
        };

        // Only check style property bindings
        if node.type_ != BindingType::Style {
            return Vec::new();
        }

        // Skip if the property already has a unit (e.g., [style.width.px])
        if node.unit.as_deref().is_some_and(|unit| !unit.is_empty()) {
            return Vec::new();
        }

        // Check if this is a CSS length property that requires units
        if !CSS_LENGTH_PROPERTIES.contains(&hyphenate(&node.name).as_str()) {
            return Vec::new();
        }

        let value = get_numeric_value(&node.value.ast);

        // Only non-zero numbers need a unit
        let Some(value) = value.filter(|value| *value != 0.0) else {
            return Vec::new();
        };

        let name = &node.name;
        let value = js_number_to_string(value);
        let diagnostic = ctx.make_template_diagnostic(
            &node.key_span,
            format_extended_error(
                ErrorCode::NumericCssPropertyRequiresUnit,
                Some(&format!(
                    "Binding a number to the CSS property '{name}' will have no effect. \
                     CSS requires units for length values. \
                     For example, use [style.{name}.px]=\"{value}\" or \
                     [style.{name}]=\"'{value}px'\" instead."
                )),
            ),
            None,
        );
        vec![diagnostic]
    }
}

/// Converts a camelCase style property name to kebab-case (e.g. `fontSize` to `font-size`), the
/// same way the compiler does before it emits the style binding
/// (`name.replace(/[a-z][A-Z]/g, ...).toLowerCase()`).
fn hyphenate(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut result = String::with_capacity(name.len() + 4);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_lowercase() && chars.get(i + 1).is_some_and(char::is_ascii_uppercase) {
            result.push(c);
            result.push('-');
            result.push(chars[i + 1]);
            i += 2;
        } else {
            result.push(c);
            i += 1;
        }
    }
    result.to_lowercase()
}

/// Returns the value of a numeric literal or numeric string literal (e.g. `500`, `-500` or
/// `'500'`), or `None` if the expression is not one.
fn get_numeric_value(ast: &AST) -> Option<f64> {
    // Signed numbers such as `-10` are parsed as a unary expression wrapping the literal.
    if let AST::Unary(unary) = ast {
        if unary.operator == "-" || unary.operator == "+" {
            let value = get_numeric_value(&unary.expr);
            return match value {
                Some(value) if unary.operator == "-" => Some(-value),
                value => value,
            };
        }
    }

    let AST::LiteralPrimitive(literal) = ast else {
        return None;
    };

    match &literal.value {
        LiteralValue::Number(value) => Some(*value),
        // Empty strings are used to reset a style, so they are not treated as numbers.
        LiteralValue::String(value) if !value.trim_matches(is_js_whitespace).is_empty() => {
            let value = js_string_to_number(value);
            (!value.is_nan()).then_some(value)
        }
        _ => None,
    }
}

/// `StrWhiteSpaceChar`: the characters `String.prototype.trim` and `Number()` strip.
fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{9}'
            | '\u{B}'
            | '\u{C}'
            | ' '
            | '\u{A0}'
            | '\u{FEFF}'
            | '\n'
            | '\r'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}'
    )
}

/// JavaScript's `Number(string)` (`StringToNumber`): a decimal literal, optionally signed, or an
/// unsigned binary, octal or hexadecimal integer literal, or `Infinity`, surrounded by optional
/// whitespace; `0` for an empty string and `NaN` for anything else.
fn js_string_to_number(text: &str) -> f64 {
    let text = text.trim_matches(is_js_whitespace);
    if text.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(digits) = text.strip_prefix(prefix) {
            if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return digits.chars().fold(0.0, |value, c| {
                value * f64::from(radix) + f64::from(c.to_digit(radix).expect("checked above"))
            });
        }
    }
    let (sign, unsigned) = match text.as_bytes()[0] {
        b'-' => (-1.0, &text[1..]),
        b'+' => (1.0, &text[1..]),
        _ => (1.0, text),
    };
    if unsigned == "Infinity" {
        return sign * f64::INFINITY;
    }
    if !is_str_unsigned_decimal_literal(unsigned) {
        return f64::NAN;
    }
    unsigned
        .parse::<f64>()
        .map_or(f64::NAN, |value| sign * value)
}

/// `StrUnsignedDecimalLiteral` without `Infinity`: `digits[.digits?]` or `.digits`, with an
/// optional exponent.
fn is_str_unsigned_decimal_literal(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize| {
        let start = *i;
        while *i < bytes.len() && bytes[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - start
    };
    let integer_digits = digits(&mut i);
    let mut fraction_digits = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        fraction_digits = digits(&mut i);
    }
    if integer_digits == 0 && fraction_digits == 0 {
        return false;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        if digits(&mut i) == 0 {
            return false;
        }
    }
    i == bytes.len()
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::NumericCssPropertyRequiresUnit,
    name: extended_template_diagnostic_name::NUMERIC_CSS_PROPERTY_REQUIRES_UNIT,
    create: |_| Some(Box::new(NumericCssPropertyRequiresUnitCheck)),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyphenates_like_the_compiler() {
        assert_eq!(hyphenate("fontSize"), "font-size");
        assert_eq!(hyphenate("borderTopLeftRadius"), "border-top-left-radius");
        assert_eq!(hyphenate("aBC"), "a-bc");
        assert_eq!(hyphenate("width"), "width");
    }

    #[test]
    fn converts_strings_like_number() {
        assert_eq!(js_string_to_number(" 12 "), 12.0);
        assert_eq!(js_string_to_number("-1.5e2"), -150.0);
        assert_eq!(js_string_to_number(".5"), 0.5);
        assert_eq!(js_string_to_number("5."), 5.0);
        assert_eq!(js_string_to_number("0x1F"), 31.0);
        assert_eq!(js_string_to_number("0b101"), 5.0);
        assert_eq!(js_string_to_number("-Infinity"), f64::NEG_INFINITY);
        assert!(js_string_to_number("12px").is_nan());
        assert!(js_string_to_number("-0x1").is_nan());
        assert!(js_string_to_number("inf").is_nan());
        assert!(js_string_to_number("1e").is_nan());
        assert!(js_string_to_number(".").is_nan());
    }
}
