//! Source locations, spans and parse errors.
//!
//! Port of `@angular/compiler/src/parse_util.ts`.
//!
//! Offsets are UTF-8 byte offsets into [`ParseSourceFile::content`], where upstream uses UTF-16
//! code unit indices. Columns are counted in UTF-16 code units, as upstream reports them, so the
//! `url@line:col` locations embedded in messages match upstream's text. The two only differ for
//! non-ASCII sources; diagnostics convert byte offsets to UTF-16 at the compiler-cli boundary.

use std::fmt;
use std::sync::Arc;

/// A source file being parsed (upstream `ParseSourceFile`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseSourceFile {
    pub content: String,
    pub url: String,
}

impl ParseSourceFile {
    pub fn new(content: impl Into<String>, url: impl Into<String>) -> Arc<Self> {
        Arc::new(Self {
            content: content.into(),
            url: url.into(),
        })
    }
}

/// A position in a [`ParseSourceFile`] (upstream `ParseLocation`).
#[derive(Clone)]
pub struct ParseLocation {
    pub file: Arc<ParseSourceFile>,
    /// UTF-8 byte offset into the file content.
    pub offset: usize,
    /// Zero-based line.
    pub line: usize,
    /// Zero-based column, in UTF-16 code units.
    pub col: usize,
}

impl ParseLocation {
    pub fn new(file: Arc<ParseSourceFile>, offset: usize, line: usize, col: usize) -> Self {
        Self {
            file,
            offset,
            line,
            col,
        }
    }

    /// Upstream `moveBy`: the location `delta` bytes away, stepping whole characters.
    pub fn move_by(&self, delta: isize) -> ParseLocation {
        let source = self.file.content.as_str();
        let len = source.len();
        let mut offset = self.offset;
        let mut line = self.line;
        let mut col = self.col;
        let mut delta = delta;
        while offset > 0 && delta < 0 {
            let ch = source[..offset].chars().next_back().unwrap_or('\0');
            offset -= ch.len_utf8();
            delta += ch.len_utf8() as isize;
            if ch == '\n' {
                line = line.saturating_sub(1);
                // Upstream: `source.substring(0, offset - 1).lastIndexOf('\n')`, and
                // `col = priorLine > 0 ? offset - priorLine : offset`.
                let prior_end = offset.saturating_sub(1);
                let prior_line = source[..floor_char_boundary(source, prior_end)].rfind('\n');
                col = match prior_line {
                    Some(prior) if prior > 0 => utf16_len(&source[prior..offset]),
                    _ => utf16_len(&source[..offset]),
                };
            } else {
                col = col.saturating_sub(ch.len_utf16());
            }
        }
        while offset < len && delta > 0 {
            let ch = source[offset..].chars().next().unwrap_or('\0');
            offset += ch.len_utf8();
            delta -= ch.len_utf8() as isize;
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += ch.len_utf16();
            }
        }
        ParseLocation::new(self.file.clone(), offset, line, col)
    }

    /// Upstream `getContext`: the source around the location, up to `max_chars` characters or
    /// `max_lines` lines on each side.
    pub fn get_context(&self, max_chars: usize, max_lines: usize) -> Option<(String, String)> {
        let content: Vec<(usize, char)> = self.file.content.char_indices().collect();
        if content.is_empty() {
            return Some((String::new(), String::new()));
        }
        let text = self.file.content.as_str();
        // Work in character indices, as upstream works in code units.
        let this_index = content
            .iter()
            .position(|(offset, _)| *offset >= self.offset)
            .unwrap_or(content.len());
        let mut start = this_index.min(content.len() - 1);
        let mut end = start;
        let mut ctx_chars = 0;
        let mut ctx_lines = 0;
        while ctx_chars < max_chars && start > 0 {
            start -= 1;
            ctx_chars += 1;
            if content[start].1 == '\n' {
                ctx_lines += 1;
                if ctx_lines == max_lines {
                    break;
                }
            }
        }
        ctx_chars = 0;
        ctx_lines = 0;
        while ctx_chars < max_chars && end < content.len() - 1 {
            end += 1;
            ctx_chars += 1;
            if content[end].1 == '\n' {
                ctx_lines += 1;
                if ctx_lines == max_lines {
                    break;
                }
            }
        }
        let byte = |index: usize| content.get(index).map_or(text.len(), |(offset, _)| *offset);
        let this_offset = self.offset.min(text.len());
        let before_start = byte(start).min(this_offset);
        Some((
            text[before_start..this_offset].to_string(),
            text[this_offset..byte(end + 1).max(this_offset)].to_string(),
        ))
    }
}

impl PartialEq for ParseLocation {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset
            && self.line == other.line
            && self.col == other.col
            && (Arc::ptr_eq(&self.file, &other.file) || self.file.url == other.file.url)
    }
}

impl fmt::Display for ParseLocation {
    /// Upstream `toString`: `url@line:col`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}:{}", self.file.url, self.line, self.col)
    }
}

impl fmt::Debug for ParseLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self, self.offset)
    }
}

/// A span of source text (upstream `ParseSourceSpan`).
#[derive(Clone, PartialEq)]
pub struct ParseSourceSpan {
    /// The start of the span, having skipped leading trivia.
    pub start: ParseLocation,
    pub end: ParseLocation,
    /// The start of the span without skipping leading trivia.
    pub full_start: ParseLocation,
    /// Additional information (such as identifier names) associated with the span.
    pub details: Option<String>,
}

impl ParseSourceSpan {
    pub fn new(start: ParseLocation, end: ParseLocation) -> Self {
        Self {
            full_start: start.clone(),
            start,
            end,
            details: None,
        }
    }

    pub fn with_full_start(
        start: ParseLocation,
        end: ParseLocation,
        full_start: ParseLocation,
        details: Option<String>,
    ) -> Self {
        Self {
            start,
            end,
            full_start,
            details,
        }
    }

    /// The span's byte range as an [`oxc_span::Span`].
    pub fn to_oxc_span(&self) -> oxc_span::Span {
        oxc_span::Span::new(self.start.offset as u32, self.end.offset as u32)
    }
}

impl fmt::Display for ParseSourceSpan {
    /// Upstream `toString`: the spanned source text.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let content = self.start.file.content.as_str();
        let start = self.start.offset.min(content.len());
        let end = self.end.offset.clamp(start, content.len());
        f.write_str(content.get(start..end).unwrap_or(""))
    }
}

impl fmt::Debug for ParseSourceSpan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start.offset, self.end.offset)?;
        if self.full_start.offset != self.start.offset {
            write!(f, "(full {})", self.full_start.offset)?;
        }
        write!(f, " {:?}", self.to_string())
    }
}

/// Upstream `ParseErrorLevel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseErrorLevel {
    Warning,
    Error,
}

impl ParseErrorLevel {
    fn name(self) -> &'static str {
        match self {
            ParseErrorLevel::Warning => "WARNING",
            ParseErrorLevel::Error => "ERROR",
        }
    }
}

/// An error found while parsing (upstream `ParseError`).
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    /// Location of the error.
    pub span: ParseSourceSpan,
    /// Error message.
    pub msg: String,
    /// Severity level of the error.
    pub level: ParseErrorLevel,
    /// Message of the error that caused this one, if any (upstream `relatedError`).
    pub related_error: Option<String>,
}

impl ParseError {
    pub fn new(span: ParseSourceSpan, msg: impl Into<String>) -> Self {
        Self::with_level(span, msg, ParseErrorLevel::Error)
    }

    pub fn with_level(
        span: ParseSourceSpan,
        msg: impl Into<String>,
        level: ParseErrorLevel,
    ) -> Self {
        Self {
            span,
            msg: msg.into(),
            level,
            related_error: None,
        }
    }

    /// Upstream `contextualMessage`.
    pub fn contextual_message(&self) -> String {
        match self.span.start.get_context(100, 3) {
            Some((before, after)) => format!(
                "{} (\"{}[{} ->]{}\")",
                self.msg,
                before,
                self.level.name(),
                after
            ),
            None => self.msg.clone(),
        }
    }
}

impl fmt::Display for ParseError {
    /// Upstream `toString`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let details = self
            .span
            .details
            .as_ref()
            .map(|d| format!(", {d}"))
            .unwrap_or_default();
        write!(
            f,
            "{}: {}{}",
            self.contextual_message(),
            self.span.start,
            details
        )
    }
}

impl std::error::Error for ParseError {}

/// Upstream `sanitizeIdentifier`: replaces every non-word character with `_`.
pub fn sanitize_identifier(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

fn floor_char_boundary(s: &str, mut index: usize) -> usize {
    index = index.min(s.len());
    while !s.is_char_boundary(index) {
        index -= 1;
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc(file: &Arc<ParseSourceFile>, offset: usize) -> ParseLocation {
        ParseLocation::new(file.clone(), 0, 0, 0).move_by(offset as isize)
    }

    #[test]
    fn move_by_tracks_lines_and_columns() {
        let file = ParseSourceFile::new("ab\ncd\nef", "file://");
        let l = loc(&file, 4);
        assert_eq!((l.offset, l.line, l.col), (4, 1, 1));
        let back = l.move_by(-2);
        assert_eq!((back.offset, back.line, back.col), (2, 0, 2));
    }

    #[test]
    fn error_to_string_includes_context_and_location() {
        let file = ParseSourceFile::new("<div>", "TestComp");
        let start = loc(&file, 1);
        let span = ParseSourceSpan::new(start.clone(), start.move_by(3));
        let error = ParseError::new(span, "Oops");
        assert_eq!(
            error.to_string(),
            "Oops (\"<[ERROR ->]div>\"): TestComp@0:1"
        );
    }
}
