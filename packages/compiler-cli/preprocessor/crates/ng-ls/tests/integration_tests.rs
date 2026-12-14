//! End-to-end integration tests for `ng-ls` (pure-Rust features + live `tsgo --lsp` E2E suite).
//!
//! Pure-Rust tests always run in `cargo test -p ng-ls`.
//! Live TS7 `tsgo --lsp` tests run automatically whenever `NG_LS_TSGO_PATH` points to a `tsgo`
//! binary (covering real type-checked diagnostics, hover, go-to-definition, expression
//! completions, references, cross-file rename, signature help, and full LSP stdio round-trips).

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use ng_analyze::{FileUpdate, FileUpdateType};
use ng_ls::definitions::DefinitionResponse;
use ng_ls::jsonrpc::{read_message, write_message, RpcId, RpcMessage};
use ng_ls::language_service::LanguageService;
use ng_ls::lsp_types::{path_to_uri, Position};
use ng_ls::server::{LspServer, ServerConfig};
use ng_ls::text::byte_offset_to_position;
use ng_ls::tsgo_backend::{ChildTsGoLspBackend, NoopTsGoBackend, TsGoBackend};
use serde_json::json;

static WS_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TestWorkspace {
    dir: PathBuf,
}

impl TestWorkspace {
    fn new(name: &str) -> Self {
        let id = WS_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "ng-ls-int-{name}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let ws = Self { dir };
        ws.write(
            "node_modules/@angular/core/package.json",
            r#"{"name": "@angular/core", "types": "index.d.ts"}"#,
        );
        ws.write(
            "node_modules/@angular/core/index.d.ts",
            r#"
            export declare const Component: any;
            export declare const Directive: any;
            export declare const Pipe: any;
            export declare const NgModule: any;
            export declare const Injectable: any;
            export declare const Input: any;
            export declare const Output: any;
            export declare class EventEmitter<T = any> {
                emit(value?: T): void;
                subscribe(next?: (value: T) => void): any;
            }
            export interface PipeTransform {
                transform(value: any, ...args: any[]): any;
            }
            export declare function input<T = unknown>(): InputSignal<T | undefined>;
            export declare function input<T>(initialValue: T): InputSignal<T>;
            export interface InputSignal<T> {
                (): T;
            }
            export type ɵUnwrapDirectiveSignalInputs<T, K extends keyof T> = {
                [P in K]: T[P] extends InputSignal<infer U> ? U : T[P];
            };
            export declare const ɵINPUT_SIGNAL_BRAND_WRITE_TYPE: unique symbol;
            "#,
        );
        ws.write(
            "tsconfig.json",
            r#"{
                "compilerOptions": {
                    "target": "ES2022",
                    "module": "ES2022",
                    "moduleResolution": "bundler",
                    "experimentalDecorators": true,
                    "strict": true,
                    "skipLibCheck": true
                },
                "angularCompilerOptions": {
                    "strictTemplates": true,
                    "extendedDiagnostics": {
                        "defaultCategory": "warning"
                    }
                },
                "include": ["src/**/*.ts"]
            }"#,
        );
        ws
    }

    fn write(&self, rel: &str, content: &str) -> PathBuf {
        let p = self.dir.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&p, content).unwrap();
        p
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.dir.join(rel)
    }

    fn canonical(&self, rel: &str) -> String {
        let p = self.path(rel);
        std::fs::canonicalize(&p)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    }

    fn seed_rich_app(&self) -> (String, String, String, String, String) {
        self.write(
            "src/child.component.ts",
            r#"import {Component, Input, Output, EventEmitter} from '@angular/core';

@Component({
  selector: 'app-child',
  standalone: true,
  template: `<span>{{ label }}</span>`,
})
export class ChildComponent {
  @Input() label: string = '';
  @Input() count: number = 0;
  @Output() countChange = new EventEmitter<number>();
  @Output() clicked = new EventEmitter<string>();
}
"#,
        );
        self.write(
            "src/highlight.directive.ts",
            r#"import {Directive, Input} from '@angular/core';

@Directive({
  selector: '[appHighlight]',
  standalone: true,
})
export class HighlightDirective {
  @Input() appHighlight: string = 'yellow';
}
"#,
        );
        self.write(
            "src/shout.pipe.ts",
            r#"import {Pipe, PipeTransform} from '@angular/core';

@Pipe({
  name: 'shout',
  standalone: true,
})
export class ShoutPipe implements PipeTransform {
  transform(value: string, suffix: string = '!'): string {
    return value.toUpperCase() + suffix;
  }
}
"#,
        );
        self.write("src/app.component.css", ".title { color: blue; }\n");
        self.write(
            "src/app.component.html",
            r#"<div appHighlight="gold">
  <h1 #heading>{{ title | shout }}</h1>
  <p>{{ user.firstName }}</p>
  <app-child [label]="title" [count]="counter" (clicked)="greet(title, 42)"></app-child>
  @let doubled = counter * 2;
  @for (item of items; track item) {
    <span>{{ item }} - {{ doubled }}</span>
  } @empty {
    <span>None</span>
  }
  @defer (on idle) {
    <p>{{ $any(title) }}</p>
  } @placeholder {
    <span>Loading...</span>
  }
</div>
"#,
        );
        self.write(
            "src/app.component.ts",
            r#"import {Component} from '@angular/core';
import {ChildComponent} from './child.component';
import {HighlightDirective} from './highlight.directive';
import {ShoutPipe} from './shout.pipe';

export interface UserProfile {
  firstName: string;
  age: number;
}

@Component({
  selector: 'app-root',
  standalone: true,
  imports: [ChildComponent, HighlightDirective, ShoutPipe],
  templateUrl: './app.component.html',
  styleUrls: ['./app.component.css'],
})
export class AppComponent {
  title: string = 'Hello Angular';
  counter: number = 5;
  items: string[] = ['a', 'b'];
  user: UserProfile = { firstName: 'Ada', age: 36 };

  greet(name: string, times: number): string {
    return `${name} x${times}`;
  }
}
"#,
        );
        (
            self.canonical("src/app.component.ts"),
            self.canonical("src/app.component.html"),
            self.canonical("src/child.component.ts"),
            self.canonical("src/highlight.directive.ts"),
            self.canonical("src/shout.pipe.ts"),
        )
    }
}

impl Drop for TestWorkspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn pos_of(content: &str, needle: &str, offset_in_needle: usize) -> Position {
    let idx = content
        .find(needle)
        .unwrap_or_else(|| panic!("needle {needle:?} not found in:\n{content}"));
    byte_offset_to_position(content, idx + offset_in_needle)
}

#[test]
fn pure_rust_get_tcb_hover_builtins_definitions_and_document_features() {
    let ws = TestWorkspace::new("pure-rust-core");
    let (app_ts, app_html, _, _, _) = ws.seed_rich_app();
    let html = std::fs::read_to_string(&app_html).unwrap();
    let ts_src = std::fs::read_to_string(&app_ts).unwrap();

    let mut ls = LanguageService::open(&ws.path("tsconfig.json"), Arc::new(NoopTsGoBackend))
        .expect("open language service");
    ls.ensure_ready().expect("initial compile");

    // 1. angular/getTcb on `title` inside external `.html` template
    let tcb = ls
        .get_tcb(&app_html, pos_of(&html, "title | shout", 2))
        .unwrap()
        .expect("tcb result");
    assert!(tcb.code.contains("_tcb"));
    assert!(tcb.file_path.ends_with(".ngtypecheck.ts"));
    assert!(!tcb.selections.is_empty(), "expected non-empty TCB selection for `title`, tcb:\n{}", tcb.code);

    // 2. Pure-Rust hover on built-ins (`$any`, `@defer`, `idle`, `@empty`, `track`)
    let any_hover = ls
        .get_hover(&app_html, pos_of(&html, "$any(title)", 1))
        .unwrap()
        .expect("hover on $any");
    assert!(any_hover.text.contains("$any"), "got: {}", any_hover.text);

    let defer_hover = ls
        .get_hover(&app_html, pos_of(&html, "@defer", 2))
        .unwrap()
        .expect("hover on @defer");
    assert!(defer_hover.text.contains("defer"), "got: {}", defer_hover.text);

    let idle_hover = ls
        .get_hover(&app_html, pos_of(&html, "on idle", 4))
        .unwrap()
        .expect("hover on idle trigger");
    assert!(idle_hover.text.contains("idle"), "got: {}", idle_hover.text);

    let empty_hover = ls
        .get_hover(&app_html, pos_of(&html, "@empty", 2))
        .unwrap()
        .expect("hover on @empty");
    assert!(empty_hover.text.contains("@empty"), "got: {}", empty_hover.text);

    let track_hover = ls
        .get_hover(&app_html, pos_of(&html, "track item", 2))
        .unwrap()
        .expect("hover on track");
    assert!(track_hover.text.contains("track"), "got: {}", track_hover.text);

    // 3. Pure-Rust Go-to-Definition on `templateUrl` & `styleUrls` in `.ts`
    let tpl_def = ls
        .get_definition(&app_ts, pos_of(&ts_src, "./app.component.html", 4))
        .unwrap()
        .expect("templateUrl definition");
    match tpl_def {
        DefinitionResponse::Links(links) => {
            assert_eq!(links.len(), 1);
            assert!(links[0].target_uri.ends_with("app.component.html"));
        }
        other => panic!("expected LocationLinks, got {other:?}"),
    }

    let css_def = ls
        .get_definition(&app_ts, pos_of(&ts_src, "./app.component.css", 4))
        .unwrap()
        .expect("styleUrls definition");
    match css_def {
        DefinitionResponse::Links(links) => {
            assert_eq!(links.len(), 1);
            assert!(links[0].target_uri.ends_with("app.component.css"));
        }
        other => panic!("expected LocationLinks, got {other:?}"),
    }

    // 4. Pure-Rust document symbols, folding ranges, selection ranges, linked editing ranges
    let syms = ls.get_document_symbols(&app_html).unwrap();
    assert!(!syms.is_empty());
    assert_eq!(syms[0].name, "<div>");

    let folds = ls.get_folding_ranges(&app_html).unwrap();
    assert!(!folds.is_empty());

    let sels = ls
        .get_selection_ranges(&app_html, &[pos_of(&html, "title | shout", 2)])
        .unwrap();
    assert_eq!(sels.len(), 1);
    assert!(sels[0].parent.is_some());

    let linked = ls
        .get_linked_editing_ranges(&app_html, pos_of(&html, "<app-child", 3))
        .unwrap()
        .expect("linked editing ranges for <app-child>...</app-child>");
    assert_eq!(linked.ranges.len(), 2);
}

#[test]
fn pure_rust_completions_and_incremental_diagnostics() {
    let ws = TestWorkspace::new("pure-rust-completions");
    let (_, app_html, _, _, _) = ws.seed_rich_app();

    let mut ls = LanguageService::open(&ws.path("tsconfig.json"), Arc::new(NoopTsGoBackend))
        .expect("open ls");
    ls.ensure_ready().unwrap();

    // 1. Pipe completion (`{{ title | shout }}` -> inside pipe name)
    let html = std::fs::read_to_string(&app_html).unwrap();
    let pipe_comps = ls
        .get_completions_at_position(&app_html, pos_of(&html, "| shout", 3))
        .unwrap()
        .expect("pipe completions");
    assert!(
        pipe_comps.items.iter().any(|i| i.label == "shout"),
        "expected `shout` pipe completion, got {:?}",
        pipe_comps.items.iter().map(|i| &i.label).collect::<Vec<_>>()
    );

    // 2. Attribute/input/output/two-way completions inside `<app-child  >`
    let edited_html = "<app-child ></app-child>\n<div >@</div>\n";
    ls.update_file_content(vec![FileUpdate {
        file_path: app_html.clone(),
        content: edited_html.to_string(),
        id_kind: None,
        format: None,
    }])
    .unwrap();

    let attr_comps = ls
        .get_completions_at_position(&app_html, pos_of(edited_html, "<app-child >", 11))
        .unwrap()
        .expect("attribute completions on <app-child>");
    let labels: Vec<&str> = attr_comps.items.iter().map(|i| i.label.as_str()).collect();
    assert!(labels.contains(&"[label]"), "missing [label] in {labels:?}");
    assert!(labels.contains(&"[count]"), "missing [count] in {labels:?}");
    assert!(labels.contains(&"[(count)]"), "missing [(count)] two-way in {labels:?}");
    assert!(labels.contains(&"(clicked)"), "missing (clicked) output in {labels:?}");
    assert!(labels.contains(&"appHighlight"), "missing directive attr in {labels:?}");

    // 3. Control-flow block completion after `@`
    let block_comps = ls
        .get_completions_at_position(&app_html, pos_of(edited_html, "@</div>", 1))
        .unwrap()
        .expect("control-flow completions");
    let block_labels: Vec<&str> = block_comps.items.iter().map(|i| i.label.as_str()).collect();
    assert!(block_labels.contains(&"if"));
    assert!(block_labels.contains(&"for"));
    assert!(block_labels.contains(&"defer"));
    assert!(block_labels.contains(&"let"));

    // 4. Incremental pure-Rust extended diagnostic: invalid banana-in-box `([count])` -> NG8101
    let bad_html = "<app-child ([count])=\"counter\"></app-child>\n";
    ls.update_file_content(vec![FileUpdate {
        file_path: app_html.clone(),
        content: bad_html.to_string(),
        id_kind: None,
        format: None,
    }])
    .unwrap();
    let diags = ls.get_diagnostics_for_file(&app_html).unwrap();
    assert!(
        diags.iter().any(|d| d.code == Some(json!(8101))),
        "expected NG8101 invalid banana-in-box diagnostic, got {diags:?}"
    );

    // Fix the template via didChange and confirm NG8101 clears immediately.
    ls.update_file_content(vec![FileUpdate {
        file_path: app_html.clone(),
        content: "<app-child [(count)]=\"counter\"></app-child>\n".to_string(),
        id_kind: None,
        format: None,
    }])
    .unwrap();
    let diags_after = ls.get_diagnostics_for_file(&app_html).unwrap();
    assert!(
        !diags_after.iter().any(|d| d.code == Some(json!(8101))),
        "expected NG8101 to clear, got {diags_after:?}"
    );
}

#[test]
fn lsp_stdio_protocol_roundtrip() {
    let ws = TestWorkspace::new("lsp-stdio");
    let (_, app_html, _, _, _) = ws.seed_rich_app();
    let html = std::fs::read_to_string(&app_html).unwrap();
    let html_uri = path_to_uri(&app_html);
    let tsconfig = ws.canonical("tsconfig.json");

    let mut input_bytes = Vec::new();
    let messages = vec![
        RpcMessage::request(
            RpcId::Int(1),
            "initialize",
            json!({ "rootUri": path_to_uri(&ws.dir.to_string_lossy()) }),
        ),
        RpcMessage::notification("initialized", json!({})),
        RpcMessage::request(
            RpcId::Int(2),
            "$/syncProject",
            json!({ "tsconfigPath": tsconfig }),
        ),
        RpcMessage::notification(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": html_uri,
                    "languageId": "html",
                    "version": 1,
                    "text": html,
                }
            }),
        ),
        RpcMessage::request(
            RpcId::Int(3),
            "angular/getTcb",
            json!({
                "textDocument": { "uri": html_uri },
                "position": pos_of(&html, "title | shout", 2),
            }),
        ),
        RpcMessage::request(
            RpcId::Int(4),
            "textDocument/documentSymbol",
            json!({ "textDocument": { "uri": html_uri } }),
        ),
        RpcMessage::request(RpcId::Int(5), "shutdown", json!(null)),
        RpcMessage::notification("exit", json!(null)),
    ];
    for m in &messages {
        write_message(&mut input_bytes, m).unwrap();
    }

    let mut output_bytes = Vec::new();
    let mut server = LspServer::new(ServerConfig { tsgo_bin: None });
    server
        .run(Cursor::new(input_bytes), &mut output_bytes)
        .unwrap();

    let mut out_cursor = Cursor::new(output_bytes);
    let mut responses = std::collections::HashMap::new();
    while let Ok(Some(msg)) = read_message(&mut out_cursor) {
        if let (Some(RpcId::Int(id)), Some(res)) = (msg.id, msg.result) {
            responses.insert(id, res);
        }
    }

    assert!(responses.get(&1).unwrap()["capabilities"]["hoverProvider"].as_bool() == Some(true));
    let tcb_res = responses.get(&3).unwrap();
    assert!(tcb_res["code"].as_str().unwrap().contains("_tcb"));
    assert!(!tcb_res["selections"].as_array().unwrap().is_empty());
    let syms = responses.get(&4).unwrap().as_array().unwrap();
    assert!(!syms.is_empty());
}

/// Live end-to-end verification against a real Go TS 7 (`tsgo --lsp --stdio`) binary!
/// Set `NG_LS_TSGO_PATH=/path/to/tsgo` to execute.
#[test]
fn live_tsgo_end_to_end_all_features() {
    let Ok(tsgo_path) = std::env::var("NG_LS_TSGO_PATH") else {
        eprintln!("skipping live_tsgo_end_to_end_all_features (NG_LS_TSGO_PATH not set)");
        return;
    };
    let tsgo = Path::new(&tsgo_path);
    assert!(tsgo.is_file(), "NG_LS_TSGO_PATH does not exist: {tsgo_path}");

    let ws = TestWorkspace::new("live-tsgo-e2e");
    let (app_ts, app_html, child_ts, _, _) = ws.seed_rich_app();
    let html = std::fs::read_to_string(&app_html).unwrap();

    let backend: Arc<dyn TsGoBackend> =
        Arc::new(ChildTsGoLspBackend::spawn(tsgo, &ws.dir).expect("spawn real tsgo --lsp"));
    let mut ls = LanguageService::open(&ws.path("tsconfig.json"), backend).expect("open ls");
    ls.ensure_ready().unwrap();

    // 1. Clean template has ZERO TS7 type errors!
    let clean_diags = ls.get_diagnostics_for_file(&app_html).unwrap();
    assert!(
        clean_diags.is_empty(),
        "expected 0 diagnostics on valid template, got: {clean_diags:#?}"
    );

    // 2. Hover on component property `title` (`string`)
    let title_hover = ls
        .get_hover(&app_html, pos_of(&html, "title | shout", 2))
        .unwrap()
        .expect("hover on `title`");
    assert!(
        title_hover.text.contains("string"),
        "expected `string` in title hover, got: {}",
        title_hover.text
    );

    // 3. Hover on nested expression `user.firstName`
    let nested_hover = ls
        .get_hover(&app_html, pos_of(&html, "user.firstName", 7))
        .unwrap()
        .expect("hover on `firstName`");
    assert!(
        nested_hover.text.contains("firstName") && nested_hover.text.contains("string"),
        "expected `firstName: string` in hover, got: {}",
        nested_hover.text
    );

    // 4. Hover on directive/component `<app-child>` (multi-hop typeDefinition -> class hover!)
    let cmp_hover = ls
        .get_hover(&app_html, pos_of(&html, "<app-child", 3))
        .unwrap()
        .expect("hover on <app-child>");
    assert!(
        cmp_hover.text.contains("ChildComponent"),
        "expected ChildComponent in hover, got: {}",
        cmp_hover.text
    );

    // 5. Go-to-Definition from `{{ title }}` -> `app.component.ts`
    let title_def = ls
        .get_definition(&app_html, pos_of(&html, "title | shout", 2))
        .unwrap()
        .expect("definition for `title`");
    match title_def {
        DefinitionResponse::Locations(locs) => {
            assert!(
                locs.iter().any(|l| l.uri.ends_with("app.component.ts")),
                "expected app.component.ts in {locs:?}"
            );
        }
        other => panic!("unexpected definition response: {other:?}"),
    }

    // 6. Go-to-Definition from `<app-child>` -> `child.component.ts`
    let cmp_def = ls
        .get_definition(&app_html, pos_of(&html, "<app-child", 3))
        .unwrap()
        .expect("definition for <app-child>");
    match cmp_def {
        DefinitionResponse::Locations(locs) => {
            assert!(
                locs.iter().any(|l| l.uri.ends_with("child.component.ts")),
                "expected child.component.ts in {locs:?}"
            );
        }
        other => panic!("unexpected definition response: {other:?}"),
    }

    // 7. Signature help inside `greet(title, 42)`
    let sig_help = ls
        .get_signature_help(&app_html, pos_of(&html, "greet(title, 42)", 7), None)
        .unwrap()
        .expect("signature help for greet()");
    assert!(!sig_help.signatures.is_empty());
    assert!(
        sig_help.signatures[0].label.contains("name: string"),
        "expected parameter label in {:?}",
        sig_help.signatures[0]
    );

    // 8. Expression completions (`user.firstName` -> `firstName`, `age`, with NO `_t1`/`ctx`)
    let expr_comps = ls
        .get_completions_at_position(&app_html, pos_of(&html, "user.firstName", 6))
        .unwrap()
        .expect("completions on `user.`");
    let expr_labels: Vec<&str> = expr_comps.items.iter().map(|i| i.label.as_str()).collect();
    assert!(
        expr_labels.contains(&"firstName") && expr_labels.contains(&"age"),
        "expected UserProfile fields in {expr_labels:?}"
    );
    assert!(
        !expr_labels.iter().any(|l| l.starts_with("_t") || *l == "ctx"),
        "synthetic TCB identifiers leaked into completions: {expr_labels:?}"
    );

    // 9. Cross-file References on `title` spanning `app.component.ts` AND `app.component.html`
    let refs = ls
        .get_references_at_position(&app_html, pos_of(&html, "title | shout", 2))
        .unwrap()
        .expect("references for `title`");
    assert!(
        refs.iter().any(|r| r.uri.ends_with("app.component.ts")),
        "expected TS declaration in refs: {refs:?}"
    );
    assert!(
        refs.iter().any(|r| r.uri.ends_with("app.component.html")),
        "expected HTML template usage in refs: {refs:?}"
    );

    // 10. Cross-file PrepareRename & Rename on `title` -> `headingTitle`
    let rename_info = ls
        .get_rename_info(&app_html, pos_of(&html, "title | shout", 2))
        .unwrap()
        .expect("prepareRename for `title`");
    assert!(rename_info.can_rename);
    let edit = ls
        .rename(&app_html, pos_of(&html, "title | shout", 2), "headingTitle")
        .unwrap()
        .expect("rename WorkspaceEdit");
    let changes = edit.changes.expect("workspace edit changes");
    assert!(
        changes.keys().any(|u| u.ends_with("app.component.ts")),
        "expected TS file in rename edits: {:?}",
        changes.keys().collect::<Vec<_>>()
    );
    assert!(
        changes.keys().any(|u| u.ends_with("app.component.html")),
        "expected HTML file in rename edits: {:?}",
        changes.keys().collect::<Vec<_>>()
    );
    assert!(
        !changes.keys().any(|u| u.contains(".ngtypecheck.ts")),
        "TCB URI leaked into rename WorkspaceEdit: {:?}",
        changes.keys().collect::<Vec<_>>()
    );

    // 11. Live TS7 Type-Checking Diagnostics: introduce a real type error in `.html`!
    let broken_html = html.replace("{{ user.firstName }}", "{{ user.doesNotExist }}");
    ls.update_file_content(vec![FileUpdate {
        file_path: app_html.clone(),
        content: broken_html.clone(),
        id_kind: None,
        format: None,
    }])
    .unwrap();
    let err_diags = ls.get_diagnostics_for_file(&app_html).unwrap();
    assert!(
        err_diags.iter().any(|d| d.message.contains("doesNotExist")),
        "expected TS2339 doesNotExist mapped to app.component.html, got: {err_diags:#?}"
    );
    // Verify diagnostic points to the exact line of `{{ user.doesNotExist }}`!
    let expected_line = pos_of(&broken_html, "doesNotExist", 0).line;
    assert!(
        err_diags
            .iter()
            .any(|d| d.message.contains("doesNotExist") && d.range.start.line == expected_line),
        "expected diagnostic on line {expected_line}, got: {err_diags:#?}"
    );

    // Fix it back and verify diagnostics clear cleanly!
    ls.update_file_content(vec![FileUpdate {
        file_path: app_html.clone(),
        content: html,
        id_kind: None,
        format: None,
    }])
    .unwrap();
    let cleared = ls.get_diagnostics_for_file(&app_html).unwrap();
    assert!(
        cleared.is_empty(),
        "expected diagnostics to clear after fix, got: {cleared:#?}"
    );

    // Avoid unused variable warning on child_ts / app_ts
    let _ = (app_ts, child_ts, FileUpdateType::Changed);
}

/// Verifies inline templates, host bindings in `.ts`, `.ts`-initiated cross-file references/rename,
/// and spawning the compiled `ng-ls --stdio --tsgo <path>` binary as a real subprocess.
#[test]
fn live_tsgo_inline_templates_host_bindings_ts_initiated_refs_and_binary_stdio() {
    let Ok(tsgo_path) = std::env::var("NG_LS_TSGO_PATH") else {
        eprintln!(
            "skipping live_tsgo_inline_templates_host_bindings_ts_initiated_refs_and_binary_stdio (NG_LS_TSGO_PATH not set)"
        );
        return;
    };
    let tsgo = Path::new(&tsgo_path);
    assert!(tsgo.is_file(), "NG_LS_TSGO_PATH does not exist: {tsgo_path}");

    let ws = TestWorkspace::new("live-tsgo-inline-and-bin");
    let (app_ts, app_html, _, _, _) = ws.seed_rich_app();
    ws.write(
        "src/inline.component.ts",
        r#"import {Component} from '@angular/core';

@Component({
  selector: 'app-inline',
  standalone: true,
  host: {
    '[class.active]': 'isActive',
  },
  template: `<div>{{ message }}</div>`,
})
export class InlineComponent {
  isActive: boolean = true;
  message: string = 'inline works';
}
"#,
    );
    let inline_ts = ws.canonical("src/inline.component.ts");
    let inline_src = std::fs::read_to_string(&inline_ts).unwrap();
    let app_ts_src = std::fs::read_to_string(&app_ts).unwrap();

    // Part A: In-process LanguageService checks for inline template, host binding, and .ts-initiated refs/rename
    {
        let backend: Arc<dyn TsGoBackend> =
            Arc::new(ChildTsGoLspBackend::spawn(tsgo, &ws.dir).expect("spawn real tsgo"));
        let mut ls = LanguageService::open(&ws.path("tsconfig.json"), backend).expect("open ls");
        ls.ensure_ready().unwrap();

        // 1. Hover on inline template expression `{{ message }}` inside `.ts`
        let msg_hover = ls
            .get_hover(&inline_ts, pos_of(&inline_src, "{{ message }}", 4))
            .unwrap()
            .expect("hover on inline `message`");
        assert!(
            msg_hover.text.contains("string"),
            "expected string in inline hover: {}",
            msg_hover.text
        );

        // 2. Hover on host binding expression `isActive` inside `@Component({ host: ... })`
        let host_hover = ls
            .get_hover(&inline_ts, pos_of(&inline_src, "'isActive'", 2))
            .unwrap()
            .expect("hover on host binding `isActive`");
        assert!(
            host_hover.text.contains("boolean"),
            "expected boolean in host binding hover: {}",
            host_hover.text
        );

        // 3. Inline template type error mapped to exact line inside `.ts`
        let broken_inline = inline_src.replace("{{ message }}", "{{ missingInlineProp }}");
        ls.update_file_content(vec![FileUpdate {
            file_path: inline_ts.clone(),
            content: broken_inline.clone(),
            id_kind: None,
            format: None,
        }])
        .unwrap();
        let inline_diags = ls.get_diagnostics_for_file(&inline_ts).unwrap();
        let expected_line = pos_of(&broken_inline, "missingInlineProp", 0).line;
        assert!(
            inline_diags
                .iter()
                .any(|d| d.message.contains("missingInlineProp") && d.range.start.line == expected_line),
            "expected missingInlineProp diagnostic on line {expected_line}, got: {inline_diags:#?}"
        );

        // 4. `.ts`-initiated references on `title: string` in `app.component.ts` finds `app.component.html`!
        let ts_refs = ls
            .get_references_at_position(&app_ts, pos_of(&app_ts_src, "title: string", 1))
            .unwrap()
            .expect("TS-initiated references for `title`");
        assert!(
            ts_refs.iter().any(|r| r.uri.ends_with("app.component.html")),
            "expected HTML template usage from .ts-initiated references: {ts_refs:?}"
        );
    }

    // Part B: Spawn the real compiled `ng-ls` binary as a subprocess over stdio with `--tsgo`!
    let ng_ls_bin_str = option_env!("CARGO_BIN_EXE_ng-ls")
        .map(str::to_string)
        .or_else(|| std::env::var("NG_LS_BIN_PATH").ok())
        .expect("neither CARGO_BIN_EXE_ng-ls nor NG_LS_BIN_PATH is set");
    let ng_ls_bin = Path::new(&ng_ls_bin_str);
    assert!(ng_ls_bin.is_file(), "ng-ls binary missing at {}", ng_ls_bin.display());

    let mut child = std::process::Command::new(ng_ls_bin)
        .args(["--stdio", "--tsgo", &tsgo_path])
        .current_dir(&ws.dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn ng-ls binary");

    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut reader = std::io::BufReader::new(stdout);

    let html = std::fs::read_to_string(&app_html).unwrap();
    let html_uri = path_to_uri(&app_html);
    let tsconfig = ws.canonical("tsconfig.json");

    let send_and_recv = |stdin: &mut std::process::ChildStdin,
                         reader: &mut std::io::BufReader<std::process::ChildStdout>,
                         id: i64,
                         method: &str,
                         params: serde_json::Value|
     -> serde_json::Value {
        write_message(stdin, &RpcMessage::request(RpcId::Int(id), method, params)).unwrap();
        loop {
            let msg = read_message(reader)
                .expect("read LSP frame")
                .expect("unexpected EOF from ng-ls");
            if msg.id == Some(RpcId::Int(id)) {
                assert!(msg.error.is_none(), "LSP error on {method}: {:?}", msg.error);
                return msg.result.unwrap_or(serde_json::Value::Null);
            }
        }
    };

    let init = send_and_recv(
        &mut stdin,
        &mut reader,
        1,
        "initialize",
        json!({ "rootUri": path_to_uri(&ws.dir.to_string_lossy()) }),
    );
    assert_eq!(init["serverInfo"]["name"].as_str(), Some("ng-ls"));
    write_message(&mut stdin, &RpcMessage::notification("initialized", json!({}))).unwrap();

    send_and_recv(
        &mut stdin,
        &mut reader,
        2,
        "$/syncProject",
        json!({ "tsconfigPath": tsconfig }),
    );

    write_message(
        &mut stdin,
        &RpcMessage::notification(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": html_uri,
                    "languageId": "html",
                    "version": 1,
                    "text": html,
                }
            }),
        ),
    )
    .unwrap();

    let hover_val = send_and_recv(
        &mut stdin,
        &mut reader,
        3,
        "textDocument/hover",
        json!({
            "textDocument": { "uri": html_uri },
            "position": pos_of(&html, "user.firstName", 7),
        }),
    );
    assert!(
        hover_val["contents"]["value"]
            .as_str()
            .is_some_and(|v| v.contains("firstName") && v.contains("string")),
        "unexpected subprocess hover: {hover_val}"
    );

    let rename_val = send_and_recv(
        &mut stdin,
        &mut reader,
        4,
        "textDocument/rename",
        json!({
            "textDocument": { "uri": html_uri },
            "position": pos_of(&html, "title | shout", 2),
            "newName": "pageTitle",
        }),
    );
    let changes = rename_val["changes"].as_object().expect("rename changes object");
    assert!(changes.keys().any(|k| k.ends_with("app.component.ts")));
    assert!(changes.keys().any(|k| k.ends_with("app.component.html")));

    send_and_recv(&mut stdin, &mut reader, 5, "shutdown", json!(null));
    write_message(&mut stdin, &RpcMessage::notification("exit", json!(null))).unwrap();
    drop(stdin);
    let status = child.wait().expect("wait ng-ls exit");
    assert!(status.success(), "ng-ls exited with {status}");
}
