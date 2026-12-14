//! Lexer for Angular template expressions.
//!
//! Port of `@angular/compiler/src/expression_parser/lexer.ts`. Token positions are UTF-8 byte
//! offsets into the input (upstream: UTF-16 code unit indices).

/// Upstream `TokenType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Character,
    Identifier,
    PrivateIdentifier,
    Keyword,
    String,
    Operator,
    Number,
    RegExpBody,
    RegExpFlags,
    Error,
}

/// Upstream `StringTokenKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringTokenKind {
    Plain,
    TemplateLiteralPart,
    TemplateLiteralEnd,
}

const KEYWORDS: &[&str] = &[
    "var",
    "let",
    "as",
    "null",
    "undefined",
    "true",
    "false",
    "if",
    "else",
    "this",
    "typeof",
    "void",
    "in",
    "instanceof",
];

/// Upstream `Lexer`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lexer;

impl Lexer {
    pub fn new() -> Self {
        Lexer
    }

    pub fn tokenize(&self, text: &str) -> Vec<Token> {
        Scanner::new(text).scan()
    }
}

/// Upstream `Token` (and its `StringToken` subclass, whose `kind` is `Some` here).
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub index: usize,
    pub end: usize,
    pub token_type: TokenType,
    /// The character code of a `Character` token, or the value of a `Number` token.
    pub num_value: f64,
    pub str_value: String,
    /// The kind of a `String` token.
    pub kind: Option<StringTokenKind>,
    /// Whether this is upstream's `EOF` sentinel.
    pub is_eof: bool,
}

impl Token {
    fn new(
        index: usize,
        end: usize,
        token_type: TokenType,
        num_value: f64,
        str_value: String,
    ) -> Self {
        Self {
            index,
            end,
            token_type,
            num_value,
            str_value,
            kind: None,
            is_eof: false,
        }
    }

    /// Upstream `EOF`: `new Token(-1, -1, TokenType.Character, 0, '')`.
    pub fn eof() -> Self {
        Self {
            index: usize::MAX,
            end: usize::MAX,
            token_type: TokenType::Character,
            num_value: 0.0,
            str_value: String::new(),
            kind: None,
            is_eof: true,
        }
    }

    pub fn is_character(&self, code: char) -> bool {
        self.token_type == TokenType::Character
            && !self.is_eof
            && self.num_value == code as u32 as f64
    }

    pub fn is_number(&self) -> bool {
        self.token_type == TokenType::Number
    }

    pub fn is_string(&self) -> bool {
        self.token_type == TokenType::String
    }

    pub fn is_operator(&self, operator: &str) -> bool {
        self.token_type == TokenType::Operator && self.str_value == operator
    }

    pub fn is_identifier(&self) -> bool {
        self.token_type == TokenType::Identifier
    }

    pub fn is_private_identifier(&self) -> bool {
        self.token_type == TokenType::PrivateIdentifier
    }

    pub fn is_keyword(&self) -> bool {
        self.token_type == TokenType::Keyword
    }

    fn is_keyword_named(&self, name: &str) -> bool {
        self.token_type == TokenType::Keyword && self.str_value == name
    }

    pub fn is_keyword_let(&self) -> bool {
        self.is_keyword_named("let")
    }

    pub fn is_keyword_as(&self) -> bool {
        self.is_keyword_named("as")
    }

    pub fn is_keyword_null(&self) -> bool {
        self.is_keyword_named("null")
    }

    pub fn is_keyword_undefined(&self) -> bool {
        self.is_keyword_named("undefined")
    }

    pub fn is_keyword_true(&self) -> bool {
        self.is_keyword_named("true")
    }

    pub fn is_keyword_false(&self) -> bool {
        self.is_keyword_named("false")
    }

    pub fn is_keyword_this(&self) -> bool {
        self.is_keyword_named("this")
    }

    pub fn is_keyword_typeof(&self) -> bool {
        self.is_keyword_named("typeof")
    }

    pub fn is_keyword_void(&self) -> bool {
        self.is_keyword_named("void")
    }

    pub fn is_keyword_in(&self) -> bool {
        self.is_keyword_named("in")
    }

    pub fn is_keyword_instance_of(&self) -> bool {
        self.is_keyword_named("instanceof")
    }

    pub fn is_error(&self) -> bool {
        self.token_type == TokenType::Error
    }

    pub fn is_regexp_body(&self) -> bool {
        self.token_type == TokenType::RegExpBody
    }

    pub fn is_regexp_flags(&self) -> bool {
        self.token_type == TokenType::RegExpFlags
    }

    pub fn to_number(&self) -> f64 {
        if self.token_type == TokenType::Number {
            self.num_value
        } else {
            -1.0
        }
    }

    pub fn is_template_literal_part(&self) -> bool {
        self.is_string() && self.kind == Some(StringTokenKind::TemplateLiteralPart)
    }

    pub fn is_template_literal_end(&self) -> bool {
        self.is_string() && self.kind == Some(StringTokenKind::TemplateLiteralEnd)
    }

    pub fn is_template_literal_interpolation_start(&self) -> bool {
        self.is_operator("${")
    }
}

impl std::fmt::Display for Token {
    /// Upstream `toString`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.token_type {
            TokenType::Number => f.write_str(&js_number_to_string(self.num_value)),
            _ => f.write_str(&self.str_value),
        }
    }
}

fn new_character_token(index: usize, end: usize, code: char) -> Token {
    Token::new(
        index,
        end,
        TokenType::Character,
        code as u32 as f64,
        code.to_string(),
    )
}

fn new_identifier_token(index: usize, end: usize, text: String) -> Token {
    Token::new(index, end, TokenType::Identifier, 0.0, text)
}

fn new_private_identifier_token(index: usize, end: usize, text: String) -> Token {
    Token::new(index, end, TokenType::PrivateIdentifier, 0.0, text)
}

fn new_keyword_token(index: usize, end: usize, text: String) -> Token {
    Token::new(index, end, TokenType::Keyword, 0.0, text)
}

fn new_operator_token(index: usize, end: usize, text: &str) -> Token {
    Token::new(index, end, TokenType::Operator, 0.0, text.to_string())
}

fn new_number_token(index: usize, end: usize, n: f64) -> Token {
    Token::new(index, end, TokenType::Number, n, String::new())
}

fn new_error_token(index: usize, end: usize, message: String) -> Token {
    Token::new(index, end, TokenType::Error, 0.0, message)
}

fn new_regexp_body_token(index: usize, end: usize, text: String) -> Token {
    Token::new(index, end, TokenType::RegExpBody, 0.0, text)
}

fn new_regexp_flags_token(index: usize, end: usize, text: String) -> Token {
    Token::new(index, end, TokenType::RegExpFlags, 0.0, text)
}

fn new_string_token(index: usize, end: usize, text: String, kind: StringTokenKind) -> Token {
    let mut token = Token::new(index, end, TokenType::String, 0.0, text);
    token.kind = Some(kind);
    token
}

/// Upstream `chars.$EOF`.
const EOF_CHAR: char = '\0';
const NBSP: char = '\u{00A0}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Brace {
    Interpolation,
    Expression,
}

/// Upstream `_Scanner`.
struct Scanner<'a> {
    input: &'a str,
    tokens: Vec<Token>,
    length: usize,
    peek: char,
    index: usize,
    brace_stack: Vec<Brace>,
}

impl<'a> Scanner<'a> {
    fn new(input: &'a str) -> Self {
        let mut scanner = Self {
            input,
            tokens: Vec::new(),
            length: input.len(),
            peek: EOF_CHAR,
            index: 0,
            brace_stack: Vec::new(),
        };
        scanner.peek = scanner.char_at(0);
        scanner
    }

    fn char_at(&self, index: usize) -> char {
        if index >= self.length {
            EOF_CHAR
        } else {
            self.input[index..].chars().next().unwrap_or(EOF_CHAR)
        }
    }

    fn scan(mut self) -> Vec<Token> {
        while let Some(token) = self.scan_token() {
            self.tokens.push(token);
        }
        self.tokens
    }

    /// Upstream `advance`: steps over the current character.
    fn advance(&mut self) {
        if self.index < self.length {
            self.index += self.peek.len_utf8().max(1);
        } else {
            self.index += 1;
        }
        self.peek = self.char_at(self.index);
    }

    fn scan_token(&mut self) -> Option<Token> {
        // Skip whitespace.
        while self.index < self.length && self.peek <= ' ' {
            self.advance();
        }
        if self.index >= self.length {
            return None;
        }

        let peek = self.peek;
        let index = self.index;

        // Handle identifiers and numbers.
        if is_identifier_start(peek) {
            return Some(self.scan_identifier());
        }
        if peek.is_ascii_digit() {
            return Some(self.scan_number(index));
        }

        let start = index;
        let token = match peek {
            '.' => {
                self.advance();
                if self.peek.is_ascii_digit() {
                    return Some(self.scan_number(start));
                }
                if self.peek != '.' {
                    return Some(new_character_token(start, self.index, '.'));
                }
                self.advance();
                if self.peek == '.' {
                    self.advance();
                    return Some(new_operator_token(start, self.index, "..."));
                }
                return Some(self.error(&format!("Unexpected character [{peek}]"), 0));
            }
            '(' | ')' | '[' | ']' | ',' | ':' | ';' => self.scan_character(start, peek),
            '{' => self.scan_open_brace(start, peek),
            '}' => self.scan_close_brace(start, peek),
            '\'' | '"' => self.scan_string(),
            '`' => {
                self.advance();
                self.scan_template_literal_part(start)
            }
            '#' => self.scan_private_identifier(),
            '+' | '-' => self.scan_plus_or_minus(start, peek),
            '/' => {
                if self.is_start_of_regex() {
                    self.scan_regex(index)
                } else {
                    self.scan_complex_operator(start, "/", '=', "=", None)
                }
            }
            '%' => self.scan_complex_operator(start, "%", '=', "=", None),
            '^' => self.scan_operator(start, "^"),
            '*' => self.scan_star(start),
            '?' => self.scan_question(start),
            '<' | '>' => self.scan_complex_operator(start, &peek.to_string(), '=', "=", None),
            '!' => self.scan_complex_operator(start, "!", '=', "=", Some(('=', "="))),
            '=' => self.scan_equals(start),
            '&' => self.scan_complex_operator(start, "&", '&', "&", Some(('=', "="))),
            '|' => self.scan_complex_operator(start, "|", '|', "|", Some(('=', "="))),
            NBSP => {
                while is_whitespace(self.peek) {
                    self.advance();
                }
                return self.scan_token();
            }
            _ => {
                self.advance();
                self.error(&format!("Unexpected character [{peek}]"), 0)
            }
        };
        Some(token)
    }

    fn scan_character(&mut self, start: usize, code: char) -> Token {
        self.advance();
        new_character_token(start, self.index, code)
    }

    fn scan_operator(&mut self, start: usize, s: &str) -> Token {
        self.advance();
        new_operator_token(start, self.index, s)
    }

    fn scan_open_brace(&mut self, start: usize, code: char) -> Token {
        self.brace_stack.push(Brace::Expression);
        self.advance();
        new_character_token(start, self.index, code)
    }

    fn scan_close_brace(&mut self, start: usize, code: char) -> Token {
        self.advance();
        let current_brace = self.brace_stack.pop();
        if current_brace == Some(Brace::Interpolation) {
            self.tokens
                .push(new_character_token(start, self.index, '}'));
            return self.scan_template_literal_part(self.index);
        }
        new_character_token(start, self.index, code)
    }

    /// Upstream `scanComplexOperator`: tokenizes a 2/3 char long operator.
    fn scan_complex_operator(
        &mut self,
        start: usize,
        one: &str,
        two_code: char,
        two: &str,
        three: Option<(char, &str)>,
    ) -> Token {
        self.advance();
        let mut s = one.to_string();
        if self.peek == two_code {
            self.advance();
            s.push_str(two);
        }
        if let Some((three_code, three)) = three {
            if self.peek == three_code {
                self.advance();
                s.push_str(three);
            }
        }
        new_operator_token(start, self.index, &s)
    }

    fn scan_equals(&mut self, start: usize) -> Token {
        self.advance();
        let mut s = String::from("=");
        if self.peek == '=' {
            self.advance();
            s.push('=');
        } else if self.peek == '>' {
            self.advance();
            s.push('>');
            return new_operator_token(start, self.index, &s);
        }
        if self.peek == '=' {
            self.advance();
            s.push('=');
        }
        new_operator_token(start, self.index, &s)
    }

    fn scan_identifier(&mut self) -> Token {
        let start = self.index;
        self.advance();
        while is_identifier_part(self.peek) {
            self.advance();
        }
        let s = self.input[start..self.index].to_string();
        if KEYWORDS.contains(&s.as_str()) {
            new_keyword_token(start, self.index, s)
        } else {
            new_identifier_token(start, self.index, s)
        }
    }

    /// Scans an ECMAScript private identifier.
    fn scan_private_identifier(&mut self) -> Token {
        let start = self.index;
        self.advance();
        if !is_identifier_start(self.peek) {
            return self.error("Invalid character [#]", -1);
        }
        while is_identifier_part(self.peek) {
            self.advance();
        }
        let name = self.input[start..self.index].to_string();
        new_private_identifier_token(start, self.index, name)
    }

    fn scan_number(&mut self, start: usize) -> Token {
        let mut simple = self.index == start;
        let mut has_separators = false;
        self.advance(); // Skip initial digit.
        loop {
            if self.peek.is_ascii_digit() {
                // Do nothing.
            } else if self.peek == '_' {
                // Separators are only valid when they're surrounded by digits.
                let before = self.index.checked_sub(1).map(|i| self.input.as_bytes()[i]);
                let after = self.input.as_bytes().get(self.index + 1).copied();
                if !before.is_some_and(|b| b.is_ascii_digit())
                    || !after.is_some_and(|b| b.is_ascii_digit())
                {
                    return self.error("Invalid numeric separator", 0);
                }
                has_separators = true;
            } else if self.peek == '.' {
                simple = false;
            } else if is_exponent_start(self.peek) {
                self.advance();
                if is_exponent_sign(self.peek) {
                    self.advance();
                }
                if !self.peek.is_ascii_digit() {
                    return self.error("Invalid exponent", -1);
                }
                simple = false;
            } else {
                break;
            }
            self.advance();
        }

        let mut s = self.input[start..self.index].to_string();
        if has_separators {
            s = s.replace('_', "");
        }
        let value = if simple {
            parse_int_auto_radix(&s)
        } else {
            parse_float(&s)
        };
        new_number_token(start, self.index, value)
    }

    fn scan_string(&mut self) -> Token {
        let start = self.index;
        let quote = self.peek;
        self.advance(); // Skip initial quote.

        let mut buffer = String::new();
        let mut marker = self.index;

        while self.peek != quote {
            if self.peek == '\\' {
                match self.scan_string_backslash(buffer, marker) {
                    Ok(result) => buffer = result,
                    Err(error) => return error,
                }
                marker = self.index;
            } else if self.peek == EOF_CHAR && self.index >= self.length {
                return self.error("Unterminated quote", 0);
            } else {
                self.advance();
            }
        }

        let last = &self.input[marker..self.index];
        buffer.push_str(last);
        self.advance(); // Skip terminating quote.
        new_string_token(start, self.index, buffer, StringTokenKind::Plain)
    }

    fn scan_question(&mut self, start: usize) -> Token {
        self.advance();
        let mut operator = String::from("?");
        // `a ?? b` or `a ??= b`.
        if self.peek == '?' {
            operator.push('?');
            self.advance();
            if self.peek == '=' {
                operator.push('=');
                self.advance();
            }
        } else if self.peek == '.' {
            // `a?.b`
            operator.push('.');
            self.advance();
        }
        new_operator_token(start, self.index, &operator)
    }

    fn scan_template_literal_part(&mut self, start: usize) -> Token {
        let mut buffer = String::new();
        let mut marker = self.index;

        while self.peek != '`' {
            if self.peek == '\\' {
                match self.scan_string_backslash(buffer, marker) {
                    Ok(result) => buffer = result,
                    Err(error) => return error,
                }
                marker = self.index;
            } else if self.peek == '$' {
                let dollar = self.index;
                self.advance();
                if self.peek == '{' {
                    self.brace_stack.push(Brace::Interpolation);
                    let text = format!("{}{}", buffer, &self.input[marker..dollar]);
                    self.tokens.push(new_string_token(
                        start,
                        dollar,
                        text,
                        StringTokenKind::TemplateLiteralPart,
                    ));
                    self.advance();
                    return new_operator_token(dollar, self.index, &self.input[dollar..self.index]);
                }
            } else if self.peek == EOF_CHAR && self.index >= self.length {
                return self.error("Unterminated template literal", 0);
            } else {
                self.advance();
            }
        }

        let last = &self.input[marker..self.index];
        buffer.push_str(last);
        self.advance();
        new_string_token(
            start,
            self.index,
            buffer,
            StringTokenKind::TemplateLiteralEnd,
        )
    }

    fn error(&self, message: &str, offset: isize) -> Token {
        let position = (self.index as isize + offset).max(0) as usize;
        new_error_token(
            position,
            self.index,
            format!(
                "Lexer Error: {message} at column {position} in expression [{}]",
                self.input
            ),
        )
    }

    /// Upstream `scanStringBackslash`. Upstream builds UTF-16 code units, so a surrogate pair
    /// written as two escapes (`\uD83D\uDE00`) forms one character; Rust strings hold scalar
    /// values, so the pair is combined here, and a lone surrogate becomes U+FFFD.
    fn scan_string_backslash(
        &mut self,
        mut buffer: String,
        marker: usize,
    ) -> Result<String, Token> {
        buffer.push_str(&self.input[marker..self.index.min(self.length)]);
        self.advance();
        let unescaped = if self.peek == 'u' {
            // 4 character hex code for unicode character.
            let hex = self.hex_after(self.index + 1);
            let Some(code) = hex.as_deref().and_then(parse_hex4) else {
                let shown = self
                    .input
                    .get(self.index + 1..(self.index + 5).min(self.length))
                    .unwrap_or("");
                return Err(self.error(&format!("Invalid unicode escape [\\u{shown}]"), 0));
            };
            for _ in 0..5 {
                self.advance();
            }
            let code = if (0xD800..0xDC00).contains(&code) {
                self.low_surrogate_escape().map_or(code, |low| {
                    0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00)
                })
            } else {
                code
            };
            char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
        } else {
            let ch = unescape(self.peek);
            self.advance();
            ch
        };
        if !(unescaped == EOF_CHAR && self.index > self.length) {
            buffer.push(unescaped);
        }
        Ok(buffer)
    }

    fn hex_after(&self, from: usize) -> Option<String> {
        self.input.get(from..from + 4).map(str::to_string)
    }

    /// A `\uDC00`-`\uDFFF` escape directly after a high surrogate escape, consumed only if
    /// present.
    fn low_surrogate_escape(&mut self) -> Option<u32> {
        if self.input.get(self.index..self.index + 2) != Some("\\u") {
            return None;
        }
        let low = self
            .hex_after(self.index + 2)
            .as_deref()
            .and_then(parse_hex4)?;
        if !(0xDC00..0xE000).contains(&low) {
            return None;
        }
        for _ in 0..6 {
            self.advance();
        }
        Some(low)
    }

    fn scan_plus_or_minus(&mut self, start: usize, code: char) -> Token {
        self.advance();
        let mut operator = code.to_string();
        if self.peek == code {
            operator.push(code);
            self.advance();
        } else if self.peek == '=' {
            operator.push('=');
            self.advance();
        }
        new_operator_token(start, self.index, &operator)
    }

    fn scan_star(&mut self, start: usize) -> Token {
        self.advance();
        // `*`, `**`, `**=` or `*=`
        let mut operator = String::from("*");
        if self.peek == '*' {
            operator.push('*');
            self.advance();
            if self.peek == '=' {
                operator.push('=');
                self.advance();
            }
        } else if self.peek == '=' {
            operator.push('=');
            self.advance();
        }
        new_operator_token(start, self.index, &operator)
    }

    fn is_start_of_regex(&self) -> bool {
        let Some(prev_token) = self.tokens.last() else {
            return true;
        };

        // If a slash is preceded by a `!` operator, we need to distinguish whether it's a
        // negation or a non-null assertion. Regexes can only be preceded by negations.
        if prev_token.is_operator("!") {
            let before_prev_token = self.tokens.len().checked_sub(2).map(|i| &self.tokens[i]);
            return match before_prev_token {
                None => true,
                Some(t) => {
                    t.token_type != TokenType::Identifier
                        && !t.is_character(')')
                        && !t.is_character(']')
                }
            };
        }

        // Only consider the slash a regex if it's preceded by any operator (aside from `!`), an
        // opening paren or bracket, a comma or a colon.
        prev_token.token_type == TokenType::Operator
            || prev_token.is_character('(')
            || prev_token.is_character('[')
            || prev_token.is_character(',')
            || prev_token.is_character(':')
    }

    fn scan_regex(&mut self, token_start: usize) -> Token {
        self.advance();
        let text_start = self.index;
        let mut in_escape = false;
        let mut in_character_class = false;

        loop {
            let peek = self.peek;
            if self.index >= self.length {
                return self.error("Unterminated regular expression", 0);
            }
            if in_escape {
                in_escape = false;
            } else if peek == '\\' {
                in_escape = true;
            } else if peek == '[' {
                in_character_class = true;
            } else if peek == ']' {
                in_character_class = false;
            } else if peek == '/' && !in_character_class {
                break;
            }
            self.advance();
        }

        // We want the text without the slashes, but the slashes are part of the span.
        let value = self.input[text_start..self.index].to_string();
        self.advance();
        let body_token = new_regexp_body_token(token_start, self.index, value);
        if let Some(flags_token) = self.scan_regex_flags(self.index) {
            self.tokens.push(body_token);
            return flags_token;
        }
        body_token
    }

    fn scan_regex_flags(&mut self, start: usize) -> Option<Token> {
        if !self.peek.is_ascii_alphabetic() {
            return None;
        }
        while self.peek.is_ascii_alphabetic() {
            self.advance();
        }
        Some(new_regexp_flags_token(
            start,
            self.index,
            self.input[start..self.index].to_string(),
        ))
    }
}

fn parse_hex4(hex: &str) -> Option<u32> {
    if hex.len() == 4 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        u32::from_str_radix(hex, 16).ok()
    } else {
        None
    }
}

/// Upstream `chars.isWhitespace`.
fn is_whitespace(code: char) -> bool {
    ('\t'..=' ').contains(&code) || code == NBSP
}

fn is_identifier_start(code: char) -> bool {
    code.is_ascii_lowercase() || code.is_ascii_uppercase() || code == '_' || code == '$'
}

/// Upstream `isIdentifier`: whether `input` is a valid identifier.
pub fn is_identifier(input: &str) -> bool {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    is_identifier_start(first) && chars.all(is_identifier_part)
}

fn is_identifier_part(code: char) -> bool {
    code.is_ascii_alphabetic() || code.is_ascii_digit() || code == '_' || code == '$'
}

fn is_exponent_start(code: char) -> bool {
    code == 'e' || code == 'E'
}

fn is_exponent_sign(code: char) -> bool {
    code == '-' || code == '+'
}

/// Upstream `unescape`: anything but `n`, `f`, `r`, `t` and `v` stands for itself.
fn unescape(code: char) -> char {
    match code {
        'n' => '\n',
        'f' => '\u{000C}',
        'r' => '\r',
        't' => '\t',
        'v' => '\u{000B}',
        other => other,
    }
}

/// Upstream `parseIntAutoRadix`, i.e. JavaScript's `parseInt(text)` on a decimal literal.
fn parse_int_auto_radix(text: &str) -> f64 {
    text.parse::<f64>().unwrap_or(f64::NAN)
}

/// JavaScript's `parseFloat`: the longest numeric prefix of `text`.
fn parse_float(text: &str) -> f64 {
    if let Ok(value) = text.parse::<f64>() {
        return value;
    }
    (1..text.len())
        .rev()
        .find_map(|end| {
            text.get(..end)
                .and_then(|prefix| prefix.parse::<f64>().ok())
        })
        .unwrap_or(f64::NAN)
}

/// JavaScript's `Number.prototype.toString()` for the values the lexer produces.
pub fn js_number_to_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if value == value.trunc() && value.abs() < 1e21 {
        return format!("{}", value as i128);
    }
    let abs = value.abs();
    if (1e-7..1e21).contains(&abs) {
        return format!("{value}");
    }
    // Exponential notation, as JavaScript writes it (`1e+21`, `1.5e-7`).
    let formatted = format!("{value:e}");
    match formatted.split_once('e') {
        Some((mantissa, exponent)) if !exponent.starts_with('-') => {
            format!("{mantissa}e+{exponent}")
        }
        _ => formatted,
    }
}
