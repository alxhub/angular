//! UTF-16 position/offset utilities, path canonicalization, and TCB path helpers.

use crate::lsp_types::{Position, Range};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Returns UTF-16 code-unit start offsets of each line in `text`.
pub fn get_line_starts_utf16(text: &str) -> Vec<usize> {
    let mut starts = vec![0usize];
    let mut utf16_offset = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        utf16_offset += ch.len_utf16();
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
                utf16_offset += 1;
            }
            starts.push(utf16_offset);
        } else if ch == '\n' {
            starts.push(utf16_offset);
        }
    }
    starts
}

/// Converts a UTF-16 offset in `text` to an LSP `Position` (0-based line, UTF-16 character).
pub fn utf16_offset_to_position(text: &str, offset: usize) -> Position {
    let starts = get_line_starts_utf16(text);
    let line = match starts.binary_search(&offset) {
        Ok(i) => i,
        Err(i) => i.saturating_sub(1),
    };
    let line_start = starts[line];
    Position::new(line as u32, offset.saturating_sub(line_start) as u32)
}

/// Converts an LSP `Position` (0-based line, UTF-16 character) to a UTF-16 offset in `text`.
pub fn position_to_utf16_offset(text: &str, pos: Position) -> usize {
    let starts = get_line_starts_utf16(text);
    let line_idx = (pos.line as usize).min(starts.len().saturating_sub(1));
    let total_utf16: usize = text.encode_utf16().count();
    (starts[line_idx] + pos.character as usize).min(total_utf16)
}

/// Converts a UTF-8 byte offset in `text` to a UTF-16 code-unit offset.
pub fn utf8_to_utf16_offset(text: &str, byte_offset: usize) -> usize {
    let clamped = clamp_to_char_boundary(text, byte_offset);
    text[..clamped].encode_utf16().count()
}

/// Converts a UTF-16 code-unit offset in `text` to a UTF-8 byte offset.
pub fn utf16_to_utf8_offset(text: &str, utf16_offset: usize) -> usize {
    let mut seen = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        if seen >= utf16_offset {
            return byte_idx;
        }
        seen += ch.len_utf16();
    }
    text.len()
}

/// Converts a UTF-8 byte offset in `text` directly to an LSP `Position`.
pub fn byte_offset_to_position(text: &str, byte_offset: usize) -> Position {
    let utf16 = utf8_to_utf16_offset(text, byte_offset);
    utf16_offset_to_position(text, utf16)
}

/// Converts an LSP `Position` directly to a UTF-8 byte offset in `text`.
pub fn position_to_byte_offset(text: &str, pos: Position) -> usize {
    let utf16 = position_to_utf16_offset(text, pos);
    utf16_to_utf8_offset(text, utf16)
}

/// Converts a UTF-8 byte span `(start, end)` in `text` to an LSP `Range`.
pub fn byte_span_to_range(text: &str, start: usize, end: usize) -> Range {
    Range::new(
        byte_offset_to_position(text, start),
        byte_offset_to_position(text, end),
    )
}

/// Converts a UTF-16 span `(start, end)` in `text` to an LSP `Range`.
pub fn utf16_span_to_range(text: &str, start: usize, end: usize) -> Range {
    Range::new(
        utf16_offset_to_position(text, start),
        utf16_offset_to_position(text, end),
    )
}

fn clamp_to_char_boundary(text: &str, byte_offset: usize) -> usize {
    let mut idx = byte_offset.min(text.len());
    while idx > 0 && !text.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

/// Returns the `.ngtypecheck.ts` path corresponding to a TypeScript file path.
pub fn get_tcb_path(ts_file_path: &str) -> String {
    if let Some(stem) = ts_file_path.strip_suffix(".ts") {
        format!("{stem}.ngtypecheck.ts")
    } else {
        format!("{ts_file_path}.ngtypecheck.ts")
    }
}

/// Reverses [`get_tcb_path`], turning `foo.ngtypecheck.ts` back into `foo.ts`.
pub fn tcb_path_to_ts_path(tcb_path: &str) -> Option<String> {
    if let Some(stem) = tcb_path.strip_suffix(".ts.ngtypecheck.ts") {
        return Some(format!("{stem}.ts"));
    }
    tcb_path
        .strip_suffix(".ngtypecheck.ts")
        .map(|stem| format!("{stem}.ts"))
}

/// Constructs the class key (`ClassName:spanStart`) matching `makeClassKey` in `compiler-utils.ts`.
pub fn make_class_key(class_name: &str, span_start: u32) -> String {
    format!("{class_name}:{span_start}")
}

/// Canonicalizes a filesystem path, resolving symlinks when present (falling back to parent dir
/// canonicalization for virtual/non-existent files like `.ngtypecheck.ts`).
pub fn canonicalize_path(file_path: &str) -> String {
    let normalized = file_path.replace('\\', "/");
    let p = Path::new(&normalized);
    if let Ok(real) = std::fs::canonicalize(p) {
        return real.to_string_lossy().replace('\\', "/");
    }
    if let (Some(parent), Some(name)) = (p.parent(), p.file_name()) {
        if let Ok(real_parent) = std::fs::canonicalize(parent) {
            return real_parent.join(name).to_string_lossy().replace('\\', "/");
        }
    }
    PathBuf::from(normalized)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Finds the closest `/*start,end*/` span comment in `tcb_code` to `target_byte_pos`.
/// Returns the parsed UTF-16 `(start, end)` offsets encoded in the comment.
pub fn get_template_location_from_tcb_location(
    tcb_code: &str,
    target_byte_pos: usize,
) -> Option<(usize, usize)> {
    static SPAN_RE: OnceLock<Regex> = OnceLock::new();
    let re = SPAN_RE.get_or_init(|| Regex::new(r"/\*(\d+),(\d+)\*/").unwrap());

    let mut best: Option<(usize, usize)> = None;
    let mut min_distance = usize::MAX;

    for cap in re.captures_iter(tcb_code) {
        let m = cap.get(0)?;
        let comment_pos = m.start();
        let distance = comment_pos.abs_diff(target_byte_pos);
        if distance < min_distance {
            min_distance = distance;
            let start = cap.get(1)?.as_str().parse::<usize>().ok()?;
            let end = cap.get(2)?.as_str().parse::<usize>().ok()?;
            best = Some((start, end));
        } else {
            break;
        }
    }
    best
}

/// Inclusive range containment (`start <= pos && pos <= end`).
pub fn is_within(pos: usize, start: usize, end: usize) -> bool {
    start <= pos && pos <= end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_and_offset_conversions_handle_multibyte_and_crlf() {
        let text = "a😀b\r\ncde";
        // UTF-16: 'a'(0), '😀'(1..3), 'b'(3), '\r'(4), '\n'(5), 'c'(6)
        assert_eq!(utf16_offset_to_position(text, 3), Position::new(0, 3));
        assert_eq!(utf16_offset_to_position(text, 6), Position::new(1, 0));
        assert_eq!(position_to_utf16_offset(text, Position::new(1, 2)), 8);
        assert_eq!(byte_offset_to_position(text, text.find('b').unwrap()), Position::new(0, 3));
        assert_eq!(position_to_byte_offset(text, Position::new(0, 3)), text.find('b').unwrap());
    }

    #[test]
    fn finds_closest_span_comment() {
        let tcb = "var _t1 = ctx.title /*10,15*/; ctx.other /*30,35*/;";
        assert_eq!(get_template_location_from_tcb_location(tcb, 14), Some((10, 15)));
        assert_eq!(get_template_location_from_tcb_location(tcb, 36), Some((30, 35)));
    }
}
