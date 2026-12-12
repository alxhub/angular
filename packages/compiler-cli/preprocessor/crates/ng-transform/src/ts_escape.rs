//! String-literal escaping as TypeScript's printer applies it to a synthesized string literal
//! (`ts.factory.createStringLiteral`), which is how ngtsc writes the literals it creates in
//! decorator metadata (`transformDecoratorResources`).
//!
//! Ported from TypeScript's `escapeString` (`src/compiler/utilities.ts`).

/// The quote a string literal is delimited by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteChar {
    Single,
    Double,
}

/// TypeScript's `escapedCharsMap`.
fn escaped_char(c: char) -> Option<&'static str> {
    match c {
        '\t' => Some("\\t"),
        '\u{000B}' => Some("\\v"),
        '\u{000C}' => Some("\\f"),
        '\u{0008}' => Some("\\b"),
        '\r' => Some("\\r"),
        '\n' => Some("\\n"),
        '\\' => Some("\\\\"),
        '"' => Some("\\\""),
        '\'' => Some("\\'"),
        '`' => Some("\\`"),
        '\u{2028}' => Some("\\u2028"),
        '\u{2029}' => Some("\\u2029"),
        '\u{0085}' => Some("\\u0085"),
        _ => None,
    }
}

/// TypeScript's `escapeString` for a single- or double-quoted literal: escapes the backslash,
/// the delimiting quote, C0 control characters and the line/paragraph separators
/// (`singleQuoteEscapedCharsRegExp`/`doubleQuoteEscapedCharsRegExp`) through `getReplacement`.
///
/// TODO(parity): TypeScript's printer additionally `\uXXXX`-escapes non-ASCII characters in a
/// synthesized literal (`escapeNonAsciiString`); the TS pipeline the goldens come from writes them
/// as-is, so this does too.
pub fn escape_string(s: &str, quote_char: QuoteChar) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let needs_escape = match c {
            '\\' | '\u{0000}'..='\u{001F}' | '\u{2028}' | '\u{2029}' | '\u{0085}' => true,
            '\'' => quote_char == QuoteChar::Single,
            '"' => quote_char == QuoteChar::Double,
            _ => false,
        };
        if !needs_escape {
            out.push(c);
            continue;
        }
        if c == '\u{0000}' {
            let next_is_digit = chars.peek().is_some_and(char::is_ascii_digit);
            out.push_str(if next_is_digit { "\\x00" } else { "\\0" });
            continue;
        }
        match escaped_char(c) {
            Some(escape) => out.push_str(escape),
            None => out.push_str(&format!("\\u{:04X}", u32::from(c))),
        }
    }
    out
}

/// Prints `ts.factory.createStringLiteral(value, /* isSingleQuote */ true)`.
pub fn create_string_literal(value: &str) -> String {
    format!("'{}'", escape_string(value, QuoteChar::Single))
}

/// `JSON.stringify` of a string, as the TS pipeline writes the literals it synthesizes into
/// decorator metadata (`inlineDecoratorResources`): a double-quoted literal escaping `"`, `\\`
/// and the C0 control characters (ECMA-262 `QuoteJSONString`).
pub fn json_stringify(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0000}'..='\u{001F}' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stringifies_like_json_stringify() {
        assert_eq!(
            json_stringify("a\"b\\c\nd'\u{1}\u{2028}é"),
            "\"a\\\"b\\\\c\\nd'\\u0001\u{2028}é\""
        );
    }

    #[test]
    fn escapes_like_typescript_escape_string() {
        assert_eq!(
            create_string_literal("a\tb'c\"d\ne\u{2028}é\u{1}"),
            "'a\\tb\\'c\"d\\ne\\u2028é\\u0001'"
        );
        assert_eq!(escape_string("a\"b'c", QuoteChar::Double), "a\\\"b'c");
        assert_eq!(
            escape_string("\u{0}1\u{0}x", QuoteChar::Single),
            "\\x001\\0x"
        );
    }
}
