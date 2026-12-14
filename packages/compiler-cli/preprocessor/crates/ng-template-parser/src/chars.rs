//! Character classes.
//!
//! Port of `@angular/compiler/src/chars.ts`. Upstream works on UTF-16 char codes, with `$EOF`
//! (`0`) standing for the end of the input; here the classes take a `char`, and [`EOF`] is the
//! NUL character.

/// Upstream `$EOF`.
pub const EOF: char = '\0';
/// Upstream `$BSPACE`.
pub const BSPACE: char = '\u{8}';
/// Upstream `$VTAB`.
pub const VTAB: char = '\u{B}';
/// Upstream `$FF`.
pub const FF: char = '\u{C}';
/// Upstream `$NBSP`.
pub const NBSP: char = '\u{A0}';

/// Upstream `isWhitespace`.
pub fn is_whitespace(code: char) -> bool {
    ('\t'..=' ').contains(&code) || code == NBSP
}

/// Upstream `isDigit`.
pub fn is_digit(code: char) -> bool {
    code.is_ascii_digit()
}

/// Upstream `isAsciiLetter`.
pub fn is_ascii_letter(code: char) -> bool {
    code.is_ascii_alphabetic()
}

/// Upstream `isAsciiHexDigit`.
pub fn is_ascii_hex_digit(code: char) -> bool {
    code.is_ascii_hexdigit()
}

/// Upstream `isNewLine`.
pub fn is_new_line(code: char) -> bool {
    code == '\n' || code == '\r'
}

/// Upstream `isOctalDigit`.
pub fn is_octal_digit(code: char) -> bool {
    ('0'..='7').contains(&code)
}

/// Upstream `isQuote`.
pub fn is_quote(code: char) -> bool {
    code == '\'' || code == '"' || code == '`'
}
