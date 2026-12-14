//! The source map of a compiled file (`<file>.ng.ts.map`), mapping the emitted code back to the
//! file it was compiled from.
//!
//! The TS pipeline edits a file's text through a `MagicString` and writes the map
//! `s.generateMap({source, file, includeContent: true})` returns (`ngp.ts`), a map at
//! MagicString's default (`hires: false`) resolution. The emit here applies the same operations as
//! [`SourceEdit`]s, so this replays them over MagicString's model of the text and ports the map
//! generation (`MagicString.generateDecodedMap`, its `Mappings` and the `SourceMap` it wraps,
//! magic-string 1.2) over that model:
//!
//! - The original text is split into chunks at every position an operation touched: both ends
//!   of a removed or overwritten range, and the position text was inserted at
//!   (`MagicString._split`).
//! - A chunk carried over unedited gets a segment at its first character and at the first
//!   character of each line it continues on (`Mappings.addUneditedChunk`).
//! - An overwritten chunk gets a segment, pointing at the chunk's start, at the start of its
//!   replacement and at the start of each line the replacement continues on
//!   (`Mappings.addEdit`); a removed one gets none.
//! - Inserted text only moves the generated position (`Mappings.advance`).
//!
//! Lines and columns count UTF-16 code units, as MagicString (a JavaScript string) does and as
//! the map's consumers (`ng_vfs_plugin`, TypeScript) read them.

use std::sync::Arc;

use crate::transform::SourceEdit;

/// The source file an [`EditMapping`] points to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MappingSource {
    /// The primary file being compiled (source index `0` in the emitted map).
    Original,
    /// An external template file referenced via `templateUrl`, with its URL and content.
    External {
        url: String,
        content: Option<Arc<str>>,
    },
}

/// A fine-grained source-map point inside a [`SourceEdit`]'s `replacement` text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditMapping {
    /// UTF-8 byte offset within `SourceEdit::replacement`.
    pub offset: usize,
    /// The source file this point maps back to.
    pub source: MappingSource,
    /// Zero-based line in the source file.
    pub line: u32,
    /// Zero-based UTF-16 column in the source file.
    pub column: u32,
}

/// The options of `MagicString.generateMap` the TS pipeline sets.
#[derive(Clone, Copy, Debug, Default)]
pub struct SourceMapOptions<'a> {
    /// `file`: the generated file's name. Only its last path segment is recorded.
    pub file: Option<&'a str>,
    /// `source`: the original file's path, recorded relative to `file`.
    pub source: Option<&'a str>,
    /// `includeContent`: whether the original text is recorded as the source's content.
    pub include_content: bool,
}

/// A decoded mapping segment: the generated column, the source index, and the original line and
/// column, all zero-based.
pub type Segment = [u32; 4];

/// A version 3 source map, with its mappings decoded (MagicString's `DecodedSourceMap`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceMap {
    pub file: Option<String>,
    pub sources: Vec<String>,
    pub sources_content: Option<Vec<String>>,
    pub names: Vec<String>,
    /// The segments of each generated line.
    pub mappings: Vec<Vec<Segment>>,
}

impl SourceMap {
    /// The `mappings` field: the segments encoded as Base64 VLQ (`encode` in
    /// `@jridgewell/sourcemap-codec`).
    pub fn encoded_mappings(&self) -> String {
        let mut out = String::new();
        // Relative to the previous segment of the map, except the generated column, which is
        // relative to the previous segment of its line.
        let (mut source_index, mut source_line, mut source_column) = (0i64, 0i64, 0i64);
        for (line_index, line) in self.mappings.iter().enumerate() {
            if line_index > 0 {
                out.push(';');
            }
            let mut generated_column = 0i64;
            for (segment_index, segment) in line.iter().enumerate() {
                if segment_index > 0 {
                    out.push(',');
                }
                let [column, index, original_line, original_column] = segment.map(i64::from);
                encode_vlq(column - generated_column, &mut out);
                generated_column = column;
                encode_vlq(index - source_index, &mut out);
                source_index = index;
                encode_vlq(original_line - source_line, &mut out);
                source_line = original_line;
                encode_vlq(original_column - source_column, &mut out);
                source_column = original_column;
            }
        }
        out
    }

    /// The map as `SourceMap.toString()` serializes it (`JSON.stringify` of its fields, in
    /// their order: `version`, `file`, `sources`, `sourcesContent`, `names`, `mappings`; a field
    /// that is `undefined` is left out).
    pub fn to_json(&self) -> String {
        let string = |s: &str| serde_json::to_string(s).expect("a string serializes");
        let list = |items: &[String]| {
            let items: Vec<String> = items.iter().map(|s| string(s)).collect();
            format!("[{}]", items.join(","))
        };
        let mut out = String::from("{\"version\":3");
        if let Some(file) = &self.file {
            out.push_str(",\"file\":");
            out.push_str(&string(file));
        }
        out.push_str(",\"sources\":");
        out.push_str(&list(&self.sources));
        if let Some(sources_content) = &self.sources_content {
            out.push_str(",\"sourcesContent\":");
            out.push_str(&list(sources_content));
        }
        out.push_str(",\"names\":");
        out.push_str(&list(&self.names));
        out.push_str(",\"mappings\":");
        out.push_str(&string(&self.encoded_mappings()));
        out.push('}');
        out
    }
}

const BASE64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `encodeInteger` (`@jridgewell/sourcemap-codec`): `value` as a Base64 VLQ, the sign in the
/// lowest bit and five bits per digit, least significant first.
fn encode_vlq(value: i64, out: &mut String) {
    let mut num: u64 = if value < 0 {
        ((-value as u64) << 1) | 1
    } else {
        (value as u64) << 1
    };
    loop {
        let mut digit = (num & 31) as usize;
        num >>= 5;
        if num > 0 {
            digit |= 32;
        }
        out.push(BASE64_CHARS[digit] as char);
        if num == 0 {
            break;
        }
    }
}

/// `getRelativePath` (magic-string): `to` relative to the directory of `from`, both split on
/// `/` and `\` and compared segment by segment.
fn relative_path(from: &str, to: &str) -> String {
    let mut from_parts: Vec<&str> = from.split(['/', '\\']).collect();
    let mut to_parts: Vec<&str> = to.split(['/', '\\']).collect();
    from_parts.pop();
    // JavaScript compares `fromParts[0] === toParts[0]`, which also holds once both are
    // exhausted (`undefined === undefined`); the shift then leaves them empty.
    while from_parts.first() == to_parts.first() {
        if from_parts.is_empty() {
            break;
        }
        from_parts.remove(0);
        to_parts.remove(0);
    }
    from_parts
        .iter()
        .map(|_| "..")
        .chain(to_parts)
        .collect::<Vec<_>>()
        .join("/")
}

/// The UTF-16 length of the character a UTF-8 byte starts, or 0 for a continuation byte: what
/// a byte adds to a JavaScript string index.
fn utf16_units(byte: u8) -> u32 {
    match byte {
        0x00..=0x7f => 1,
        0x80..=0xbf => 0,
        0xc0..=0xef => 1,
        _ => 2,
    }
}

/// MagicString's `Mappings`: the segments of the generated text, built as the text is walked.
struct Mappings {
    raw: Vec<Vec<Segment>>,
    generated_column: u32,
}

impl Mappings {
    fn new() -> Self {
        Self {
            raw: vec![Vec::new()],
            generated_column: 0,
        }
    }

    fn new_line(&mut self) {
        self.raw.push(Vec::new());
        self.generated_column = 0;
    }

    fn push(&mut self, line: u32, column: u32) {
        self.push_with_source(0, line, column);
    }

    fn push_with_source(&mut self, source_index: u32, line: u32, column: u32) {
        let generated_column = self.generated_column;
        let line_segments = self.raw.last_mut().expect("there is always a line");
        if let Some(last) = line_segments.last_mut() {
            if last[0] == generated_column {
                // Equal generated column: the later segment wins (matches TS OutputSourceMapBuilder).
                *last = [generated_column, source_index, line, column];
                return;
            }
        }
        line_segments.push([generated_column, source_index, line, column]);
    }

    /// Walks inserted text containing fine-grained [`EditMapping`] points, advancing the
    /// generated position and emitting segments for each point.
    fn add_mapped_insertion(
        &mut self,
        text: &str,
        edit_mappings: &[EditMapping],
        sources: &mut Vec<String>,
        sources_content: &mut Option<Vec<String>>,
    ) {
        let mut ordered: Vec<&EditMapping> = edit_mappings
            .iter()
            .filter(|m| m.offset <= text.len() && text.is_char_boundary(m.offset))
            .collect();
        ordered.sort_by_key(|m| m.offset);

        let mut pos = 0;
        for m in ordered {
            if m.offset > pos {
                self.advance(&text[pos..m.offset]);
                pos = m.offset;
            }
            let source_index = resolve_source_index(&m.source, sources, sources_content);
            self.push_with_source(source_index, m.line, m.column);
        }
        if pos < text.len() {
            self.advance(&text[pos..]);
        }
    }

    /// `advance`: moves past generated text that maps to nothing.
    fn advance(&mut self, text: &str) {
        let mut lines = text.split('\n');
        let first = lines.next().unwrap_or_default();
        let mut last = first;
        let mut multiline = false;
        for line in lines {
            self.raw.push(Vec::new());
            last = line;
            multiline = true;
        }
        if multiline {
            self.generated_column = 0;
        }
        self.generated_column += last.encode_utf16().count() as u32;
    }

    /// `addEdit`: the replacement of an overwritten chunk starting at `(line, column)`.
    fn add_edit(&mut self, content: &str, line: u32, column: u32) {
        if content.is_empty() {
            return;
        }
        // A segment at the start of each line of the replacement, except an empty last line
        // (the replacement ends with a newline).
        let mut previous_line_end = None;
        let last_index = content.len() - 1;
        for (newline, _) in content.match_indices('\n') {
            if newline >= last_index {
                break;
            }
            self.push(line, column);
            self.new_line();
            previous_line_end = Some(newline);
        }
        self.push(line, column);
        self.advance(&content[previous_line_end.map_or(0, |end| end + 1)..]);
    }

    /// `addUneditedChunk`: the original text of a chunk carried over unedited, starting at
    /// `(line, column)` in the original.
    fn add_unedited_chunk(&mut self, text: &str, mut line: u32, mut column: u32) {
        let mut first = true;
        for &byte in text.as_bytes() {
            if byte == b'\n' {
                line += 1;
                column = 0;
                self.new_line();
                first = true;
                continue;
            }
            let units = utf16_units(byte);
            if units == 0 {
                continue;
            }
            if first {
                self.push(line, column);
                first = false;
            }
            column += units;
            self.generated_column += units;
        }
    }
}

/// `getLocator`: the zero-based line and UTF-16 column of byte offsets into a text.
struct Locator<'a> {
    text: &'a str,
    line_starts: Vec<usize>,
}

impl<'a> Locator<'a> {
    fn new(text: &'a str) -> Self {
        let line_starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        Self { text, line_starts }
    }

    fn locate(&self, offset: usize) -> (u32, u32) {
        let line = self.line_starts.partition_point(|&start| start <= offset) - 1;
        let column = self.text[self.line_starts[line]..offset]
            .encode_utf16()
            .count();
        (line as u32, column as u32)
    }
}

/// `MagicString.generateDecodedMap({...options, hires: false})` of the MagicString the TS
/// pipeline edits `original` with, given the edits the emit applied to it (sorted by start, then
/// end, as [`crate::TransformOutput::edits`] holds them).
pub fn generate_map(original: &str, edits: &[SourceEdit], options: SourceMapOptions) -> SourceMap {
    // The chunk boundaries. Removing an empty range is a no-op that splits nothing
    // (`MagicString.remove`).
    let mut boundaries: Vec<usize> = edits
        .iter()
        .filter(|edit| edit.start != edit.end || !edit.replacement.is_empty())
        .flat_map(|edit| [edit.start, edit.end])
        .filter(|&offset| offset > 0 && offset < original.len())
        .collect();
    boundaries.sort_unstable();
    boundaries.dedup();

    let locator = Locator::new(original);
    let mut mappings = Mappings::new();
    // Carries `original[from..to]` over unedited, chunk by chunk.
    let unedited = |mappings: &mut Mappings, from: usize, to: usize| {
        if from >= to {
            return;
        }
        let first = boundaries.partition_point(|&b| b <= from);
        let mut start = from;
        for &end in boundaries[first..].iter().take_while(|&&b| b < to) {
            let (line, column) = locator.locate(start);
            mappings.add_unedited_chunk(&original[start..end], line, column);
            start = end;
        }
        let (line, column) = locator.locate(start);
        mappings.add_unedited_chunk(&original[start..to], line, column);
    };

    let file = options.file;
    let mut sources = vec![match options.source {
        Some(source) => relative_path(file.unwrap_or(""), source),
        None => file.unwrap_or("").to_string(),
    }];
    let mut sources_content = options.include_content.then(|| vec![original.to_string()]);

    let mut cursor = 0;
    for edit in edits {
        unedited(&mut mappings, cursor, edit.start);
        if edit.start < edit.end && edit.start >= cursor {
            // An overwritten (or, with an empty replacement, removed) range.
            let (line, column) = locator.locate(edit.start);
            mappings.add_edit(&edit.replacement, line, column);
        } else if !edit.mappings.is_empty() {
            // Text inserted at a position carrying fine-grained template source mappings.
            mappings.add_mapped_insertion(
                &edit.replacement,
                &edit.mappings,
                &mut sources,
                &mut sources_content,
            );
        } else {
            // Text inserted at a position (a chunk's intro or outro).
            mappings.advance(&edit.replacement);
        }
        cursor = cursor.max(edit.end).max(edit.start);
    }
    unedited(&mut mappings, cursor, original.len());

    SourceMap {
        file: file.map(|file| file.rsplit(['/', '\\']).next().unwrap_or(file).to_string()),
        sources,
        sources_content,
        names: Vec::new(),
        mappings: mappings.raw,
    }
}

fn resolve_source_index(
    source: &MappingSource,
    sources: &mut Vec<String>,
    sources_content: &mut Option<Vec<String>>,
) -> u32 {
    match source {
        MappingSource::Original => 0,
        MappingSource::External { url, content } => {
            if let Some(idx) = sources.iter().position(|s| s == url) {
                return idx as u32;
            }
            let idx = sources.len() as u32;
            sources.push(url.clone());
            if let Some(contents) = sources_content.as_mut() {
                contents.push(content.as_deref().unwrap_or("").to_string());
            }
            idx
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(start: usize, end: usize, replacement: &str) -> SourceEdit {
        SourceEdit {
            start,
            end,
            replacement: replacement.to_string(),
            mappings: Vec::new(),
        }
    }

    #[test]
    fn vlq_encodes_like_sourcemap_codec() {
        let encode = |value| {
            let mut out = String::new();
            encode_vlq(value, &mut out);
            out
        };
        assert_eq!(encode(0), "A");
        assert_eq!(encode(1), "C");
        assert_eq!(encode(-1), "D");
        assert_eq!(encode(15), "e");
        assert_eq!(encode(16), "gB");
        assert_eq!(encode(-16), "hB");
        assert_eq!(encode(1000), "w+B");
    }

    #[test]
    fn relative_path_matches_magic_string() {
        assert_eq!(relative_path("foo.ng.ts", "foo.ts"), "foo.ts");
        assert_eq!(relative_path("a/foo.ng.ts", "a/foo.ts"), "foo.ts");
        assert_eq!(relative_path("out/foo.ts", "src/foo.ts"), "../src/foo.ts");
        assert_eq!(relative_path("", "foo.ts"), "foo.ts");
    }

    #[test]
    fn unchanged_text_maps_each_line_start() {
        let map = generate_map("ab\n\ncd\n", &[], SourceMapOptions::default());
        assert_eq!(
            map.mappings,
            vec![vec![[0, 0, 0, 0]], vec![], vec![[0, 0, 2, 0]], vec![]]
        );
        assert_eq!(map.encoded_mappings(), "AAAA;;AAEA;");
    }

    #[test]
    fn insertion_splits_the_chunk_and_shifts_the_columns() {
        // `s.appendLeft(2, 'XY')` on `abcd`.
        let map = generate_map("abcd", &[edit(2, 2, "XY")], SourceMapOptions::default());
        assert_eq!(map.mappings, vec![vec![[0, 0, 0, 0], [4, 0, 0, 2]]]);
    }

    #[test]
    fn multiline_insertion_moves_to_new_lines() {
        let map = generate_map(
            "ab\ncd",
            &[edit(3, 3, "X\nY\n")],
            SourceMapOptions::default(),
        );
        assert_eq!(
            map.mappings,
            vec![vec![[0, 0, 0, 0]], vec![], vec![], vec![[0, 0, 1, 0]]]
        );
    }

    #[test]
    fn removal_maps_nothing_and_overwrite_maps_its_start() {
        // `s.remove(1, 2)` and `s.overwrite(3, 5, 'P\nQ')` on `abcdef`.
        let map = generate_map(
            "abcdef",
            &[edit(1, 2, ""), edit(3, 5, "P\nQ")],
            SourceMapOptions::default(),
        );
        assert_eq!(
            map.mappings,
            vec![
                vec![[0, 0, 0, 0], [1, 0, 0, 2], [2, 0, 0, 3]],
                vec![[0, 0, 0, 3], [1, 0, 0, 5]]
            ]
        );
    }

    #[test]
    fn columns_count_utf16_code_units() {
        let map = generate_map("é😀x", &[edit(6, 6, "!")], SourceMapOptions::default());
        // `é` is one code unit and `😀` two, so `x` is at column 3, both in the original and,
        // after the one-unit insertion before it, at column 4 of the output.
        assert_eq!(map.mappings, vec![vec![[0, 0, 0, 0], [4, 0, 0, 3]]]);
    }

    #[test]
    fn json_matches_magic_string_field_order() {
        // `generateMap({file: 'dir/foo.ng.ts', source: 'foo.ts', includeContent: true})`, whose
        // `source` is recorded relative to the directory of `file`.
        let map = generate_map(
            "a\"\n",
            &[],
            SourceMapOptions {
                file: Some("dir/foo.ng.ts"),
                source: Some("foo.ts"),
                include_content: true,
            },
        );
        assert_eq!(
            map.to_json(),
            r#"{"version":3,"file":"foo.ng.ts","sources":["../foo.ts"],"sourcesContent":["a\"\n"],"names":[],"mappings":"AAAA;"}"#
        );
    }

    #[test]
    fn mapped_insertions_add_external_sources_and_preserve_unedited_boundaries() {
        let original = "export class C {}";
        let ext_content: Arc<str> = Arc::from("<div>hi</div>");
        let insertion = "\n  i0.ɵɵelementStart(0, 'div');\n";
        let start_off = insertion.find("i0.").unwrap();
        let end_off = insertion.find(';').unwrap();
        let mapped_edit = SourceEdit {
            start: original.len() - 1, // right before `}`
            end: original.len() - 1,
            replacement: insertion.to_string(),
            mappings: vec![
                EditMapping {
                    offset: start_off,
                    source: MappingSource::External {
                        url: "/cmp.html".to_string(),
                        content: Some(Arc::clone(&ext_content)),
                    },
                    line: 0,
                    column: 0,
                },
                EditMapping {
                    offset: end_off,
                    source: MappingSource::External {
                        url: "/cmp.html".to_string(),
                        content: Some(Arc::clone(&ext_content)),
                    },
                    line: 0,
                    column: 5,
                },
                // Trailing mapping at exact boundary before unedited `}` must yield to unedited `}`.
                EditMapping {
                    offset: insertion.len(),
                    source: MappingSource::External {
                        url: "/cmp.html".to_string(),
                        content: Some(Arc::clone(&ext_content)),
                    },
                    line: 0,
                    column: 5,
                },
            ],
        };
        let map = generate_map(
            original,
            &[mapped_edit],
            SourceMapOptions {
                file: None,
                source: Some("/cmp.ts"),
                include_content: true,
            },
        );
        assert_eq!(
            map.sources,
            vec!["/cmp.ts".to_string(), "/cmp.html".to_string()]
        );
        assert_eq!(
            map.sources_content.as_deref(),
            Some(&[original.to_string(), ext_content.to_string()][..])
        );
        // Line 0: `export class C {` -> [0, 0, 0, 0]
        assert_eq!(map.mappings[0], vec![[0, 0, 0, 0]]);
        // Line 1: `  i0.ɵɵelementStart(0, 'div');` -> start at col 2, end at col 29 pointing to source 1
        assert_eq!(map.mappings[1], vec![[2, 1, 0, 0], [29, 1, 0, 5]]);
        // Line 2: `}` -> unedited chunk at col 0 wins over trailing edit mapping!
        assert_eq!(map.mappings[2], vec![[0, 0, 0, 16]]);
    }
}
