//! String helpers of upstream `util.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/util.ts
//!
//! `utf8Encode` (Rust strings are UTF-8 already), `stringify`, `Version`, `global` and the JIT
//! version defaults have no use in this compiler and are not ported.

/// JavaScript's `WhiteSpace` and `LineTerminator`, which `String.prototype.trim` strips: Rust's
/// `char::is_whitespace` less U+0085 (not JavaScript whitespace) plus U+FEFF (which is).
pub fn is_js_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// JavaScript's `String.prototype.trim`.
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

/// `dashCaseToCamelCase`: replaces each run of dashes followed by a lowercase ASCII letter or
/// digit with that character upper-cased (`input.replace(/-+([a-z0-9])/g, ...)`). Dashes not
/// followed by such a character are kept.
pub fn dash_case_to_camel_case(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(dash) = rest.find('-') {
        result.push_str(&rest[..dash]);
        let after_dashes = rest[dash..].trim_start_matches('-');
        let dashes = &rest[dash..rest.len() - after_dashes.len()];
        match after_dashes.chars().next() {
            Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {
                result.push(c.to_ascii_uppercase());
                rest = &after_dashes[c.len_utf8()..];
            }
            _ => {
                result.push_str(dashes);
                rest = after_dashes;
            }
        }
    }
    result.push_str(rest);
    result
}

/// `splitAtColon`: the trimmed parts before and after the first `:`, or `default_values` when
/// `input` has none.
pub fn split_at_colon<'a>(
    input: &'a str,
    default_values: [Option<&'a str>; 2],
) -> [Option<&'a str>; 2] {
    split_at(input, ':', default_values)
}

/// `splitAtPeriod`: the trimmed parts before and after the first `.`, or `default_values` when
/// `input` has none.
pub fn split_at_period<'a>(
    input: &'a str,
    default_values: [Option<&'a str>; 2],
) -> [Option<&'a str>; 2] {
    split_at(input, '.', default_values)
}

/// `_splitAt`.
fn split_at<'a>(
    input: &'a str,
    character: char,
    default_values: [Option<&'a str>; 2],
) -> [Option<&'a str>; 2] {
    let Some(character_index) = input.find(character) else {
        return default_values;
    };
    [
        Some(js_trim(&input[..character_index])),
        Some(js_trim(&input[character_index + character.len_utf8()..])),
    ]
}

/// `escapeRegExp`: escapes the characters that have a special meaning in regular expressions
/// (`s.replace(/([.*+?^=!:${}()|[\]\/\\])/g, '\\$1')`).
pub fn escape_reg_exp(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(
            c,
            '.' | '*'
                | '+'
                | '?'
                | '^'
                | '='
                | '!'
                | ':'
                | '$'
                | '{'
                | '}'
                | '('
                | ')'
                | '|'
                | '['
                | ']'
                | '/'
                | '\\'
        ) {
            result.push('\\');
        }
        result.push(c);
    }
    result
}

/// `namespaceCssVariable`: namespaces a CSS variable name (`--name` becomes `--%NS%name`), unless
/// it opts out with the `--global--` prefix, which is dropped (`--global--name` becomes
/// `--name`).
///
/// Upstream's single-hyphen `--global-` check is commented out (a TODO for v23), so it is not
/// enforced here either.
pub fn namespace_css_variable(var_name: &str) -> String {
    if let Some(name) = var_name.strip_prefix("--global--") {
        format!("--{name}")
    } else {
        // `varName.substring('--'.length)`: the first two characters are dropped as written.
        let rest: String = var_name.chars().skip(2).collect();
        format!("--%NS%{rest}")
    }
}
