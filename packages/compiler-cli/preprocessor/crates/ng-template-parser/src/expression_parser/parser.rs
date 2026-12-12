//! Parser for Angular template expressions.
//!
//! Port of `@angular/compiler/src/expression_parser/parser.ts`: the public [`Parser`] and the
//! recursive descent `_ParseAST` ([`ParseAst`]), including its error recording and recovery.
//! Positions are UTF-8 byte offsets (upstream: UTF-16 code unit indices).

use crate::expression_parser::ast::*;
use crate::expression_parser::lexer::{Lexer, StringTokenKind, Token, TokenType};
use crate::parse_util::{ParseError, ParseSourceSpan};

/// Upstream `InterpolationPiece`.
#[derive(Debug, Clone, PartialEq)]
pub struct InterpolationPiece {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// Upstream `SplitInterpolation`.
#[derive(Debug, Clone, PartialEq)]
pub struct SplitInterpolation {
    pub strings: Vec<InterpolationPiece>,
    pub expressions: Vec<InterpolationPiece>,
    pub offsets: Vec<usize>,
}

/// Upstream `TemplateBindingParseResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateBindingParseResult {
    pub template_bindings: Vec<TemplateBinding>,
    pub warnings: Vec<String>,
    pub errors: Vec<ParseError>,
}

/// Upstream `ParseFlags`, a bitmask of parse modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseFlags(u8);

impl ParseFlags {
    pub const NONE: ParseFlags = ParseFlags(0);
    /// Whether an output binding is being parsed.
    pub const ACTION: ParseFlags = ParseFlags(1);

    fn contains(self, other: ParseFlags) -> bool {
        self.0 & other.0 != 0
    }
}

/// The view of an `InterpolatedAttributeToken`/`InterpolatedTextToken` of the HTML lexer the
/// expression parser needs: whether it is an `ENCODED_ENTITY`, its parts and its span.
pub trait InterpolatedToken {
    fn is_encoded_entity(&self) -> bool;
    fn parts(&self) -> &[String];
    fn source_span(&self) -> &ParseSourceSpan;
}

/// The token type to name for a `null` list of interpolated tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoInterpolatedTokens {}

impl InterpolatedToken for NoInterpolatedTokens {
    fn is_encoded_entity(&self) -> bool {
        match *self {}
    }
    fn parts(&self) -> &[String] {
        match *self {}
    }
    fn source_span(&self) -> &ParseSourceSpan {
        match *self {}
    }
}

/// Upstream `getLocation`.
fn get_location(span: &ParseSourceSpan) -> String {
    let location = span.start.to_string();
    if location.is_empty() {
        "(unknown)".to_string()
    } else {
        location
    }
}

/// Upstream `Parser`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Parser {
    lexer: Lexer,
    supports_direct_pipe_references: bool,
}

impl Parser {
    pub fn new(lexer: Lexer) -> Self {
        Self {
            lexer,
            supports_direct_pipe_references: false,
        }
    }

    pub fn with_direct_pipe_references(
        lexer: Lexer,
        supports_direct_pipe_references: bool,
    ) -> Self {
        Self {
            lexer,
            supports_direct_pipe_references,
        }
    }

    pub fn parse_action(
        &self,
        input: &str,
        parse_source_span: &ParseSourceSpan,
        absolute_offset: usize,
    ) -> ASTWithSource {
        let mut errors = Vec::new();
        self.check_no_interpolation(&mut errors, input, parse_source_span);
        let (source_to_lex, _) = strip_comments(input);
        let tokens = self.lexer.tokenize(source_to_lex);
        let ast = ParseAst::new(
            input,
            parse_source_span,
            absolute_offset,
            tokens,
            ParseFlags::ACTION,
            &mut errors,
            0,
            self.supports_direct_pipe_references,
        )
        .parse_chain();
        ASTWithSource::new(
            ast,
            Some(input.to_string()),
            get_location(parse_source_span),
            absolute_offset,
            errors,
        )
    }

    pub fn parse_binding(
        &self,
        input: &str,
        parse_source_span: &ParseSourceSpan,
        absolute_offset: usize,
    ) -> ASTWithSource {
        let mut errors = Vec::new();
        let ast = self.parse_binding_ast(input, parse_source_span, absolute_offset, &mut errors);
        ASTWithSource::new(
            ast,
            Some(input.to_string()),
            get_location(parse_source_span),
            absolute_offset,
            errors,
        )
    }

    fn check_simple_expression(ast: &AST) -> Vec<String> {
        let mut checker = SimpleExpressionChecker::default();
        checker.visit(ast);
        checker.errors
    }

    /// Host bindings are parsed here (upstream `parseSimpleBinding`).
    pub fn parse_simple_binding(
        &self,
        input: &str,
        parse_source_span: &ParseSourceSpan,
        absolute_offset: usize,
    ) -> ASTWithSource {
        let mut errors = Vec::new();
        let ast = self.parse_binding_ast(input, parse_source_span, absolute_offset, &mut errors);
        let simple_expression_errors = Self::check_simple_expression(&ast);
        if !simple_expression_errors.is_empty() {
            errors.push(get_parse_error(
                &format!(
                    "Host binding expression cannot contain {}",
                    simple_expression_errors.join(" ")
                ),
                input,
                "",
                parse_source_span,
            ));
        }
        ASTWithSource::new(
            ast,
            Some(input.to_string()),
            get_location(parse_source_span),
            absolute_offset,
            errors,
        )
    }

    fn parse_binding_ast(
        &self,
        input: &str,
        parse_source_span: &ParseSourceSpan,
        absolute_offset: usize,
        errors: &mut Vec<ParseError>,
    ) -> AST {
        self.check_no_interpolation(errors, input, parse_source_span);
        let (source_to_lex, _) = strip_comments(input);
        let tokens = self.lexer.tokenize(source_to_lex);
        ParseAst::new(
            input,
            parse_source_span,
            absolute_offset,
            tokens,
            ParseFlags::NONE,
            errors,
            0,
            self.supports_direct_pipe_references,
        )
        .parse_chain()
    }

    /// Upstream `parseTemplateBindings`: parses the microsyntax expression `template_value` of
    /// the structural directive `template_key` (the attribute name without its `*`).
    pub fn parse_template_bindings(
        &self,
        template_key: &str,
        template_value: &str,
        parse_source_span: &ParseSourceSpan,
        absolute_key_offset: usize,
        absolute_value_offset: usize,
    ) -> TemplateBindingParseResult {
        let tokens = self.lexer.tokenize(template_value);
        let mut errors = Vec::new();
        let mut parser = ParseAst::new(
            template_value,
            parse_source_span,
            absolute_value_offset,
            tokens,
            ParseFlags::NONE,
            &mut errors,
            0,
            self.supports_direct_pipe_references,
        );
        let mut bindings = parser.parse_template_bindings(TemplateBindingIdentifier {
            source: template_key.to_string(),
            span: AbsoluteSourceSpan::new(
                absolute_key_offset,
                absolute_key_offset + template_key.len(),
            ),
        });
        // Upstream hands each bound target's `ASTWithSource` the parser's own `errors` array,
        // so every one of them holds all the errors of the microsyntax expression.
        for binding in &mut bindings {
            if let TemplateBinding::Expression(ExpressionBinding {
                value: Some(value), ..
            }) = binding
            {
                value.errors = errors.clone();
            }
        }
        TemplateBindingParseResult {
            template_bindings: bindings,
            warnings: Vec::new(),
            errors,
        }
    }

    pub fn parse_interpolation<T: InterpolatedToken>(
        &self,
        input: &str,
        parse_source_span: &ParseSourceSpan,
        absolute_offset: usize,
        interpolated_tokens: Option<&[T]>,
    ) -> Option<ASTWithSource> {
        let mut errors = Vec::new();
        let SplitInterpolation {
            strings,
            expressions,
            offsets,
        } = self.split_interpolation(input, parse_source_span, &mut errors, interpolated_tokens);
        if expressions.is_empty() {
            return None;
        }

        let mut expression_nodes = Vec::new();
        for (i, expression) in expressions.iter().enumerate() {
            // If we have a token for the specific expression, it's preferable to use it because
            // it allows us to produce more accurate error messages. The expressions are always at
            // the odd indexes inside the tokens.
            let expression_span = interpolated_tokens
                .and_then(|tokens| tokens.get(i * 2 + 1).map(|t| t.source_span()));
            let expression_text = expression.text.as_str();
            let (source_to_lex, has_comments) = strip_comments(expression_text);
            let tokens = self.lexer.tokenize(source_to_lex);

            if has_comments && source_to_lex.trim().is_empty() && tokens.is_empty() {
                // Empty expressions errors are handled further down; here we only take care of
                // the comment case.
                errors.push(get_parse_error(
                    "Interpolation expression cannot only contain a comment",
                    input,
                    &format!("at column {} in", expression.start),
                    parse_source_span,
                ));
                continue;
            }

            let raw_offset = utf16_offset_to_raw_byte_delta(
                &parse_source_span.start.file.content,
                absolute_offset,
                offsets[i],
            );
            let ast = ParseAst::new_with_token_source(
                if expression_span.is_some() {
                    expression_text
                } else {
                    input
                },
                expression_text,
                expression_span.unwrap_or(parse_source_span),
                absolute_offset,
                absolute_offset + raw_offset,
                tokens,
                ParseFlags::NONE,
                &mut errors,
                offsets[i],
                self.supports_direct_pipe_references,
            )
            .parse_chain();
            expression_nodes.push(ast);
        }

        Some(Self::create_interpolation_ast(
            strings.into_iter().map(|s| s.text).collect(),
            expression_nodes,
            input,
            get_location(parse_source_span),
            absolute_offset,
            errors,
        ))
    }

    /// Upstream `parseInterpolationExpression`: parses `expression` as a single interpolated
    /// expression, as used for the switch expression of ICUs.
    pub fn parse_interpolation_expression(
        &self,
        expression: &str,
        parse_source_span: &ParseSourceSpan,
        absolute_offset: usize,
    ) -> ASTWithSource {
        let (source_to_lex, _) = strip_comments(expression);
        let tokens = self.lexer.tokenize(source_to_lex);
        let mut errors = Vec::new();
        let ast = ParseAst::new(
            expression,
            parse_source_span,
            absolute_offset,
            tokens,
            ParseFlags::NONE,
            &mut errors,
            0,
            self.supports_direct_pipe_references,
        )
        .parse_chain();
        // The prefix and suffix strings are both empty.
        let strings = vec![String::new(), String::new()];
        Self::create_interpolation_ast(
            strings,
            vec![ast],
            expression,
            get_location(parse_source_span),
            absolute_offset,
            errors,
        )
    }

    fn create_interpolation_ast(
        strings: Vec<String>,
        expressions: Vec<AST>,
        input: &str,
        location: String,
        absolute_offset: usize,
        errors: Vec<ParseError>,
    ) -> ASTWithSource {
        let span = ParseSpan::new(0, input.len());
        let interpolation = AST::Interpolation(Interpolation {
            span,
            source_span: span.to_absolute(absolute_offset),
            strings,
            expressions,
        });
        ASTWithSource::new(
            interpolation,
            Some(input.to_string()),
            location,
            absolute_offset,
            errors,
        )
    }

    /// Upstream `splitInterpolation`: splits `input` into raw text segments and the expressions
    /// of its interpolations.
    pub fn split_interpolation<T: InterpolatedToken>(
        &self,
        input: &str,
        parse_source_span: &ParseSourceSpan,
        errors: &mut Vec<ParseError>,
        interpolated_tokens: Option<&[T]>,
    ) -> SplitInterpolation {
        let mut strings: Vec<InterpolationPiece> = Vec::new();
        let mut expressions = Vec::new();
        let mut offsets = Vec::new();
        let input_to_template_index_map =
            interpolated_tokens.map(get_index_map_for_original_template);
        let mut i = 0;
        let mut at_interpolation = false;
        let mut extend_last_string = false;
        let interp_start = "{{";
        let interp_end = "}}";
        while i < input.len() {
            if !at_interpolation {
                // Parse until starting {{.
                let start = i;
                i = input[i..].find(interp_start).map_or(input.len(), |p| p + i);
                strings.push(InterpolationPiece {
                    text: input[start..i].to_string(),
                    start,
                    end: i,
                });
                at_interpolation = true;
            } else {
                // Parse from starting {{ to ending }} while ignoring content inside quotes.
                let full_start = i;
                let expr_start = full_start + interp_start.len();
                let Some(expr_end) = get_interpolation_end_index(input, interp_end, expr_start)
                else {
                    // Could not find the end of the interpolation; do not parse an expression.
                    // Instead we should extend the content on the last raw string.
                    at_interpolation = false;
                    extend_last_string = true;
                    break;
                };
                let full_end = expr_end + interp_end.len();
                let text = &input[expr_start..expr_end];
                if text.trim().is_empty() {
                    errors.push(get_parse_error(
                        "Blank expressions are not allowed in interpolated strings",
                        input,
                        &format!("at column {i} in"),
                        parse_source_span,
                    ));
                }
                expressions.push(InterpolationPiece {
                    text: text.to_string(),
                    start: full_start,
                    end: full_end,
                });
                let start_in_original_template = input_to_template_index_map
                    .as_ref()
                    .and_then(|map| map.iter().find(|(k, _)| *k == full_start).map(|(_, v)| *v))
                    .unwrap_or_else(|| input[..full_start].encode_utf16().count());
                offsets.push(start_in_original_template + interp_start.len());
                i = full_end;
                at_interpolation = false;
            }
        }
        if !at_interpolation {
            // If we are now at a text section, add the remaining content as a raw string.
            if extend_last_string {
                if let Some(piece) = strings.last_mut() {
                    piece.text.push_str(&input[i..]);
                    piece.end = input.len();
                }
            } else {
                strings.push(InterpolationPiece {
                    text: input[i..].to_string(),
                    start: i,
                    end: input.len(),
                });
            }
        }
        SplitInterpolation {
            strings,
            expressions,
            offsets,
        }
    }

    /// Upstream `wrapLiteralPrimitive`.
    pub fn wrap_literal_primitive(
        &self,
        input: Option<&str>,
        location: &str,
        absolute_offset: usize,
    ) -> ASTWithSource {
        let span = ParseSpan::new(0, input.map_or(0, str::len));
        ASTWithSource::new(
            AST::LiteralPrimitive(LiteralPrimitive {
                span,
                source_span: span.to_absolute(absolute_offset),
                value: input.map_or(LiteralValue::Null, |s| LiteralValue::String(s.to_string())),
            }),
            input.map(str::to_string),
            location,
            absolute_offset,
            Vec::new(),
        )
    }

    /// Upstream `wrapLiteralPrimitive` with a source span for the location.
    pub fn wrap_literal_primitive_at(
        &self,
        input: Option<&str>,
        source_span: &ParseSourceSpan,
        absolute_offset: usize,
    ) -> ASTWithSource {
        self.wrap_literal_primitive(input, &get_location(source_span), absolute_offset)
    }

    fn check_no_interpolation(
        &self,
        errors: &mut Vec<ParseError>,
        input: &str,
        parse_source_span: &ParseSourceSpan,
    ) {
        let mut start_index: Option<usize> = None;
        let mut end_index: Option<usize> = None;

        for char_index in for_each_unquoted_char(input, 0) {
            if start_index.is_none() {
                if input.starts_with("{{") {
                    start_index = Some(char_index);
                }
            } else {
                end_index = get_interpolation_end_index(input, "}}", char_index);
                if end_index.is_some() {
                    break;
                }
            }
        }

        if let (Some(start_index), Some(_)) = (start_index, end_index) {
            errors.push(get_parse_error(
                "Got interpolation ({{}}) where expression was expected",
                input,
                &format!("at column {start_index} in"),
                parse_source_span,
            ));
        }
    }
}

/// Upstream `_stripComments`: the input up to a `//` comment, and whether there was one.
fn strip_comments(input: &str) -> (&str, bool) {
    match comment_start(input) {
        Some(i) => (&input[..i], true),
        None => (input, false),
    }
}

/// Upstream `_commentStart`.
fn comment_start(input: &str) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut outer_quote: Option<u8> = None;
    let mut i = 0;
    while i + 1 < bytes.len() {
        let ch = bytes[i];
        let next_char = bytes[i + 1];
        if ch == b'\\' {
            i += 2;
            continue;
        }
        if ch == b'/' && next_char == b'/' && outer_quote.is_none() {
            return Some(i);
        }
        if outer_quote == Some(ch) {
            outer_quote = None;
        } else if outer_quote.is_none() && is_quote(ch) {
            outer_quote = Some(ch);
        }
        i += 1;
    }
    None
}

fn is_quote(ch: u8) -> bool {
    ch == b'\'' || ch == b'"' || ch == b'`'
}

/// Upstream `_getInterpolationEndIndex`: the index of the end of an interpolation expression,
/// ignoring comments and quoted content.
fn get_interpolation_end_index(input: &str, expression_end: &str, start: usize) -> Option<usize> {
    for char_index in for_each_unquoted_char(input, start) {
        if input[char_index..].starts_with(expression_end) {
            return Some(char_index);
        }
        // Nothing else in the expression matters after we've hit a comment so look directly
        // for the end token.
        if input[char_index..].starts_with("//") {
            return input[char_index..]
                .find(expression_end)
                .map(|p| p + char_index);
        }
    }
    None
}

/// Upstream `_forEachUnquotedChar`: the indexes of the characters of `input` outside of quotes,
/// from `start`.
fn for_each_unquoted_char(input: &str, start: usize) -> impl Iterator<Item = usize> + '_ {
    let mut current_quote: Option<char> = None;
    let mut escape_count = 0;
    input
        .char_indices()
        .filter(move |(i, _)| *i >= start)
        .filter_map(move |(i, ch)| {
            // Skip the characters inside quotes. Note that we only care about the outer-most
            // quotes matching up and we need to account for escape characters.
            let mut result = None;
            if is_quote_char(ch)
                && (current_quote.is_none() || current_quote == Some(ch))
                && escape_count % 2 == 0
            {
                current_quote = if current_quote.is_none() {
                    Some(ch)
                } else {
                    None
                };
            } else if current_quote.is_none() {
                result = Some(i);
            }
            escape_count = if ch == '\\' { escape_count + 1 } else { 0 };
            result
        })
}

fn is_quote_char(ch: char) -> bool {
    ch == '\'' || ch == '"' || ch == '`'
}

/// Upstream `ParseContextFlags`.
const CONTEXT_WRITABLE: u8 = 1;

/// Possible flags that can be used in a regex literal.
const SUPPORTED_REGEX_FLAGS: [char; 8] = ['d', 'g', 'i', 'm', 's', 'u', 'v', 'y'];

/// Upstream `_ParseAST`.
pub struct ParseAst<'a> {
    input: &'a str,
    parse_source_span: &'a ParseSourceSpan,
    absolute_offset: usize,
    /// Raw-template UTF-8 byte offset where `token_source` begins (`absolute_offset + offset` by
    /// default, or `absolute_offset + raw_offset` for interpolations).
    raw_base: usize,
    tokens: Vec<Token>,
    parse_flags: ParseFlags,
    errors: &'a mut Vec<ParseError>,
    offset: usize,
    supports_direct_pipe_references: bool,
    rparens_expected: usize,
    rbrackets_expected: usize,
    rbraces_expected: usize,
    context: u8,
    index: usize,
    eof: Token,
    /// When `token_source` differs from the raw template slice starting at `raw_base` (e.g.
    /// decoded HTML entities or `\uXXXX` escapes), maps each UTF-8 byte offset in `token_source`
    /// to the raw-template UTF-8 byte offset whose UTF-16 distance from `raw_base` equals the
    /// UTF-16 offset in `token_source`, matching upstream JS `ParseSpan.toAbsolute`.
    decoded_offset_map: Option<Vec<usize>>,
}

impl<'a> ParseAst<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        input: &'a str,
        parse_source_span: &'a ParseSourceSpan,
        absolute_offset: usize,
        tokens: Vec<Token>,
        parse_flags: ParseFlags,
        errors: &'a mut Vec<ParseError>,
        offset: usize,
        supports_direct_pipe_references: bool,
    ) -> Self {
        Self::new_with_token_source(
            input,
            input,
            parse_source_span,
            absolute_offset,
            absolute_offset + offset,
            tokens,
            parse_flags,
            errors,
            offset,
            supports_direct_pipe_references,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_token_source(
        input: &'a str,
        token_source: &'a str,
        parse_source_span: &'a ParseSourceSpan,
        absolute_offset: usize,
        raw_base: usize,
        tokens: Vec<Token>,
        parse_flags: ParseFlags,
        errors: &'a mut Vec<ParseError>,
        offset: usize,
        supports_direct_pipe_references: bool,
    ) -> Self {
        let decoded_offset_map = build_decoded_offset_map(
            token_source,
            &parse_source_span.start.file.content,
            raw_base,
        );
        Self {
            input,
            parse_source_span,
            absolute_offset,
            raw_base,
            tokens,
            parse_flags,
            errors,
            offset,
            supports_direct_pipe_references,
            rparens_expected: 0,
            rbrackets_expected: 0,
            rbraces_expected: 0,
            context: 0,
            index: 0,
            eof: Token::eof(),
            decoded_offset_map,
        }
    }

    fn peek(&self, offset: isize) -> &Token {
        let i = self.index as isize + offset;
        if i >= 0 && (i as usize) < self.tokens.len() {
            &self.tokens[i as usize]
        } else {
            &self.eof
        }
    }

    fn next(&self) -> &Token {
        self.peek(0)
    }

    /// Whether all the parser input has been processed.
    fn at_eof(&self) -> bool {
        self.index >= self.tokens.len()
    }

    /// Index of the next token to be processed, or the end of the last token if all have been
    /// processed.
    fn input_index(&self) -> usize {
        if self.at_eof() {
            self.current_end_index()
        } else {
            self.next().index + self.offset
        }
    }

    /// End index of the last processed token, or the start of the first token if none have
    /// been processed.
    fn current_end_index(&self) -> usize {
        if self.index > 0 {
            let cur_token = self.peek(-1);
            if !cur_token.is_eof {
                return cur_token.end + self.offset;
            }
            // Past EOF (e.g. after `self.error()`/`self.skip()` followed by `self.advance()`):
            // upstream JS computes `-1 + this.offset` on its sentinel EOF token.
            return self.offset.saturating_sub(1);
        }
        // No tokens have been processed yet; return the next token's start or the length of
        // the input if there is no token.
        if self.tokens.is_empty() {
            return self.input.len() + self.offset;
        }
        self.next().index + self.offset
    }

    fn to_absolute_offset(&self, pos_with_offset: usize) -> usize {
        if let Some(map) = &self.decoded_offset_map {
            if let Some(rel) = pos_with_offset.checked_sub(self.offset) {
                if let Some(&mapped) = map.get(rel) {
                    return mapped;
                }
            }
        }
        if let Some(rel) = pos_with_offset.checked_sub(self.offset) {
            self.raw_base + rel
        } else {
            self.raw_base.saturating_sub(self.offset - pos_with_offset)
        }
    }

    fn to_absolute_span(&self, span: ParseSpan) -> AbsoluteSourceSpan {
        AbsoluteSourceSpan::new(
            self.to_absolute_offset(span.start),
            self.to_absolute_offset(span.end),
        )
    }

    /// Returns the absolute offset of the start of the current token.
    fn current_absolute_offset(&self) -> usize {
        self.to_absolute_offset(self.input_index())
    }

    /// Upstream `span`: a `ParseSpan` from `start` to the current position (or to
    /// `artificial_end_index` if provided and greater).
    fn span(&self, start: usize, artificial_end_index: Option<usize>) -> ParseSpan {
        let mut start = start;
        let mut end_index = self.current_end_index();
        if let Some(artificial) = artificial_end_index {
            if artificial > end_index {
                end_index = artificial;
            }
        }
        // In some unusual parsing scenarios the current token may already be advanced beyond
        // `currentEndIndex`; as upstream, swap the indices to keep the span valid.
        if start > end_index {
            std::mem::swap(&mut start, &mut end_index);
        }
        ParseSpan::new(start, end_index)
    }

    fn source_span(&self, start: usize, artificial_end_index: Option<usize>) -> AbsoluteSourceSpan {
        self.to_absolute_span(self.span(start, artificial_end_index))
    }

    fn sp(&self, start: usize) -> (ParseSpan, AbsoluteSourceSpan) {
        (self.span(start, None), self.source_span(start, None))
    }

    fn advance(&mut self) {
        self.index += 1;
    }

    fn consume_optional_character(&mut self, code: char) -> bool {
        if self.next().is_character(code) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn peek_keyword_let(&self) -> bool {
        self.next().is_keyword_let()
    }

    fn peek_keyword_as(&self) -> bool {
        self.next().is_keyword_as()
    }

    /// Consumes an expected character, otherwise emits an error about the missing expected
    /// character and skips over the token stream until reaching a recoverable point.
    fn expect_character(&mut self, code: char) {
        if self.consume_optional_character(code) {
            return;
        }
        self.error(&format!("Missing expected {code}"), None);
    }

    fn consume_optional_operator(&mut self, op: &str) -> bool {
        if self.next().is_operator(op) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn is_assignment_operator(token: &Token) -> bool {
        token.token_type == TokenType::Operator && is_assignment_operation(&token.str_value)
    }

    fn validate_increment_decrement_target(&mut self, operand: &AST) -> bool {
        if !self.parse_flags.contains(ParseFlags::ACTION) {
            self.error("Bindings cannot contain assignments", None);
            return false;
        }
        let target = unwrap_write_target(operand);
        match target {
            AST::PropertyRead(_) | AST::KeyedRead(_) => return true,
            AST::EmptyExpr(_) => {}
            AST::SafePropertyRead(_) | AST::SafeKeyedRead(_) => {
                self.error("The '?.' operator cannot be used in the assignment", None);
            }
            _ => self.error("The expression cannot be used in the assignment", None),
        }
        false
    }

    fn expect_operator(&mut self, operator: &str) {
        if self.consume_optional_operator(operator) {
            return;
        }
        self.error(&format!("Missing expected operator {operator}"), None);
    }

    fn pretty_print_token(tok: &Token) -> String {
        if tok.is_eof {
            "end of input".to_string()
        } else {
            format!("token {tok}")
        }
    }

    fn expect_identifier_or_keyword(&mut self) -> Option<String> {
        let n = self.next().clone();
        if !n.is_identifier() && !n.is_keyword() {
            if n.is_private_identifier() {
                self.report_error_for_private_identifier(
                    &n,
                    Some("expected identifier or keyword"),
                );
            } else {
                self.error(
                    &format!(
                        "Unexpected {}, expected identifier or keyword",
                        Self::pretty_print_token(&n)
                    ),
                    None,
                );
            }
            return None;
        }
        self.advance();
        Some(n.to_string())
    }

    fn expect_identifier_or_keyword_or_string(&mut self) -> String {
        let n = self.next().clone();
        if !n.is_identifier() && !n.is_keyword() && !n.is_string() {
            if n.is_private_identifier() {
                self.report_error_for_private_identifier(
                    &n,
                    Some("expected identifier, keyword or string"),
                );
            } else {
                self.error(
                    &format!(
                        "Unexpected {}, expected identifier, keyword, or string",
                        Self::pretty_print_token(&n)
                    ),
                    None,
                );
            }
            return String::new();
        }
        self.advance();
        n.to_string()
    }

    pub fn parse_chain(&mut self) -> AST {
        let mut exprs = Vec::new();
        let start = self.input_index();
        while self.index < self.tokens.len() {
            let expr = self.parse_pipe();
            exprs.push(expr);

            if self.consume_optional_character(';') {
                if !self.parse_flags.contains(ParseFlags::ACTION) {
                    self.error("Binding expression cannot contain chained expression", None);
                }
                while self.consume_optional_character(';') {} // read all semicolons
            } else if self.index < self.tokens.len() {
                let error_index = self.index;
                let message = format!("Unexpected token '{}'", self.next());
                self.error(&message, None);
                // The `error` call above will skip ahead to the next recovery point in an
                // attempt to recover part of the expression, but that might be the token we
                // started from which will lead to an infinite loop. If that's the case, break
                // the loop assuming that we can't parse further.
                if self.index == error_index {
                    break;
                }
            }
        }
        if exprs.is_empty() {
            // We have no expressions so create an empty expression that spans the entire input.
            let artificial_start = self.offset;
            let artificial_end = self.offset + self.input.len();
            return AST::EmptyExpr(EmptyExpr {
                span: self.span(artificial_start, Some(artificial_end)),
                source_span: self.source_span(artificial_start, Some(artificial_end)),
            });
        }
        if exprs.len() == 1 {
            return exprs.remove(0);
        }
        let (span, source_span) = self.sp(start);
        AST::Chain(Chain {
            span,
            source_span,
            expressions: exprs,
        })
    }

    fn parse_pipe(&mut self) -> AST {
        let start = self.input_index();
        let mut result = self.parse_expression();
        if self.consume_optional_operator("|") {
            if self.parse_flags.contains(ParseFlags::ACTION) {
                self.error("Cannot have a pipe in an action expression", None);
            }

            loop {
                let name_start = self.input_index();
                let name_id = self.expect_identifier_or_keyword();
                let name_span;
                let mut full_span_end = None;
                let name_id = match name_id {
                    Some(name_id) => {
                        name_span = self.source_span(name_start, None);
                        name_id
                    }
                    None => {
                        // No valid identifier was found, so we'll assume an empty pipe name.
                        // The pipe then covers any whitespace up to the next token (or the end
                        // of input), where the zero-length name is assumed to be.
                        let end = if self.next().is_eof {
                            self.input.len() + self.offset
                        } else {
                            self.next().index
                        };
                        full_span_end = Some(end);
                        name_span = self.to_absolute_span(ParseSpan::new(end, end));
                        String::new()
                    }
                };

                let mut args = Vec::new();
                while self.consume_optional_character(':') {
                    args.push(self.parse_expression());
                }
                let pipe_type = if self.supports_direct_pipe_references {
                    let first = name_id.chars().next();
                    if first.is_some_and(|c| c == '_' || c.is_ascii_uppercase()) {
                        BindingPipeType::ReferencedDirectly
                    } else {
                        BindingPipeType::ReferencedByName
                    }
                } else {
                    BindingPipeType::ReferencedByName
                };

                result = AST::BindingPipe(BindingPipe {
                    span: self.span(start, None),
                    source_span: self.source_span(start, full_span_end),
                    exp: Box::new(result),
                    name: name_id,
                    args,
                    pipe_type,
                    name_span,
                });
                if !self.consume_optional_operator("|") {
                    break;
                }
            }
        }
        result
    }

    fn parse_expression(&mut self) -> AST {
        self.parse_conditional()
    }

    fn parse_conditional(&mut self) -> AST {
        let start = self.input_index();
        let result = self.parse_logical_or();

        if self.consume_optional_operator("?") {
            let yes = self.parse_pipe();
            let no = if !self.consume_optional_character(':') {
                let end = self.input_index();
                let expression = self.input.get(start..end).unwrap_or("").to_string();
                self.error(
                    &format!("Conditional expression {expression} requires all 3 expressions"),
                    None,
                );
                let (span, source_span) = self.sp(start);
                AST::EmptyExpr(EmptyExpr { span, source_span })
            } else {
                self.parse_pipe()
            };
            let (span, source_span) = self.sp(start);
            AST::Conditional(Conditional {
                span,
                source_span,
                condition: Box::new(result),
                true_exp: Box::new(yes),
                false_exp: Box::new(no),
            })
        } else {
            result
        }
    }

    fn binary(&self, start: usize, operation: &str, left: AST, right: AST) -> AST {
        let (span, source_span) = self.sp(start);
        AST::Binary(Binary {
            span,
            source_span,
            operation: operation.to_string(),
            left: Box::new(left),
            right: Box::new(right),
        })
    }

    fn parse_logical_or(&mut self) -> AST {
        // '||'
        let start = self.input_index();
        let mut result = self.parse_logical_and();
        while self.consume_optional_operator("||") {
            let right = self.parse_logical_and();
            result = self.binary(start, "||", result, right);
        }
        result
    }

    fn parse_logical_and(&mut self) -> AST {
        // '&&'
        let start = self.input_index();
        let mut result = self.parse_nullish_coalescing();
        while self.consume_optional_operator("&&") {
            let right = self.parse_nullish_coalescing();
            result = self.binary(start, "&&", result, right);
        }
        result
    }

    fn parse_nullish_coalescing(&mut self) -> AST {
        // '??'
        let start = self.input_index();
        let mut result = self.parse_equality();
        while self.consume_optional_operator("??") {
            let right = self.parse_equality();
            result = self.binary(start, "??", result, right);
        }
        result
    }

    fn parse_equality(&mut self) -> AST {
        // '==','!=','===','!=='
        let start = self.input_index();
        let mut result = self.parse_relational();
        while self.next().token_type == TokenType::Operator {
            let operator = self.next().str_value.clone();
            match operator.as_str() {
                "==" | "===" | "!=" | "!==" => {
                    self.advance();
                    let right = self.parse_relational();
                    result = self.binary(start, &operator, result, right);
                    continue;
                }
                _ => {}
            }
            break;
        }
        result
    }

    fn parse_relational(&mut self) -> AST {
        // '<', '>', '<=', '>=', 'in', 'instanceof'
        let start = self.input_index();
        let mut result = self.parse_additive();
        while self.next().token_type == TokenType::Operator
            || self.next().is_keyword_in()
            || self.next().is_keyword_instance_of()
        {
            let operator = self.next().str_value.clone();
            match operator.as_str() {
                "<" | ">" | "<=" | ">=" | "in" | "instanceof" => {
                    self.advance();
                    let right = self.parse_additive();
                    result = self.binary(start, &operator, result, right);
                    continue;
                }
                _ => {}
            }
            break;
        }
        result
    }

    fn parse_additive(&mut self) -> AST {
        // '+', '-'
        let start = self.input_index();
        let mut result = self.parse_multiplicative();
        while self.next().token_type == TokenType::Operator {
            let operator = self.next().str_value.clone();
            match operator.as_str() {
                "+" | "-" => {
                    self.advance();
                    let right = self.parse_multiplicative();
                    result = self.binary(start, &operator, result, right);
                    continue;
                }
                _ => {}
            }
            break;
        }
        result
    }

    fn parse_multiplicative(&mut self) -> AST {
        // '*', '%', '/'
        let start = self.input_index();
        let mut result = self.parse_exponentiation();
        while self.next().token_type == TokenType::Operator {
            let operator = self.next().str_value.clone();
            match operator.as_str() {
                "*" | "%" | "/" => {
                    self.advance();
                    let right = self.parse_exponentiation();
                    result = self.binary(start, &operator, result, right);
                    continue;
                }
                _ => {}
            }
            break;
        }
        result
    }

    fn parse_exponentiation(&mut self) -> AST {
        // '**'
        let start = self.input_index();
        let mut result = self.parse_prefix();
        while self.next().token_type == TokenType::Operator && self.next().str_value == "**" {
            // This aligns with Javascript semantics which require any unary operator preceding
            // the exponentiation operation to be explicitly grouped as either applying to the
            // base or result of the exponentiation operation. `++`/`--` are excluded, because JS
            // allows update expressions on the left-hand side of `**`.
            let is_unary = match &result {
                AST::Unary(u) => !is_update_operation(&u.operator),
                AST::PrefixNot(_) | AST::TypeofExpression(_) | AST::VoidExpression(_) => true,
                _ => false,
            };
            if is_unary {
                self.error(
                    "Unary operator used immediately before exponentiation expression. Parenthesis must be used to disambiguate operator precedence",
                    None,
                );
            }
            self.advance();
            let right = self.parse_exponentiation();
            result = self.binary(start, "**", result, right);
        }
        result
    }

    fn unary(&self, start: usize, operator: &str, expr: AST, is_prefix: bool) -> AST {
        let (span, source_span) = self.sp(start);
        AST::Unary(Unary {
            span,
            source_span,
            operator: operator.to_string(),
            expr: Box::new(expr),
            is_prefix,
        })
    }

    fn empty(&self, start: usize) -> AST {
        let (span, source_span) = self.sp(start);
        AST::EmptyExpr(EmptyExpr { span, source_span })
    }

    fn parse_prefix(&mut self) -> AST {
        if self.next().token_type == TokenType::Operator {
            let start = self.input_index();
            let operator = self.next().str_value.clone();
            match operator.as_str() {
                "+" | "-" => {
                    self.advance();
                    let result = self.parse_prefix();
                    return self.unary(start, &operator, result, true);
                }
                "!" => {
                    self.advance();
                    let result = self.parse_prefix();
                    let (span, source_span) = self.sp(start);
                    return AST::PrefixNot(PrefixNot {
                        span,
                        source_span,
                        expression: Box::new(result),
                    });
                }
                "++" | "--" => {
                    self.advance();
                    let operand = self.parse_prefix();
                    return if self.validate_increment_decrement_target(&operand) {
                        self.unary(start, &operator, operand, true)
                    } else {
                        self.empty(start)
                    };
                }
                _ => {}
            }
        } else if self.next().is_keyword_typeof() {
            let start = self.input_index();
            self.advance();
            let result = self.parse_prefix();
            let (span, source_span) = self.sp(start);
            return AST::TypeofExpression(TypeofExpression {
                span,
                source_span,
                expression: Box::new(result),
            });
        } else if self.next().is_keyword_void() {
            let start = self.input_index();
            self.advance();
            let result = self.parse_prefix();
            let (span, source_span) = self.sp(start);
            return AST::VoidExpression(VoidExpression {
                span,
                source_span,
                expression: Box::new(result),
            });
        }
        self.parse_call_chain()
    }

    fn parse_call_chain(&mut self) -> AST {
        let start = self.input_index();
        let mut result = self.parse_primary();
        loop {
            if self.consume_optional_character('.') {
                result = self.parse_access_member(result, start, false);
            } else if self.consume_optional_operator("?.") {
                if self.consume_optional_character('(') {
                    result = self.parse_call(result, start, true);
                } else if self.consume_optional_character('[') {
                    result = self.parse_keyed_read_or_write(result, start, true);
                } else {
                    result = self.parse_access_member(result, start, true);
                }
            } else if self.consume_optional_character('[') {
                result = self.parse_keyed_read_or_write(result, start, false);
            } else if self.consume_optional_character('(') {
                result = self.parse_call(result, start, false);
            } else if self.consume_optional_operator("!") {
                let (span, source_span) = self.sp(start);
                result = AST::NonNullAssert(NonNullAssert {
                    span,
                    source_span,
                    expression: Box::new(result),
                });
            } else if self.next().is_template_literal_end() {
                result = self.parse_no_interpolation_tagged_template_literal(result, start);
            } else if self.next().is_template_literal_part() {
                result = self.parse_tagged_template_literal(result, start);
            } else {
                break;
            }
        }

        if self.next().is_operator("++") || self.next().is_operator("--") {
            // Capture the operator before advancing.
            let operator = self.next().str_value.clone();
            self.advance();
            return if self.validate_increment_decrement_target(&result) {
                self.unary(start, &operator, result, false)
            } else {
                self.empty(start)
            };
        }
        result
    }

    fn literal(&self, start: usize, value: LiteralValue) -> AST {
        let (span, source_span) = self.sp(start);
        AST::LiteralPrimitive(LiteralPrimitive {
            span,
            source_span,
            value,
        })
    }

    fn parse_primary(&mut self) -> AST {
        let start = self.input_index();
        if self.is_arrow_function() {
            self.parse_arrow_function(start)
        } else if self.consume_optional_character('(') {
            self.rparens_expected += 1;
            let result = self.parse_pipe();
            if !self.consume_optional_character(')') {
                self.error("Missing closing parentheses", None);
                // Calling into `error` above will attempt to recover up until the next closing
                // paren. If that's the case, consume it so we can partially recover.
                self.consume_optional_character(')');
            }
            self.rparens_expected -= 1;
            let (span, source_span) = self.sp(start);
            AST::ParenthesizedExpression(ParenthesizedExpression {
                span,
                source_span,
                expression: Box::new(result),
            })
        } else if self.next().is_keyword_null() {
            self.advance();
            self.literal(start, LiteralValue::Null)
        } else if self.next().is_keyword_undefined() {
            self.advance();
            self.literal(start, LiteralValue::Undefined)
        } else if self.next().is_keyword_true() {
            self.advance();
            self.literal(start, LiteralValue::Boolean(true))
        } else if self.next().is_keyword_false() {
            self.advance();
            self.literal(start, LiteralValue::Boolean(false))
        } else if self.next().is_keyword_this() {
            self.advance();
            let (span, source_span) = self.sp(start);
            AST::ThisReceiver(ThisReceiver { span, source_span })
        } else if self.consume_optional_character('[') {
            self.parse_literal_array(start)
        } else if self.next().is_character('{') {
            self.parse_literal_map()
        } else if self.next().is_identifier() {
            let (span, source_span) = self.sp(start);
            self.parse_access_member(
                AST::ImplicitReceiver(ImplicitReceiver { span, source_span }),
                start,
                false,
            )
        } else if self.next().is_number() {
            let value = self.next().to_number();
            self.advance();
            self.literal(start, LiteralValue::Number(value))
        } else if self.next().is_template_literal_end() {
            AST::TemplateLiteral(self.parse_no_interpolation_template_literal())
        } else if self.next().is_template_literal_part() {
            AST::TemplateLiteral(self.parse_template_literal())
        } else if self.next().is_string() && self.next().kind == Some(StringTokenKind::Plain) {
            let literal_value = self.next().to_string();
            self.advance();
            self.literal(start, LiteralValue::String(literal_value))
        } else if self.next().is_private_identifier() {
            let token = self.next().clone();
            self.report_error_for_private_identifier(&token, None);
            self.empty(start)
        } else if self.next().is_regexp_body() {
            self.parse_regular_expression_literal()
        } else if self.index >= self.tokens.len() {
            let message = format!("Unexpected end of expression: {}", self.input);
            self.error(&message, None);
            self.empty(start)
        } else {
            let message = format!("Unexpected token {}", self.next());
            self.error(&message, None);
            self.empty(start)
        }
    }

    fn parse_literal_array(&mut self, array_start: usize) -> AST {
        self.rbrackets_expected += 1;
        let mut elements = Vec::new();
        loop {
            if self.next().is_operator("...") {
                elements.push(self.parse_spread_element());
            } else if !self.next().is_character(']') {
                elements.push(self.parse_pipe());
            } else {
                break;
            }
            if !self.consume_optional_character(',') {
                break;
            }
        }
        self.rbrackets_expected -= 1;
        self.expect_character(']');
        let (span, source_span) = self.sp(array_start);
        AST::LiteralArray(LiteralArray {
            span,
            source_span,
            expressions: elements,
        })
    }

    fn parse_literal_map(&mut self) -> AST {
        let mut keys = Vec::new();
        let mut values = Vec::new();
        let start = self.input_index();
        self.expect_character('{');
        if !self.consume_optional_character('}') {
            self.rbraces_expected += 1;
            loop {
                let key_start = self.input_index();

                if self.next().is_operator("...") {
                    self.advance();
                    let (span, source_span) = self.sp(key_start);
                    keys.push(LiteralMapKey::Spread(LiteralMapSpreadKey {
                        span,
                        source_span,
                    }));
                    values.push(self.parse_pipe());
                } else {
                    let quoted = self.next().is_string();
                    let key = self.expect_identifier_or_keyword_or_string();
                    let key_span = self.span(key_start, None);
                    let key_source_span = self.source_span(key_start, None);
                    let mut literal_map_key = LiteralMapPropertyKey {
                        key: key.clone(),
                        quoted,
                        span: key_span,
                        source_span: key_source_span,
                        is_shorthand_initialized: false,
                    };

                    // Properties with quoted keys can't use the shorthand syntax.
                    if quoted {
                        self.expect_character(':');
                        values.push(self.parse_pipe());
                    } else if self.consume_optional_character(':') {
                        values.push(self.parse_pipe());
                    } else {
                        literal_map_key.is_shorthand_initialized = true;
                        values.push(AST::PropertyRead(PropertyRead {
                            span: key_span,
                            source_span: key_source_span,
                            name_span: key_source_span,
                            receiver: Box::new(AST::ImplicitReceiver(ImplicitReceiver {
                                span: key_span,
                                source_span: key_source_span,
                            })),
                            name: key,
                        }));
                    }
                    keys.push(LiteralMapKey::Property(literal_map_key));
                }
                if !(self.consume_optional_character(',') && !self.next().is_character('}')) {
                    break;
                }
            }
            self.rbraces_expected -= 1;
            self.expect_character('}');
        }
        let (span, source_span) = self.sp(start);
        AST::LiteralMap(LiteralMap {
            span,
            source_span,
            keys,
            values,
        })
    }

    fn parse_access_member(&mut self, read_receiver: AST, start: usize, is_safe: bool) -> AST {
        let name_start = self.input_index();
        self.context |= CONTEXT_WRITABLE;
        let id = self.expect_identifier_or_keyword().unwrap_or_default();
        if id.is_empty() {
            self.error(
                "Expected identifier for property access",
                Some(read_receiver.span().end),
            );
        }
        self.context ^= CONTEXT_WRITABLE;
        let name_span = self.source_span(name_start, None);

        if is_safe {
            if Self::is_assignment_operator(self.next()) {
                self.advance();
                self.error("The '?.' operator cannot be used in the assignment", None);
                self.empty(start)
            } else {
                let (span, source_span) = self.sp(start);
                AST::SafePropertyRead(SafePropertyRead {
                    span,
                    source_span,
                    name_span,
                    receiver: Box::new(read_receiver),
                    name: id,
                })
            }
        } else if Self::is_assignment_operator(self.next()) {
            let operation = self.next().str_value.clone();
            if !self.parse_flags.contains(ParseFlags::ACTION) {
                self.advance();
                self.error("Bindings cannot contain assignments", None);
                return self.empty(start);
            }
            let (span, source_span) = self.sp(start);
            let receiver = AST::PropertyRead(PropertyRead {
                span,
                source_span,
                name_span,
                receiver: Box::new(read_receiver),
                name: id,
            });
            self.advance();
            let value = self.parse_conditional();
            self.binary(start, &operation, receiver, value)
        } else {
            let (span, source_span) = self.sp(start);
            AST::PropertyRead(PropertyRead {
                span,
                source_span,
                name_span,
                receiver: Box::new(read_receiver),
                name: id,
            })
        }
    }

    fn parse_call(&mut self, receiver: AST, start: usize, is_safe: bool) -> AST {
        let argument_start = self.input_index();
        self.rparens_expected += 1;
        let args = self.parse_call_arguments();
        let argument_span =
            self.to_absolute_span(self.span(argument_start, Some(self.input_index())));
        self.expect_character(')');
        self.rparens_expected -= 1;
        let (span, source_span) = self.sp(start);
        if is_safe {
            AST::SafeCall(SafeCall {
                span,
                source_span,
                receiver: Box::new(receiver),
                args,
                argument_span,
            })
        } else {
            AST::Call(Call {
                span,
                source_span,
                receiver: Box::new(receiver),
                args,
                argument_span,
            })
        }
    }

    fn parse_call_arguments(&mut self) -> Vec<AST> {
        if self.next().is_character(')') {
            return Vec::new();
        }
        let mut positionals = Vec::new();
        loop {
            positionals.push(if self.next().is_operator("...") {
                self.parse_spread_element()
            } else {
                self.parse_pipe()
            });
            if !self.consume_optional_character(',') {
                break;
            }
        }
        positionals
    }

    fn parse_spread_element(&mut self) -> AST {
        if !self.next().is_operator("...") {
            self.error("Spread element must start with '...' operator", None);
        }
        let spread_start = self.input_index();
        self.advance();
        let expression = self.parse_pipe();
        let (span, source_span) = self.sp(spread_start);
        AST::SpreadElement(SpreadElement {
            span,
            source_span,
            expression: Box::new(expression),
        })
    }

    /// Parses an identifier, a keyword, a string with an optional `-` in between, and returns
    /// the string along with its absolute source span.
    fn expect_template_binding_key(&mut self) -> TemplateBindingIdentifier {
        let mut result = String::new();
        let start = self.current_absolute_offset();
        loop {
            result.push_str(&self.expect_identifier_or_keyword_or_string());
            let operator_found = self.consume_optional_operator("-");
            if operator_found {
                result.push('-');
            } else {
                break;
            }
        }
        TemplateBindingIdentifier {
            span: AbsoluteSourceSpan::new(start, start + result.len()),
            source: result,
        }
    }

    /// Upstream `parseTemplateBindings`: parses a microsyntax expression, e.g.
    /// `let item of items; index as i; trackBy: func`.
    pub fn parse_template_bindings(
        &mut self,
        template_key: TemplateBindingIdentifier,
    ) -> Vec<TemplateBinding> {
        let mut bindings = Vec::new();

        // The first binding is for the template key itself.
        bindings.extend(self.parse_directive_keyword_bindings(template_key.clone()));

        while self.index < self.tokens.len() {
            // If it starts with 'let', then this must be variable declaration.
            if let Some(let_binding) = self.parse_let_binding() {
                bindings.push(let_binding);
            } else {
                // Two possible cases here, either `value "as" key` or
                // "directive-keyword expression". Both start with a template binding key.
                let mut key = self.expect_template_binding_key();
                // If the next token is "as" then this must be a variable declaration.
                if let Some(binding) = self.parse_as_binding(key.clone()) {
                    bindings.push(binding);
                } else {
                    // Otherwise the key must be a directive keyword, like "of". Transform the
                    // key to the actual key, e.g. of -> ngForOf, trackBy -> ngForTrackBy.
                    key.source = format!(
                        "{}{}",
                        template_key.source,
                        capitalize_first_js(&key.source)
                    );
                    bindings.extend(self.parse_directive_keyword_bindings(key));
                }
            }
            self.consume_statement_terminator();
        }
        bindings
    }

    fn parse_keyed_read_or_write(&mut self, receiver: AST, start: usize, is_safe: bool) -> AST {
        self.context |= CONTEXT_WRITABLE;
        let result = self.parse_keyed_read_or_write_in_context(receiver, start, is_safe);
        self.context ^= CONTEXT_WRITABLE;
        result
    }

    fn parse_keyed_read_or_write_in_context(
        &mut self,
        receiver: AST,
        start: usize,
        is_safe: bool,
    ) -> AST {
        self.rbrackets_expected += 1;
        let key = self.parse_pipe();
        if key.is_empty_expr() {
            self.error("Key access cannot be empty", None);
        }
        self.rbrackets_expected -= 1;
        self.expect_character(']');
        if Self::is_assignment_operator(self.next()) {
            let operation = self.next().str_value.clone();
            if is_safe {
                self.advance();
                self.error("The '?.' operator cannot be used in the assignment", None);
            } else {
                let (span, source_span) = self.sp(start);
                let binary_receiver = AST::KeyedRead(KeyedRead {
                    span,
                    source_span,
                    receiver: Box::new(receiver),
                    key: Box::new(key),
                });
                self.advance();
                let value = self.parse_conditional();
                return self.binary(start, &operation, binary_receiver, value);
            }
        } else {
            let (span, source_span) = self.sp(start);
            return if is_safe {
                AST::SafeKeyedRead(SafeKeyedRead {
                    span,
                    source_span,
                    receiver: Box::new(receiver),
                    key: Box::new(key),
                })
            } else {
                AST::KeyedRead(KeyedRead {
                    span,
                    source_span,
                    receiver: Box::new(receiver),
                    key: Box::new(key),
                })
            };
        }
        self.empty(start)
    }

    /// Upstream `parseDirectiveKeywordBindings`: a directive keyword followed by a mandatory
    /// expression (`of items`, `trackBy: func`) and an optional `as` binding.
    fn parse_directive_keyword_bindings(
        &mut self,
        key: TemplateBindingIdentifier,
    ) -> Vec<TemplateBinding> {
        let mut bindings = Vec::new();
        self.consume_optional_character(':'); // trackBy: trackByFunction
        let value = self.get_directive_bound_target();
        let mut span_end = self.current_absolute_offset();
        // The binding could optionally be followed by "as", e.g. *ngIf="cond | pipe as x". In
        // this case, the key in the "as" binding is "x" and the value is the template key
        // itself ("ngIf").
        let as_binding = self.parse_as_binding(key.clone());
        if as_binding.is_none() {
            self.consume_statement_terminator();
            span_end = self.current_absolute_offset();
        }
        let source_span = AbsoluteSourceSpan::new(key.span.start, span_end);
        bindings.push(TemplateBinding::Expression(ExpressionBinding {
            source_span,
            key,
            value,
        }));
        bindings.extend(as_binding);
        bindings
    }

    /// Upstream `getDirectiveBoundTarget`: the expression bound to a directive keyword.
    fn get_directive_bound_target(&mut self) -> Option<ASTWithSource> {
        if self.next().is_eof || self.peek_keyword_as() || self.peek_keyword_let() {
            return None;
        }
        let ast = self.parse_pipe(); // example: "condition | async"
        let ParseSpan { start, end } = ast.span();
        let value = self.input.get(start..end).unwrap_or("").to_string();
        Some(ASTWithSource::new(
            ast,
            Some(value),
            get_location(self.parse_source_span),
            self.absolute_offset + start,
            Vec::new(),
        ))
    }

    /// Upstream `parseAsBinding`: a variable declared with `as`, e.g. `index as i`, where
    /// `value` (`index`) is already consumed.
    fn parse_as_binding(&mut self, value: TemplateBindingIdentifier) -> Option<TemplateBinding> {
        if !self.peek_keyword_as() {
            return None;
        }
        self.advance(); // consume the 'as' keyword
        let key = self.expect_template_binding_key();
        self.consume_statement_terminator();
        let source_span = AbsoluteSourceSpan::new(value.span.start, self.current_absolute_offset());
        Some(TemplateBinding::Variable(VariableBinding {
            source_span,
            key,
            value: Some(value),
        }))
    }

    /// Upstream `parseLetBinding`: a variable declared with `let`, e.g. `let i=index`.
    fn parse_let_binding(&mut self) -> Option<TemplateBinding> {
        if !self.peek_keyword_let() {
            return None;
        }
        let span_start = self.current_absolute_offset();
        self.advance(); // consume the 'let' keyword
        let key = self.expect_template_binding_key();
        let mut value = None;
        if self.consume_optional_operator("=") {
            value = Some(self.expect_template_binding_key());
        }
        self.consume_statement_terminator();
        let source_span = AbsoluteSourceSpan::new(span_start, self.current_absolute_offset());
        Some(TemplateBinding::Variable(VariableBinding {
            source_span,
            key,
            value,
        }))
    }

    fn parse_no_interpolation_tagged_template_literal(&mut self, tag: AST, start: usize) -> AST {
        let template = self.parse_no_interpolation_template_literal();
        let (span, source_span) = self.sp(start);
        AST::TaggedTemplateLiteral(TaggedTemplateLiteral {
            span,
            source_span,
            tag: Box::new(tag),
            template,
        })
    }

    fn parse_no_interpolation_template_literal(&mut self) -> TemplateLiteral {
        let text = self.next().str_value.clone();
        let start = self.input_index();
        self.advance();
        let (span, source_span) = self.sp(start);
        TemplateLiteral {
            span,
            source_span,
            elements: vec![TemplateLiteralElement {
                span,
                source_span,
                text,
            }],
            expressions: Vec::new(),
        }
    }

    fn parse_tagged_template_literal(&mut self, tag: AST, start: usize) -> AST {
        let template = self.parse_template_literal();
        let (span, source_span) = self.sp(start);
        AST::TaggedTemplateLiteral(TaggedTemplateLiteral {
            span,
            source_span,
            tag: Box::new(tag),
            template,
        })
    }

    fn parse_template_literal(&mut self) -> TemplateLiteral {
        let mut elements = Vec::new();
        let mut expressions = Vec::new();
        let start = self.input_index();

        while !self.next().is_eof {
            let token = self.next().clone();
            if token.is_template_literal_part() || token.is_template_literal_end() {
                let part_start = self.input_index();
                self.advance();
                let (span, source_span) = self.sp(part_start);
                elements.push(TemplateLiteralElement {
                    span,
                    source_span,
                    text: token.str_value.clone(),
                });
                if token.is_template_literal_end() {
                    break;
                }
            } else if token.is_template_literal_interpolation_start() {
                self.advance();
                self.rbraces_expected += 1;
                let expression = self.parse_pipe();
                if expression.is_empty_expr() {
                    self.error("Template literal interpolation cannot be empty", None);
                }
                expressions.push(expression);
                // Expect the closing brace before decrementing `rbracesExpected` so that, if the
                // brace is missing, error recovery stops at this interpolation's brace instead
                // of skipping the rest of the literal.
                self.expect_character('}');
                self.rbraces_expected -= 1;
            } else if token.is_error() {
                // The lexer produces an error token if the template literal isn't terminated.
                // Report it directly and advance; `error` would skip over the same token again
                // and report it twice.
                let location = self.get_error_location_text(self.index);
                self.errors.push(get_parse_error(
                    &token.to_string(),
                    self.input,
                    &location,
                    self.parse_source_span,
                ));
                self.advance();
            } else {
                // Skip over any leftover tokens of an interpolation already reported as invalid.
                self.advance();
            }
        }

        let (span, source_span) = self.sp(start);
        TemplateLiteral {
            span,
            source_span,
            elements,
            expressions,
        }
    }

    fn parse_regular_expression_literal(&mut self) -> AST {
        let body_token = self.next().clone();
        self.advance();

        if !body_token.is_regexp_body() {
            let index = self.input_index();
            return self.empty(index);
        }

        let mut flags_token: Option<Token> = None;
        if self.next().is_regexp_flags() {
            let token = self.next().clone();
            self.advance();
            let mut seen_flags: Vec<char> = Vec::new();
            for (i, ch) in token.str_value.chars().enumerate() {
                if !SUPPORTED_REGEX_FLAGS.contains(&ch) {
                    let supported = SUPPORTED_REGEX_FLAGS
                        .iter()
                        .map(|f| format!("\"{f}\""))
                        .collect::<Vec<_>>()
                        .join(", ");
                    self.error(
                        &format!(
                            "Unsupported regular expression flag \"{ch}\". The supported flags are: {supported}"
                        ),
                        Some(token.index + i),
                    );
                } else if seen_flags.contains(&ch) {
                    self.error(
                        &format!("Duplicate regular expression flag \"{ch}\""),
                        Some(token.index + i),
                    );
                } else {
                    seen_flags.push(ch);
                }
            }
            flags_token = Some(token);
        }

        let start = body_token.index;
        let end = flags_token.as_ref().map_or(body_token.end, |t| t.end);
        AST::RegularExpressionLiteral(RegularExpressionLiteral {
            span: self.span(start, Some(end)),
            source_span: self.source_span(start, Some(end)),
            body: body_token.str_value,
            flags: flags_token.map(|t| t.str_value),
        })
    }

    fn parse_arrow_function(&mut self, start: usize) -> AST {
        let parameters;
        if self.next().is_identifier() {
            let token = self.next().clone();
            self.advance();
            parameters = vec![self.get_arrow_function_identifier_arg(&token)];
        } else if self.next().is_character('(') {
            self.rparens_expected += 1;
            self.advance();
            parameters = self.parse_arrow_function_parameters();
            self.rparens_expected -= 1;
        } else {
            parameters = Vec::new();
            let message = format!("Unexpected token {}", self.next());
            self.error(&message, None);
        }

        self.expect_operator("=>");
        let body = if self.next().is_character('{') {
            self.error(
                "Multi-line arrow functions are not supported. If you meant to return an object literal, wrap it with parentheses.",
                None,
            );
            self.empty(start)
        } else {
            let prev_flags = self.parse_flags;
            // Arrow function can contain assignments even in a binding context.
            self.parse_flags = ParseFlags::ACTION;
            let body = self.parse_expression();
            self.parse_flags = prev_flags;
            body
        };

        let (span, source_span) = self.sp(start);
        AST::ArrowFunction(ArrowFunction {
            span,
            source_span,
            parameters,
            body: Box::new(body),
        })
    }

    fn parse_arrow_function_parameters(&mut self) -> Vec<ArrowFunctionIdentifierParameter> {
        let mut params = Vec::new();
        if !self.consume_optional_character(')') {
            while !self.next().is_eof {
                if self.next().is_identifier() {
                    let token = self.next().clone();
                    self.advance();
                    params.push(self.get_arrow_function_identifier_arg(&token));
                    if self.consume_optional_character(')') {
                        break;
                    } else {
                        self.expect_character(',');
                    }
                } else {
                    let message = format!("Unexpected token {}", self.next());
                    self.error(&message, None);
                    break;
                }
            }
        }
        params
    }

    fn get_arrow_function_identifier_arg(&self, token: &Token) -> ArrowFunctionIdentifierParameter {
        let start = token.index + self.offset;
        ArrowFunctionIdentifierParameter {
            name: token.str_value.clone(),
            span: self.span(start, None),
            source_span: self.source_span(start, None),
        }
    }

    fn is_arrow_function(&self) -> bool {
        // Scan ahead without advancing the pointer since we don't know if there is an arrow
        // function.
        let start = self.index;
        let tokens = &self.tokens;
        if tokens.len() < 2 || start > tokens.len() - 2 {
            return false;
        }

        // One parameter and no parens.
        if tokens[start].is_identifier() && tokens[start + 1].is_operator("=>") {
            return true;
        }

        // Multiple parenthesized params.
        if tokens[start].is_character('(') {
            let mut i = start + 1;
            while i < tokens.len() {
                if !tokens[i].is_identifier() && !tokens[i].is_character(',') {
                    break;
                }
                i += 1;
            }
            return i + 1 < tokens.len()
                && tokens[i].is_character(')')
                && tokens[i + 1].is_operator("=>");
        }
        false
    }

    /// Consume the optional statement terminator: semicolon or comma.
    fn consume_statement_terminator(&mut self) {
        if !self.consume_optional_character(';') {
            self.consume_optional_character(',');
        }
    }

    /// Records an error and skips over the token stream until reaching a recoverable point.
    /// `index` defaults to the current token index (upstream passes some character offsets
    /// here, which `getErrorLocationText` then reads as token indexes; that is kept as is).
    fn error(&mut self, message: &str, index: Option<usize>) {
        let index = index.unwrap_or(self.index);
        let location = self.get_error_location_text(index);
        self.errors.push(get_parse_error(
            message,
            self.input,
            &location,
            self.parse_source_span,
        ));
        self.skip();
    }

    fn get_error_location_text(&self, index: usize) -> String {
        if index < self.tokens.len() {
            format!("at column {} in", self.tokens[index].index + 1)
        } else {
            "at the end of the expression".to_string()
        }
    }

    /// Records an error for an unexpected private identifier.
    fn report_error_for_private_identifier(&mut self, token: &Token, extra_message: Option<&str>) {
        let mut error_message = format!(
            "Private identifiers are not supported. Unexpected private identifier: {token}"
        );
        if let Some(extra) = extra_message {
            error_message.push_str(", ");
            error_message.push_str(extra);
        }
        self.error(&error_message, None);
    }

    /// Upstream `skip`: error recovery skips tokens until it encounters a recovery point.
    ///
    /// Unconditional recovery points are the end of input, `;` and `|`. `)`, `}` and `]` are
    /// recovery points if one of the calling productions is expecting them, and an assignment
    /// operator is one in a `Writable` context.
    fn skip(&mut self) {
        loop {
            let n = self.next();
            let stop = self.index >= self.tokens.len()
                || n.is_character(';')
                || n.is_operator("|")
                || (self.rparens_expected > 0 && n.is_character(')'))
                || (self.rbraces_expected > 0 && n.is_character('}'))
                || (self.rbrackets_expected > 0 && n.is_character(']'))
                || (self.context & CONTEXT_WRITABLE != 0 && Self::is_assignment_operator(n));
            if stop {
                break;
            }
            if n.is_error() {
                let error = get_parse_error(
                    &n.to_string(),
                    self.input,
                    &self.get_error_location_text(n.index),
                    self.parse_source_span,
                );
                self.errors.push(error);
            }
            self.advance();
        }
    }
}

/// Converts a UTF-16 code unit distance `offset_u16` starting at UTF-8 byte offset `base` in
/// `raw_content` into a raw-file UTF-8 byte delta.
fn utf16_offset_to_raw_byte_delta(raw_content: &str, base: usize, offset_u16: usize) -> usize {
    if let Some(end) = base.checked_add(offset_u16) {
        if raw_content.get(base..end).is_some_and(str::is_ascii) {
            return offset_u16;
        }
    }
    let mut raw_byte = 0usize;
    let mut raw_u16 = 0usize;
    if let Some(tail) = raw_content.get(base..) {
        for ch in tail.chars() {
            if raw_u16 >= offset_u16 {
                break;
            }
            raw_byte += ch.len_utf8();
            raw_u16 += ch.len_utf16();
        }
    }
    if raw_u16 < offset_u16 {
        raw_byte += offset_u16 - raw_u16;
    }
    raw_byte
}

/// Builds a map from UTF-8 byte offsets in a decoded expression `token_source` to raw-template
/// UTF-8 byte offsets starting at `base` whose UTF-16 distance from `base` matches the UTF-16
/// offset in `token_source`. Returns `None` on the fast path (exact slice match at `base`, or
/// both `token_source` and the matching raw slice are ASCII).
fn build_decoded_offset_map(
    token_source: &str,
    raw_content: &str,
    base: usize,
) -> Option<Vec<usize>> {
    if raw_content
        .get(base..)
        .is_some_and(|s| s.starts_with(token_source))
    {
        return None;
    }
    if token_source.is_ascii()
        && base
            .checked_add(token_source.len())
            .and_then(|end| raw_content.get(base..end))
            .is_some_and(str::is_ascii)
    {
        return None;
    }
    let mut map = vec![0usize; token_source.len() + 1];
    let mut raw_byte = base;
    let mut raw_u16 = 0usize;
    let mut input_u16 = 0usize;
    let mut raw_chars = raw_content
        .get(base..)
        .map(str::chars)
        .into_iter()
        .flatten();
    for (byte_idx, ch) in token_source.char_indices() {
        while raw_u16 < input_u16 {
            if let Some(rc) = raw_chars.next() {
                raw_byte += rc.len_utf8();
                raw_u16 += rc.len_utf16();
            } else {
                raw_byte += input_u16 - raw_u16;
                raw_u16 = input_u16;
            }
        }
        map[byte_idx] = raw_byte;
        input_u16 += ch.len_utf16();
    }
    while raw_u16 < input_u16 {
        if let Some(rc) = raw_chars.next() {
            raw_byte += rc.len_utf8();
            raw_u16 += rc.len_utf16();
        } else {
            raw_byte += input_u16 - raw_u16;
            raw_u16 = input_u16;
        }
    }
    map[token_source.len()] = raw_byte;
    Some(map)
}

/// JavaScript's `s.charAt(0).toUpperCase() + s.substring(1)`.
fn capitalize_first_js(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Upstream `getParseError`.
fn get_parse_error(
    message: &str,
    input: &str,
    location_text: &str,
    parse_source_span: &ParseSourceSpan,
) -> ParseError {
    let location_text = if location_text.is_empty() {
        String::new()
    } else {
        format!(" {location_text} ")
    };
    let location = get_location(parse_source_span);
    let error = format!("Parser Error: {message}{location_text}[{input}] in {location}");
    ParseError::new(parse_source_span.clone(), error)
}

/// Upstream `SimpleExpressionChecker`.
#[derive(Default)]
struct SimpleExpressionChecker {
    errors: Vec<String>,
}

impl AstVisitor for SimpleExpressionChecker {
    fn visit_pipe(&mut self, _ast: &BindingPipe) {
        self.errors.push("pipes".to_string());
    }
}

/// Upstream `getIndexMapForOriginalTemplate`: maps UTF-8 byte indexes in the decoded interpolation
/// input to UTF-16 code unit indexes in the original (entity-encoded) template.
fn get_index_map_for_original_template<T: InterpolatedToken>(
    interpolated_tokens: &[T],
) -> Vec<(usize, usize)> {
    let mut offset_map: Vec<(usize, usize)> = Vec::new();
    let mut consumed_in_original_template = 0;
    let mut consumed_in_input = 0;
    for current_token in interpolated_tokens {
        let parts = current_token.parts();
        if current_token.is_encoded_entity() {
            let decoded = parts.first().map_or(0, String::len);
            let encoded = parts.get(1).map_or(0, |s| s.encode_utf16().count());
            consumed_in_original_template += encoded;
            consumed_in_input += decoded;
        } else {
            let length_of_parts: usize = parts.iter().map(String::len).sum();
            let u16_length_of_parts: usize =
                parts.iter().map(|s| s.encode_utf16().count()).sum();
            consumed_in_input += length_of_parts;
            consumed_in_original_template += u16_length_of_parts;
        }
        // `Map.set` overwrites an existing key, keeping its insertion position.
        if let Some(entry) = offset_map.iter_mut().find(|(k, _)| *k == consumed_in_input) {
            entry.1 = consumed_in_original_template;
        } else {
            offset_map.push((consumed_in_input, consumed_in_original_template));
        }
    }
    offset_map
}
