//! Tests for source-file component `ngContentSelectors` resolution (`dependency_templates.rs`)
//! and control-flow content projection diagnostics (`NG8011`).

use std::collections::HashMap;

use serde_json::{json, Value};

fn diagnose(
    source: &str,
    external_resources: HashMap<String, String>,
    ng: Value,
) -> Vec<ng_analyze::NgDiagnostic> {
    let options = ng_transform::TransformOptions {
        external_resources,
        type_checking:
            ng_transform::typecheck::tcb::TypeCheckingOptions::from_angular_compiler_options(&ng),
        option_diagnostics: Some(ng_transform::compiler_options::verify_compiler_options(&ng)),
        ..Default::default()
    };
    let output =
        ng_transform::transform_component_file_with_diagnostics(source, "/test.ts", options, false)
            .expect("transform failed");
    output
        .diagnostics
        .into_iter()
        .filter(|d| d.code == 8011)
        .collect()
}

fn diagnose_single(source: &str) -> Vec<ng_analyze::NgDiagnostic> {
    diagnose(source, HashMap::new(), json!({}))
}

#[test]
fn same_file_if_else_if_else_prevents_content_projection() {
    let source = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'comp',
  template: '<ng-content/> <ng-content select="bar, [foo]"/> <ng-content select="[baz]"/>',
})
class Comp {}

@Component({
  imports: [Comp],
  template: `
    <comp>
      @if (expr === 1) {
        <div foo></div>
        breaks projection
      } @else if (expr === 2) {
        <div baz></div>
        breaks projection
      } @else {
        <ng-template foo></ng-template>
        breaks projection
      }
    </comp>
  `,
})
class TestCmp {
  expr = 0;
}
"#;
    let diags = diagnose_single(source);
    assert_eq!(diags.len(), 3, "{diags:?}");
    assert_eq!(diags[0].category, 0);
    assert!(
        diags[0].message_text.contains(
            r#"Node matches the "bar, [foo]" slot of the "Comp" component, but will not be projected into the specific slot because the surrounding @if has more than one node at its root."#
        ),
        "{}",
        diags[0].message_text
    );
    assert!(
        diags[1].message_text.contains(
            r#"Node matches the "[baz]" slot of the "Comp" component, but will not be projected into the specific slot because the surrounding @else if has more than one node at its root."#
        ),
        "{}",
        diags[1].message_text
    );
    assert!(
        diags[2].message_text.contains(
            r#"Node matches the "bar, [foo]" slot of the "Comp" component, but will not be projected into the specific slot because the surrounding @else has more than one node at its root."#
        ),
        "{}",
        diags[2].message_text
    );
}

#[test]
fn same_file_for_empty_switch_case_default_and_boundary() {
    let source = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'comp',
  template: '<ng-content/> <ng-content select="bar, [foo]"/> <ng-content select="[baz]"/>',
})
class Comp {}

@Component({
  imports: [Comp],
  template: `
    <comp>
      @for (i of [1, 2]; track i) {
        <div foo></div>
        breaks for
      } @empty {
        <div foo></div>
        breaks empty
      }
      @switch (expr) {
        @case (1) {
          <div foo></div>
          breaks case
        }
        @default {
          <div baz></div>
          breaks default
        }
      }
      @boundary {
        <div foo></div>
        breaks boundary
      } @error {
        <div foo></div>
        error block ignored
      }
    </comp>
  `,
})
class TestCmp {
  expr = 1;
}
"#;
    let diags = diagnose_single(source);
    let msgs: Vec<&str> = diags.iter().map(|d| d.message_text.as_str()).collect();
    assert_eq!(msgs.len(), 5, "{msgs:#?}");
    assert!(msgs[0].contains("surrounding @for has more than one node at its root."));
    assert!(msgs[1].contains("surrounding @empty has more than one node at its root."));
    assert!(msgs[2].contains("surrounding @case has more than one node at its root."));
    assert!(msgs[3].contains("surrounding @default has more than one node at its root."));
    assert!(msgs[4].contains("surrounding @boundary has more than one node at its root."));
}

#[test]
fn same_file_preserve_whitespaces_let_comments_and_catch_all() {
    let preserve_ws = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'comp',
  template: '<ng-content select="[foo]"/>',
})
class Comp {}

@Component({
  imports: [Comp],
  preserveWhitespaces: true,
  template: `
    <comp>
      @if (true) {
        <div foo></div>
      }
    </comp>
  `,
})
class TestCmp {}
"#;
    let diags = diagnose_single(preserve_ws);
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(diags[0]
        .message_text
        .contains("Note: the host component has `preserveWhitespaces: true`"));

    let no_diag_cases = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'catch-all',
  template: '<ng-content/>',
})
class CatchAll {}

@Component({
  selector: 'slotted',
  template: '<ng-content/> <ng-content select="[foo]"/>',
})
class Slotted {}

@Component({
  imports: [CatchAll, Slotted],
  template: `
    <catch-all>
      @if (true) {
        <div foo></div>
        breaks nothing
      }
    </catch-all>
    <slotted>
      @if (true) {
        <!-- before -->
        @let value = 1;
        <div foo>{{value}}</div>
        <!-- after -->
      }
      @boundary {
        <div foo></div>
      } @error {
        <div foo></div>
        fallback
      }
    </slotted>
  `,
})
class TestCmp {}
"#;
    assert_eq!(diagnose_single(no_diag_cases), vec![]);
}

#[test]
fn same_file_unicode_before_class_matches_utf16_name_span() {
    let source = r#"
// Non-ASCII prefix (emoji = 4 UTF-8 bytes, 2 UTF-16 code units; accented = 2 UTF-8, 1 UTF-16): 🚀 é
import {Component} from '@angular/core';

@Component({
  selector: 'comp',
  template: '<ng-content select="[foo]"/>',
})
class Comp {}

@Component({
  imports: [Comp],
  template: `<comp>@if (true) { <div foo></div> extra }</comp>`,
})
class TestCmp {}
"#;
    let diags = diagnose_single(source);
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(diags[0]
        .message_text
        .contains(r#"Node matches the "[foo]" slot of the "Comp" component"#));
}

#[test]
fn respects_suppress_and_error_category_options() {
    let source = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'comp',
  template: '<ng-content/> <ng-content select="bar, [foo]"/>',
})
class Comp {}

@Component({
  imports: [Comp],
  template: `<comp>@if (true) { <div foo></div> extra }</comp>`,
})
class TestCmp {}
"#;
    assert_eq!(
        diagnose(
            source,
            HashMap::new(),
            json!({
                "extendedDiagnostics": {
                    "checks": {
                        "controlFlowPreventingContentProjection": "suppress"
                    }
                }
            })
        ),
        vec![]
    );
    assert_eq!(
        diagnose(
            source,
            HashMap::new(),
            json!({
                "extendedDiagnostics": {
                    "defaultCategory": "suppress"
                }
            })
        ),
        vec![]
    );
    let errors = diagnose(
        source,
        HashMap::new(),
        json!({
            "extendedDiagnostics": {
                "checks": {
                    "controlFlowPreventingContentProjection": "error"
                }
            }
        }),
    );
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].category, 1);
}

#[test]
fn cross_file_inline_indirect_and_external_template_dependencies() {
    let mut resources = HashMap::new();
    resources.insert(
        "/comp_inline.ts".to_string(),
        r#"
// Unicode prefix 🚀 é
import {Component} from '@angular/core';

@Component({
  selector: 'comp-inline',
  template: '<ng-content/> <ng-content select="bar, [foo]"/>',
})
export class CompInline {}
"#
        .to_string(),
    );
    resources.insert(
        "/comp_ext.html".to_string(),
        r#"<ng-content/> <ng-content select="[ext-slot]"/>"#.to_string(),
    );
    resources.insert(
        "/comp_ext.ts".to_string(),
        r#"
import {Component} from '@angular/core';

const INDIRECT_TPL = '<ng-content select="[ind-slot]"/>';

@Component({
  selector: 'comp-ext',
  templateUrl: './comp_ext.html',
})
export class CompExt {}

@Component({
  selector: 'comp-ind',
  template: INDIRECT_TPL,
})
export class CompInd {}
"#
        .to_string(),
    );

    let source = r#"
import {Component} from '@angular/core';
import {CompInline} from './comp_inline';
import {CompExt, CompInd} from './comp_ext';

@Component({
  imports: [CompInline, CompExt, CompInd],
  template: `
    <comp-inline>
      @if (true) {
        <div foo></div>
        breaks projection
      }
    </comp-inline>
    <comp-ext>
      @if (true) {
        <div ext-slot></div>
        breaks projection
      }
    </comp-ext>
    <comp-ind>
      @if (true) {
        <div ind-slot></div>
        breaks projection
      }
    </comp-ind>
  `,
})
export class TestCmp {}
"#;

    let diags = diagnose(source, resources, json!({}));
    assert_eq!(diags.len(), 3, "{diags:?}");
    assert!(diags[0]
        .message_text
        .contains(r#"Node matches the "bar, [foo]" slot of the "CompInline" component"#));
    assert!(diags[1]
        .message_text
        .contains(r#"Node matches the "[ext-slot]" slot of the "CompExt" component"#));
    assert!(diags[2]
        .message_text
        .contains(r#"Node matches the "[ind-slot]" slot of the "CompInd" component"#));
}

#[test]
fn project_compiles_cross_file_dependencies_with_shared_cache() {
    let dir =
        std::env::temp_dir().join(format!("ng-transform-dep-templates-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    std::fs::write(
        dir.join("tsconfig.json"),
        r#"{"files": ["comp.ts", "consumer_a.ts", "consumer_b.ts"]}"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("comp.html"),
        r#"<ng-content/> <ng-content select="[slot]"/>"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("comp.ts"),
        r#"
import {Component} from '@angular/core';

@Component({
  selector: 'shared-comp',
  templateUrl: './comp.html',
})
export class SharedComp {}
"#,
    )
    .unwrap();
    let consumer = |name: &str| {
        format!(
            r#"
import {{Component}} from '@angular/core';
import {{SharedComp}} from './comp';

@Component({{
  selector: '{name}',
  imports: [SharedComp],
  template: `<shared-comp>@if (true) {{ <div slot></div> extra }}</shared-comp>`,
}})
export class {name} {{}}
"#
        )
    };
    std::fs::write(dir.join("consumer_a.ts"), consumer("ConsumerA")).unwrap();
    std::fs::write(dir.join("consumer_b.ts"), consumer("ConsumerB")).unwrap();

    let tsconfig = dir.join("tsconfig.json");
    let config = ng_transform::project::ProjectConfig::read(&tsconfig, false).unwrap();
    let project = ng_transform::project::Project::open(&tsconfig, config, true, &dir).unwrap();
    let chunks = project.chunks().unwrap();

    let mut ng8011_by_file: HashMap<String, Vec<String>> = HashMap::new();
    for chunk in &chunks {
        let chunk_ctx = project.prepare_chunk(chunk);
        for file in &chunk.files {
            let path = std::path::Path::new(&file.file_path);
            let content = project.read_file(path).unwrap();
            let out = project.compile_file(path, &content, &chunk_ctx).unwrap();
            let msgs: Vec<String> = out
                .diagnostics
                .into_iter()
                .filter(|d| d.code == 8011)
                .map(|d| d.message_text)
                .collect();
            if !msgs.is_empty() {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                ng8011_by_file.insert(name, msgs);
            }
        }
    }

    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(ng8011_by_file.len(), 2, "{ng8011_by_file:?}");
    for consumer_file in ["consumer_a.ts", "consumer_b.ts"] {
        let msgs = ng8011_by_file
            .get(consumer_file)
            .unwrap_or_else(|| panic!("expected NG8011 for {consumer_file}"));
        assert_eq!(msgs.len(), 1);
        assert!(msgs[0].contains(r#"Node matches the "[slot]" slot of the "SharedComp" component"#));
    }
}

#[test]
fn dts_components_with_and_without_selectors_are_handled_cleanly() {
    let mut resources = HashMap::new();
    resources.insert(
        "/ext.d.ts".to_string(),
        r#"
import * as i0 from '@angular/core';
export declare class SlotCmp {
  static ɵcmp: i0.ɵɵComponentDeclaration<SlotCmp, 'with-slot', never, {}, {}, never, ['[header]'], true, never>;
}
export declare class LegacyCmp {
  static ɵcmp: i0.ɵɵComponentDeclaration<LegacyCmp, 'legacy-comp', never, {}, {}, never>;
}
export declare class LegacyModule {
  static ɵmod: i0.ɵɵNgModuleDeclaration<LegacyModule, [typeof LegacyCmp], never, [typeof LegacyCmp]>;
}
"#
        .to_string(),
    );
    let source = r#"
import {Component} from '@angular/core';
import {SlotCmp, LegacyModule} from './ext';

@Component({
  imports: [SlotCmp, LegacyModule],
  template: `
    <with-slot>@if (true) { <div header>a</div> <span>b</span> }</with-slot>
    <legacy-comp>@if (true) { <span>a</span> <span>b</span> }</legacy-comp>
  `,
})
export class AppCmp {}
"#;
    let diags = diagnose(source, resources, json!({}));
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(diags[0]
        .message_text
        .contains(r#"Node matches the "[header]" slot of the "SlotCmp" component"#));
}
