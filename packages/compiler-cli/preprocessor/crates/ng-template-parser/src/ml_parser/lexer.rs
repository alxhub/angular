//! The HTML lexer.
//!
//! Port of `@angular/compiler/src/ml_parser/lexer.ts`.
//!
//! Upstream reads the input as UTF-16 code units; this lexer reads `char`s, so offsets are UTF-8
//! byte offsets while columns stay in UTF-16 units (see [`crate::parse_util`]). Upstream's
//! exceptions (`ParseError` and `CursorError`) are [`LexError`]s propagated with `?` to the same
//! `catch` sites.

use std::sync::Arc;

use super::entities::named_entity;
use super::tags::{GetTagDefinition, TagContentType};
use super::tokens::{Token, TokenType};
use crate::chars;
use crate::parse_util::{ParseError, ParseLocation, ParseSourceFile, ParseSourceSpan};

/// Upstream `TokenizeResult`.
#[derive(Debug, Clone)]
pub struct TokenizeResult {
    pub tokens: Vec<Token>,
    pub errors: Vec<ParseError>,
    pub non_normalized_icu_expressions: Vec<Token>,
}

/// Upstream `LexerRange`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LexerRange {
    pub start_pos: usize,
    pub start_line: usize,
    pub start_col: usize,
    pub end_pos: usize,
}

/// Options that modify how the text is tokenized (upstream `TokenizeOptions`).
#[derive(Debug, Clone, Default)]
pub struct TokenizeOptions {
    /// Whether to tokenize ICU messages (considered as text nodes when false).
    pub tokenize_expansion_forms: bool,
    /// The start and end point of the text to parse within the `source` string.
    /// The entire `source` string is parsed if this is not provided.
    pub range: Option<LexerRange>,
    /// If this text is stored in a JavaScript string, then we have to deal with escape sequences.
    ///
    /// **Example 1:**
    ///
    /// ```text
    /// "abc\"def\nghi"
    /// ```
    ///
    /// - The `\"` must be converted to `"`.
    /// - The `\n` must be converted to a new line character in a token,
    ///   but it should not increment the current line for source mapping.
    ///
    /// **Example 2:**
    ///
    /// ```text
    /// "abc\
    ///  def"
    /// ```
    ///
    /// The line continuation (`\` followed by a newline) should be removed from a token
    /// but the new line should increment the current line for source mapping.
    pub escaped_string: bool,
    /// If this text is stored in an external template (e.g. via `templateUrl`) then we need to
    /// decide whether or not to normalize the line-endings (from `\r\n` to `\n`) when processing
    /// ICU expressions.
    ///
    /// If `true` then we will normalize ICU expression line endings.
    /// The default is `false`, but this will be switched in a future major release.
    pub i18n_normalize_line_endings_in_icus: bool,
    /// An array of characters that should be considered as leading trivia.
    /// Leading trivia are characters that are not important to the developer, and so should not
    /// be included in source-map segments.  A common example is whitespace.
    pub leading_trivia_chars: Option<Vec<char>>,
    /// If true, do not convert CRLF to LF.
    pub preserve_line_endings: bool,
    /// Whether to tokenize @ block syntax. Otherwise considered text,
    /// or ICU tokens if `tokenizeExpansionForms` is enabled. Defaults to `true`.
    pub tokenize_blocks: Option<bool>,
    /// Whether to tokenize the `@let` syntax. Otherwise will be considered either
    /// text or an incomplete block, depending on whether `tokenizeBlocks` is enabled.
    /// Defaults to `true`.
    pub tokenize_let: Option<bool>,
    /// Whether the selectorless syntax is enabled.
    pub selectorless_enabled: bool,
}

/// Upstream `tokenize`.
pub fn tokenize(
    source: &str,
    url: &str,
    get_tag_definition: GetTagDefinition,
    options: &TokenizeOptions,
) -> TokenizeResult {
    let file = ParseSourceFile::new(source, url);
    let mut tokenizer = Tokenizer::new(&file, get_tag_definition, options);
    tokenizer.tokenize();
    TokenizeResult {
        tokens: merge_text_tokens(tokenizer.tokens),
        errors: tokenizer.errors,
        non_normalized_icu_expressions: tokenizer.non_normalized_icu_expressions,
    }
}

fn unexpected_character_error_msg(char_code: char) -> String {
    let ch = if char_code == chars::EOF {
        "EOF".to_string()
    } else {
        char_code.to_string()
    };
    format!("Unexpected character \"{ch}\"")
}

fn unknown_entity_error_msg(entity_src: &str) -> String {
    format!("Unknown entity \"{entity_src}\" - use the \"&#<decimal>;\" or  \"&#x<hex>;\" syntax")
}

fn unparsable_entity_error_msg(type_: CharacterReferenceType, entity_str: &str) -> String {
    format!(
        "Unable to parse entity \"{entity_str}\" - {} character reference entities must end with \";\"",
        type_.as_str()
    )
}

/// Upstream `CharacterReferenceType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CharacterReferenceType {
    Hex,
    Dec,
}

impl CharacterReferenceType {
    fn as_str(self) -> &'static str {
        match self {
            CharacterReferenceType::Hex => "hexadecimal",
            CharacterReferenceType::Dec => "decimal",
        }
    }
}

const SUPPORTED_BLOCKS: &[&str] = &[
    "@if",
    "@else", // Covers `@else if` as well
    "@for",
    "@switch",
    "@case",
    "@default",
    "@empty",
    "@defer",
    "@placeholder",
    "@loading",
    "@boundary",
    "@error",
    "@content",
];

const INTERPOLATION_START: &str = "{{";
const INTERPOLATION_END: &str = "}}";

/// Whether `c` is matched by JavaScript's `\s`.
pub(crate) fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{B}' | '\u{C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// JavaScript's `String.prototype.trim`.
pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

/// Upstream `DEFAULT_NEVER_PATTERN` (`/^default[^\S\r\n]+never/`) and `ELSE_IF_PATTERN`
/// (`/^else[^\S\r\n]+if/`): whether `name` is `first`, one or more non-newline whitespace
/// characters and `second`.
fn matches_two_word_block_name(name: &str, first: &str, second: &str) -> bool {
    let Some(rest) = name.strip_prefix(first) else {
        return false;
    };
    let after_space = rest.trim_start_matches(|c| is_js_whitespace(c) && c != '\r' && c != '\n');
    after_space.len() < rest.len() && after_space.starts_with(second)
}

/// The exceptions thrown inside the tokenizer: upstream `ParseError` and `CursorError`.
enum LexError<'a> {
    Parse(Box<ParseError>),
    Cursor(Box<CursorError<'a>>),
}

/// Upstream `CursorError`.
struct CursorError<'a> {
    msg: String,
    cursor: CharacterCursor<'a>,
}

impl<'a> LexError<'a> {
    fn parse(error: ParseError) -> Self {
        LexError::Parse(Box::new(error))
    }

    fn cursor(msg: impl Into<String>, cursor: CharacterCursor<'a>) -> Self {
        LexError::Cursor(Box::new(CursorError {
            msg: msg.into(),
            cursor,
        }))
    }
}

type LexResult<'a, T> = Result<T, LexError<'a>>;

/// The predicates upstream passes as closures to `_consumeWithInterpolation` and
/// `_consumeInterpolation`.
#[derive(Debug, Clone, Copy)]
enum EndPredicate {
    /// `() => this._isTextEnd()`.
    TextEnd,
    /// `() => this._isTagStart()`.
    TagStart,
    /// `() => this._cursor.peek() === quoteChar`.
    Quote(char),
    /// `() => isNameEnd(this._cursor.peek())`.
    NameEnd,
}

/// The end marker predicates upstream passes as closures to `_consumeRawText`.
enum RawTextEnd<'s> {
    /// `() => this._attemptStr(marker)`.
    Str(&'static str),
    /// The closing tag of a raw text element (`_consumeRawTextWithTagClose`).
    TagClose(&'s str),
}

/// See <https://www.w3.org/TR/html51/syntax.html#writing-html-documents> (upstream `_Tokenizer`).
struct Tokenizer<'a> {
    cursor: CharacterCursor<'a>,
    get_tag_definition: GetTagDefinition,
    tokenize_icu: bool,
    leading_trivia_code_points: Option<Vec<char>>,
    current_token_start: Option<CharacterCursor<'a>>,
    current_token_type: Option<TokenType>,
    expansion_case_stack: Vec<TokenType>,
    open_directive_count: usize,
    in_interpolation: bool,
    preserve_line_endings: bool,
    i18n_normalize_line_endings_in_icus: bool,
    tokenize_blocks: bool,
    tokenize_let: bool,
    selectorless_enabled: bool,
    tokens: Vec<Token>,
    errors: Vec<ParseError>,
    non_normalized_icu_expressions: Vec<Token>,
}

impl<'a> Tokenizer<'a> {
    /// `file` is the html source file being tokenized; `get_tag_definition` retrieves a tag
    /// definition for a given tag name; `options` configures the tokenization.
    fn new(
        file: &'a Arc<ParseSourceFile>,
        get_tag_definition: GetTagDefinition,
        options: &TokenizeOptions,
    ) -> Self {
        let range = options.range.unwrap_or(LexerRange {
            end_pos: file.content.len(),
            start_pos: 0,
            start_line: 0,
            start_col: 0,
        });
        let mut tokenizer = Self {
            cursor: CharacterCursor::new(file, range, options.escaped_string),
            get_tag_definition,
            tokenize_icu: options.tokenize_expansion_forms,
            leading_trivia_code_points: options.leading_trivia_chars.clone(),
            current_token_start: None,
            current_token_type: None,
            expansion_case_stack: Vec::new(),
            open_directive_count: 0,
            in_interpolation: false,
            preserve_line_endings: options.preserve_line_endings,
            i18n_normalize_line_endings_in_icus: options.i18n_normalize_line_endings_in_icus,
            tokenize_blocks: options.tokenize_blocks.unwrap_or(true),
            tokenize_let: options.tokenize_let.unwrap_or(true),
            selectorless_enabled: options.selectorless_enabled,
            tokens: Vec::new(),
            errors: Vec::new(),
            non_normalized_icu_expressions: Vec::new(),
        };
        if let Err(e) = tokenizer.cursor.init() {
            tokenizer.handle_error(e);
        }
        tokenizer
    }

    fn process_carriage_returns(&self, content: String) -> String {
        if self.preserve_line_endings {
            return content;
        }
        // https://www.w3.org/TR/html51/syntax.html#preprocessing-the-input-stream
        // In order to keep the original position in the source, we can not
        // pre-process it.
        // Instead CRs are processed right before instantiating the tokens.
        if !content.contains('\r') {
            return content;
        }
        content.replace("\r\n", "\n").replace('\r', "\n")
    }

    fn tokenize(&mut self) {
        while self.cursor.peek() != chars::EOF {
            let start = self.cursor;
            if let Err(e) = self.tokenize_one(start) {
                self.handle_error(e);
            }
        }
        self.begin_token(TokenType::Eof, None);
        // Ending a token that was just begun cannot fail.
        let _ = self.end_token(Vec::new(), None);
    }

    /// The body of upstream `tokenize`'s `try` block.
    fn tokenize_one(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        if self.attempt_char_code('<')? {
            if self.attempt_char_code('!')? {
                if self.attempt_char_code('[')? {
                    self.consume_cdata(start)?;
                } else if self.attempt_char_code('-')? {
                    self.consume_comment(start)?;
                } else {
                    self.consume_doc_type(start)?;
                }
            } else if self.attempt_char_code('/')? {
                self.consume_tag_close(start)?;
            } else if self.attempt_char_code('?')? {
                self.consume_processing_instruction(start)?;
            } else {
                self.consume_tag_open(start)?;
            }
        } else if self.tokenize_let
            // Use `peek` instead of `attempCharCode` since we
            // don't want to advance in case it's not `@let`.
            && self.cursor.peek() == '@'
            && !self.in_interpolation
            && self.is_let_start()?
        {
            self.consume_let_declaration(start)?;
        } else if self.tokenize_blocks && self.is_block_start()? {
            self.consume_block_start(start)?;
        } else if self.tokenize_blocks
            && !self.in_interpolation
            && !self.is_in_expansion_case()
            && !self.is_in_expansion_form()
            && self.attempt_char_code('}')?
        {
            self.consume_block_end(start)?;
        } else if !(self.tokenize_icu && self.tokenize_expansion_form()?) {
            // In (possibly interpolated) text the end of the text is given by `isTextEnd()`,
            // while the premature end of an interpolation is given by the start of a new HTML
            // element.
            self.consume_with_interpolation(
                TokenType::Text,
                TokenType::Interpolation,
                EndPredicate::TextEnd,
                EndPredicate::TagStart,
            )?;
        }
        Ok(())
    }

    fn get_block_name(&mut self) -> LexResult<'a, String> {
        // This allows us to capture up something like `@else if`, but not `@ if`.
        let mut spaces_in_name_allowed = false;
        let name_cursor = self.cursor;

        self.attempt_char_code_until_fn(|code| {
            if chars::is_whitespace(code) {
                return !spaces_in_name_allowed;
            }
            if is_block_name_char(code) {
                spaces_in_name_allowed = true;
                return false;
            }
            true
        })?;

        let result = self.cursor.get_chars(&name_cursor);
        let result = js_trim(&result);

        // Normalize whitespaces.
        Ok(if matches_two_word_block_name(result, "else", "if") {
            "else if".to_string()
        } else if matches_two_word_block_name(result, "default", "never") {
            "default never".to_string()
        } else {
            result.to_string()
        })
    }

    fn consume_block_start(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        self.require_char_code('@')?;
        self.begin_token(TokenType::BlockOpenStart, Some(start));
        let name = self.get_block_name()?;
        let start_token = self.end_token(vec![name], None)?;

        if self.cursor.peek() == '(' {
            // Advance past the opening paren.
            self.cursor.advance()?;
            // Capture the parameters.
            self.consume_block_parameters()?;
            // Allow spaces before the closing paren.
            self.attempt_char_code_until_fn(is_not_whitespace)?;

            if self.attempt_char_code(')')? {
                // Allow spaces after the paren.
                self.attempt_char_code_until_fn(is_not_whitespace)?;
            } else {
                self.tokens[start_token].type_ = TokenType::IncompleteBlockOpen;
                return Ok(());
            }
        }

        let start_name = self.tokens[start_token].parts[0].clone();
        if start_name == "default never" && self.attempt_char_code(';')? {
            self.begin_token(TokenType::BlockOpenEnd, None);
            self.end_token(Vec::new(), None)?;
            self.begin_token(TokenType::BlockClose, None);
            self.end_token(Vec::new(), None)?;
            return Ok(());
        }

        if self.attempt_char_code('{')? {
            self.begin_token(TokenType::BlockOpenEnd, None);
            self.end_token(Vec::new(), None)?;
        } else if self.is_block_start()? && (start_name == "case" || start_name == "default") {
            // We only allow @case statements to be consecutive without a block in between.
            self.begin_token(TokenType::BlockOpenEnd, None);
            self.end_token(Vec::new(), None)?;
            self.begin_token(TokenType::BlockClose, None);
            self.end_token(Vec::new(), None)?;
        } else {
            self.tokens[start_token].type_ = TokenType::IncompleteBlockOpen;
        }
        Ok(())
    }

    fn consume_block_end(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        self.begin_token(TokenType::BlockClose, Some(start));
        self.end_token(Vec::new(), None)?;
        Ok(())
    }

    fn consume_block_parameters(&mut self) -> LexResult<'a, ()> {
        // Trim the whitespace until the first parameter.
        self.attempt_char_code_until_fn(is_block_parameter_char)?;

        while self.cursor.peek() != ')' && self.cursor.peek() != chars::EOF {
            self.begin_token(TokenType::BlockParameter, None);
            let start = self.cursor;
            let mut in_quote: Option<char> = None;
            let mut open_parens = 0usize;

            // Consume the parameter until the next semicolon or brace.
            // Note that we skip over semicolons/braces inside of strings.
            while (self.cursor.peek() != ';' && self.cursor.peek() != chars::EOF)
                || in_quote.is_some()
            {
                let ch = self.cursor.peek();

                // Skip to the next character if it was escaped.
                if ch == '\\' {
                    self.cursor.advance()?;
                } else if Some(ch) == in_quote {
                    in_quote = None;
                } else if in_quote.is_none() && chars::is_quote(ch) {
                    in_quote = Some(ch);
                } else if ch == '(' && in_quote.is_none() {
                    open_parens += 1;
                } else if ch == ')' && in_quote.is_none() {
                    if open_parens == 0 {
                        break;
                    } else {
                        open_parens -= 1;
                    }
                }

                self.cursor.advance()?;
            }

            let chars = self.cursor.get_chars(&start);
            self.end_token(vec![chars], None)?;

            // Skip to the next parameter.
            self.attempt_char_code_until_fn(is_block_parameter_char)?;
        }
        Ok(())
    }

    fn consume_let_declaration(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        self.require_str("@let")?;
        self.begin_token(TokenType::LetStart, Some(start));

        // Require at least one white space after the `@let`.
        if chars::is_whitespace(self.cursor.peek()) {
            self.attempt_char_code_until_fn(is_not_whitespace)?;
        } else {
            let chars = self.cursor.get_chars(&start);
            let token = self.end_token(vec![chars], None)?;
            self.tokens[token].type_ = TokenType::IncompleteLet;
            return Ok(());
        }

        let name = self.get_let_declaration_name()?;
        let start_token = self.end_token(vec![name], None)?;

        // Skip over white space before the equals character.
        self.attempt_char_code_until_fn(is_not_whitespace)?;

        // Expect an equals sign.
        if !self.attempt_char_code('=')? {
            self.tokens[start_token].type_ = TokenType::IncompleteLet;
            return Ok(());
        }

        // Skip spaces after the equals.
        self.attempt_char_code_until_fn(|code| {
            is_not_whitespace(code) && !chars::is_new_line(code)
        })?;
        self.consume_let_declaration_value()?;

        // Terminate the `@let` with a semicolon.
        let end_char = self.cursor.peek();
        if end_char == ';' {
            self.begin_token(TokenType::LetEnd, None);
            self.cursor.advance()?;
            self.end_token(Vec::new(), None)?;
        } else {
            self.tokens[start_token].type_ = TokenType::IncompleteLet;
            self.tokens[start_token].source_span = self.cursor.get_span(Some(&start), None);
        }
        Ok(())
    }

    fn get_let_declaration_name(&mut self) -> LexResult<'a, String> {
        let name_cursor = self.cursor;
        let mut allow_digit = false;

        self.attempt_char_code_until_fn(|code| {
            if chars::is_ascii_letter(code)
                || code == '$'
                || code == '_'
                // `@let` names can't start with a digit, but digits are valid anywhere else in
                // the name.
                || (allow_digit && chars::is_digit(code))
            {
                allow_digit = true;
                return false;
            }
            true
        })?;

        Ok(js_trim(&self.cursor.get_chars(&name_cursor)).to_string())
    }

    fn consume_let_declaration_value(&mut self) -> LexResult<'a, ()> {
        let start = self.cursor;
        self.begin_token(TokenType::LetValue, Some(start));
        // `@let` declarations terminate with a semicolon.
        self.attempt_until_ignore_quotes(|ch| ch == ';')?;
        let chars = self.cursor.get_chars(&start);
        self.end_token(vec![chars], None)?;
        Ok(())
    }

    /// Returns whether an ICU token has been created.
    fn tokenize_expansion_form(&mut self) -> LexResult<'a, bool> {
        if self.is_expansion_form_start()? {
            self.consume_expansion_form_start()?;
            return Ok(true);
        }

        if is_expansion_case_start(self.cursor.peek()) && self.is_in_expansion_form() {
            self.consume_expansion_case_start()?;
            return Ok(true);
        }

        if self.cursor.peek() == '}' {
            if self.is_in_expansion_case() {
                self.consume_expansion_case_end()?;
                return Ok(true);
            }

            if self.is_in_expansion_form() {
                self.consume_expansion_form_end()?;
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn begin_token(&mut self, type_: TokenType, start: Option<CharacterCursor<'a>>) {
        self.current_token_start = Some(start.unwrap_or(self.cursor));
        self.current_token_type = Some(type_);
    }

    /// Ends the current token, returning its index in `self.tokens`.
    fn end_token(
        &mut self,
        parts: Vec<String>,
        end: Option<CharacterCursor<'a>>,
    ) -> LexResult<'a, usize> {
        let Some(current_token_start) = self.current_token_start else {
            return Err(LexError::parse(ParseError::new(
                self.cursor.get_span(end.as_ref(), None),
                "Programming error - attempted to end a token when there was no start to the token",
            )));
        };
        let Some(current_token_type) = self.current_token_type else {
            return Err(LexError::parse(ParseError::new(
                self.cursor.get_span(Some(&current_token_start), None),
                "Programming error - attempted to end a token which has no token type",
            )));
        };
        let source_span = end.unwrap_or(self.cursor).get_span(
            Some(&current_token_start),
            self.leading_trivia_code_points.as_deref(),
        );
        self.tokens
            .push(Token::new(current_token_type, parts, source_span));
        self.current_token_start = None;
        self.current_token_type = None;
        Ok(self.tokens.len() - 1)
    }

    fn create_error(&mut self, msg: impl Into<String>, span: ParseSourceSpan) -> LexError<'a> {
        let mut msg = msg.into();
        if self.is_in_expansion_form() {
            msg.push_str(
                " (Do you have an unescaped \"{\" in your template? Use \"{{ '{' }}\") to escape it.)",
            );
        }
        let error = ParseError::new(span, msg);
        self.current_token_start = None;
        self.current_token_type = None;
        LexError::parse(error)
    }

    fn handle_error(&mut self, e: LexError<'a>) {
        let error = match e {
            LexError::Cursor(e) => {
                let span = self.cursor.get_span(Some(&e.cursor), None);
                match self.create_error(e.msg, span) {
                    LexError::Parse(error) => error,
                    LexError::Cursor(_) => unreachable!("create_error returns a ParseError"),
                }
            }
            LexError::Parse(error) => error,
        };
        self.errors.push(*error);
    }

    fn attempt_char_code(&mut self, char_code: char) -> LexResult<'a, bool> {
        if self.cursor.peek() == char_code {
            self.cursor.advance()?;
            return Ok(true);
        }
        Ok(false)
    }

    fn attempt_char_code_case_insensitive(&mut self, char_code: char) -> LexResult<'a, bool> {
        if compare_char_code_case_insensitive(self.cursor.peek(), char_code) {
            self.cursor.advance()?;
            return Ok(true);
        }
        Ok(false)
    }

    fn require_char_code(&mut self, char_code: char) -> LexResult<'a, ()> {
        let location = self.cursor;
        if !self.attempt_char_code(char_code)? {
            let span = self.cursor.get_span(Some(&location), None);
            return Err(self.create_error(unexpected_character_error_msg(self.cursor.peek()), span));
        }
        Ok(())
    }

    fn attempt_str(&mut self, chars: &str) -> LexResult<'a, bool> {
        let len = chars.len();
        if self.cursor.chars_left() < len {
            return Ok(false);
        }
        let initial_position = self.cursor;
        for ch in chars.chars() {
            if !self.attempt_char_code(ch)? {
                // If attempting to parse the string fails, we want to reset the parser
                // to where it was before the attempt
                self.cursor = initial_position;
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn attempt_str_case_insensitive(&mut self, chars: &str) -> LexResult<'a, bool> {
        for ch in chars.chars() {
            if !self.attempt_char_code_case_insensitive(ch)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn require_str(&mut self, chars: &str) -> LexResult<'a, ()> {
        let location = self.cursor;
        if !self.attempt_str(chars)? {
            let span = self.cursor.get_span(Some(&location), None);
            return Err(self.create_error(unexpected_character_error_msg(self.cursor.peek()), span));
        }
        Ok(())
    }

    fn attempt_char_code_until_fn(
        &mut self,
        mut predicate: impl FnMut(char) -> bool,
    ) -> LexResult<'a, ()> {
        while !predicate(self.cursor.peek()) {
            self.cursor.advance()?;
        }
        Ok(())
    }

    fn require_char_code_until_fn(
        &mut self,
        predicate: impl FnMut(char) -> bool,
        len: usize,
    ) -> LexResult<'a, ()> {
        let start = self.cursor;
        self.attempt_char_code_until_fn(predicate)?;
        if self.cursor.diff(&start) < len as isize {
            let span = self.cursor.get_span(Some(&start), None);
            return Err(self.create_error(unexpected_character_error_msg(self.cursor.peek()), span));
        }
        Ok(())
    }

    fn attempt_until_char(&mut self, ch: char) -> LexResult<'a, ()> {
        while self.cursor.peek() != ch {
            self.cursor.advance()?;
        }
        Ok(())
    }

    fn attempt_until_ignore_quotes(
        &mut self,
        predicate: impl Fn(char) -> bool,
    ) -> LexResult<'a, ()> {
        while self.cursor.peek() != chars::EOF {
            let ch = self.cursor.peek();

            if predicate(ch) {
                break;
            }

            if chars::is_quote(ch) {
                self.cursor.advance()?;
                // `_attemptCharCodeUntilFn` whose predicate skips over escaped characters.
                loop {
                    let inner = self.cursor.peek();
                    if inner == '\\' {
                        self.cursor.advance()?;
                    } else if inner == ch {
                        break;
                    }
                    self.cursor.advance()?;
                }
            }

            self.cursor.advance()?;
        }
        Ok(())
    }

    fn read_char(&mut self) -> LexResult<'a, char> {
        // Don't rely upon reading directly from `_input` as the actual char value
        // may have been generated from an escape sequence.
        let ch = self.cursor.peek();
        self.cursor.advance()?;
        Ok(ch)
    }

    fn peek_str(&self, chars: &str) -> LexResult<'a, bool> {
        let len = chars.len();
        if self.cursor.chars_left() < len {
            return Ok(false);
        }
        let mut cursor = self.cursor;
        for ch in chars.chars() {
            if cursor.peek() != ch {
                return Ok(false);
            }
            cursor.advance()?;
        }
        Ok(true)
    }

    fn is_block_start(&self) -> LexResult<'a, bool> {
        if self.cursor.peek() != '@' {
            return Ok(false);
        }
        for block_name in SUPPORTED_BLOCKS {
            if self.peek_str(block_name)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn is_let_start(&self) -> LexResult<'a, bool> {
        Ok(self.cursor.peek() == '@' && self.peek_str("@let")?)
    }

    fn consume_entity(&mut self, text_token_type: TokenType) -> LexResult<'a, ()> {
        self.begin_token(TokenType::EncodedEntity, None);
        let start = self.cursor;
        self.cursor.advance()?;
        if self.attempt_char_code('#')? {
            let is_hex = self.attempt_char_code('x')? || self.attempt_char_code('X')?;
            let code_start = self.cursor;
            self.attempt_char_code_until_fn(is_digit_entity_end)?;
            if self.cursor.peek() != ';' {
                // Advance cursor to include the peeked character in the string provided to the
                // error message.
                self.cursor.advance()?;
                let entity_type = if is_hex {
                    CharacterReferenceType::Hex
                } else {
                    CharacterReferenceType::Dec
                };
                let msg = unparsable_entity_error_msg(entity_type, &self.cursor.get_chars(&start));
                let span = self.cursor.get_span(None, None);
                return Err(self.create_error(msg, span));
            }
            let str_num = self.cursor.get_chars(&code_start);
            self.cursor.advance()?;
            // `String.fromCodePoint(parseInt(strNum, isHex ? 16 : 10))`, which throws for `NaN`
            // and for code points beyond U+10FFFF.
            let code_point = parse_int(&str_num, if is_hex { 16 } else { 10 })
                .and_then(|c| u32::try_from(c).ok())
                .filter(|&c| c <= 0x10FFFF);
            match code_point {
                Some(code) => {
                    let ch = if (0xD800..=0xDBFF).contains(&code) {
                        if let Some(lo) = self.try_consume_low_surrogate_entity() {
                            combine_surrogates(code, lo)
                        } else {
                            char::REPLACEMENT_CHARACTER
                        }
                    } else {
                        char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
                    };
                    let encoded = self.cursor.get_chars(&start);
                    self.end_token(vec![ch.to_string(), encoded], None)?;
                }
                None => {
                    let msg = unknown_entity_error_msg(&self.cursor.get_chars(&start));
                    let span = self.cursor.get_span(None, None);
                    return Err(self.create_error(msg, span));
                }
            }
        } else {
            let name_start = self.cursor;
            self.attempt_char_code_until_fn(is_named_entity_end)?;
            if self.cursor.peek() != ';' {
                // No semicolon was found so abort the encoded entity token that was in progress,
                // and treat this as a text token
                self.begin_token(text_token_type, Some(start));
                self.cursor = name_start;
                self.end_token(vec!["&".to_string()], None)?;
            } else {
                let name = self.cursor.get_chars(&name_start);
                self.cursor.advance()?;
                match named_entity(&name) {
                    Some(ch) if !ch.is_empty() => {
                        self.end_token(vec![ch.to_string(), format!("&{name};")], None)?;
                    }
                    _ => {
                        let span = self.cursor.get_span(Some(&start), None);
                        return Err(self.create_error(unknown_entity_error_msg(&name), span));
                    }
                }
            }
        }
        Ok(())
    }

    /// Peeks whether the text immediately following a high-surrogate numeric entity is another
    /// numeric entity decoding to a low surrogate (`0xDC00..=0xDFFF`). Consumes it on success and
    /// restores `self.cursor` on failure.
    fn try_consume_low_surrogate_entity(&mut self) -> Option<u32> {
        let saved = self.cursor;
        let res = (|| -> Option<u32> {
            if self.cursor.peek() != '&' {
                return None;
            }
            self.cursor.advance().ok()?;
            if !self.attempt_char_code('#').ok()? {
                return None;
            }
            let is_hex = self.attempt_char_code('x').ok()? || self.attempt_char_code('X').ok()?;
            let code_start = self.cursor;
            self.attempt_char_code_until_fn(is_digit_entity_end).ok()?;
            if self.cursor.peek() != ';' {
                return None;
            }
            let str_num = self.cursor.get_chars(&code_start);
            let lo = parse_int(&str_num, if is_hex { 16 } else { 10 })
                .and_then(|c| u32::try_from(c).ok())?;
            if !(0xDC00..=0xDFFF).contains(&lo) {
                return None;
            }
            self.cursor.advance().ok()?;
            Some(lo)
        })();
        if res.is_none() {
            self.cursor = saved;
        }
        res
    }

    fn consume_raw_text(
        &mut self,
        consume_entities: bool,
        end_marker_predicate: RawTextEnd<'_>,
    ) -> LexResult<'a, ()> {
        self.begin_token(
            if consume_entities {
                TokenType::EscapableRawText
            } else {
                TokenType::RawText
            },
            None,
        );
        let mut parts = String::new();
        loop {
            let tag_close_start = self.cursor;
            let found_end_marker = self.raw_text_end_marker(&end_marker_predicate)?;
            self.cursor = tag_close_start;
            if found_end_marker {
                break;
            }
            if consume_entities && self.cursor.peek() == '&' {
                let text = self.process_carriage_returns(std::mem::take(&mut parts));
                self.end_token(vec![text], None)?;
                self.consume_entity(TokenType::EscapableRawText)?;
                self.begin_token(TokenType::EscapableRawText, None);
            } else {
                parts.push(self.read_char()?);
            }
        }
        let text = self.process_carriage_returns(parts);
        self.end_token(vec![text], None)?;
        Ok(())
    }

    fn raw_text_end_marker(&mut self, end_marker: &RawTextEnd<'_>) -> LexResult<'a, bool> {
        match end_marker {
            RawTextEnd::Str(marker) => self.attempt_str(marker),
            RawTextEnd::TagClose(tag_name) => {
                if !self.attempt_char_code('<')? {
                    return Ok(false);
                }
                if !self.attempt_char_code('/')? {
                    return Ok(false);
                }
                self.attempt_char_code_until_fn(is_not_whitespace)?;
                if !self.attempt_str_case_insensitive(tag_name)? {
                    return Ok(false);
                }
                self.attempt_char_code_until_fn(is_not_whitespace)?;
                self.attempt_char_code('>')
            }
        }
    }

    fn consume_comment(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        self.begin_token(TokenType::CommentStart, Some(start));
        self.require_char_code('-')?;
        self.end_token(Vec::new(), None)?;
        self.consume_raw_text(false, RawTextEnd::Str("-->"))?;
        self.begin_token(TokenType::CommentEnd, None);
        self.require_str("-->")?;
        self.end_token(Vec::new(), None)?;
        Ok(())
    }

    fn consume_cdata(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        self.begin_token(TokenType::CdataStart, Some(start));
        self.require_str("CDATA[")?;
        self.end_token(Vec::new(), None)?;
        self.consume_raw_text(false, RawTextEnd::Str("]]>"))?;
        self.begin_token(TokenType::CdataEnd, None);
        self.require_str("]]>")?;
        self.end_token(Vec::new(), None)?;
        Ok(())
    }

    fn consume_doc_type(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        self.begin_token(TokenType::DocType, Some(start));
        let content_start = self.cursor;
        self.attempt_until_char('>')?;
        let content = self.cursor.get_chars(&content_start);
        self.cursor.advance()?;
        self.end_token(vec![content], None)?;
        Ok(())
    }

    fn consume_processing_instruction(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        self.begin_token(TokenType::ProcessingInstruction, Some(start));
        let content_start = self.cursor;
        self.attempt_until_ignore_quotes(|ch| ch == '?' || ch == '>')?;
        let end_char = self.cursor.peek();
        let content = self.cursor.get_chars(&content_start);
        self.cursor.advance()?;

        if end_char == '?' {
            self.require_char_code('>')?;
        }

        self.end_token(vec![content], None)?;
        Ok(())
    }

    fn consume_prefix_and_name(
        &mut self,
        end_predicate: impl FnMut(char) -> bool,
    ) -> LexResult<'a, Vec<String>> {
        let name_or_prefix_start = self.cursor;
        let mut prefix = String::new();
        while self.cursor.peek() != ':' && !is_prefix_end(self.cursor.peek()) {
            self.cursor.advance()?;
        }
        let name_start = if self.cursor.peek() == ':' && self.cursor.diff(&name_or_prefix_start) > 0
        {
            prefix = self.cursor.get_chars(&name_or_prefix_start);
            self.cursor.advance()?;
            self.cursor
        } else {
            name_or_prefix_start
        };
        self.require_char_code_until_fn(end_predicate, if prefix.is_empty() { 0 } else { 1 })?;
        let name = self.cursor.get_chars(&name_start);
        Ok(vec![prefix, name])
    }

    fn consume_single_line_comment(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        let content_start = self.cursor;
        self.attempt_char_code_until_fn(|code| chars::is_new_line(code) || code == chars::EOF)?;

        let span_end = self.cursor;
        let content = span_end.get_chars(&content_start);

        self.begin_token(TokenType::InElementComment, Some(start));
        self.end_token(vec![content, "single".to_string()], Some(span_end))?;

        self.attempt_char_code_until_fn(is_not_whitespace)?;
        Ok(())
    }

    fn consume_multi_line_comment(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        let content_start = self.cursor;
        loop {
            let code = self.cursor.peek();
            if code == chars::EOF {
                break;
            }
            if code == '*' {
                let mut next = self.cursor;
                next.advance()?;
                if next.peek() == '/' {
                    break;
                }
            }
            self.cursor.advance()?;
        }

        let content_end = self.cursor;
        let content = content_end.get_chars(&content_start);

        let mut span_end = content_end;
        if self.attempt_str("*/")? {
            span_end = self.cursor;
            self.attempt_char_code_until_fn(is_not_whitespace)?;
        }

        self.begin_token(TokenType::InElementComment, Some(start));
        self.end_token(vec![content, "multi".to_string()], Some(span_end))?;
        Ok(())
    }

    fn consume_tag_open(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        let mut open_token: Option<usize> = None;
        let (tag_name, prefix, closing_tag_name) =
            match self.consume_tag_open_start_and_attributes(start, &mut open_token) {
                Ok(names) => names,
                Err(LexError::Parse(_)) => {
                    if let Some(open_token) = open_token {
                        // We errored before we could close the opening tag, so it is incomplete.
                        let token = &mut self.tokens[open_token];
                        token.type_ = if token.type_ == TokenType::ComponentOpenStart {
                            TokenType::IncompleteComponentOpen
                        } else {
                            TokenType::IncompleteTagOpen
                        };
                    } else {
                        // When the start tag is invalid, assume we want a "<" as text.
                        // Back to back text tokens are merged at the end.
                        self.begin_token(TokenType::Text, Some(start));
                        self.end_token(vec!["<".to_string()], None)?;
                    }
                    return Ok(());
                }
                Err(e) => return Err(e),
            };

        let content_token_type =
            (self.get_tag_definition)(&tag_name).get_content_type(Some(&prefix));

        let open_token = open_token.expect("the open token was consumed");
        if content_token_type == TagContentType::RawText {
            self.consume_raw_text_with_tag_close(open_token, &closing_tag_name, false)?;
        } else if content_token_type == TagContentType::EscapableRawText {
            self.consume_raw_text_with_tag_close(open_token, &closing_tag_name, true)?;
        }
        Ok(())
    }

    /// The body of upstream `_consumeTagOpen`'s `try` block: returns the tag name, prefix and
    /// closing tag name.
    fn consume_tag_open_start_and_attributes(
        &mut self,
        start: CharacterCursor<'a>,
        open_token: &mut Option<usize>,
    ) -> LexResult<'a, (String, String, String)> {
        let tag_name: String;
        let prefix: String;
        let mut closing_tag_name: String;
        if self.selectorless_enabled && is_selectorless_name_start(self.cursor.peek()) {
            let token = self.consume_component_open_start(start)?;
            *open_token = Some(token);
            let parts = &self.tokens[token].parts;
            closing_tag_name = parts[0].clone();
            prefix = parts[1].clone();
            tag_name = parts[2].clone();
            if !prefix.is_empty() {
                closing_tag_name.push(':');
                closing_tag_name.push_str(&prefix);
            }
            if !tag_name.is_empty() {
                closing_tag_name.push(':');
                closing_tag_name.push_str(&tag_name);
            }
            self.attempt_char_code_until_fn(is_not_whitespace)?;
        } else {
            if !chars::is_ascii_letter(self.cursor.peek()) {
                let span = self.cursor.get_span(Some(&start), None);
                return Err(
                    self.create_error(unexpected_character_error_msg(self.cursor.peek()), span)
                );
            }

            let token = self.consume_tag_open_start(start)?;
            *open_token = Some(token);
            prefix = self.tokens[token].parts[0].clone();
            tag_name = self.tokens[token].parts[1].clone();
            closing_tag_name = tag_name.clone();
            self.attempt_char_code_until_fn(is_not_whitespace)?;
        }

        loop {
            let comment_start = self.cursor;
            if self.attempt_str("//")? {
                self.consume_single_line_comment(comment_start)?;
                continue;
            }

            if self.attempt_str("/*")? {
                self.consume_multi_line_comment(comment_start)?;
                continue;
            }

            if is_attribute_terminator(self.cursor.peek()) {
                break;
            }

            if self.selectorless_enabled && self.cursor.peek() == '@' {
                let start = self.cursor;
                let mut name_start = start;
                name_start.advance()?;

                if is_selectorless_name_start(name_start.peek()) {
                    self.consume_directive(start, name_start)?;
                }
            } else {
                self.consume_attribute()?;
            }
        }

        let open_token_type = self.tokens[open_token.expect("the open token was consumed")].type_;
        if open_token_type == TokenType::ComponentOpenStart {
            self.consume_component_open_end()?;
        } else {
            self.consume_tag_open_end()?;
        }
        Ok((tag_name, prefix, closing_tag_name))
    }

    fn consume_raw_text_with_tag_close(
        &mut self,
        open_token: usize,
        tag_name: &str,
        consume_entities: bool,
    ) -> LexResult<'a, ()> {
        self.consume_raw_text(consume_entities, RawTextEnd::TagClose(tag_name))?;
        let open_token = &self.tokens[open_token];
        let close_type = if open_token.type_ == TokenType::ComponentOpenStart {
            TokenType::ComponentClose
        } else {
            TokenType::TagClose
        };
        let parts = open_token.parts.clone();
        self.begin_token(close_type, None);
        self.require_char_code_until_fn(|code| code == '>', 3)?;
        self.cursor.advance()?; // Consume the `>`
        self.end_token(parts, None)?;
        Ok(())
    }

    fn consume_tag_open_start(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, usize> {
        self.begin_token(TokenType::TagOpenStart, Some(start));
        let parts = self.consume_prefix_and_name(is_name_end)?;
        self.end_token(parts, None)
    }

    fn consume_component_open_start(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, usize> {
        self.begin_token(TokenType::ComponentOpenStart, Some(start));
        let parts = self.consume_component_name()?;
        self.end_token(parts, None)
    }

    fn consume_component_name(&mut self) -> LexResult<'a, Vec<String>> {
        let name_start = self.cursor;
        while is_selectorless_name_char(self.cursor.peek()) {
            self.cursor.advance()?;
        }
        let name = self.cursor.get_chars(&name_start);
        let mut prefix = String::new();
        let mut tag_name = String::new();
        if self.cursor.peek() == ':' {
            self.cursor.advance()?;
            let mut prefix_and_name = self.consume_prefix_and_name(is_name_end)?;
            tag_name = prefix_and_name.pop().unwrap_or_default();
            prefix = prefix_and_name.pop().unwrap_or_default();
        }
        Ok(vec![name, prefix, tag_name])
    }

    fn consume_attribute(&mut self) -> LexResult<'a, ()> {
        self.consume_attribute_name()?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;
        if self.attempt_char_code('=')? {
            self.attempt_char_code_until_fn(is_not_whitespace)?;
            self.consume_attribute_value()?;
        }
        self.attempt_char_code_until_fn(is_not_whitespace)?;
        Ok(())
    }

    fn consume_attribute_name(&mut self) -> LexResult<'a, ()> {
        let attr_name_start = self.cursor.peek();
        if attr_name_start == '\'' || attr_name_start == '"' {
            let span = self.cursor.get_span(None, None);
            return Err(self.create_error(unexpected_character_error_msg(attr_name_start), span));
        }
        self.begin_token(TokenType::AttrName, None);

        let prefix_and_name = if self.open_directive_count > 0 {
            // If we're parsing attributes inside of directive syntax, we have to terminate the
            // name on the first non-matching closing paren. For example, if we have
            // `@Dir(someAttr)`, `@Dir` and `(` will have already been captured as
            // `DIRECTIVE_NAME` and `DIRECTIVE_OPEN` respectively, but the `)` will get captured
            // as a part of the name for `someAttr` because normally that would be an event
            // binding.
            let mut open_parens = 0usize;
            self.consume_prefix_and_name(|code| {
                if code == '(' {
                    open_parens += 1;
                } else if code == ')' {
                    if open_parens == 0 {
                        return true;
                    }
                    open_parens -= 1;
                }
                is_name_end(code)
            })?
        } else if attr_name_start == '[' {
            let mut open_brackets = 0isize;

            // Be more permissive for which characters are allowed inside square-bracketed
            // attributes, because they usually end up being bound as attribute values. Some
            // third-party packages like Tailwind take advantage of this.
            self.consume_prefix_and_name(|code| {
                if code == '[' {
                    open_brackets += 1;
                } else if code == ']' {
                    open_brackets -= 1;
                }
                // Only check for name-ending characters if the brackets are balanced or
                // mismatched. Also interrupt the matching on new lines.
                if open_brackets <= 0 {
                    is_name_end(code)
                } else {
                    chars::is_new_line(code)
                }
            })?
        } else {
            self.consume_prefix_and_name(is_name_end)?
        };

        self.end_token(prefix_and_name, None)?;
        Ok(())
    }

    fn consume_attribute_value(&mut self) -> LexResult<'a, ()> {
        if self.cursor.peek() == '\'' || self.cursor.peek() == '"' {
            let quote_char = self.cursor.peek();
            self.consume_quote(quote_char)?;
            // In an attribute then end of the attribute value and the premature end to an
            // interpolation are both triggered by the `quoteChar`.
            let end_predicate = EndPredicate::Quote(quote_char);
            self.consume_with_interpolation(
                TokenType::AttrValueText,
                TokenType::AttrValueInterpolation,
                end_predicate,
                end_predicate,
            )?;
            self.consume_quote(quote_char)?;
        } else {
            let end_predicate = EndPredicate::NameEnd;
            self.consume_with_interpolation(
                TokenType::AttrValueText,
                TokenType::AttrValueInterpolation,
                end_predicate,
                end_predicate,
            )?;
        }
        Ok(())
    }

    fn consume_quote(&mut self, quote_char: char) -> LexResult<'a, ()> {
        self.begin_token(TokenType::AttrQuote, None);
        self.require_char_code(quote_char)?;
        self.end_token(vec![quote_char.to_string()], None)?;
        Ok(())
    }

    fn consume_tag_open_end(&mut self) -> LexResult<'a, ()> {
        let token_type = if self.attempt_char_code('/')? {
            TokenType::TagOpenEndVoid
        } else {
            TokenType::TagOpenEnd
        };
        self.begin_token(token_type, None);
        self.require_char_code('>')?;
        self.end_token(Vec::new(), None)?;
        Ok(())
    }

    fn consume_component_open_end(&mut self) -> LexResult<'a, ()> {
        let token_type = if self.attempt_char_code('/')? {
            TokenType::ComponentOpenEndVoid
        } else {
            TokenType::ComponentOpenEnd
        };
        self.begin_token(token_type, None);
        self.require_char_code('>')?;
        self.end_token(Vec::new(), None)?;
        Ok(())
    }

    fn consume_tag_close(&mut self, start: CharacterCursor<'a>) -> LexResult<'a, ()> {
        if self.selectorless_enabled {
            let mut clone = start;
            while clone.peek() != '>' && !is_selectorless_name_start(clone.peek()) {
                clone.advance()?;
            }
            if is_selectorless_name_start(clone.peek()) {
                self.begin_token(TokenType::ComponentClose, Some(start));
                let parts = self.consume_component_name()?;
                self.attempt_char_code_until_fn(is_not_whitespace)?;
                self.require_char_code('>')?;
                self.end_token(parts, None)?;
                return Ok(());
            }
        }

        self.begin_token(TokenType::TagClose, Some(start));
        self.attempt_char_code_until_fn(is_not_whitespace)?;
        let prefix_and_name = self.consume_prefix_and_name(is_name_end)?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;
        self.require_char_code('>')?;
        self.end_token(prefix_and_name, None)?;
        Ok(())
    }

    fn consume_expansion_form_start(&mut self) -> LexResult<'a, ()> {
        self.begin_token(TokenType::ExpansionFormStart, None);
        self.require_char_code('{')?;
        self.end_token(Vec::new(), None)?;

        self.expansion_case_stack
            .push(TokenType::ExpansionFormStart);

        self.begin_token(TokenType::RawText, None);
        let condition = self.read_until(',')?;
        let normalized_condition = self.process_carriage_returns(condition.clone());
        if self.i18n_normalize_line_endings_in_icus {
            // We explicitly want to normalize line endings for this text.
            self.end_token(vec![normalized_condition], None)?;
        } else {
            // We are not normalizing line endings.
            let condition_token = self.end_token(vec![condition.clone()], None)?;
            if normalized_condition != condition {
                self.non_normalized_icu_expressions
                    .push(self.tokens[condition_token].clone());
            }
        }
        self.require_char_code(',')?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;

        self.begin_token(TokenType::RawText, None);
        let type_ = self.read_until(',')?;
        self.end_token(vec![type_], None)?;
        self.require_char_code(',')?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;
        Ok(())
    }

    fn consume_expansion_case_start(&mut self) -> LexResult<'a, ()> {
        self.begin_token(TokenType::ExpansionCaseValue, None);
        let value = js_trim(&self.read_until('{')?).to_string();
        self.end_token(vec![value], None)?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;

        self.begin_token(TokenType::ExpansionCaseExpStart, None);
        self.require_char_code('{')?;
        self.end_token(Vec::new(), None)?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;

        self.expansion_case_stack
            .push(TokenType::ExpansionCaseExpStart);
        Ok(())
    }

    fn consume_expansion_case_end(&mut self) -> LexResult<'a, ()> {
        self.begin_token(TokenType::ExpansionCaseExpEnd, None);
        self.require_char_code('}')?;
        self.end_token(Vec::new(), None)?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;

        self.expansion_case_stack.pop();
        Ok(())
    }

    fn consume_expansion_form_end(&mut self) -> LexResult<'a, ()> {
        self.begin_token(TokenType::ExpansionFormEnd, None);
        self.require_char_code('}')?;
        self.end_token(Vec::new(), None)?;

        self.expansion_case_stack.pop();
        Ok(())
    }

    /// Consume a string that may contain interpolation expressions.
    ///
    /// The first token consumed will be of `text_token_type` and then there will be alternating
    /// `interpolation_token_type` and `text_token_type` tokens until the `end_predicate` returns
    /// true.
    ///
    /// If an interpolation token ends prematurely it will have no end marker in its `parts` array.
    ///
    /// `end_interpolation` returns true if there is a premature end to an interpolation
    /// expression - i.e. before we get to the normal interpolation closing marker.
    fn consume_with_interpolation(
        &mut self,
        text_token_type: TokenType,
        interpolation_token_type: TokenType,
        end_predicate: EndPredicate,
        end_interpolation: EndPredicate,
    ) -> LexResult<'a, ()> {
        self.begin_token(text_token_type, None);
        let mut parts = String::new();

        while !self.check_end_predicate(end_predicate)? {
            let current = self.cursor;
            if self.attempt_str(INTERPOLATION_START)? {
                let text = self.process_carriage_returns(std::mem::take(&mut parts));
                self.end_token(vec![text], Some(current))?;
                self.consume_interpolation(
                    interpolation_token_type,
                    current,
                    Some(end_interpolation),
                )?;
                self.begin_token(text_token_type, None);
            } else if self.cursor.peek() == '&' {
                let text = self.process_carriage_returns(std::mem::take(&mut parts));
                self.end_token(vec![text], None)?;
                self.consume_entity(text_token_type)?;
                self.begin_token(text_token_type, None);
            } else {
                parts.push(self.read_char()?);
            }
        }

        // It is possible that an interpolation was started but not ended inside this text token.
        // Make sure that we reset the state of the lexer correctly.
        self.in_interpolation = false;

        let text = self.process_carriage_returns(parts);
        self.end_token(vec![text], None)?;
        Ok(())
    }

    fn check_end_predicate(&mut self, predicate: EndPredicate) -> LexResult<'a, bool> {
        match predicate {
            EndPredicate::TextEnd => self.is_text_end(),
            EndPredicate::TagStart => self.is_tag_start(),
            EndPredicate::Quote(quote_char) => Ok(self.cursor.peek() == quote_char),
            EndPredicate::NameEnd => Ok(is_name_end(self.cursor.peek())),
        }
    }

    /// Consume a block of text that has been interpreted as an Angular interpolation.
    ///
    /// `interpolation_start` points to the start of this interpolation;
    /// `premature_end_predicate` returns true if the next characters indicate an end to the
    /// interpolation before its normal closing marker.
    fn consume_interpolation(
        &mut self,
        interpolation_token_type: TokenType,
        interpolation_start: CharacterCursor<'a>,
        premature_end_predicate: Option<EndPredicate>,
    ) -> LexResult<'a, ()> {
        let mut parts: Vec<String> = Vec::new();
        self.begin_token(interpolation_token_type, Some(interpolation_start));
        parts.push(INTERPOLATION_START.to_string());

        // Find the end of the interpolation, ignoring content inside quotes.
        let expression_start = self.cursor;
        let mut in_quote: Option<char> = None;
        let mut in_comment = false;
        while self.cursor.peek() != chars::EOF
            && match premature_end_predicate {
                None => true,
                Some(predicate) => !self.check_end_predicate(predicate)?,
            }
        {
            let current = self.cursor;

            if self.is_tag_start()? {
                // We are starting what looks like an HTML element in the middle of this
                // interpolation. Reset the cursor to before the `<` character and end the
                // interpolation token. (This is actually wrong but here for backward
                // compatibility).
                self.cursor = current;
                parts.push(self.get_processed_chars(&expression_start, &current));
                self.end_token(parts, None)?;
                return Ok(());
            }

            if in_quote.is_none() {
                if self.attempt_str(INTERPOLATION_END)? {
                    // We are not in a string, and we hit the end interpolation marker
                    parts.push(self.get_processed_chars(&expression_start, &current));
                    parts.push(INTERPOLATION_END.to_string());
                    self.end_token(parts, None)?;
                    return Ok(());
                } else if self.attempt_str("//")? {
                    // Once we are in a comment we ignore any quotes
                    in_comment = true;
                }
            }

            let ch = self.cursor.peek();
            self.cursor.advance()?;
            if ch == '\\' {
                // Skip the next character because it was escaped.
                self.cursor.advance()?;
            } else if Some(ch) == in_quote {
                // Exiting the current quoted string
                in_quote = None;
            } else if !in_comment && in_quote.is_none() && chars::is_quote(ch) {
                // Entering a new quoted string
                in_quote = Some(ch);
            }
        }

        // We hit EOF without finding a closing interpolation marker
        let cursor = self.cursor;
        parts.push(self.get_processed_chars(&expression_start, &cursor));
        self.end_token(parts, None)?;
        Ok(())
    }

    fn consume_directive(
        &mut self,
        start: CharacterCursor<'a>,
        name_start: CharacterCursor<'a>,
    ) -> LexResult<'a, ()> {
        self.require_char_code('@')?;

        // Skip over the @ since it's not part of the name.
        self.cursor.advance()?;

        // Capture the rest of the name.
        while is_selectorless_name_char(self.cursor.peek()) {
            self.cursor.advance()?;
        }

        // Capture the opening token.
        self.begin_token(TokenType::DirectiveName, Some(start));
        let name = self.cursor.get_chars(&name_start);
        self.end_token(vec![name], None)?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;

        // Optionally there might be attributes bound to the specific directive.
        // Stop parsing if there's no opening character for them.
        if self.cursor.peek() != '(' {
            return Ok(());
        }

        self.open_directive_count += 1;
        self.begin_token(TokenType::DirectiveOpen, None);
        self.cursor.advance()?;
        self.end_token(Vec::new(), None)?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;

        // Capture all the attributes until we hit a closing paren.
        while !is_attribute_terminator(self.cursor.peek()) && self.cursor.peek() != ')' {
            self.consume_attribute()?;
        }

        // Trim any trailing whitespace.
        self.attempt_char_code_until_fn(is_not_whitespace)?;
        self.open_directive_count -= 1;

        if self.cursor.peek() != ')' {
            // Stop parsing, instead of throwing, if we've hit the end of the tag.
            // This can be handled better later when turning the tokens into AST.
            if self.cursor.peek() == '>' || self.cursor.peek() == '/' {
                return Ok(());
            }

            let span = self.cursor.get_span(Some(&start), None);
            return Err(self.create_error(unexpected_character_error_msg(self.cursor.peek()), span));
        }

        // Capture the closing token.
        self.begin_token(TokenType::DirectiveClose, None);
        self.cursor.advance()?;
        self.end_token(Vec::new(), None)?;
        self.attempt_char_code_until_fn(is_not_whitespace)?;
        Ok(())
    }

    fn get_processed_chars(
        &self,
        start: &CharacterCursor<'a>,
        end: &CharacterCursor<'a>,
    ) -> String {
        self.process_carriage_returns(end.get_chars(start))
    }

    fn is_text_end(&mut self) -> LexResult<'a, bool> {
        if self.is_tag_start()? || self.cursor.peek() == chars::EOF {
            return Ok(true);
        }

        if self.tokenize_icu && !self.in_interpolation {
            if self.is_expansion_form_start()? {
                // start of an expansion form
                return Ok(true);
            }

            if self.cursor.peek() == '}' && self.is_in_expansion_case() {
                // end of and expansion case
                return Ok(true);
            }
        }

        if self.tokenize_blocks
            && !self.in_interpolation
            && !self.is_in_expansion()
            && (self.is_block_start()? || self.is_let_start()? || self.cursor.peek() == '}')
        {
            return Ok(true);
        }

        Ok(false)
    }

    /// Returns true if the current cursor is pointing to the start of a tag
    /// (opening/closing/comments/cdata/etc).
    fn is_tag_start(&self) -> LexResult<'a, bool> {
        if self.cursor.peek() == '<' {
            // We assume that `<` followed by whitespace is not the start of an HTML element.
            let mut tmp = self.cursor;
            tmp.advance()?;
            // If the next character is alphabetic, ! nor / then it is a tag start
            let code = tmp.peek();
            if code.is_ascii_lowercase()
                || code.is_ascii_uppercase()
                || code == '/'
                || code == '!'
                || code == '?'
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn read_until(&mut self, ch: char) -> LexResult<'a, String> {
        let start = self.cursor;
        self.attempt_until_char(ch)?;
        Ok(self.cursor.get_chars(&start))
    }

    fn is_in_expansion(&self) -> bool {
        self.is_in_expansion_case() || self.is_in_expansion_form()
    }

    fn is_in_expansion_case(&self) -> bool {
        self.expansion_case_stack.last() == Some(&TokenType::ExpansionCaseExpStart)
    }

    fn is_in_expansion_form(&self) -> bool {
        self.expansion_case_stack.last() == Some(&TokenType::ExpansionFormStart)
    }

    fn is_expansion_form_start(&mut self) -> LexResult<'a, bool> {
        if self.cursor.peek() != '{' {
            return Ok(false);
        }
        let start = self.cursor;
        let is_interpolation = self.attempt_str(INTERPOLATION_START)?;
        self.cursor = start;
        Ok(!is_interpolation)
    }
}

fn is_not_whitespace(code: char) -> bool {
    !chars::is_whitespace(code) || code == chars::EOF
}

fn is_name_end(code: char) -> bool {
    chars::is_whitespace(code)
        || code == '>'
        || code == '<'
        || code == '/'
        || code == '\''
        || code == '"'
        || code == '='
        || code == chars::EOF
}

fn is_prefix_end(code: char) -> bool {
    !code.is_ascii_lowercase() && !code.is_ascii_uppercase() && !code.is_ascii_digit()
}

fn is_digit_entity_end(code: char) -> bool {
    code == ';' || code == chars::EOF || !chars::is_ascii_hex_digit(code)
}

fn is_named_entity_end(code: char) -> bool {
    // Named entities may contain digits (e.g. &sup1;, &frac12;, &blk34;).
    code == ';' || code == chars::EOF || !(chars::is_ascii_letter(code) || chars::is_digit(code))
}

fn is_expansion_case_start(peek: char) -> bool {
    peek != '}'
}

fn compare_char_code_case_insensitive(code1: char, code2: char) -> bool {
    to_upper_case_char_code(code1) == to_upper_case_char_code(code2)
}

fn to_upper_case_char_code(code: char) -> char {
    if code.is_ascii_lowercase() {
        code.to_ascii_uppercase()
    } else {
        code
    }
}

fn is_block_name_char(code: char) -> bool {
    chars::is_ascii_letter(code) || chars::is_digit(code) || code == '_'
}

fn is_block_parameter_char(code: char) -> bool {
    code != ';' && is_not_whitespace(code)
}

fn is_selectorless_name_start(code: char) -> bool {
    code == '_' || code.is_ascii_uppercase()
}

fn is_selectorless_name_char(code: char) -> bool {
    chars::is_ascii_letter(code) || chars::is_digit(code) || code == '_'
}

fn is_attribute_terminator(code: char) -> bool {
    code == '/' || code == '>' || code == '<' || code == chars::EOF
}

fn merge_text_tokens(src_tokens: Vec<Token>) -> Vec<Token> {
    let mut dst_tokens: Vec<Token> = Vec::with_capacity(src_tokens.len());
    for token in src_tokens {
        if let Some(last_dst_token) = dst_tokens.last_mut() {
            if (last_dst_token.type_ == TokenType::Text && token.type_ == TokenType::Text)
                || (last_dst_token.type_ == TokenType::AttrValueText
                    && token.type_ == TokenType::AttrValueText)
            {
                last_dst_token.parts[0].push_str(&token.parts[0]);
                last_dst_token.source_span.end = token.source_span.end;
                continue;
            }
        }
        dst_tokens.push(token);
    }
    dst_tokens
}

/// JavaScript's `parseInt(text, radix)`: the value of the longest prefix of `text` made of digits
/// of `radix`, or `None` (`NaN`) if there is none. Saturates instead of losing precision.
pub(crate) fn parse_int(text: &str, radix: u32) -> Option<u64> {
    let digits: Vec<u32> = text.chars().map_while(|c| c.to_digit(radix)).collect();
    if digits.is_empty() {
        return None;
    }
    Some(digits.into_iter().fold(0u64, |value, digit| {
        value
            .saturating_mul(u64::from(radix))
            .saturating_add(u64::from(digit))
    }))
}

pub(crate) fn combine_surrogates(hi: u32, lo: u32) -> char {
    debug_assert!((0xD800..=0xDBFF).contains(&hi));
    debug_assert!((0xDC00..=0xDFFF).contains(&lo));
    char::from_u32(0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)).unwrap()
}

/// JavaScript's `String.fromCodePoint`, which throws (`None`) beyond U+10FFFF. Upstream produces a
/// lone surrogate for a code point in U+D800..U+DFFF, which a Rust string cannot hold; it becomes
/// U+FFFD.
pub(crate) fn from_code_point(code: u64) -> Option<char> {
    let code = u32::try_from(code).ok()?;
    if code > 0x10FFFF {
        return None;
    }
    Some(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER))
}

/// Upstream `CursorState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CursorState {
    peek: char,
    offset: usize,
    line: usize,
    column: usize,
}

/// The `_Tokenizer` uses objects of this type to move through the input text,
/// extracting "parsed characters". These could be more than one actual character
/// if the text contains escape sequences.
///
/// Upstream `CharacterCursor`, implemented by `PlainCharacterCursor` and, when `escaped` is set,
/// by `EscapedCharacterCursor`. Upstream cursors are objects copied by `clone()`; this one is
/// `Copy`.
#[derive(Clone, Copy)]
struct CharacterCursor<'a> {
    file: &'a Arc<ParseSourceFile>,
    input: &'a str,
    end: usize,
    state: CursorState,
    /// `EscapedCharacterCursor.internalState` while it differs from `state` (i.e. while the
    /// cursor is on an escape sequence); upstream otherwise aliases it to `state`.
    internal_state: Option<CursorState>,
    escaped: bool,
}

impl<'a> CharacterCursor<'a> {
    fn new(file: &'a Arc<ParseSourceFile>, range: LexerRange, escaped: bool) -> Self {
        Self {
            file,
            input: &file.content,
            end: range.end_pos,
            state: CursorState {
                peek: chars::EOF,
                offset: range.start_pos,
                line: range.start_line,
                column: range.start_col,
            },
            internal_state: None,
            escaped,
        }
    }

    /// Initialize the cursor.
    fn init(&mut self) -> LexResult<'a, ()> {
        self.state.peek = self.peek_at(self.state.offset);
        if self.escaped {
            self.process_escape_sequence()?;
        }
        Ok(())
    }

    /// The parsed character at the current cursor position.
    fn peek(&self) -> char {
        self.state.peek
    }

    /// The number of characters left before the end of the cursor.
    fn chars_left(&self) -> usize {
        self.end.saturating_sub(self.state.offset)
    }

    /// The number of characters between `this` cursor and `other` cursor.
    fn diff(&self, other: &Self) -> isize {
        self.state.offset as isize - other.state.offset as isize
    }

    /// Advance the cursor by one parsed character.
    fn advance(&mut self) -> LexResult<'a, ()> {
        if self.escaped {
            if let Some(internal_state) = self.internal_state.take() {
                self.state = internal_state;
            }
            self.advance_state()?;
            self.process_escape_sequence()
        } else {
            self.advance_state()
        }
    }

    /// Get a span from the marked start point to the current point.
    fn get_span(
        &self,
        start: Option<&Self>,
        leading_trivia_code_points: Option<&[char]>,
    ) -> ParseSourceSpan {
        let full_start = *start.unwrap_or(self);
        let mut start = full_start;
        let mut skipped_trivia = false;
        if let Some(leading_trivia_code_points) = leading_trivia_code_points {
            while self.diff(&start) > 0 && leading_trivia_code_points.contains(&start.peek()) {
                if start.advance().is_err() {
                    break;
                }
                skipped_trivia = true;
            }
        }
        let start_location = self.location_from_cursor(&start);
        let end_location = self.location_from_cursor(self);
        let full_start_location = if skipped_trivia {
            self.location_from_cursor(&full_start)
        } else {
            start_location.clone()
        };
        ParseSourceSpan::with_full_start(start_location, end_location, full_start_location, None)
    }

    /// Get the parsed characters from the marked start point to the current point.
    fn get_chars(&self, start: &Self) -> String {
        if self.escaped {
            let mut cursor = *start;
            let mut chars = String::new();
            while cursor.internal_offset() < self.internal_offset() {
                chars.push(cursor.peek());
                if cursor.advance().is_err() {
                    break;
                }
            }
            return chars;
        }
        // `String.prototype.substring` swaps its arguments when the start is after the end.
        let (from, to) = if start.state.offset <= self.state.offset {
            (start.state.offset, self.state.offset)
        } else {
            (self.state.offset, start.state.offset)
        };
        self.input.get(from..to).unwrap_or_default().to_string()
    }

    fn internal_offset(&self) -> usize {
        self.internal_state.unwrap_or(self.state).offset
    }

    fn peek_at(&self, offset: usize) -> char {
        if offset >= self.end {
            chars::EOF
        } else {
            self.input[offset..].chars().next().unwrap_or(chars::EOF)
        }
    }

    /// Upstream `advanceState(this.state)`.
    fn advance_state(&mut self) -> LexResult<'a, ()> {
        let mut state = self.state;
        let result = self.advance_given_state(&mut state);
        self.state = state;
        result
    }

    /// Upstream `advanceState(this.internalState)` (escaped cursors only).
    fn advance_internal_state(&mut self) -> LexResult<'a, ()> {
        let mut state = self.internal_state.unwrap_or(self.state);
        let result = self.advance_given_state(&mut state);
        if result.is_err() {
            // Upstream sets `this.state = state` before throwing.
            self.state = state;
            self.internal_state = None;
        } else {
            self.internal_state = Some(state);
        }
        result
    }

    fn advance_given_state(&self, state: &mut CursorState) -> LexResult<'a, ()> {
        if state.offset >= self.end {
            let mut cursor = *self;
            cursor.state = *state;
            cursor.internal_state = None;
            return Err(LexError::cursor("Unexpected character \"EOF\"", cursor));
        }
        let current_char = self.input[state.offset..]
            .chars()
            .next()
            .unwrap_or(chars::EOF);
        if current_char == '\n' {
            state.line += 1;
            state.column = 0;
        } else if !chars::is_new_line(current_char) {
            state.column += current_char.len_utf16();
        }
        state.offset += current_char.len_utf8().max(1);
        state.peek = self.peek_at(state.offset);
        Ok(())
    }

    fn location_from_cursor(&self, cursor: &Self) -> ParseLocation {
        ParseLocation::new(
            self.file.clone(),
            cursor.state.offset,
            cursor.state.line,
            cursor.state.column,
        )
    }

    fn internal_peek(&self) -> char {
        self.internal_state.unwrap_or(self.state).peek
    }

    /// Process the escape sequence that starts at the current position in the text.
    ///
    /// This method is called to ensure that `peek` has the unescaped value of escape sequences.
    fn process_escape_sequence(&mut self) -> LexResult<'a, ()> {
        if self.internal_peek() != '\\' {
            return Ok(());
        }
        // We have hit an escape sequence so we need the internal state to become independent
        // of the external state.
        self.internal_state = Some(self.state);

        // Move past the backslash
        self.advance_internal_state()?;

        let peek = self.internal_peek();
        // First check for standard control char sequences
        if peek == 'n' {
            self.state.peek = '\n';
        } else if peek == 'r' {
            self.state.peek = '\r';
        } else if peek == 'v' {
            self.state.peek = chars::VTAB;
        } else if peek == 't' {
            self.state.peek = '\t';
        } else if peek == 'b' {
            self.state.peek = chars::BSPACE;
        } else if peek == 'f' {
            self.state.peek = chars::FF;
        }
        // Now consider more complex sequences
        else if peek == 'u' {
            // Unicode code-point sequence
            self.advance_internal_state()?; // advance past the `u` char
            if self.internal_peek() == '{' {
                // Variable length Unicode, e.g. `\x{123}`
                self.advance_internal_state()?; // advance past the `{` char
                                                // Advance past the variable number of hex digits until we hit a `}` char
                let digit_start = *self;
                let mut length = 0;
                while self.internal_peek() != '}' {
                    self.advance_internal_state()?;
                    length += 1;
                }
                self.state.peek = self.decode_hex_digits(digit_start, length)?;
            } else {
                // Fixed length Unicode, e.g. `\u1234`
                let digit_start = *self;
                self.advance_internal_state()?;
                self.advance_internal_state()?;
                self.advance_internal_state()?;
                let hi = self.decode_hex_code_point(digit_start, 4)?;
                if (0xD800..=0xDBFF).contains(&hi) {
                    if let Some(lo) = self
                        .input
                        .get(self.internal_offset() + 1..self.end)
                        .and_then(|rest| rest.strip_prefix("\\u"))
                        .filter(|rest| {
                            rest.len() >= 4
                                && rest.as_bytes()[..4]
                                    .iter()
                                    .all(u8::is_ascii_hexdigit)
                        })
                        .and_then(|rest| u32::from_str_radix(&rest[..4], 16).ok())
                        .filter(|&lo| (0xDC00..=0xDFFF).contains(&lo))
                    {
                        for _ in 0..6 {
                            self.advance_internal_state()?;
                        }
                        self.state.peek = combine_surrogates(hi as u32, lo);
                    } else {
                        self.state.peek = char::REPLACEMENT_CHARACTER;
                    }
                } else {
                    self.state.peek = from_code_point(hi).unwrap_or(char::REPLACEMENT_CHARACTER);
                }
            }
        } else if peek == 'x' {
            // Hex char code, e.g. `\x2F`
            self.advance_internal_state()?; // advance past the `x` char
            let digit_start = *self;
            self.advance_internal_state()?;
            self.state.peek = self.decode_hex_digits(digit_start, 2)?;
        } else if chars::is_octal_digit(peek) {
            // Octal char code, e.g. `\012`,
            let mut octal = String::new();
            let mut length = 0;
            let mut previous = *self;
            while chars::is_octal_digit(self.internal_peek()) && length < 3 {
                previous = *self;
                octal.push(self.internal_peek());
                self.advance_internal_state()?;
                length += 1;
            }
            self.state.peek = parse_int(&octal, 8)
                .and_then(from_code_point)
                .unwrap_or(char::REPLACEMENT_CHARACTER);
            // Backup one char
            self.internal_state = previous.internal_state;
        } else if chars::is_new_line(peek) {
            // Line continuation `\` followed by a new line
            self.advance_internal_state()?; // advance over the newline
            self.state = self.internal_state.take().unwrap_or(self.state);
        } else {
            // If none of the `if` blocks were executed then we just have an escaped normal
            // character. In that case we just, effectively, skip the backslash from the
            // character.
            self.state.peek = peek;
        }
        Ok(())
    }

    fn decode_hex_code_point(&self, start: Self, length: usize) -> LexResult<'a, u64> {
        let offset = start.internal_offset();
        let hex = self
            .input
            .get(offset..(offset + length).min(self.input.len()))
            .unwrap_or_default();
        match parse_int(hex, 16) {
            Some(char_code) => Ok(char_code),
            None => {
                let mut start = start;
                start.state = start.internal_state.unwrap_or(start.state);
                start.internal_state = None;
                Err(LexError::cursor(
                    "Invalid hexadecimal escape sequence",
                    start,
                ))
            }
        }
    }

    fn decode_hex_digits(&self, start: Self, length: usize) -> LexResult<'a, char> {
        let char_code = self.decode_hex_code_point(start, length)?;
        Ok(from_code_point(char_code).unwrap_or(char::REPLACEMENT_CHARACTER))
    }
}
