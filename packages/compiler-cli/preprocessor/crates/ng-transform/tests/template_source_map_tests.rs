//! End-to-end integration tests verifying fine-grained template source-map spans emitted by
//! `ng-transform` + `ng-template-pipeline` for inline templates, i18n `$localize` messages,
//! bindings, interpolations, pipes, structural directives, escape sequences, and external
//! `templateUrl` templates.

use std::collections::HashMap;

use ng_transform::source_map::{generate_map, SourceMap, SourceMapOptions};
use ng_transform::{transform_component_file_with_diagnostics, TransformOptions};

/// A decoded mapping segment with resolved source URL.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DecodedSegment {
    gen_line: u32,
    gen_col: u32,
    source: String,
    orig_line: u32,
    orig_col: u32,
}

fn decode_map(map: &SourceMap) -> Vec<DecodedSegment> {
    let mut out = Vec::new();
    for (line_idx, line) in map.mappings.iter().enumerate() {
        for &[gen_col, src_idx, orig_line, orig_col] in line {
            out.push(DecodedSegment {
                gen_line: line_idx as u32,
                gen_col,
                source: map.sources[src_idx as usize].clone(),
                orig_line,
                orig_col,
            });
        }
    }
    out
}

/// Converts a `(zero-based line, zero-based UTF-16 column)` into a UTF-8 byte offset in `text`.
fn line_col_to_byte_offset(text: &str, target_line: u32, target_col: u32) -> usize {
    let mut line = 0u32;
    let mut col = 0u32;
    for (idx, ch) in text.char_indices() {
        if line == target_line && col == target_col {
            return idx;
        }
        if ch == '\n' {
            if line == target_line {
                return idx;
            }
            line += 1;
            col = 0;
        } else {
            col += ch.len_utf16() as u32;
        }
    }
    text.len()
}

/// Finds `(line, utf16_col)` of the first occurrence of `needle` inside `haystack`.
fn find_line_col(haystack: &str, needle: &str) -> (u32, u32) {
    let byte_off = haystack
        .find(needle)
        .unwrap_or_else(|| panic!("Could not find {needle:?} in:\n{haystack}"));
    let prefix = &haystack[..byte_off];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() as u32;
    let line_start = prefix.rfind('\n').map_or(0, |i| i + 1);
    let col = prefix[line_start..].encode_utf16().count() as u32;
    (line, col)
}

struct CompiledWithMap {
    code: String,
    map: SourceMap,
    segments: Vec<DecodedSegment>,
    sources_by_url: HashMap<String, String>,
}

impl CompiledWithMap {
    /// Like [`Self::assert_maps_to`], searching starting from the first occurrence of `anchor`.
    fn assert_maps_to_after(
        &self,
        anchor: &str,
        generated_needle: &str,
        expected_source: &str,
        expected_original: &str,
    ) {
        let anchor_byte = self
            .code
            .find(anchor)
            .unwrap_or_else(|| panic!("Could not find anchor {anchor:?} in:\n{}", self.code));
        let rel_byte = self.code[anchor_byte..]
            .find(generated_needle)
            .unwrap_or_else(|| {
                panic!(
                    "Could not find {generated_needle:?} after {anchor:?} in:\n{}",
                    self.code
                )
            });
        let byte_start = anchor_byte + rel_byte;
        self.assert_maps_to_at(
            byte_start,
            generated_needle,
            expected_source,
            expected_original,
            false,
        );
    }

    /// Like [`Self::assert_exact_span`], searching starting from the first occurrence of `anchor`.
    fn assert_exact_span_after(
        &self,
        anchor: &str,
        generated_needle: &str,
        expected_source: &str,
        expected_original: &str,
    ) {
        let anchor_byte = self
            .code
            .find(anchor)
            .unwrap_or_else(|| panic!("Could not find anchor {anchor:?} in:\n{}", self.code));
        let rel_byte = self.code[anchor_byte..]
            .find(generated_needle)
            .unwrap_or_else(|| {
                panic!(
                    "Could not find {generated_needle:?} after {anchor:?} in:\n{}",
                    self.code
                )
            });
        let byte_start = anchor_byte + rel_byte;
        self.assert_maps_to_at(
            byte_start,
            generated_needle,
            expected_source,
            expected_original,
            true,
        );
    }

    fn assert_maps_to(
        &self,
        generated_needle: &str,
        expected_source: &str,
        expected_original: &str,
    ) {
        let byte_start = self
            .code
            .find(generated_needle)
            .unwrap_or_else(|| panic!("Could not find {generated_needle:?} in:\n{}", self.code));
        self.assert_maps_to_at(
            byte_start,
            generated_needle,
            expected_source,
            expected_original,
            false,
        );
    }

    fn assert_exact_span(
        &self,
        generated_needle: &str,
        expected_source: &str,
        expected_original: &str,
    ) {
        let byte_start = self
            .code
            .find(generated_needle)
            .unwrap_or_else(|| panic!("Could not find {generated_needle:?} in:\n{}", self.code));
        self.assert_maps_to_at(
            byte_start,
            generated_needle,
            expected_source,
            expected_original,
            true,
        );
    }

    fn assert_maps_to_at(
        &self,
        byte_start: usize,
        generated_needle: &str,
        expected_source: &str,
        expected_original: &str,
        check_end: bool,
    ) {
        let prefix = &self.code[..byte_start];
        let gen_line = prefix.bytes().filter(|&b| b == b'\n').count() as u32;
        let line_start = prefix.rfind('\n').map_or(0, |i| i + 1);
        let gen_col = prefix[line_start..].encode_utf16().count() as u32;

        let seg_idx = self
            .segments
            .iter()
            .position(|s| s.gen_line == gen_line && s.gen_col == gen_col)
            .unwrap_or_else(|| {
                let on_line: Vec<_> = self
                    .segments
                    .iter()
                    .filter(|s| s.gen_line == gen_line)
                    .collect();
                panic!(
                    "No exact segment at {gen_line}:{gen_col} for generated {generated_needle:?}.\n\
                     Segments on line {gen_line}: {on_line:#?}\n\
                     Generated code:\n{}",
                    self.code
                )
            });
        let seg = &self.segments[seg_idx];
        assert_eq!(
            seg.source, expected_source,
            "Wrong source for generated {generated_needle:?}"
        );
        let src_text = self
            .sources_by_url
            .get(&seg.source)
            .unwrap_or_else(|| panic!("Missing source content for {}", seg.source));
        let start_byte = line_col_to_byte_offset(src_text, seg.orig_line, seg.orig_col);
        let actual_prefix = &src_text[start_byte..];
        assert!(
            actual_prefix.starts_with(expected_original),
            "For generated {generated_needle:?} at {gen_line}:{gen_col}, expected original to \
             start with {expected_original:?}, but got {:?} (at {}:{}:{})",
            &actual_prefix[..actual_prefix.len().min(expected_original.len() + 20)],
            seg.source,
            seg.orig_line,
            seg.orig_col,
        );

        if check_end {
            let byte_end = byte_start + generated_needle.len();
            let prefix_end = &self.code[..byte_end];
            let end_line = prefix_end.bytes().filter(|&b| b == b'\n').count() as u32;
            let end_line_start = prefix_end.rfind('\n').map_or(0, |i| i + 1);
            let end_col = prefix_end[end_line_start..].encode_utf16().count() as u32;

            let end_seg = self
                .segments
                .iter()
                .find(|s| s.gen_line == end_line && s.gen_col == end_col)
                .unwrap_or_else(|| {
                    panic!(
                        "No end segment at {end_line}:{end_col} immediately after {generated_needle:?}\n\
                         Generated code:\n{}",
                        self.code
                    )
                });
            assert_eq!(end_seg.source, expected_source);
            let orig_end = line_col_to_byte_offset(src_text, end_seg.orig_line, end_seg.orig_col);
            assert_eq!(
                &src_text[start_byte..orig_end],
                expected_original,
                "Exact mapped span mismatch for generated {generated_needle:?}"
            );
        }
    }
}

fn compile_with_map(
    file_path: &str,
    source: &str,
    external_resources: HashMap<String, String>,
) -> CompiledWithMap {
    let options = TransformOptions {
        external_resources: external_resources.clone(),
        ..Default::default()
    };
    let output = transform_component_file_with_diagnostics(source, file_path, options, false)
        .expect("transform succeeds");
    let map = generate_map(
        source,
        &output.edits,
        SourceMapOptions {
            file: None,
            source: Some(file_path),
            include_content: true,
        },
    );
    // Round-trip through JSON to verify VLQ encoding + JSON serialization never panics.
    let json = map.to_json();
    assert!(json.contains("\"version\":3"));
    let segments = decode_map(&map);
    let mut sources_by_url = external_resources;
    sources_by_url.insert(file_path.to_string(), source.to_string());
    CompiledWithMap {
        code: output.code,
        map,
        segments,
        sources_by_url,
    }
}

#[test]
fn inline_simple_and_void_elements() {
    let src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<h1>Heading 1</h1><hr>',
  standalone: false
})
export class TestCmp {}
"#;
    let c = compile_with_map("/simple.ts", src, HashMap::new());
    c.assert_exact_span("i0.ɵɵelementStart(0, 'h1')", "/simple.ts", "<h1>");
    c.assert_exact_span("i0.ɵɵtext(1, 'Heading 1')", "/simple.ts", "Heading 1");
    c.assert_exact_span("i0.ɵɵelementEnd()", "/simple.ts", "</h1>");
    c.assert_exact_span("i0.ɵɵelement(2, 'hr')", "/simple.ts", "<hr>");
}

#[test]
fn inline_interpolations_and_pipe() {
    let src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<h3>{{ name }}</h3><h2>{{ 1 + 2 }} {{ 3 + 4 }}</h2><div id="{{name}}"></div><div>{{200.3 | percent : 2 }}</div>',
  standalone: false
})
export class TestCmp {
  name = '';
}
"#;
    let c = compile_with_map("/interp.ts", src, HashMap::new());
    c.assert_exact_span("i0.ɵɵtextInterpolate(ctx.name)", "/interp.ts", "{{ name }}");
    c.assert_exact_span(
        "i0.ɵɵtextInterpolate2('', 1 + 2, ' ', 3 + 4)",
        "/interp.ts",
        "{{ 1 + 2 }} {{ 3 + 4 }}",
    );
    c.assert_exact_span(
        "i0.ɵɵinterpolate(ctx.name)",
        "/interp.ts",
        "id=\"{{name}}\"",
    );
    c.assert_exact_span(
        "i0.ɵɵtextInterpolate(i0.ɵɵpipeBind2(7, 6, 200.3, 2))",
        "/interp.ts",
        "{{200.3 | percent : 2 }}",
    );
}

#[test]
fn inline_input_class_two_way_and_output_bindings() {
    let src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: `<div [title]="greeting + name" [class.initial]="isInitial"></div><input [(ngModel)]="name"><button (click)="items.push('item' + items.length)">Add Item</button>`,
  standalone: false
})
export class TestCmp {
  greeting = '';
  name = '';
  isInitial = false;
  items: string[] = [];
}
"#;
    let c = compile_with_map("/bindings.ts", src, HashMap::new());
    c.assert_exact_span(
        "i0.ɵɵproperty('title', ctx.greeting + ctx.name)",
        "/bindings.ts",
        "[title]=\"greeting + name\"",
    );
    c.assert_exact_span(
        "i0.ɵɵclassProp('initial', ctx.isInitial)",
        "/bindings.ts",
        "[class.initial]=\"isInitial\"",
    );
    c.assert_exact_span(
        "i0.ɵɵtwoWayProperty('ngModel', ctx.name)",
        "/bindings.ts",
        "[(ngModel)]=\"name\"",
    );
    c.assert_maps_to(
        "i0.ɵɵtwoWayListener('ngModelChange'",
        "/bindings.ts",
        "[(ngModel)]=\"name\"",
    );
    c.assert_maps_to("ctx.items.push(", "/bindings.ts", "items.push(");
    c.assert_exact_span("'item'", "/bindings.ts", "'item'");
}

#[test]
fn inline_structural_directives_ng_if_and_ng_for_embedded_views() {
    let src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<div *ngIf="showMessage()">{{ name }}</div><div *ngFor="let item of items; index as i; trackBy: trackByFn">{{ item }}</div>',
  standalone: false
})
export class TestCmp {
  name = '';
  items: string[] = [];
  showMessage() { return true; }
  trackByFn(i: number) { return i; }
}
"#;
    let c = compile_with_map("/structural.ts", src, HashMap::new());
    // Embedded views hoisted to top of file must carry mappings!
    c.assert_exact_span(
        "i0.ɵɵtextInterpolate(ctx_r0.name)",
        "/structural.ts",
        "{{ name }}",
    );
    c.assert_exact_span(
        "i0.ɵɵtextInterpolate(item_r2)",
        "/structural.ts",
        "{{ item }}",
    );
    // Advance in embedded view inherits the consumer's span
    c.assert_exact_span("i0.ɵɵadvance()", "/structural.ts", "{{ name }}");
    // Chained property instructions for *ngFor
    c.assert_maps_to(
        "i0.ɵɵproperty('ngForOf', ctx.items)",
        "/structural.ts",
        "of items; ",
    );
    c.assert_maps_to(
        "('ngForTrackBy', ctx.trackByFn)",
        "/structural.ts",
        "index as i; trackBy: trackByFn",
    );
}

#[test]
fn inline_escape_sequences_and_projection() {
    let src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<div class=\"some-class\"><h3><ng-content></ng-content></h3></div>',
  standalone: false
})
export class TestCmp {}
"#;
    let c = compile_with_map("/escaped.ts", src, HashMap::new());
    c.assert_exact_span(
        "i0.ɵɵelementStart(0, 'div', 0)",
        "/escaped.ts",
        r#"<div class=\"some-class\">"#,
    );
    c.assert_exact_span(
        "i0.ɵɵprojection(2)",
        "/escaped.ts",
        "<ng-content></ng-content>",
    );
}

#[test]
fn inline_i18n_localize_messages_placeholders_tags_whitespace_and_entities() {
    // 1. Simple + placeholder + container tag + entities
    let src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<div i18n>Hello, World!</div><div i18n>Hello, {{name}}!</div><div i18n>Hello, <b>World</b>!</div><div i18n>Interpolation: {{ one }}&nbsp;Interpolation: {{ two }}</div>',
  standalone: false
})
export class TestCmp {
  name = '';
  one = '';
  two = '';
}
"#;
    let c = compile_with_map("/i18n.ts", src, HashMap::new());
    c.assert_exact_span("`Hello, World!`", "/i18n.ts", "Hello, World!");
    c.assert_maps_to_after("i18n_1 = $localize", "`Hello, ${", "/i18n.ts", "Hello, ");
    c.assert_exact_span_after(
        "i18n_1 = $localize",
        "'\\uFFFD0\\uFFFD'",
        "/i18n.ts",
        "{{name}}",
    );
    c.assert_exact_span_after("i18n_1 = $localize", "}:INTERPOLATION:!`", "/i18n.ts", "!");
    c.assert_exact_span_after(
        "i18n_2 = $localize",
        "'\\uFFFD#6\\uFFFD'",
        "/i18n.ts",
        "<b>",
    );
    c.assert_maps_to_after(
        "i18n_2 = $localize",
        "}:START_BOLD_TEXT:World${",
        "/i18n.ts",
        "World",
    );
    c.assert_exact_span_after(
        "i18n_2 = $localize",
        "'\\uFFFD/#6\\uFFFD'",
        "/i18n.ts",
        "</b>",
    );
    c.assert_exact_span_after(
        "i18n_2 = $localize",
        "}:CLOSE_BOLD_TEXT:!`",
        "/i18n.ts",
        "!",
    );
    c.assert_maps_to_after(
        "i18n_3 = $localize",
        "}:INTERPOLATION:\u{00A0}Interpolation: ${",
        "/i18n.ts",
        "&nbsp;Interpolation: ",
    );
    // Final empty part maps to the end of `{{ two }}` (right at `</div>`)
    c.assert_maps_to_after(
        "i18n_3 = $localize",
        "}:INTERPOLATION_1:`",
        "/i18n.ts",
        "</div>",
    );

    // 2. Collapsed element whitespace with escaped \n in inline template
    let ws_src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<div i18n>\n  pre-p\n  <p>\n    in-p\n  </p>\n  post-p\n</div>',
  standalone: false
})
export class TestCmp {}
"#;
    let ws = compile_with_map("/i18n_ws.ts", ws_src, HashMap::new());
    ws.assert_maps_to_after(
        "i18n_0 = $localize",
        "` pre-p ${",
        "/i18n_ws.ts",
        r"\n  pre-p\n  ",
    );
    ws.assert_exact_span_after(
        "i18n_0 = $localize",
        "'\\uFFFD#2\\uFFFD'",
        "/i18n_ws.ts",
        "<p>",
    );
    ws.assert_maps_to_after(
        "i18n_0 = $localize",
        "}:START_PARAGRAPH: in-p ${",
        "/i18n_ws.ts",
        r"\n    in-p\n  ",
    );
    ws.assert_exact_span_after(
        "i18n_0 = $localize",
        "'\\uFFFD/#2\\uFFFD'",
        "/i18n_ws.ts",
        "</p>",
    );
    ws.assert_maps_to_after(
        "i18n_0 = $localize",
        "}:CLOSE_PARAGRAPH: post-p\n`",
        "/i18n_ws.ts",
        r"\n  post-p\n",
    );
    ws.assert_exact_span("i0.ɵɵelementStart(0, 'div')", "/i18n_ws.ts", "<div i18n>");
    ws.assert_exact_span("i0.ɵɵi18nStart(1, 0)", "/i18n_ws.ts", "<div i18n>");
    ws.assert_exact_span("i0.ɵɵi18nEnd()", "/i18n_ws.ts", "</div>");

    // 3. Collapsed interpolation whitespace in attribute and element body
    let interp_ws_src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<div i18n title="  pre-title {{titleValue}}  post-title" i18n-title>  pre-body {{bodyValue}}  post-body</div>',
  standalone: false
})
export class TestCmp {
  titleValue = '';
  bodyValue = '';
}
"#;
    let iws = compile_with_map("/i18n_interp_ws.ts", interp_ws_src, HashMap::new());
    iws.assert_exact_span_after(
        "i18n_0 = $localize",
        "'\\uFFFD0\\uFFFD'",
        "/i18n_interp_ws.ts",
        "{{titleValue}}",
    );
    iws.assert_exact_span_after(
        "i18n_0 = $localize",
        "}:INTERPOLATION:  post-title`",
        "/i18n_interp_ws.ts",
        "  post-title",
    );
    iws.assert_exact_span_after(
        "i18n_1 = $localize",
        "'\\uFFFD0\\uFFFD'",
        "/i18n_interp_ws.ts",
        "{{bodyValue}}",
    );
    iws.assert_exact_span_after(
        "i18n_1 = $localize",
        "}:INTERPOLATION: post-body`",
        "/i18n_interp_ws.ts",
        "  post-body",
    );
}

#[test]
fn external_template_separate_source_and_crlf_emoji_utf16_columns() {
    let ts_src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  templateUrl: './dir/test.html',
  standalone: false
})
export class TestCmp {
  items: string[] = [];
}
"#;
    let html_src = "<div>\r\n  Some Message\r\n  Encoded character: 🚀\r\n</div><div *ngFor=\"let item of items\">{{ item }}</div>";
    let mut resources = HashMap::new();
    resources.insert("/dir/test.html".to_string(), html_src.to_string());

    let c = compile_with_map("/external_template.ts", ts_src, resources);
    assert_eq!(
        c.map.sources,
        vec![
            "/external_template.ts".to_string(),
            "/dir/test.html".to_string()
        ]
    );
    assert_eq!(
        c.map.sources_content.as_deref(),
        Some(&[ts_src.to_string(), html_src.to_string()][..])
    );
    c.assert_exact_span_after(
        "function TestCmp_Template",
        "i0.ɵɵelementStart(0, 'div')",
        "/dir/test.html",
        "<div>",
    );
    c.assert_exact_span_after(
        "function TestCmp_Template",
        "i0.ɵɵtext(1, ' Some Message Encoded character: \\uD83D\\uDE80\\n')",
        "/dir/test.html",
        "Some Message\r\n  Encoded character: 🚀\r\n",
    );
    c.assert_exact_span_after(
        "function TestCmp_Template",
        "i0.ɵɵelementEnd()",
        "/dir/test.html",
        "</div>",
    );
    // Embedded view hoisted to top-of-file also points to the external HTML source!
    c.assert_exact_span(
        "i0.ɵɵtextInterpolate(item_r1)",
        "/dir/test.html",
        "{{ item }}",
    );
}

#[test]
fn external_template_different_root_dir() {
    let ts_src = r#"import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  templateUrl: '../extraRootDir/dir/extra.html',
  standalone: false
})
export class TestCmp {}
"#;
    let html_src = "<div>this is a test</div><div>{{ 1 + 2 }}</div>";
    let mut resources = HashMap::new();
    resources.insert(
        "/extraRootDir/dir/extra.html".to_string(),
        html_src.to_string(),
    );

    let c = compile_with_map("/root/extra_root_dir.ts", ts_src, resources);
    assert_eq!(
        c.map.sources,
        vec![
            "/root/extra_root_dir.ts".to_string(),
            "/extraRootDir/dir/extra.html".to_string()
        ]
    );
    c.assert_exact_span(
        "i0.ɵɵelementStart(0, 'div')",
        "/extraRootDir/dir/extra.html",
        "<div>",
    );
    c.assert_exact_span(
        "i0.ɵɵtext(1, 'this is a test')",
        "/extraRootDir/dir/extra.html",
        "this is a test",
    );
    c.assert_exact_span(
        "i0.ɵɵtextInterpolate(1 + 2)",
        "/extraRootDir/dir/extra.html",
        "{{ 1 + 2 }}",
    );
}

#[test]
fn indirect_inline_template_does_not_emit_bogus_ts_mappings() {
    let ts_src = r#"import {Component} from '@angular/core';

const TMPL = '<div>Hello</div>';

@Component({
  selector: 'test-cmp',
  template: TMPL,
  standalone: false
})
export class TestCmp {}
"#;
    let c = compile_with_map("/indirect.ts", ts_src, HashMap::new());
    let (gen_line, gen_col) = find_line_col(&c.code, "i0.ɵɵelementStart(0, 'div')");
    assert!(
        !c.segments
            .iter()
            .any(|s| s.gen_line == gen_line && s.gen_col == gen_col),
        "Indirect template should not emit template source mappings into the TS file"
    );
}
