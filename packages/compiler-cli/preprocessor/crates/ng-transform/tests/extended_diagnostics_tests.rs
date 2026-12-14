//! The template semantics (NG8005), extended template (NG81xx, NG8021) and
//! `unusedStandaloneImports` (NG8113) diagnostics of the type-checking stage, and the compiler
//! option diagnostics that disable them: a selection of the TS suite's
//! `tests/extended_diagnostics.test.ts` and `tests/template_semantics.test.ts`.

use serde_json::{json, Value};

/// A diagnostic the pipeline reported: its code, category, message and the text it underlines.
#[derive(Debug, PartialEq)]
struct Reported {
    code: u32,
    category: u8,
    message: String,
    text: String,
}

/// The diagnostics of `/app.component.ts` holding `source`, compiled in optimized mode with the
/// Angular compiler options `ng`.
fn diagnose_with(source: &str, ng: Value) -> Vec<Reported> {
    let options = ng_transform::TransformOptions {
        type_checking:
            ng_transform::typecheck::tcb::TypeCheckingOptions::from_angular_compiler_options(&ng),
        option_diagnostics: Some(ng_transform::compiler_options::verify_compiler_options(&ng)),
        ..Default::default()
    };
    let output = ng_transform::transform_component_file_with_diagnostics(
        source,
        "/app.component.ts",
        options,
        false,
    )
    .expect("transform failed");
    output
        .diagnostics
        .into_iter()
        .map(|d| {
            let text = d
                .span
                .map(|span| {
                    // The spans count UTF-16 code units; the sources here are ASCII.
                    source[span.start as usize..span.end as usize].to_string()
                })
                .unwrap_or_default();
            Reported {
                code: d.code,
                category: d.category,
                message: d.message_text,
                text,
            }
        })
        .collect()
}

fn diagnose(source: &str) -> Vec<Reported> {
    diagnose_with(source, json!({}))
}

fn component(template: &str, members: &str) -> String {
    format!(
        r#"import {{ Component, signal }} from '@angular/core';

@Component({{
  selector: 'app-comp',
  template: `{template}`,
}})
export class AppComponent {{
  {members}
}}
"#
    )
}

#[test]
fn ng8101_invalid_banana_in_box() {
    let diagnostics = diagnose(&component(r#"<input ([ngModel])="value">"#, "value = '';"));
    assert_eq!(
        diagnostics,
        vec![Reported {
            code: 8101,
            category: 0,
            message: "In the two-way binding syntax the parentheses should be inside the brackets, ex. '[(ngModel)]=\"value\"'. Find more at https://angular.dev/extended-diagnostics/NG8101".to_string(),
            text: r#"([ngModel])="value""#.to_string(),
        }]
    );
}

#[test]
fn category_overrides_and_default_category() {
    let source = component(
        r#"<input ([ngModel])="value"> @let unused = 1; <div attr.id="a"></div>"#,
        "value = '';",
    );
    let diagnostics = diagnose_with(
        &source,
        json!({"extendedDiagnostics": {
            "defaultCategory": "error",
            "checks": {"invalidBananaInBox": "warning", "unusedLetDeclaration": "suppress"},
        }}),
    );
    let summary: Vec<(u32, u8)> = diagnostics.iter().map(|d| (d.code, d.category)).collect();
    assert_eq!(summary, vec![(8101, 0), (8104, 1)]);
    assert_eq!(
        diagnostics[1].message,
        "Static attributes should be written without the 'attr.' prefix. For example, id=\"a\"."
    );
}

#[test]
fn option_diagnostics_disable_the_template_checks() {
    let source = component(r#"<input ([ngModel])="value">"#, "value = '';");
    let diagnostics = diagnose_with(
        &source,
        json!({"extendedDiagnostics": {"checks": {"notACheck": "error"}}}),
    );
    assert_eq!(diagnostics, vec![]);
}

#[test]
fn ng8112_unused_let_declaration() {
    let diagnostics = diagnose(&component("@let used = 1; @let unused = 2; {{ used }}", ""));
    assert_eq!(
        diagnostics
            .iter()
            .map(|d| (d.code, d.text.as_str()))
            .collect::<Vec<_>>(),
        vec![(8112, "@let unused = 2;")]
    );
}

#[test]
fn ng8114_unparenthesized_nullish_coalescing() {
    let diagnostics = diagnose(&component(
        "{{ a ?? b || c }} {{ (a ?? b) || c }}",
        "a: string | null = null; b = ''; c = '';",
    ));
    assert_eq!(
        diagnostics
            .iter()
            .map(|d| (d.code, d.text.as_str()))
            .collect::<Vec<_>>(),
        vec![(8114, "a ?? b || c")]
    );
}

#[test]
fn ng8109_interpolated_signal_not_invoked() {
    let diagnostics = diagnose(&component(
        "{{ count }} {{ count() }} @let alias = count; {{ alias }} <div [title]=\"count\"></div>",
        "count = signal(0);",
    ));
    assert_eq!(
        diagnostics
            .iter()
            .map(|d| (d.code, d.text.as_str()))
            .collect::<Vec<_>>(),
        vec![(8109, "count"), (8109, "alias"), (8109, "count")]
    );
    assert_eq!(
        diagnostics[0].message,
        "count is a function and should be invoked: count()}. Find more at https://angular.dev/extended-diagnostics/NG8109"
    );
}

#[test]
fn ng8021_defer_trigger_misconfiguration() {
    let diagnostics = diagnose(&component(
        "@defer (on immediate; prefetch on idle) { a } @defer (on timer(100ms); prefetch on timer(200ms)) { b }",
        "",
    ));
    assert_eq!(
        diagnostics
            .iter()
            .map(|d| (d.code, d.message.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (8021, "Prefetch triggers have no effect because 'immediate' executes earlier. Find more at https://angular.dev/extended-diagnostics/NG8021"),
            (8021, "The Prefetch 'timer(200ms)' is not scheduled before the main 'timer(100ms)', so it won't run prior to rendering. Lower the prefetch timing or remove it. Find more at https://angular.dev/extended-diagnostics/NG8021"),
        ]
    );
}

#[test]
fn ng8005_write_to_a_template_variable_with_related_information() {
    let source = component(
        r#"@for (item of items; track item) { <button (click)="$index = 1"></button> }"#,
        "items: string[] = [];",
    );
    let options = ng_transform::TransformOptions {
        option_diagnostics: Some(Vec::new()),
        ..Default::default()
    };
    let output = ng_transform::transform_component_file_with_diagnostics(
        &source,
        "/app.component.ts",
        options,
        false,
    )
    .expect("transform failed");
    assert_eq!(output.diagnostics.len(), 1, "{:?}", output.diagnostics);
    let diagnostic = &output.diagnostics[0];
    assert_eq!(diagnostic.code, 8005);
    assert_eq!(diagnostic.category, 1);
    assert_eq!(
        diagnostic.message_text,
        "Cannot use variable '$index' as the left-hand side of an assignment expression. Template variables are read-only."
    );
    let span = diagnostic.span.expect("span");
    assert_eq!(
        &source[span.start as usize..span.end as usize],
        "$index = 1"
    );
    assert_eq!(diagnostic.related_information.len(), 1);
    let related = &diagnostic.related_information[0];
    assert_eq!(related.message_text, "'$index' is declared here.");
    assert_eq!(related.file_path, "/app.component.ts");
}

#[test]
fn ng8113_unused_standalone_imports() {
    let source = r#"import { Component, Directive } from '@angular/core';

@Directive({ selector: '[used]' })
export class UsedDir {}

@Directive({ selector: '[unused]' })
export class UnusedDir {}

@Component({
  selector: 'app-comp',
  imports: [UsedDir, UnusedDir],
  template: '<div used></div>',
})
export class AppComponent {}
"#;
    let diagnostics = diagnose(source);
    assert_eq!(
        diagnostics,
        vec![Reported {
            code: 8113,
            category: 0,
            message: "UnusedDir is not used within the template of AppComponent".to_string(),
            text: "UnusedDir".to_string(),
        }]
    );
}

#[test]
fn arrow_function_param_shadowing_template_variable_allows_writes_and_track() {
    let source = component(
        r#"
          @for (item of items; track item.tags.find((tag) => tag.primary)) {
            <button (click)="run((item) => item = 1)"></button>
          }
        "#,
        "items = [{tags: [{primary: true}]}]; run(fn: (v: number) => void) {}",
    );
    let options = ng_transform::TransformOptions {
        option_diagnostics: Some(Vec::new()),
        ..Default::default()
    };
    let output = ng_transform::transform_component_file_with_diagnostics(
        &source,
        "/app.component.ts",
        options,
        false,
    )
    .expect("transform failed");
    assert!(
        output.diagnostics.is_empty(),
        "expected no diagnostics, got {:?}",
        output.diagnostics
    );
    let tcb = output.tcb.expect("tcb");
    assert!(
        tcb.diagnostics.is_empty(),
        "expected no TCB diagnostics, got {:?}",
        tcb.diagnostics
    );
    assert!(
        !output.code.contains("ɵɵarrowFunction"),
        "arrow function inside @for track should not be hoisted into ɵɵarrowFunction:\n{}",
        output.code
    );
}

#[test]
fn arrow_function_parameters_in_host_bindings_resolve_in_tcb() {
    let source = r#"import { Directive } from '@angular/core';

@Directive({
  selector: 'button[dir]',
  host: {
    '[attr.id]': '((a, b) => a / b + componentProp)(6, 12)',
    '(click)': 'handle(((event) => event.target)($event))',
  },
})
export class Dir {
  componentProp = 1;
  handle(target: EventTarget | null) {}
}
"#;
    let mut options = ng_transform::TransformOptions::default();
    options.type_checking.strict_templates = Some(true);
    options.type_checking.type_check_host_bindings = Some(true);
    let output =
        ng_transform::transform_component_file_with_diagnostics(source, "/dir.ts", options, false)
            .expect("transform failed");
    assert!(
        output.diagnostics.is_empty(),
        "expected no diagnostics, got {:?}",
        output.diagnostics
    );
    let tcb = output.tcb.expect("tcb");
    assert!(
        tcb.diagnostics.is_empty(),
        "expected no TCB diagnostics, got {:?}",
        tcb.diagnostics
    );
    assert!(
        !tcb.code.contains("(this).a")
            && !tcb.code.contains("(this).b")
            && !tcb.code.contains("(this).event"),
        "arrow function parameters in host bindings should not resolve to `this`:\n{}",
        tcb.code
    );
}
