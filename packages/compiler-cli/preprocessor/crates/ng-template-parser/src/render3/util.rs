//! Template-parsing helpers of upstream `render3/util.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/util.ts
//!
//! Only the parts used while parsing templates (`IDENTIFIER_PATTERN`, `LET_PATTERN`,
//! `parseLetParameters`) are ported here; the output-AST helpers belong to the code generator.
//! Upstream's regular expressions are written out as matchers with the same semantics (`\s` is
//! JavaScript whitespace, see [`is_js_whitespace`]).

use crate::parse_util::{ParseError, ParseSourceSpan};
use crate::render3::r3_ast as t;
use crate::util::{is_js_whitespace, js_trim};

/// Upstream `IDENTIFIER_PATTERN` (`/^[$A-Z_][0-9A-Z_$]*$/i`).
pub fn is_identifier_pattern(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '$' || first == '_' || first.is_ascii_alphabetic())
        && chars.all(|c| c == '$' || c == '_' || c.is_ascii_alphanumeric())
}

/// Upstream `LET_PATTERN` (`/^let\s+([\S\s]*)/`): `(match[0], match[1])`, i.e. the whole value
/// and the text after `let` and its whitespace.
pub fn match_let_pattern(value: &str) -> Option<(&str, &str)> {
    let rest = match_keyword_and_whitespace(value, "let")?;
    Some((value, rest))
}

/// Matches `^<keyword>\s+` and returns the text after the (greedy) whitespace run.
pub(crate) fn match_keyword_and_whitespace<'a>(value: &'a str, keyword: &str) -> Option<&'a str> {
    let after = value.strip_prefix(keyword)?;
    let rest = after.trim_start_matches(is_js_whitespace);
    (rest.len() < after.len()).then_some(rest)
}

/// Upstream `CHARACTERS_IN_SURROUNDING_WHITESPACE_PATTERN` (`/(\s*)(\S+)(\s*)/`):
/// `(leading whitespace, first non-whitespace run)`, or `None` when `value` holds no
/// non-whitespace character.
fn match_characters_in_surrounding_whitespace(value: &str) -> Option<(&str, &str)> {
    let trimmed = value.trim_start_matches(is_js_whitespace);
    let leading = &value[..value.len() - trimmed.len()];
    let end = trimmed.find(is_js_whitespace).unwrap_or(trimmed.len());
    if end == 0 {
        return None;
    }
    Some((leading, &trimmed[..end]))
}

/// Upstream `parseLetParameters`: parses the `let` parameter of a `@for` or `@error` block.
///
/// * `source_span` - the source span of the entire `let` parameter.
/// * `expression` - the expression string of the `let` parameter, e.g.
///   `"foo = $implicit, bar = $index"`.
/// * `span` - the source span of the expression string.
/// * `context` - the variable context to append parsed variables to.
/// * `errors` - the parsing errors to append to.
/// * `validate_let` - validates a `(name, variableName, sourceSpan)` triple before it is added;
///   it receives the context and errors so it can inspect and report.
/// * `message_prefix` - the prefix to use in error messages (e.g. `@for loop`).
/// * `default_implicit_variable_name` - a default variable name to use if no value is provided.
#[allow(clippy::too_many_arguments)]
pub fn parse_let_parameters(
    source_span: &ParseSourceSpan,
    expression: &str,
    span: &ParseSourceSpan,
    context: &mut Vec<t::Variable>,
    errors: &mut Vec<ParseError>,
    mut validate_let: impl FnMut(&str, &str, &ParseSourceSpan, &[t::Variable], &mut Vec<ParseError>),
    message_prefix: &str,
    default_implicit_variable_name: Option<&str>,
) {
    let parts = expression.split(',');
    let mut start_span = span.start.clone();
    for part in parts {
        let expression_parts: Vec<&str> = part.split('=').collect();
        let name = js_trim(expression_parts[0]);
        let variable_name = if expression_parts.len() == 2 {
            js_trim(expression_parts[1])
        } else {
            default_implicit_variable_name.unwrap_or("")
        };

        if name.is_empty() || variable_name.is_empty() {
            errors.push(ParseError::new(
                source_span.clone(),
                format!(
                    "Invalid {message_prefix} \"let\" parameter. Parameter should match the pattern \"<name> = <variable name>\""
                ),
            ));
        } else if !is_identifier_pattern(name) {
            errors.push(ParseError::new(
                source_span.clone(),
                "\"let\" parameter must be a valid JavaScript identifier",
            ));
        } else {
            validate_let(name, variable_name, source_span, context, errors);

            let key_span = match match_characters_in_surrounding_whitespace(expression_parts[0]) {
                Some((key_leading_whitespace, key_name)) => ParseSourceSpan::new(
                    // Strip leading spaces.
                    start_span.move_by(key_leading_whitespace.len() as isize),
                    // Advance to end of the variable name.
                    start_span.move_by((key_leading_whitespace.len() + key_name.len()) as isize),
                ),
                None => span.clone(),
            };

            let mut value_span: Option<ParseSourceSpan> = None;
            if expression_parts.len() == 2 {
                value_span = match_characters_in_surrounding_whitespace(expression_parts[1]).map(
                    |(value_leading_whitespace, implicit)| {
                        let start = expression_parts[0].len() + 1 + value_leading_whitespace.len();
                        ParseSourceSpan::new(
                            start_span.move_by(start as isize),
                            start_span.move_by((start + implicit.len()) as isize),
                        )
                    },
                );
            }
            let variable_span = ParseSourceSpan::new(
                key_span.start.clone(),
                value_span
                    .as_ref()
                    .map_or_else(|| key_span.end.clone(), |v| v.end.clone()),
            );
            context.push(t::Variable {
                name: name.to_string(),
                value: variable_name.to_string(),
                source_span: variable_span,
                key_span,
                value_span,
            });
        }
        // Add 1 to move past the comma.
        start_span = start_span.move_by((part.len() + 1) as isize);
    }
}

/// Upstream `isUnsafeObjectKey` (`render3/util.ts`): whether `key` must be quoted as an object
/// key (`UNSAFE_OBJECT_KEY_NAME_REGEXP = /[-.]/`).
pub fn is_unsafe_object_key(key: &str) -> bool {
    key.contains(['-', '.'])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifier_pattern() {
        assert!(is_identifier_pattern("$foo_1"));
        assert!(is_identifier_pattern("Abc"));
        assert!(!is_identifier_pattern("1abc"));
        assert!(!is_identifier_pattern(""));
        assert!(!is_identifier_pattern("a-b"));
    }

    #[test]
    fn let_pattern() {
        assert_eq!(match_let_pattern("let a = b"), Some(("let a = b", "a = b")));
        assert_eq!(match_let_pattern("let"), None);
        assert_eq!(match_let_pattern("letter"), None);
    }

    #[test]
    fn surrounding_whitespace() {
        assert_eq!(
            match_characters_in_surrounding_whitespace("  ab c"),
            Some(("  ", "ab"))
        );
        assert_eq!(match_characters_in_surrounding_whitespace("   "), None);
    }
}
