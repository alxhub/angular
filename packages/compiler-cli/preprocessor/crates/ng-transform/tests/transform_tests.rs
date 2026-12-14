use ng_transform::transform::transform_component_file;

#[test]
fn test_transform_basic_component() {
    let source = r#"import { Component } from '@angular/core';

@Component({
  selector: 'app-root',
  template: '<div>Hello World</div>',
  standalone: true,
})
export class AppComponent {}
"#;

    let output = transform_component_file(source, "app.component.ts")
        .expect("transform_component_file failed");

    let expected = r#"import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';


export class AppComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppComponent, never> = function AppComponent_Factory(__ngFactoryType__: any): any {
  return new (__ngFactoryType__ || AppComponent)();
};
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<AppComponent, 'app-root', never, {}, {}, never, never, true, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({type: AppComponent, selectors: [['app-root']], decls: 2, vars: 0, template: function AppComponent_Template(rf: number, ctx: any): any {
      if (rf & 1) {
        i0.ɵɵelementStart(0, 'div');
        i0.ɵɵtext(1, 'Hello World');
        i0.ɵɵelementEnd();
      }
    }, encapsulation: 2});
  static {
    ((typeof ngDevMode === 'undefined' || ngDevMode) && i0.ɵsetClassMetadata(AppComponent, [{type: Component, args: [{
  selector: 'app-root',
  template: '<div>Hello World</div>',
  standalone: true,
}]}], null, null));
  }
}
((): any => {
    ((typeof ngDevMode === 'undefined' || ngDevMode) && i0.ɵsetClassDebugInfo(AppComponent, {className: 'AppComponent', filePath: 'app.component.ts', lineNumber: 8}));

})();
"#;

    assert_eq!(output, expected);
}

#[test]
fn test_transform_non_component_file() {
    let source = r#"export function add(a: number, b: number): number {
  return a + b;
}
"#;
    let output = transform_component_file(source, "utils.ts")
        .expect("transform_component_file should succeed");
    assert_eq!(output, source);
}

/// ngtsc never reuses an import for generated code, and moves a generated namespace alias the
/// file already binds to `i<n>_<k>` (upstream d3dedf53e4). Every `@angular/core` reference the
/// emitters print, the template pipeline's included, goes through that alias.
#[test]
fn test_transform_prints_core_through_the_allocated_alias() {
    let source = r#"import { Component, Directive, Injectable, NgModule, Pipe } from '@angular/core';
import * as i0 from '@angular/core';

@Injectable({ providedIn: 'root' })
export class Svc {}

@Pipe({ name: 'up' })
export class UpPipe {
  transform(v: string) { return v; }
}

@Directive({ selector: '[dir]', host: { '[title]': 'title' } })
export class Dir {
  title = '';
}

@Component({
  selector: 'my-comp',
  template: '<span [title]="name | up" (click)="go()">{{ name }}</span>',
  imports: [UpPipe],
})
export class MyComp {
  name = '';
  go() {}
}

@NgModule({})
export class Mod {}
"#;
    let output = transform_component_file(source, "my-comp.ts")
        .expect("transform_component_file should succeed");

    assert_eq!(
        output
            .matches("import * as i0 from '@angular/core'")
            .count(),
        1,
        "the user's own namespace import stays as written:\n{output}"
    );
    assert!(
        output.contains("import * as i0_1 from '@angular/core';"),
        "{output}"
    );
    for expected in [
        "static ɵfac: i0_1.ɵɵFactoryDeclaration<MyComp, never>",
        "static ɵcmp: i0_1.ɵɵComponentDeclaration<",
        "i0_1.ɵɵdefineComponent({",
        "i0_1.ɵɵelementStart(0, 'span', 0);",
        "i0_1.ɵɵlistener('click', function MyComp_Template_span_click_0_listener(",
        "i0_1.ɵɵpipe(1, 'up');",
        "i0_1.ɵɵproperty('title', i0_1.ɵɵpipeBind1(1, 2, ctx.name));",
        "i0_1.ɵɵtextInterpolate(ctx.name);",
        "i0_1.ɵɵdefinePipe({",
        "i0_1.ɵɵdefineDirective({",
        "i0_1.ɵɵdomProperty('title', ctx.title);",
        "i0_1.ɵɵdefineInjectable({",
        "i0_1.ɵɵInjectableDeclaration<any>",
        "i0_1.ɵɵdefineNgModule({",
        "i0_1.ɵɵdefineInjector({",
        "dependencies: i0_1.ɵɵgetComponentDepsFactory(MyComp, [UpPipe]),",
    ] {
        assert!(output.contains(expected), "missing `{expected}`:\n{output}");
    }
    assert!(
        !output.contains("i0.ɵ"),
        "no generated reference may resolve to the user's `i0`:\n{output}"
    );
}

#[test]
fn test_transform_nested_template() {
    let source = r#"import { Component } from '@angular/core';

@Component({
  selector: 'nested-comp',
  template: '<div><h1>Title</h1><p>Body</p></div>',
  standalone: true,
})
export class NestedComp {}
"#;
    let output = transform_component_file(source, "nested.component.ts")
        .expect("transform_component_file should succeed");

    assert!(output.contains("decls: 5"));
    assert!(output.contains("vars: 0"));
    assert!(output.contains("i0.ɵɵelementStart(0, 'div')(1, 'h1');"));
    assert!(output.contains("i0.ɵɵtext(2, 'Title');"));
    assert!(output.contains("i0.ɵɵelementEnd();"));
    assert!(output.contains("i0.ɵɵelementStart(3, 'p');"));
    assert!(output.contains("i0.ɵɵtext(4, 'Body');"));
    assert!(output.contains("i0.ɵɵelementEnd()();"));
    assert!(output.contains("className: 'NestedComp'"));
    assert!(output.contains("filePath: 'nested.component.ts'"));
}

#[test]
fn test_transform_greeting_component_golden_parity() {
    let source_md = std::fs::read_to_string("../../test/golden/component_inputs_outputs/source.md")
        .or_else(|_| std::fs::read_to_string("test/golden/component_inputs_outputs/source.md"))
        .or_else(|_| {
            std::fs::read_to_string(
                "packages/compiler-cli/preprocessor/test/golden/component_inputs_outputs/source.md",
            )
        })
        .expect("Failed to read source.md");

    let golden_md = std::fs::read_to_string("../../test/golden/component_inputs_outputs/golden.md")
        .or_else(|_| std::fs::read_to_string("test/golden/component_inputs_outputs/golden.md"))
        .or_else(|_| {
            std::fs::read_to_string(
                "packages/compiler-cli/preprocessor/test/golden/component_inputs_outputs/golden.md",
            )
        })
        .expect("Failed to read golden.md");

    // Extract greeting.component.ts from source.md
    let source_marker = "# /greeting.component.ts\n```ts\n";
    let source_start =
        source_md.find(source_marker).expect("marker in source.md") + source_marker.len();
    let source_end = source_md[source_start..]
        .find("\n```")
        .expect("end code block")
        + source_start;
    let source_code = &source_md[source_start..source_end];

    // Extract out/greeting.component.ts from golden.md
    let golden_marker = "# /out/greeting.component.ts\n```ts\n";
    let golden_start =
        golden_md.find(golden_marker).expect("marker in golden.md") + golden_marker.len();
    let golden_end = golden_md[golden_start..]
        .find("\n```")
        .expect("end code block")
        + golden_start;
    let expected_code = &golden_md[golden_start..golden_end];

    let transformed = transform_component_file(source_code, "greeting.component.ts")
        .expect("transform_component_file should succeed");

    assert_reprints_equal(
        &transformed,
        expected_code,
        "Transformed GreetingComponent must match the golden output",
    );
}

#[test]
fn test_transform_app_component_inputs_outputs() {
    let source_md = std::fs::read_to_string("../../test/golden/component_inputs_outputs/source.md")
        .or_else(|_| std::fs::read_to_string("test/golden/component_inputs_outputs/source.md"))
        .or_else(|_| {
            std::fs::read_to_string(
                "packages/compiler-cli/preprocessor/test/golden/component_inputs_outputs/source.md",
            )
        })
        .expect("Failed to read source.md");

    let golden_md = std::fs::read_to_string("../../test/golden/component_inputs_outputs/golden.md")
        .or_else(|_| std::fs::read_to_string("test/golden/component_inputs_outputs/golden.md"))
        .or_else(|_| {
            std::fs::read_to_string(
                "packages/compiler-cli/preprocessor/test/golden/component_inputs_outputs/golden.md",
            )
        })
        .expect("Failed to read golden.md");

    // Extract app.component.ts from source.md
    let source_marker = "# /app.component.ts\n```ts\n";
    let source_start =
        source_md.find(source_marker).expect("marker in source.md") + source_marker.len();
    let source_end = source_md[source_start..]
        .find("\n```")
        .expect("end code block")
        + source_start;
    let source_code = &source_md[source_start..source_end];

    // Extract out/app.component.ts from golden.md
    let golden_marker = "# /out/app.component.ts\n```ts\n";
    let golden_start =
        golden_md.find(golden_marker).expect("marker in golden.md") + golden_marker.len();
    let golden_end = golden_md[golden_start..]
        .find("\n```")
        .expect("end code block")
        + golden_start;
    let _expected_code = &golden_md[golden_start..golden_end];
    let expected_code = &golden_md[golden_start..golden_end];

    let transformed = transform_component_file(source_code, "app.component.ts")
        .expect("transform_component_file should succeed");

    eprintln!("TRANSFORMED APP COMPONENT:\n{}", transformed);
    assert!(transformed.contains(
        "dependencies: i0.ɵɵgetComponentDepsFactory(AppComponent, [GreetingComponent]),"
    ));
    assert!(transformed.contains("static ɵcmp: i0.ɵɵComponentDeclaration<"));
    assert!(transformed.contains("static ɵfac: i0.ɵɵFactoryDeclaration<AppComponent, never>"));
    assert!(transformed.contains("i0.ɵsetClassMetadata(AppComponent, "));
    assert!(transformed.contains("className: 'AppComponent'"));
    assert_reprints_equal(
        &transformed,
        expected_code,
        "Transformed AppComponent must match the golden output",
    );
}

/// Asserts that `actual` and `expected` are the same program once both are re-printed from their
/// ASTs without comments, as the tool golden harness compares them. The goldens are stored
/// Prettier-reflowed, a layout the TS pipeline's output does not have before Prettier, and
/// neither does this one.
fn assert_reprints_equal(actual: &str, expected: &str, message: &str) {
    let reprint = |code: &str| {
        let allocator = oxc_allocator::Allocator::default();
        let ret = oxc_parser::Parser::new(&allocator, code, oxc_span::SourceType::ts()).parse();
        assert!(
            !ret.diagnostics.has_errors() && !ret.panicked,
            "{message}: does not parse as TypeScript:\n{code}"
        );
        oxc_codegen::Codegen::new()
            .with_options(oxc_codegen::CodegenOptions {
                comments: oxc_codegen::CommentOptions::disabled(),
                ..oxc_codegen::CodegenOptions::default()
            })
            .build(&ret.program)
            .code
    };
    assert_eq!(reprint(actual), reprint(expected), "{message}");
}

/// The diagnostics of `app.component.ts` with `template`/`deferred_imports` filled in, next to a
/// standalone `CompA` (the TS suite's `defer_named_blocks.test.ts` fixture).
fn defer_named_block_diagnostics(deferred_imports: &str, template: &str) -> Vec<(u32, String)> {
    let source = format!(
        r#"import {{ Component }} from '@angular/core';
import {{ CompA }} from './comp-a';

@Component({{
  selector: 'app-comp',
  standalone: true,
  imports: [CompA],
  {deferred_imports}
  template: `{template}`,
}})
export class AppComponent {{}}
"#
    );
    let mut options = ng_transform::TransformOptions::default();
    options.external_resources.insert(
        "comp-a.ts".to_string(),
        "import { Component } from '@angular/core';\n@Component({ selector: 'comp-a', template: 'A', standalone: true })\nexport class CompA {}\n".to_string(),
    );
    let output = ng_transform::transform_component_file_with_diagnostics(
        &source,
        "app.component.ts",
        options,
        true,
    )
    .expect("transform failed");
    output
        .diagnostics
        .into_iter()
        .map(|d| (d.code, d.message_text))
        .collect()
}

/// Like the TS suite's `toContain` checks: `diagnostics` include `expected` (the fixture also
/// gets NG8014, since `CompA` is in both `imports` and `deferredImports`).
fn assert_reports(diagnostics: Vec<(u32, String)>, expected: (u32, String)) {
    assert!(
        diagnostics.contains(&expected),
        "expected {expected:?} in {diagnostics:?}"
    );
}

#[test]
fn test_ng11100_defer_block_without_name_when_deferred_imports_is_an_object() {
    assert_reports(
        defer_named_block_diagnostics(
            "deferredImports: { blockA: [CompA] },",
            "@defer { <comp-a /> }"
        ),
        (
            11100,
            "@defer block must specify a 'name' parameter (e.g. '@defer (name blockName)') when 'deferredImports' is defined.".to_string()
        ),
    );
}

#[test]
fn test_ng11101_defer_block_name_references_unknown_block() {
    assert_reports(
        defer_named_block_diagnostics(
            "deferredImports: { blockA: [CompA] },",
            "@defer (name unknownBlock) { <comp-a /> }"
        ),
        (
            11101,
            "The 'name' parameter references block 'unknownBlock' which is missing from '@Component.deferredImports'.".to_string()
        ),
    );
}

#[test]
fn test_ng11102_defer_block_name_without_deferred_imports() {
    assert_reports(
        defer_named_block_diagnostics("", "@defer (name blockA) { <comp-a /> }"),
        (
            11102,
            "The 'name' parameter can only be used when '@Component.deferredImports' is defined."
                .to_string(),
        ),
    );
}

/// The TS suite's "routes template parse diagnostics through the channel"
/// (`tests/tier1_f5_ts_layer.test.ts`): a template with a parse error is reported as one NG5002
/// error (the processor's `parsed.errors` loop), at the error's span in the file, and the
/// component is not compiled.
#[test]
fn test_template_parse_errors_are_reported_as_ng5002() {
    let source = r#"
import { Component } from '@angular/core';

@Component({
  selector: 'app-invalid-template',
  template: '<div><span></div>',
  standalone: true,
})
export class InvalidTemplateComponent {}
"#;
    let output = ng_transform::transform_component_file_with_diagnostics(
        source,
        "app.component.ts",
        ng_transform::TransformOptions::default(),
        false,
    )
    .expect("transform failed");
    assert_eq!(output.diagnostics.len(), 1, "{:?}", output.diagnostics);
    let diagnostic = &output.diagnostics[0];
    assert_eq!(diagnostic.code, 5002);
    assert_eq!(diagnostic.category, 1);
    assert!(
        diagnostic
            .message_text
            .contains("Unexpected closing tag \"div\""),
        "{}",
        diagnostic.message_text
    );
    // The template is lexed in place, so the span is the offending `</div>` in the file.
    let span = diagnostic.span.as_ref().expect("span");
    assert_eq!(&source[span.start as usize..span.end as usize], "</div>");
    assert!(
        !output.code.contains("ɵɵdefineComponent"),
        "{}",
        output.code
    );
}

/// `ɵsetClassMetadata` copies the decorator arguments verbatim, so a multi-line `template` literal
/// keeps its value: the static block is indented by the printer, not line by line afterwards (which
/// re-indented the literal's lines and changed the template TestBed overrides and JIT read). The
/// golden comparison normalizes the indentation inside template literals, so it is pinned here.
#[test]
fn test_set_class_metadata_keeps_multi_line_template_literal() {
    let source = r#"import { Component } from '@angular/core';

@Component({
  selector: 'demo-controls-test',
  template: `
    <demo-controls [enableDarkModeToggle]="enabled" />
  `,
})
export class DemoControlsTestComponent {
  enabled = true;
}
"#;

    let output = transform_component_file(source, "demo-controls_test.ts")
        .expect("transform_component_file failed");

    assert!(
        output.contains(
            "args: [{\n  selector: 'demo-controls-test',\n  template: `\n    <demo-controls [enableDarkModeToggle]=\"enabled\" />\n  `,\n}]}]"
        ),
        "the decorator arguments must be copied verbatim:\n{output}"
    );
}

/// The DOM schema diagnostics (NG8002) the type-checking file of `test.ts` reports with
/// `strictNgTemplateTypes` set as given and `strictTemplates` on (the default), as upstream's
/// `strictNgTemplateTypes` suite in `template_typecheck_spec.ts` drives `env.driveDiagnostics()`.
fn ng_template_binding_diagnostics(source: &str, strict_ng_template_types: bool) -> Vec<String> {
    ng_template_binding_diagnostics_with(source, |options| {
        options.strict_ng_template_types = Some(strict_ng_template_types);
    })
}

fn ng_template_binding_diagnostics_with(
    source: &str,
    configure: impl FnOnce(&mut ng_transform::typecheck::tcb::TypeCheckingOptions),
) -> Vec<String> {
    let mut options = ng_transform::TransformOptions::default();
    configure(&mut options.type_checking);
    let output =
        ng_transform::transform_component_file_with_diagnostics(source, "test.ts", options, false)
            .expect("transform failed");
    output
        .tcb
        .expect("an optimized compilation emits a type-checking file")
        .diagnostics
        .into_iter()
        .filter(|d| d.code == Some(8002))
        .map(|d| d.message)
        .collect()
}

#[test]
fn test_strict_ng_template_types_reports_unknown_properties_on_an_ng_template() {
    let source = r#"import {Component} from '@angular/core';
@Component({
  selector: 'blah',
  template: '<ng-template [foo]="1"></ng-template>',
})
export class FooCmp {}
"#;
    assert_eq!(
        ng_template_binding_diagnostics(source, true),
        vec!["Can't bind to 'foo' since it isn't a known property of 'ng-template'.\n\
1. If 'foo' is an Angular directive, then add 'CommonModule' to the '@Component.imports' of this component.\n\
2. To allow any property add 'NO_ERRORS_SCHEMA' to the '@Component.schemas' of this component."
            .to_string()]
    );
    // Without the option, bindings on an `<ng-template>` are not checked against the schema.
    assert!(ng_template_binding_diagnostics(source, false).is_empty());
}

#[test]
fn test_strict_ng_template_types_honors_no_errors_schema() {
    let source = r#"import {Component, NO_ERRORS_SCHEMA} from '@angular/core';
@Component({
  selector: 'blah',
  template: '<ng-template [foo]="1"></ng-template>',
  schemas: [NO_ERRORS_SCHEMA],
})
export class FooCmp {}
"#;
    assert!(ng_template_binding_diagnostics(source, true).is_empty());
}

#[test]
fn test_strict_ng_template_types_reports_despite_custom_elements_schema() {
    let source = r#"import {Component, CUSTOM_ELEMENTS_SCHEMA} from '@angular/core';
@Component({
  selector: 'blah',
  schemas: [CUSTOM_ELEMENTS_SCHEMA],
  template: '<ng-template [foo]="1"></ng-template>',
})
export class FooCmp {}
"#;
    let diagnostics = ng_template_binding_diagnostics(source, true);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(diagnostics[0]
        .starts_with("Can't bind to 'foo' since it isn't a known property of 'ng-template'"));
}

#[test]
fn test_strict_ng_template_types_reports_standard_dom_properties() {
    let source = r#"import {Component} from '@angular/core';
@Component({
  selector: 'blah',
  template: `<ng-template [id]="'my-id'"></ng-template>`,
})
export class FooCmp {}
"#;
    let diagnostics = ng_template_binding_diagnostics(source, true);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(diagnostics[0]
        .starts_with("Can't bind to 'id' since it isn't a known property of 'ng-template'"));
}

#[test]
fn test_strict_ng_template_types_skips_properties_claimed_by_a_directive() {
    let source = r#"import {Component, Directive, Input} from '@angular/core';
@Directive({selector: '[foo]'})
export class FooDir {
  @Input() foo: number = 0;
}
@Component({
  selector: 'blah',
  imports: [FooDir],
  template: '<ng-template [foo]="1"></ng-template>',
})
export class FooCmp {}
"#;
    assert!(ng_template_binding_diagnostics(source, true).is_empty());
}

#[test]
fn test_strict_ng_template_types_skips_bindings_matching_a_directive_selector() {
    let source = r#"import {Component, Directive} from '@angular/core';
@Directive({selector: '[foobar]'})
export class FoobarDirective {}
@Component({
  selector: 'blah',
  imports: [FoobarDirective],
  template: '<ng-template #foo [foobar]>foo</ng-template>',
})
export class FooCmp {}
"#;
    assert!(ng_template_binding_diagnostics(source, true).is_empty());
}

#[test]
fn test_strict_ng_template_types_skips_an_ng_template_inside_svg() {
    let source = r#"import {Component, Directive} from '@angular/core';
@Directive({selector: '[ngTemplateOutlet]'})
export class NgTemplateOutlet {}
@Component({
  selector: 'blah',
  imports: [NgTemplateOutlet],
  template: '<svg><ng-template [ngTemplateOutlet]="foo"></ng-template></svg>',
})
export class FooCmp {
  foo: any;
}
"#;
    assert!(ng_template_binding_diagnostics(source, true).is_empty());
}

#[test]
fn test_strict_ng_template_types_reports_unclaimed_properties_next_to_a_directive() {
    let source = r#"import {Component, Directive, Input} from '@angular/core';
@Directive({selector: '[foo]'})
export class FooDir {
  @Input() foo: number = 0;
}
@Component({
  selector: 'blah',
  imports: [FooDir],
  template: '<ng-template [foo]="1" [bar]="2"></ng-template>',
})
export class FooCmp {}
"#;
    assert_eq!(
        ng_template_binding_diagnostics(source, true),
        vec!["Can't bind to 'bar' since it isn't a known property of 'ng-template'.\n\
1. If 'bar' is an Angular directive, then add 'CommonModule' to the '@Component.imports' of this component.\n\
2. To allow any property add 'NO_ERRORS_SCHEMA' to the '@Component.schemas' of this component."
            .to_string()]
    );
}

/// The deep schema checks (`appendDeepSchemaChecks`), which run for the bodies of templates that
/// are not type-checked themselves: here `strictTemplates: false` skips template bodies while
/// `annotateForClosureCompiler` keeps schema checks in them.
#[test]
fn test_strict_ng_template_types_reports_in_deep_schema_checks() {
    let source = r#"import {Component, Directive} from '@angular/core';
@Directive({selector: '[myDir]'})
export class MyDir {}
@Component({
  selector: 'blah',
  imports: [MyDir],
  template: '<ng-template><ng-template myDir [foo]="1"></ng-template></ng-template>',
})
export class FooCmp {}
"#;
    let diagnostics = ng_template_binding_diagnostics_with(source, |options| {
        options.strict_templates = Some(false);
        options.annotate_for_closure_compiler = true;
        options.strict_ng_template_types = Some(true);
    });
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(diagnostics[0]
        .starts_with("Can't bind to 'foo' since it isn't a known property of 'ng-template'"));
}

#[test]
fn test_strict_ng_template_types_ignores_structural_directive_templates() {
    let source = r#"import {Component, Directive, Input} from '@angular/core';
@Directive({selector: '[appIf]'})
export class AppIf {
  @Input() appIf: unknown;
}
@Component({
  selector: 'blah',
  imports: [AppIf],
  template: '<div *appIf="true" [title]="1"></div>',
})
export class FooCmp {}
"#;
    assert!(ng_template_binding_diagnostics(source, true).is_empty());
}

#[test]
fn test_signal_debug_names_in_classless_files() {
    use ng_transform::source_map::{generate_map, SourceMapOptions};
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"import {signal, computed, linkedSignal, resource} from '@angular/core';
import {httpResource} from '@angular/common/http';

const testSignal = signal('Hello World');
const testSignalOpts = signal('Hello World', { equal: () => true });
const testComputed = computed(() => testSignal());
const testComputedOpts = computed(() => testSignal(), { equal: () => true });
const testLinked = linkedSignal(() => testSignal());
const testLinkedOpts = linkedSignal(() => testSignal(), { equal: () => true });
const testLinkedObj = linkedSignal({
  source: testSignal,
  computation: (src, prev) => src,
});
const testResource = resource({
  defaultValue: 'foo',
  loader: async () => 'bar',
});
const testHttpResource = httpResource(() => '/api');
"#;

    let expected = r#"import {signal, computed, linkedSignal, resource} from '@angular/core';
import {httpResource} from '@angular/common/http';

const testSignal = signal('Hello World', ...(ngDevMode ? [{ debugName: "testSignal" }] : /* istanbul ignore next */ []) as []);
const testSignalOpts = signal('Hello World', {...(ngDevMode ? { debugName: "testSignalOpts" } : /* istanbul ignore next */ {}),  equal: () => true });
const testComputed = computed(() => testSignal(), ...(ngDevMode ? [{ debugName: "testComputed" }] : /* istanbul ignore next */ []) as []);
const testComputedOpts = computed(() => testSignal(), {...(ngDevMode ? { debugName: "testComputedOpts" } : /* istanbul ignore next */ {}),  equal: () => true });
const testLinked = linkedSignal(() => testSignal(), ...(ngDevMode ? [{ debugName: "testLinked" }] : /* istanbul ignore next */ []) as []);
const testLinkedOpts = linkedSignal(() => testSignal(), {...(ngDevMode ? { debugName: "testLinkedOpts" } : /* istanbul ignore next */ {}),  equal: () => true });
const testLinkedObj = linkedSignal({...(ngDevMode ? { debugName: "testLinkedObj" } : /* istanbul ignore next */ {}), 
  source: testSignal,
  computation: (src, prev) => src,
});
const testResource = resource({...(ngDevMode ? { debugName: "testResource" } : /* istanbul ignore next */ {}), 
  defaultValue: 'foo',
  loader: async () => 'bar',
});
const testHttpResource = httpResource(() => '/api', ...(ngDevMode ? [{ debugName: "testHttpResource" }] : /* istanbul ignore next */ []) as []);
"#;

    for local in [true, false] {
        let output = transform_component_file_with_diagnostics(
            source,
            "signals.ts",
            TransformOptions::default(),
            local,
        )
        .expect("transform should succeed");
        assert_eq!(output.code, expected);
        assert_eq!(output.edits.len(), 9);
        let map = generate_map(
            source,
            &output.edits,
            SourceMapOptions {
                file: Some("signals.ng.ts"),
                source: Some("signals.ts"),
                include_content: false,
            },
        );
        assert!(!map.encoded_mappings().is_empty());
    }
}

#[test]
fn test_signal_debug_names_in_classless_file_respects_emit_declaration_only_and_js() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"import {signal} from '@angular/core';
const count = signal(0);
"#;

    let dts_only = transform_component_file_with_diagnostics(
        source,
        "signals.ts",
        TransformOptions {
            emit_declaration_only: true,
            ..TransformOptions::default()
        },
        false,
    )
    .expect("emit_declaration_only should succeed");
    assert_eq!(dts_only.code, source);
    assert!(dts_only.edits.is_empty());

    let js_output = transform_component_file_with_diagnostics(
        source,
        "signals.js",
        TransformOptions::default(),
        true,
    )
    .expect("js transform should succeed");
    assert_eq!(
        js_output.code,
        "import {signal} from '@angular/core';\nconst count = signal(0, /* @ts-ignore */ ...(ngDevMode ? [{ debugName: \"count\" }] : /* istanbul ignore next */ []));\n"
    );
    assert_eq!(js_output.edits.len(), 1);
}

#[test]
fn test_signal_debug_names_ignored_when_not_imported_from_angular() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"declare function signal(value: any): any;
declare function computed(fn: () => any): any;
declare function linkedSignal(fn: () => any): any;
declare function resource(opts: any): any;
declare function httpResource(fn: () => any): any;
const a = signal(1);
const b = computed(() => 2);
const c = linkedSignal(() => 3);
const d = resource({ loader: async () => 4 });
const e = httpResource(() => '/api');
"#;

    let output = transform_component_file_with_diagnostics(
        source,
        "non_angular.ts",
        TransformOptions::default(),
        false,
    )
    .expect("transform should succeed");
    assert_eq!(output.code, source);
    assert!(output.edits.is_empty());
}

fn generate_tcb_for(source: &str) -> String {
    let output = ng_transform::transform_component_file_with_diagnostics(
        source,
        "test.ts",
        ng_transform::TransformOptions::default(),
        false,
    )
    .expect("transform failed");
    output
        .tcb
        .expect("optimized compilation emits a type-checking file")
        .code
}

#[test]
fn test_directive_host_binding_tcb_listens_to_aliased_host_directive_output() {
    let source = r#"import {Directive, Output, EventEmitter} from '@angular/core';

@Directive()
export class HostDir {
  @Output() customEvent = new EventEmitter<string>();
}

@Directive({
  host: {'(alias)': 'expectsNumber($event)'},
  hostDirectives: [{directive: HostDir, outputs: ['customEvent: alias']}]
})
export class Dir {
  expectsNumber(value: number) {}
}
"#;
    let tcb = generate_tcb_for(source);
    assert!(
        tcb.contains("= null! as i0.HostDir"),
        "TCB should instantiate HostDir:\n{tcb}"
    );
    assert!(
        tcb.contains("_t1[\"customEvent\"]") && tcb.contains(".subscribe(($event"),
        "TCB should subscribe to HostDir's customEvent output:\n{tcb}"
    );
    assert!(
        tcb.contains("(this).expectsNumber"),
        "TCB should invoke expectsNumber in the event handler:\n{tcb}"
    );
    assert!(
        !tcb.contains("addEventListener"),
        "Host directive output 'alias' must not fall back to a DOM event listener:\n{tcb}"
    );
}

#[test]
fn test_directive_host_binding_tcb_listens_to_own_and_host_directive_outputs() {
    let source = r#"import {Directive, Output, EventEmitter} from '@angular/core';

@Directive()
export class HostDir {
  @Output() customEvent = new EventEmitter<string>();
}

@Directive({
  host: {'(customEvent)': 'expectsNumber($event)'},
  hostDirectives: [{directive: HostDir, outputs: ['customEvent']}]
})
export class Dir {
  @Output() customEvent = new EventEmitter<boolean>();

  expectsNumber(value: number) {}
}
"#;
    let tcb = generate_tcb_for(source);
    assert_eq!(
        tcb.matches("[\"customEvent\"]").count(),
        2,
        "TCB should check both HostDir and Dir customEvent outputs:\n{tcb}"
    );
    assert_eq!(
        tcb.matches(".subscribe(($event").count(),
        2,
        "TCB should subscribe to both HostDir and Dir outputs:\n{tcb}"
    );
    let host_dir_pos = tcb
        .find("= null! as i0.HostDir")
        .expect("TCB should instantiate HostDir");
    let dir_pos = tcb
        .find("= null! as i0.Dir")
        .expect("TCB should instantiate Dir");
    assert!(
        host_dir_pos < dir_pos,
        "HostDir should be instantiated before Dir so host directive outputs are checked first:\n{tcb}"
    );
    assert!(
        !tcb.contains("addEventListener"),
        "Claimed output 'customEvent' must not fall back to a DOM event listener:\n{tcb}"
    );
}

#[test]
fn test_host_event_bindings_with_style_bang_or_class_bang_report_diagnostics() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};
    use ng_transform::typecheck::tcb::TypeCheckingOptions;

    let source = r#"import { Directive } from '@angular/core';

@Directive({
  selector: '[test1]',
  host: {
    '[style!:onclick]': 'handler',
  },
})
export class Dir1 {
  handler = 'alert(1)';
}

@Directive({
  selector: '[test2]',
  host: {
    '[class!:onclick]': 'handler',
  },
})
export class Dir2 {
  handler = 'alert(1)';
}
"#;

    let output = transform_component_file_with_diagnostics(
        source,
        "test.ts",
        TransformOptions {
            type_checking: TypeCheckingOptions {
                type_check_host_bindings: Some(false),
                ..TypeCheckingOptions::default()
            },
            ..TransformOptions::default()
        },
        false,
    )
    .expect("transform should succeed");

    let messages: Vec<&str> = output
        .diagnostics
        .iter()
        .map(|d| d.message_text.as_str())
        .collect();
    assert_eq!(
        messages,
        vec![
            "Binding to event property 'style!:onclick' is disallowed for security reasons, please use (click)=...\nIf 'style!:onclick' is a directive input, make sure the directive is imported by the current module.",
            "Binding to event property 'class!:onclick' is disallowed for security reasons, please use (click)=...\nIf 'class!:onclick' is a directive input, make sure the directive is imported by the current module.",
        ]
    );
}

#[test]
fn test_directive_host_binding_tcb_ignores_unexposed_host_directive_output() {
    let source = r#"import {Directive, Output, EventEmitter} from '@angular/core';

@Directive()
export class HostDir {
  @Output() customEvent = new EventEmitter<string>();
}

@Directive({
  host: {'(customEvent)': 'handle($event)'},
  hostDirectives: [HostDir]
})
export class Dir {
  handle(value: Event) {}
}
"#;
    let tcb = generate_tcb_for(source);
    assert!(
        !tcb.contains("[\"customEvent\"]"),
        "Unexposed host directive output must not be subscribed to:\n{tcb}"
    );
    assert!(
        tcb.contains("addEventListener") && tcb.contains("(\"customEvent\","),
        "Unexposed host directive output should fall back to DOM addEventListener:\n{tcb}"
    );
}

#[test]
fn test_template_on_event_property_binding_reports_security_diagnostic() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"import { Component } from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<div [onclick]="handler"></div>',
})
export class TestComponent {
  handler: any;
}
"#;

    let output = transform_component_file_with_diagnostics(
        source,
        "test.ts",
        TransformOptions::default(),
        false,
    )
    .expect("transform should succeed");

    assert_eq!(output.diagnostics.len(), 1);
    assert_eq!(output.diagnostics[0].code, 8002);
    assert!(
        output.diagnostics[0].message_text.contains(
            "Binding to event property 'onclick' is disallowed for security reasons, please use (click)=...\nIf 'onclick' is a directive input, make sure the directive is imported by the current module."
        ),
        "unexpected diagnostic message: {}",
        output.diagnostics[0].message_text
    );
}

#[test]
fn test_directive_host_binding_tcb_listens_to_chained_host_directive_output() {
    let source = r#"import {Directive, Output, EventEmitter} from '@angular/core';

@Directive()
export class InnerHostDir {
  @Output() innerEvent = new EventEmitter<string>();
}

@Directive({
  hostDirectives: [{directive: InnerHostDir, outputs: ['innerEvent: midEvent']}]
})
export class OuterHostDir {}

@Directive({
  host: {'(midEvent)': 'handle($event)'},
  hostDirectives: [OuterHostDir]
})
export class Dir {
  handle(value: string) {}
}
"#;
    let tcb = generate_tcb_for(source);
    assert!(
        tcb.contains("= null! as i0.InnerHostDir"),
        "TCB should include chained InnerHostDir:\n{tcb}"
    );
    assert!(
        tcb.contains("_t1[\"innerEvent\"]") && tcb.contains(".subscribe(($event"),
        "TCB should subscribe to chained InnerHostDir's innerEvent output:\n{tcb}"
    );
    assert!(
        !tcb.contains("addEventListener"),
        "Chained host directive output must not fall back to DOM addEventListener:\n{tcb}"
    );
}

#[test]
fn test_host_property_bindings_preserve_important_on_non_style_class_bindings() {
    let source = r#"import { Directive, HostBinding } from '@angular/core';

@Directive({
  selector: '[test]',
  host: {
    '[innerHTML!important]': 'html',
    '[style!important]': 'styles',
    '[class!important]': 'classes',
    '[style!foo]': 'styleFoo',
    '[class!foo]': 'classFoo',
    '[style.width!important]': 'width',
    '[style.width.px!important]': 'widthPx',
    '[style.backgroundColor!important]': 'bgColor',
    '[style.--myVar!important]': 'myVar',
    '[class.active!important]': 'isActive',
  },
})
export class Dir {
  html = '<b>bold</b>';
  styles = { color: 'red' };
  classes = { active: true };
  styleFoo = 'red';
  classFoo = true;
  width = '100px';
  widthPx = 100;
  bgColor = 'red';
  myVar = 'blue';
  isActive = true;

  @HostBinding('href!important') href = 'javascript:alert(1)';
}
"#;

    let output = transform_component_file(source, "test.ts").expect("transform should succeed");

    assert!(
        output.contains(
            "i0.ɵɵdomProperty('innerHTML!important', ctx.html)('style!important', ctx.styles)('class!important', ctx.classes)('style!foo', ctx.styleFoo)('class!foo', ctx.classFoo)('href!important', ctx.href);"
        ),
        "unexpected hostBindings output:\n{output}"
    );
    assert!(
        !output.contains("ɵɵstyleMap"),
        "unexpected styleMap:\n{output}"
    );
    assert!(
        !output.contains("ɵɵclassMap"),
        "unexpected classMap:\n{output}"
    );
    assert!(
        output.contains(
            "i0.ɵɵstyleProp('width', ctx.width)('width', ctx.widthPx, 'px')('background-color', ctx.bgColor)('--%NS%myVar', ctx.myVar);"
        ),
        "unexpected styleProp output:\n{output}"
    );
    assert!(
        output.contains("i0.ɵɵclassProp('active', ctx.isActive);"),
        "unexpected classProp output:\n{output}"
    );
}

#[test]
fn test_emits_ts_ignore_for_invalid_template_expressions_and_const_writes() {
    let cases: &[(&str, &str, &[&str])] = &[
        (
            "invalid typeof",
            r#"import { Component } from '@angular/core';
@Component({ template: ` {{typeof {} === 'foobar'}} ` })
export class TestCmp {}
"#,
            &["typeof "],
        ),
        (
            "misused not in typeof",
            r#"import { Component } from '@angular/core';
@Component({ template: ` {{!typeof {} === 'object'}} ` })
export class TestCmp {}
"#,
            &["!(typeof "],
        ),
        (
            "invalid in",
            r#"import { Component } from '@angular/core';
@Component({ template: ` {{'foo' in 'foobar'}} ` })
export class TestCmp {}
"#,
            &["'foo' in 'foobar'"],
        ),
        (
            "invalid instanceof",
            r#"import { Component } from '@angular/core';
@Component({ template: ` {{'foo' instanceof String}} ` })
export class TestCmp {}
"#,
            &["'foo' instanceof "],
        ),
        (
            "invalid tagged template literal",
            r#"import { Component } from '@angular/core';
@Component({ template: 'Result: {{ null`foo` }}' })
export class TestCmp {}
"#,
            &["null`foo`"],
        ),
        (
            "write to loop variable",
            r#"import { Component } from '@angular/core';
@Component({
  template: `@for (item of items; track item) { <button (click)="$index = 1"></button> }`,
})
export class TestCmp { items = []; }
"#,
            &["$index_r"],
        ),
        (
            "write to template variable",
            r#"import { Component } from '@angular/core';
@Component({
  template: `<div *ngIf="x as y"><button (click)="y = !y">Toggle</button></div>`,
})
export class TestCmp { x!: boolean; }
"#,
            &[" = !"],
        ),
        (
            "update template variable",
            r#"import { Component } from '@angular/core';
@Component({
  template: `<div *ngIf="x as y"><button (click)="y++">Inc</button><button (click)="--y">Dec</button></div>`,
})
export class TestCmp { x!: number; }
"#,
            &["++", "--"],
        ),
        (
            "update template variable on rhs",
            r#"import { Component } from '@angular/core';
@Component({
  template: `<div *ngIf="x as y"><button (click)="prop = y++">Inc</button></div>`,
})
export class TestCmp { x!: number; prop = 0; }
"#,
            &[".prop = "],
        ),
        (
            "write to @let",
            r#"import { Component } from '@angular/core';
@Component({
  template: `@let value = 1; <button (click)="value = 2">Click</button>`,
})
export class TestCmp {}
"#,
            &[" = 2"],
        ),
        (
            "update @let",
            r#"import { Component } from '@angular/core';
@Component({
  template: `@let value = 1; <button (click)="value++">Inc</button><button (click)="--value">Dec</button>`,
})
export class TestCmp {}
"#,
            &["++", "--"],
        ),
    ];

    for (label, source, expected_guarded_substrings) in cases {
        let output = transform_component_file(source, "test.ts")
            .unwrap_or_else(|e| panic!("transform failed for '{label}': {e}"));
        let lines: Vec<&str> = output.lines().collect();
        let guarded_lines: Vec<&str> = lines
            .windows(2)
            .filter(|w| w[0].trim() == "// @ts-ignore")
            .map(|w| w[1])
            .collect();
        for needle in *expected_guarded_substrings {
            assert!(
                guarded_lines.iter().any(|line| line.contains(needle)),
                "expected a `// @ts-ignore`-guarded line containing `{needle}` for '{label}', guarded lines were {guarded_lines:?}\nfull output:\n{output}"
            );
        }
    }
}

#[test]
fn test_skips_invalid_decorator_query_predicates_in_emitted_definitions() {
    for decorator in [
        "ContentChild",
        "ContentChildren",
        "ViewChild",
        "ViewChildren",
    ] {
        for (kind, arg) in [
            ("object", "{'invalid-predicate-type': true}"),
            ("array", "['predicate-a', {'invalid-predicate-type': true}]"),
        ] {
            let source = format!(
                r#"import {{ Component, {decorator} }} from '@angular/core';

@Component({{
  selector: 'test-cmp',
  template: '...',
}})
export class TestCmp {{
  // @ts-ignore
  @{decorator}({arg}) foo: any;
  @{decorator}('valid') bar: any;
}}
"#
            );
            let output = ng_transform::transform_component_file_with_diagnostics(
                &source,
                "test.ts",
                ng_transform::TransformOptions::default(),
                false,
            )
            .unwrap_or_else(|e| panic!("transform failed for @{decorator} ({kind}): {e}"));

            assert!(
                output
                    .diagnostics
                    .iter()
                    .any(|d| d.code == ng_analyze::ErrorCode::VALUE_HAS_WRONG_TYPE.code()),
                "expected VALUE_HAS_WRONG_TYPE diagnostic for @{decorator} ({kind}), got: {:?}",
                output.diagnostics
            );
            assert!(
                !output.code.contains("ɵɵcontentQuery(dirIndex, {")
                    && !output.code.contains("ɵɵcontentQuery(dirIndex, [")
                    && !output.code.contains("ɵɵviewQuery({")
                    && !output.code.contains("ɵɵviewQuery(["),
                "invalid query predicate must not be emitted into query fn for @{decorator} ({kind}):\n{}",
                output.code
            );
            // The valid sibling query must still be emitted.
            assert!(
                output.code.contains("ctx.bar") && !output.code.contains("ctx.foo"),
                "valid sibling query should survive while invalid query is omitted for @{decorator} ({kind}):\n{}",
                output.code
            );
        }
    }
}

#[test]
fn test_class_binding_interpolation_returns_unexpected_interpolation_error() {
    let source = r#"import { Component } from '@angular/core';

@Component({
  template: '<div class.something="{{isEnabled}}"></div>',
  standalone: false,
})
export class MyComponent {
  isEnabled = true;
}
"#;

    let err = transform_component_file(source, "test.ts")
        .expect_err("interpolation in individual class binding should return an error");
    assert!(
        err.contains("Unexpected interpolation"),
        "expected 'Unexpected interpolation' error, got: {err}"
    );
}

#[test]
fn test_literal_void_in_array_and_object_uses_pure_function_0() {
    let source = r#"import { Component } from '@angular/core';

@Component({
  template: `
    @let array = [void 0, 1];
    @let object = {a: void 0, b: 2};
    {{array}} {{object}}
  `,
})
export class VoidComp {}
"#;

    let output =
        transform_component_file(source, "literal_void.ts").expect("transform should succeed");
    assert!(
        output.contains("i0.ɵɵpureFunction0("),
        "expected void 0 array/object literals to use ɵɵpureFunction0:\n{output}"
    );
    assert!(
        !output.contains("ɵɵpureFunction1("),
        "void 0 should be treated as constant, not a pureFunction1 argument:\n{output}"
    );
}

#[test]
fn test_external_template_i18n_legacy_ids_normalized_with_crlf() {
    use ng_transform::project::Project;
    use ng_transform::transform::TransformOptions;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("ng_transform_i18n_crlf_{unique}"));
    fs::create_dir_all(&dir).unwrap();
    let out_dir = dir.join("out");

    let tsconfig_path = dir.join("tsconfig.json");
    fs::write(
        &tsconfig_path,
        r#"{
  "compilerOptions": { "target": "es2022", "module": "esnext", "experimentalDecorators": true },
  "files": ["external_template_legacy_normalized.ts"],
  "angularCompilerOptions": {
    "i18nNormalizeLineEndingsInICUs": true,
    "enableI18nLegacyMessageIdFormat": true
  }
}"#,
    )
    .unwrap();
    fs::write(
        dir.join("external_template_legacy_normalized.ts"),
        r#"import { Component, NgModule } from '@angular/core';

@Component({
  selector: 'my-component',
  templateUrl: 'template.html',
  standalone: false,
})
export class MyComponent {
  value!: any;
}

@NgModule({ declarations: [MyComponent] })
export class MyModule {}
"#,
    )
    .unwrap();
    // Real CRLF line endings inside the external template and its ICU expression.
    fs::write(
        dir.join("template.html"),
        "<div title=\"abc\r\ndef\" i18n-title i18n>\r\n  Some Message\r\n  {\r\n    value,\r\n    select,\r\n    =0 {\r\n      zero\r\n    }\r\n  }</div>",
    )
    .unwrap();

    let config = ng_transform::project::ProjectConfig::read(&tsconfig_path, false).unwrap();
    assert!(config.options.i18n_normalize_line_endings_in_icus);
    let project = Project::open(&tsconfig_path, config, true, &dir).unwrap();
    let chunks = project.chunks().unwrap();
    let mut emitted = String::new();
    for chunk in &chunks {
        let chunk_ctx = project.prepare_chunk(chunk);
        for file in &chunk.files {
            let path = std::path::Path::new(&file.file_path);
            let content = project.read_file(path).unwrap();
            let out = project.compile_file(path, &content, &chunk_ctx).unwrap();
            emitted.push_str(&out.code);
        }
    }

    assert!(
        emitted.contains("47e6af99f2e9137a977cf8c7bf39d091d339ae3a"),
        "expected normalized ICU legacy SHA-1 id:\n{emitted}"
    );
    assert!(
        emitted.contains("23ea0658f9e9f6c61c9e2798fff0f4b11c509fae"),
        "expected normalized root message legacy SHA-1 id:\n{emitted}"
    );
    let _ = fs::remove_dir_all(&dir);
    let _ = out_dir;
    let _ = TransformOptions::default();
}

#[test]
fn test_support_jit_mode_false_omits_set_ng_module_scope() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"import { Component, Directive, NgModule } from '@angular/core';

@Component({ selector: 'cmp', template: 'hi', standalone: false })
class TestComponent {}
@Directive({ selector: 'dir', standalone: false })
class TestDirective {}
@NgModule({ declarations: [TestComponent, TestDirective] })
export class TestNgModule {}
"#;

    let mut opts = TransformOptions::default();
    opts.support_jit_mode = Some(false);
    let output = transform_component_file_with_diagnostics(source, "test.ts", opts, false)
        .expect("transform should succeed");
    assert!(
        !output.code.contains("ɵɵsetNgModuleScope"),
        "expected ɵɵsetNgModuleScope to be omitted when supportJitMode is false:\n{}",
        output.code
    );

    let default_output = transform_component_file_with_diagnostics(
        source,
        "test.ts",
        TransformOptions::default(),
        false,
    )
    .expect("transform should succeed");
    assert!(
        default_output.code.contains("ɵɵsetNgModuleScope"),
        "expected ɵɵsetNgModuleScope by default:\n{}",
        default_output.code
    );
}

#[test]
fn test_content_queries_order_member_decorators_before_metadata_queries() {
    let source = r#"import { Component, ContentChild, ContentChildren, TemplateRef, ViewChild } from '@angular/core';

@Component({
  selector: 'test',
  template: '<div #foo></div>',
  queries: {
    'mview': new ViewChild('test1'),
    'mcontent': new ContentChild('test2'),
  },
})
export class FooCmp {
  @ContentChild('bar', { read: TemplateRef }) child: any;
  @ContentChildren(TemplateRef) children: any;
  get aview(): any { return null; }
  @ViewChild('accessor') set aview(value: any) {}
}
"#;

    let output = transform_component_file(source, "test.ts").expect("transform should succeed");
    assert!(
        output.contains("i0.ɵɵcontentQuery(dirIndex, _c0, 5, TemplateRef)(dirIndex, TemplateRef, 4)(dirIndex, _c1, 5);"),
        "member @ContentChild/@ContentChildren must precede decorator queries metadata:\n{output}"
    );
    assert!(
        output.contains("i0.ɵɵviewQuery(_c2, 5)(_c3, 5);"),
        "member @ViewChild must precede decorator queries metadata:\n{output}"
    );
}

#[test]
fn test_standalone_component_with_schema_wraps_class_metadata_guard_in_parens() {
    let source = r#"import { Component, NO_ERRORS_SCHEMA } from '@angular/core';

@Component({
  selector: 'test-cmp',
  template: '<is-unknown></is-unknown>',
  schemas: [NO_ERRORS_SCHEMA],
})
export class TestCmp {}
"#;

    let output = transform_component_file(source, "test.ts").expect("transform should succeed");
    assert!(
        output
            .contains("((typeof ngDevMode === 'undefined' || ngDevMode) && i0.ɵsetClassMetadata("),
        "expected parenthesized ngDevMode guard on ɵsetClassMetadata:\n{output}"
    );
    let cmp_end = output.find("static {").expect("expected static block");
    assert!(
        !output[..cmp_end].contains("schemas: [NO_ERRORS_SCHEMA]"),
        "schemas must not appear in ɵcmp:\n{}",
        &output[..cmp_end]
    );
}

#[test]
fn test_inline_input_transform_preserves_arrow_ternary_without_extra_parens() {
    let source = r#"import { Directive, Input } from '@angular/core';
import { ExternalToNumberType } from 'external';

@Directive({ standalone: true })
export class Dir {
  @Input({ transform: (value: ExternalToNumberType) => value ? 1 : 0 }) value!: number;
}
"#;

    let output = transform_component_file(source, "test.ts").expect("transform should succeed");
    assert!(
        output.contains(
            "inputs: {value: [2, 'value', 'value', (value: ExternalToNumberType) => value ? 1 : 0]}"
        ),
        "inline arrow ternary transform must not be wrapped in extra parens:\n{output}"
    );
}

#[test]
fn test_local_compilation_guards_unresolvable_ctor_param_types_in_metadata() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"import { Directive, Optional } from '@angular/core';
import { SomeService1 } from './some-where1';
import SomeService2 from './some-where2';

@Directive({
  selector: '[main]',
})
export class MainDirective {
  constructor(
    private someService1: SomeService1,
    @Optional() private someService2: SomeService2,
  ) {}
}
"#;

    let output = transform_component_file_with_diagnostics(
        source,
        "test.ts",
        TransformOptions::default(),
        true,
    )
    .expect("local transform should succeed");
    assert!(
        output.code.contains("/* @ts-ignore */\ntype: SomeService1"),
        "expected @ts-ignore guard on SomeService1:\n{}",
        output.code
    );
    assert!(
        output
            .code
            .contains("/* @ts-ignore */\ntype: SomeService2, decorators: [{type: Optional}]"),
        "expected @ts-ignore guard on SomeService2:\n{}",
        output.code
    );
}

#[test]
fn test_duplicate_variable_declaration_reports_full_source_span_and_related_info() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"import { Component } from '@angular/core';

@Component({
  selector: 'test',
  template: `
    <div *ngFor="let i of items; let i = index">
      {{i}}
    </div>
  `,
})
export class TestCmp {
  items!: string[];
}
"#;

    let output = transform_component_file_with_diagnostics(
        source,
        "test.ts",
        TransformOptions::default(),
        false,
    )
    .expect("transform should succeed");
    let dup = output
        .diagnostics
        .iter()
        .find(|d| d.code == ng_analyze::ErrorCode::DUPLICATE_VARIABLE_DECLARATION.code())
        .unwrap_or_else(|| panic!("expected NG8006, got: {:?}", output.diagnostics));
    let span = dup.span.expect("expected span on NG8006");
    let slice = &source[span.start as usize..span.end as usize];
    assert!(
        slice.contains("let i = index"),
        "expected NG8006 span to cover 'let i = index', got: {slice:?}"
    );
    assert_eq!(
        dup.related_information.len(),
        1,
        "expected related info pointing to first declaration"
    );
    assert!(
        dup.related_information[0]
            .message_text
            .contains("The variable 'i' was first declared here."),
        "unexpected related message: {:?}",
        dup.related_information[0]
    );
}

#[test]
fn test_foreign_component_allows_same_content_block_name_under_different_components() {
    use ng_transform::transform::{transform_component_file_with_diagnostics, TransformOptions};

    let source = r#"import { Component } from '@angular/core';
declare function frameworkImport(cmp: any): any;
declare class FancyButton {}

@Component({
  selector: 'test',
  template: `
    <FancyButton> @content (icon) {} </FancyButton>
    <FancyButton> @content (icon) {} </FancyButton>
  `,
  foreignImports: [frameworkImport(FancyButton)],
})
export class TestCmp {}
"#;

    let output = transform_component_file_with_diagnostics(
        source,
        "test.ts",
        TransformOptions::default(),
        false,
    )
    .expect("transform should succeed");
    assert!(
        output.diagnostics.is_empty(),
        "expected 0 diagnostics, got: {:?}",
        output.diagnostics
    );
    assert!(
        output.code.contains("function TestCmp_Icon_0_Template("),
        "expected first foreign content template function:\n{}",
        output.code
    );
    assert!(
        output.code.contains("function TestCmp_Icon_2_Template("),
        "expected distinct second foreign content template function:\n{}",
        output.code
    );
}

#[test]
fn test_enable_template_type_checker_option_and_unexported_host_directive() {
    use ng_transform::project::Project;
    use ng_transform::typecheck::tcb::{build_type_checking_config, TypeCheckingOptions};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let parsed = TypeCheckingOptions::from_angular_compiler_options(&serde_json::json!({
        "strictTemplates": true,
        "_enableTemplateTypeChecker": true
    }));
    assert_eq!(parsed.enable_template_type_checker, Some(true));
    let cfg = build_type_checking_config(&parsed, false);
    assert!(cfg.base.enable_template_type_checker);
    assert!(cfg.use_poisoned_data);

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("ng_transform_unexported_hd_{unique}"));
    fs::create_dir_all(dir.join("dist/post/lib")).unwrap();
    let out_dir = dir.join("out");

    let tsconfig_path = dir.join("tsconfig.json");
    fs::write(
        &tsconfig_path,
        r#"{
  "compilerOptions": {
    "target": "es2022",
    "module": "esnext",
    "experimentalDecorators": true,
    "paths": { "post": ["./dist/post"] }
  },
  "files": ["test.ts"],
  "angularCompilerOptions": {
    "strictTemplates": true,
    "_enableTemplateTypeChecker": true
  }
}"#,
    )
    .unwrap();
    fs::write(
        dir.join("dist/post/index.d.ts"),
        "export { PostComponent, PostModule } from './lib/post.component';\n",
    )
    .unwrap();
    fs::write(
        dir.join("dist/post/lib/post.component.d.ts"),
        r#"import * as i0 from "@angular/core";
export declare class HostBindDirective {
    static ɵdir: i0.ɵɵDirectiveDeclaration<HostBindDirective, never, never, {}, {}, never, never, true, never>;
}
export declare class PostComponent {
    static ɵcmp: i0.ɵɵComponentDeclaration<PostComponent, "lib-post", never, {}, {}, never, never, false, [{ directive: typeof HostBindDirective; inputs: {}; outputs: {}; }]>;
}
export declare class PostModule {
    static ɵmod: i0.ɵɵNgModuleDeclaration<PostModule, [typeof PostComponent], never, [typeof PostComponent]>;
    static ɵinj: i0.ɵɵInjectorDeclaration<PostModule>;
}
"#,
    )
    .unwrap();
    fs::write(
        dir.join("test.ts"),
        r#"import { Component } from '@angular/core';
import { PostModule } from 'post';

@Component({
  template: '<lib-post />',
  imports: [PostModule],
})
export class Main {}
"#,
    )
    .unwrap();

    let config = ng_transform::project::ProjectConfig::read(&tsconfig_path, false).unwrap();
    let project = Project::open(&tsconfig_path, config, true, &dir).unwrap();
    let chunks = project.chunks().unwrap();
    let mut diagnostics = Vec::new();
    for chunk in &chunks {
        let chunk_ctx = project.prepare_chunk(chunk);
        for file in &chunk.files {
            let path = std::path::Path::new(&file.file_path);
            let content = project.read_file(path).unwrap();
            let out = project.compile_file(path, &content, &chunk_ctx).unwrap();
            diagnostics.extend(out.diagnostics);
        }
    }
    let diag = diagnostics
        .iter()
        .find(|d| {
            d.message_text
                .contains("Unable to import symbol HostBindDirective")
        })
        .unwrap_or_else(|| {
            panic!(
                "expected 'Unable to import symbol HostBindDirective' diagnostic, got: {:?}",
                diagnostics
            )
        });
    assert_eq!(
        diag.code,
        ng_analyze::ErrorCode::IMPORT_GENERATION_FAILURE.code()
    );
    let _ = out_dir;
    let _ = fs::remove_dir_all(&dir);
}
