//! String-literal escaping, ported from upstream's output emitter.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/output/abstract_emitter.ts

/// Upstream `CONTROL_CHAR_ESCAPES`.
fn control_char_escape(c: char) -> Option<&'static str> {
    match c {
        '\t' => Some("\\t"),
        '\u{000B}' => Some("\\v"),
        '\u{000C}' => Some("\\f"),
        '\u{0008}' => Some("\\b"),
        _ => None,
    }
}

/// Upstream `LEGAL_IDENTIFIER_RE` (`/^[$A-Z_][0-9A-Z_$]*$/i`).
fn is_legal_identifier(body: &str) -> bool {
    let mut chars = body.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// Upstream `escapeIdentifier`: how `AbstractEmitterVisitor.visitLiteralExpr` prints a string
/// (`escapeStringOrIdentifier` with `alwaysQuote = true`, `escapeNonAscii = false`). Escapes
/// `'`, `\`, `\n` and `\r` (`SINGLE_QUOTE_ESCAPE_STRING_RE`) and wraps the result in single
/// quotes, unless `always_quote` is off and the escaped body is a legal identifier. With
/// `escape_non_ascii`, control and non-ASCII characters are escaped too
/// (`NON_ASCII_OR_CONTROL_CHAR_RE`, which works on UTF-16 code units).
pub fn escape_identifier(input: &str, always_quote: bool, escape_non_ascii: bool) -> String {
    let mut body = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '\n' => body.push_str("\\n"),
            '\r' => body.push_str("\\r"),
            '\'' | '\\' => {
                body.push('\\');
                body.push(c);
            }
            _ => body.push(c),
        }
    }

    let requires_quotes = always_quote || !is_legal_identifier(&body);
    if !requires_quotes {
        return body;
    }

    if escape_non_ascii {
        let units: Vec<u16> = body.encode_utf16().collect();
        let mut escaped = String::with_capacity(body.len());
        for (offset, &code) in units.iter().enumerate() {
            let is_non_ascii_or_control = code <= 0x1f || code >= 0x80;
            if !is_non_ascii_or_control {
                escaped.push(char::from(code as u8));
                continue;
            }
            if code == 0 {
                let next_is_digit = units
                    .get(offset + 1)
                    .is_some_and(|&next| (48..=57).contains(&next));
                escaped.push_str(if next_is_digit { "\\x00" } else { "\\0" });
                continue;
            }
            match char::from_u32(u32::from(code)).and_then(control_char_escape) {
                Some(escape) => escaped.push_str(escape),
                None => escaped.push_str(&format!("\\u{:04X}", code)),
            }
        }
        body = escaped;
    }

    format!("'{}'", body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_backslashes_and_line_terminators() {
        assert_eq!(
            escape_identifier("a'b\\c\nd\re\tf", true, false),
            "'a\\'b\\\\c\\nd\\re\tf'"
        );
    }

    #[test]
    fn leaves_legal_identifiers_bare_unless_always_quoted() {
        assert_eq!(escape_identifier("$foo_1", false, false), "$foo_1");
        assert_eq!(escape_identifier("$foo_1", true, false), "'$foo_1'");
        assert_eq!(escape_identifier("foo-bar", false, false), "'foo-bar'");
    }

    #[test]
    fn escapes_non_ascii_and_control_characters_on_request() {
        assert_eq!(
            escape_identifier("é\t\u{0}1\u{0}x😊", true, true),
            "'\\u00E9\\t\\x001\\0x\\uD83D\\uDE0A'"
        );
    }
}
