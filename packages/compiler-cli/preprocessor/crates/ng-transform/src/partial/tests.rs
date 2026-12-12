use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use ng_analyze::physical_fs::{NoopFs, PhysicalFs};
use ng_analyze::{AnalyzerOptions, NgDiagnostic};

use crate::compiler_options::{
    resolve_compilation_mode, validate_compilation_mode_options, CompilationMode,
};
use crate::project::Project;
use crate::transform::{
    transform_component_file_with_diagnostics, TransformOptions, TransformOutput,
};

fn compile_partial_single(source: &str, file_path: &str) -> TransformOutput {
    let options = TransformOptions {
        compilation_mode: CompilationMode::Partial,
        ..TransformOptions::default()
    };
    transform_component_file_with_diagnostics(source, file_path, options, false).unwrap()
}

fn compile_partial_project(files: &[(&str, &str)]) -> (HashMap<String, String>, Vec<NgDiagnostic>) {
    let mut virtual_files = HashMap::new();
    let mut file_list = Vec::new();
    for (path, content) in files {
        virtual_files.insert((*path).to_string(), (*content).to_string());
        if path.ends_with(".ts") {
            file_list.push(serde_json::Value::String((*path).to_string()));
        }
    }
    let tsconfig = serde_json::json!({
        "compilerOptions": {
            "target": "ES2022",
            "module": "ES2022",
            "experimentalDecorators": true,
        },
        "angularCompilerOptions": {
            "compilationMode": "partial",
        },
        "files": file_list,
    });
    virtual_files.insert(
        "/node_modules/@angular/core/index.d.ts".to_string(),
        r#"
        export declare enum ViewEncapsulation {
          Emulated = 0,
          None = 2,
          ShadowDom = 3,
          ExperimentalIsolatedShadowDom = 4,
        }
        export declare enum ChangeDetectionStrategy {
          OnPush = 0,
          Default = 1,
          Eager = 1,
        }
        "#
        .to_string(),
    );
    virtual_files.insert("/tsconfig.json".to_string(), tsconfig.to_string());

    let physical_fs: Arc<dyn PhysicalFs> = Arc::new(NoopFs);
    let transform_options = TransformOptions {
        compilation_mode: CompilationMode::Partial,
        ..TransformOptions::default()
    };
    let project = Project::open_with_physical_fs(
        Path::new("/tsconfig.json"),
        AnalyzerOptions {
            tsconfig_path: Some("/tsconfig.json".to_string()),
            optimize: Some(true),
            virtual_files: Some(virtual_files),
            ..Default::default()
        },
        physical_fs,
        transform_options,
        true,
        Some("/".into()),
        Vec::new(),
    )
    .unwrap();

    let chunks = project.chunks().unwrap();
    let mut outputs = HashMap::new();
    let mut diagnostics = Vec::new();
    for chunk in &chunks {
        let chunk_context = project.prepare_chunk(chunk);
        for file in &chunk.files {
            if file.file_path.ends_with(".d.ts") {
                continue;
            }
            let path = Path::new(&file.file_path);
            let content = project.read_file(path).unwrap();
            let processed = project
                .compile_file(path, &content, &chunk_context)
                .unwrap();
            diagnostics.extend(processed.diagnostics);
            outputs.insert(file.file_path.clone(), processed.code);
        }
    }
    (outputs, diagnostics)
}

#[test]
fn resolves_and_validates_compilation_mode_options() {
    assert_eq!(
        resolve_compilation_mode(&serde_json::json!({"compilationMode": "partial"}), None),
        CompilationMode::Partial
    );
    assert_eq!(
        resolve_compilation_mode(
            &serde_json::json!({"compilationMode": "partial", "_isAngularCoreCompilation": true}),
            None
        ),
        CompilationMode::Full
    );
    assert_eq!(
        resolve_compilation_mode(
            &serde_json::json!({
                "compilationMode": "partial",
                "emitDeclarationOnly": true,
                "_experimentalAllowEmitDeclarationOnly": true
            }),
            None
        ),
        CompilationMode::Local
    );
    assert_eq!(
        resolve_compilation_mode(
            &serde_json::json!({"compilationMode": "experimental-local"}),
            None
        ),
        CompilationMode::Local
    );
    assert_eq!(
        resolve_compilation_mode(&serde_json::json!({}), Some(false)),
        CompilationMode::Local
    );
    assert_eq!(
        resolve_compilation_mode(&serde_json::json!({}), Some(true)),
        CompilationMode::Full
    );

    assert!(validate_compilation_mode_options(CompilationMode::Partial, None, None, false).is_ok());
    assert_eq!(
        validate_compilation_mode_options(CompilationMode::Partial, Some(false), None, false)
            .unwrap_err(),
        "TestBed support (\"supportTestBed\" option) cannot be disabled in partial compilation mode."
    );
    assert_eq!(
        validate_compilation_mode_options(CompilationMode::Partial, None, Some(false), false)
            .unwrap_err(),
        "JIT mode support (\"supportJitMode\" option) cannot be disabled in partial compilation mode."
    );
    assert_eq!(
        validate_compilation_mode_options(CompilationMode::Full, None, Some(false), true)
            .unwrap_err(),
        "JIT mode support (\"supportJitMode\" option) cannot be disabled when forbidOrphanComponents is set to true"
    );
}

#[test]
fn detects_simple_2_hop_cycle_with_ng3003_in_partial_mode() {
    // Mirrors `ngtsc_spec.ts`: `should detect a simple cycle and fatally error if doing partial-compilation`.
    let (outputs, diagnostics) = compile_partial_project(&[
        (
            "/test.ts",
            r#"
            import {Component, NgModule} from '@angular/core';
            import {NormalComponent} from './cyclic';

            @Component({
              selector: 'cyclic-component',
              template: 'Importing this causes a cycle',
              standalone: false,
            })
            export class CyclicComponent {}

            @NgModule({
              declarations: [NormalComponent, CyclicComponent],
            })
            export class Module {}
            "#,
        ),
        (
            "/cyclic.ts",
            r#"
            import {Component} from '@angular/core';

            @Component({
              selector: 'normal-component',
              template: '<cyclic-component></cyclic-component>',
              standalone: false,
            })
            export class NormalComponent {}
            "#,
        ),
    ]);

    let cycle_diags: Vec<&NgDiagnostic> = diagnostics.iter().filter(|d| d.code == 3003).collect();
    assert_eq!(cycle_diags.len(), 1, "diagnostics: {diagnostics:?}");
    let diag = cycle_diags[0];
    assert_eq!(diag.file_path.as_deref(), Some("/cyclic.ts"));
    assert!(diag.message_text.contains(
        "One or more import cycles would need to be created to compile this component, which is not supported by the current compiler configuration."
    ));
    assert_eq!(diag.message_text.matches("errors/NG3003").count(), 1);
    let related_messages: Vec<&str> = diag
        .related_information
        .iter()
        .map(|r| r.message_text.as_str())
        .collect();
    assert_eq!(
        related_messages,
        vec![
            "The component 'CyclicComponent' is used in the template but importing it would create a cycle: /cyclic.ts -> /test.ts -> /cyclic.ts"
        ]
    );
    assert!(
        !outputs["/cyclic.ts"].contains("ɵɵngDeclareComponent"),
        "cyclic component should suppress ɵɵngDeclareComponent: {}",
        outputs["/cyclic.ts"]
    );
    assert!(outputs["/test.ts"].contains("ɵɵngDeclareComponent"));
    assert!(outputs["/test.ts"].contains("ɵɵngDeclareNgModule"));
    assert!(!outputs["/test.ts"].contains("ɵɵsetComponentScope"));
}

#[test]
fn detects_3_hop_cycle_through_non_angular_intermediate_file() {
    let (_outputs, diagnostics) = compile_partial_project(&[
        (
            "/src/consumer.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'consumer-cmp', template: '<target-cmp></target-cmp>', standalone: false})
            export class ConsumerCmp {}
            "#,
        ),
        (
            "/src/intermediate.ts",
            r#"
            import {ConsumerCmp} from './consumer';
            export const REF = ConsumerCmp;
            "#,
        ),
        (
            "/src/target.ts",
            r#"
            import {Component} from '@angular/core';
            import {REF} from './intermediate';
            @Component({selector: 'target-cmp', template: 'target', standalone: false})
            export class TargetCmp { ref = REF; }
            "#,
        ),
        (
            "/src/module.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {ConsumerCmp} from './consumer';
            import {TargetCmp} from './target';
            @NgModule({declarations: [ConsumerCmp, TargetCmp]})
            export class AppModule {}
            "#,
        ),
    ]);

    let cycle_diags: Vec<&NgDiagnostic> = diagnostics.iter().filter(|d| d.code == 3003).collect();
    assert_eq!(cycle_diags.len(), 1, "diagnostics: {diagnostics:?}");
    let related_messages: Vec<&str> = cycle_diags[0]
        .related_information
        .iter()
        .map(|r| r.message_text.as_str())
        .collect();
    assert_eq!(
        related_messages,
        vec![
            "The component 'TargetCmp' is used in the template but importing it would create a cycle: /src/consumer.ts -> /src/target.ts -> /src/intermediate.ts -> /src/consumer.ts"
        ]
    );
}

#[test]
fn detects_mutual_synthetic_import_cycle_between_two_components() {
    let (_outputs, diagnostics) = compile_partial_project(&[
        (
            "/src/a.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp-a', template: '<cmp-b></cmp-b>', standalone: false})
            export class CmpA {}
            "#,
        ),
        (
            "/src/b.ts",
            r#"
            import {Component} from '@angular/core';
            @Component({selector: 'cmp-b', template: '<cmp-a></cmp-a>', standalone: false})
            export class CmpB {}
            "#,
        ),
        (
            "/src/module.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {CmpA} from './a';
            import {CmpB} from './b';
            @NgModule({declarations: [CmpA, CmpB]})
            export class AppModule {}
            "#,
        ),
    ]);

    let cycle_diags: Vec<&NgDiagnostic> = diagnostics.iter().filter(|d| d.code == 3003).collect();
    assert_eq!(cycle_diags.len(), 1, "diagnostics: {diagnostics:?}");
    assert!(cycle_diags[0].related_information[0]
        .message_text
        .contains("is used in the template but importing it would create a cycle:"));
}

#[test]
fn does_not_report_false_ng3003_for_local_import_or_same_named_unused_directive() {
    let (outputs, diagnostics) = compile_partial_project(&[
        (
            "/src/dir-a.ts",
            r#"
            import {Directive} from '@angular/core';
            @Directive({selector: '[dirA]', standalone: false})
            export class SharedDir {}
            "#,
        ),
        (
            "/src/dir-b.ts",
            r#"
            import {Directive} from '@angular/core';
            import {TOKEN} from './consumer';
            @Directive({selector: '[dirB]', standalone: false})
            export class SharedDir { token = TOKEN; }
            "#,
        ),
        (
            "/src/consumer.ts",
            r#"
            import {Component} from '@angular/core';
            export const TOKEN = 'x';
            @Component({selector: 'consumer-cmp', template: '<div dirA></div>', standalone: false})
            export class ConsumerCmp {}
            "#,
        ),
        (
            "/src/module.ts",
            r#"
            import {NgModule} from '@angular/core';
            import {ConsumerCmp} from './consumer';
            import {SharedDir as DirA} from './dir-a';
            import {SharedDir as DirB} from './dir-b';
            @NgModule({declarations: [ConsumerCmp, DirA, DirB]})
            export class AppModule {}
            "#,
        ),
    ]);
    assert!(
        diagnostics.iter().all(|d| d.code != 3003),
        "unexpected NG3003: {diagnostics:?}"
    );
    assert!(outputs["/src/consumer.ts"].contains("ɵɵngDeclareComponent"));

    // Consumer already imports target symbol locally: no synthetic import, so no NG3003.
    let (outputs2, diagnostics2) = compile_partial_project(&[
        (
            "/src/consumer.ts",
            r#"
            import {Component, NgModule} from '@angular/core';
            import {TargetCmp} from './target';
            export const CONSUMER_TOKEN = 'consumer';
            @Component({selector: 'consumer-cmp', template: '<target-cmp></target-cmp>', standalone: false})
            export class ConsumerCmp {}
            @NgModule({declarations: [ConsumerCmp, TargetCmp]})
            export class AppModule {}
            "#,
        ),
        (
            "/src/target.ts",
            r#"
            import {Component} from '@angular/core';
            import {CONSUMER_TOKEN} from './consumer';
            @Component({selector: 'target-cmp', template: 'target', standalone: false})
            export class TargetCmp { token = CONSUMER_TOKEN; }
            "#,
        ),
    ]);
    assert!(
        diagnostics2.iter().all(|d| d.code != 3003),
        "unexpected NG3003: {diagnostics2:?}"
    );
    assert!(outputs2["/src/consumer.ts"].contains("ɵɵngDeclareComponent"));
}

#[test]
fn emits_declare_pipe_injectable_service_ngmodule_injector_and_factory() {
    let src = r#"
        import {
          Attribute,
          Host,
          Inject,
          Injectable,
          NgModule,
          Optional,
          Pipe,
          Self,
          Service,
          SkipSelf,
          forwardRef,
        } from '@angular/core';

        export class SomeDep {}
        export class AltImpl {}

        @Pipe({name: 'myPipe', pure: false, standalone: false})
        export class MyPipe {
          constructor(
            @Optional() @Self() dep: SomeDep,
            @Attribute('title') title: string,
            @Host() @SkipSelf() @Inject('TOK') tok: any,
          ) {}
          transform(v: string) { return v; }
        }

        @Injectable({providedIn: 'root', useClass: forwardRef(() => AltImpl), deps: [SomeDep]})
        export class MyInjectable {}

        @Injectable({providedIn: null})
        export class NullProvidedInjectable {}

        @Service({autoProvided: false, factory: () => new MyService()})
        export class MyService {}

        @NgModule({
          declarations: [MyPipe],
          imports: [forwardRef(() => OtherMod)],
          exports: [MyPipe],
          providers: [{provide: 'A', useValue: 1}],
          id: 'my-mod-id',
        })
        export class MyMod {}

        @NgModule({})
        export class OtherMod {}
    "#;

    let out = compile_partial_single(src, "/test.ts");
    let code = &out.code;

    assert!(!code.contains("/*@__PURE__*/"), "no pure comments:\n{code}");
    assert!(
        !code.contains("ɵɵsetNgModuleScope"),
        "no setNgModuleScope:\n{code}"
    );
    assert!(
        !code.contains("ɵɵregisterNgModuleType"),
        "no registerNgModuleType:\n{code}"
    );

    // Pipe + Factory with DI flags
    assert!(code.contains("i0.ɵɵngDeclareFactory({minVersion: '12.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: MyPipe, deps: [{token: SomeDep, optional: true, self: true}, {token: 'title', attribute: true}, {token: 'TOK', host: true, skipSelf: true}], target: i0.ɵɵFactoryTarget.Pipe})"), "pipe factory:\n{code}");
    assert!(code.contains("i0.ɵɵngDeclarePipe({minVersion: '14.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: MyPipe, isStandalone: false, name: 'myPipe', pure: false})"), "pipe:\n{code}");

    // Injectable with forwardRef useClass + deps
    assert!(code.contains("i0.ɵɵngDeclareInjectable({minVersion: '12.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: MyInjectable, providedIn: 'root', useClass: i0.forwardRef((): any => AltImpl), deps: [{token: SomeDep}]})"), "injectable:\n{code}");
    // Injectable with providedIn: null omits providedIn
    assert!(code.contains("i0.ɵɵngDeclareInjectable({minVersion: '12.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: NullProvidedInjectable})"), "null providedIn:\n{code}");

    // Service
    assert!(code.contains("i0.ɵɵngDeclareService({minVersion: '22.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: MyService, autoProvided: false, factory: () => new MyService()})"), "service:\n{code}");
    assert!(
        code.contains("target: i0.ɵɵFactoryTarget.Service"),
        "service target:\n{code}"
    );

    // NgModule with forward ref + Injector
    assert!(code.contains("i0.ɵɵngDeclareNgModule({minVersion: '14.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: MyMod, declarations: (): any => [MyPipe], imports: (): any => [OtherMod], exports: (): any => [MyPipe], id: 'my-mod-id'})"), "ngmodule:\n{code}");
    assert!(code.contains("i0.ɵɵngDeclareInjector({minVersion: '12.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: MyMod, providers: [{provide: 'A', useValue: 1}], imports: [forwardRef(() => OtherMod)]})"), "injector:\n{code}");

    // Class metadata emitted outside classes
    assert!(
        code.contains("i0.ɵɵngDeclareClassMetadata({minVersion: '12.0.0'"),
        "metadata:\n{code}"
    );
    assert!(
        !code.contains("static {"),
        "metadata must not be in static block:\n{code}"
    );
}

#[test]
fn emits_declare_directive_with_min_versions_inputs_queries_host_and_host_directives() {
    let src = r#"
        import {
          ContentChild,
          Directive,
          HostBinding,
          HostListener,
          Input,
          Output,
          EventEmitter,
          ViewChildren,
          contentChild,
          forwardRef,
          input,
          output,
          viewChildren,
        } from '@angular/core';

        function toNum(v: unknown): number { return Number(v); }

        @Directive({selector: '[base]'})
        export class BaseDir {}

        @Directive({
          selector: '[transform-dir]',
          host: {
            'role': 'button',
            'style': 'color: red',
            'class': 'foo bar',
            '[attr.aria-label]': 'label',
          },
          exportAs: 'tDir, otherDir',
          hostDirectives: [{directive: forwardRef(() => BaseDir)}],
        })
        export class TransformDir extends BaseDir {
          @Input({alias: 'val', transform: toNum}) value = 0;
          @Output('clicked') clickEvt = new EventEmitter<void>();
          @HostBinding('id') hostId = 'x';
          @HostListener('click', ['$event']) onClick(e: any) {}
          ngOnChanges() {}
        }

        @Directive({selector: '[signal-input-dir]'})
        export class SignalInputDir {
          count = input<number>(0);
          req = input.required<string>({alias: 'reqAlias'});
          changed = output<string>();
        }

        @Directive({selector: '[signal-query-dir]'})
        export class SignalQueryDir {
          c1 = contentChild<any>('locA');
          v1 = viewChildren<any>('locB, locC');
          @ContentChild(forwardRef(() => BaseDir), {static: true, read: BaseDir}) decC: any;
          @ViewChildren('d1, d2', {emitDistinctChangesOnly: false}) decV: any;
        }
    "#;

    let out = compile_partial_single(src, "/dirs.ts");
    let code = &out.code;

    // 16.1.0 for input transform, legacy array format, separate host styleAttribute/classAttribute,
    // exportAs, usesInheritance, usesOnChanges, hostDirectives with forwardRef
    assert!(code.contains("i0.ɵɵngDeclareDirective({minVersion: '16.1.0', version: '0.0.0-PLACEHOLDER', type: TransformDir, isStandalone: true, selector: '[transform-dir]'"), "transform dir minVersion:\n{code}");
    assert!(
        code.contains("inputs: {value: ['val', 'value', toNum]}"),
        "legacy transform input:\n{code}"
    );
    assert!(
        code.contains("outputs: {clickEvt: 'clicked'}"),
        "outputs:\n{code}"
    );
    assert!(code.contains("host: {attributes: {'role': 'button'}, listeners: {'click': 'onClick($event)'}, properties: {'attr.aria-label': 'label', 'id': 'this.hostId'}, styleAttribute: 'color: red', classAttribute: 'foo bar'}"), "host:\n{code}");
    assert!(
        code.contains("exportAs: ['tDir', 'otherDir']"),
        "exportAs:\n{code}"
    );
    assert!(
        code.contains("usesInheritance: true"),
        "usesInheritance:\n{code}"
    );
    assert!(
        code.contains("usesOnChanges: true"),
        "usesOnChanges:\n{code}"
    );
    assert!(
        code.contains("hostDirectives: [{directive: i0.forwardRef((): any => BaseDir)}]"),
        "hostDirectives:\n{code}"
    );

    // 17.1.0 for signal inputs with object format
    assert!(code.contains("i0.ɵɵngDeclareDirective({minVersion: '17.1.0', version: '0.0.0-PLACEHOLDER', type: SignalInputDir"), "signal input dir:\n{code}");
    assert!(code.contains("count: {classPropertyName: 'count', publicName: 'count', isSignal: true, isRequired: false, transformFunction: null}"), "signal input count:\n{code}");
    assert!(code.contains("req: {classPropertyName: 'req', publicName: 'reqAlias', isSignal: true, isRequired: true, transformFunction: null}"), "signal input req:\n{code}");

    // 17.2.0 for signal queries, unsplit comma string in signal query, forwardRef & emitDistinctChangesOnly: false in decorator queries
    assert!(code.contains("i0.ɵɵngDeclareDirective({minVersion: '17.2.0', version: '0.0.0-PLACEHOLDER', type: SignalQueryDir"), "signal query dir:\n{code}");
    assert!(code.contains("{propertyName: 'c1', first: true, predicate: ['locA'], descendants: true, isSignal: true}"), "signal contentChild:\n{code}");
    assert!(code.contains("{propertyName: 'decC', first: true, predicate: i0.forwardRef((): any => BaseDir), descendants: true, read: BaseDir, static: true}"), "decorator contentChild:\n{code}");
    assert!(
        code.contains(
            "{propertyName: 'v1', predicate: ['locB, locC'], descendants: true, isSignal: true}"
        ),
        "signal viewChildren unsplit:\n{code}"
    );
    assert!(code.contains("{propertyName: 'decV', predicate: ['d1, d2'], emitDistinctChangesOnly: false, descendants: true}"), "decorator viewChildren:\n{code}");
    // No ConstantPool hoisting for query selectors in partial mode!
    assert!(
        !code.contains("const _c0"),
        "no pooled constants in partial mode:\n{code}"
    );
}

#[test]
fn emits_declare_component_with_blocks_styles_dependencies_defer_and_async_metadata() {
    let (outputs, diagnostics) = compile_partial_project(&[
        (
            "/src/lazy.ts",
            r#"
            import {Component, Input} from '@angular/core';
            @Component({selector: 'lazy-cmp', template: 'lazy'})
            export class LazyCmp {
              @Input() label = '';
            }
            "#,
        ),
        ("/src/app.html", "<div>external template</div>"),
        (
            "/src/app.ts",
            r#"
            import {ChangeDetectionStrategy, Component, ViewEncapsulation, forwardRef} from '@angular/core';
            import {LazyCmp} from './lazy';

            @Component({
              selector: 'eager-cmp',
              template: 'eager',
            })
            export class EagerCmp {}

            @Component({
              selector: 'app-root',
              imports: [EagerCmp, LazyCmp, forwardRef(() => LaterCmp)],
              styles: ['div { color: red; }'],
              encapsulation: ViewEncapsulation.ShadowDom,
              changeDetection: ChangeDetectionStrategy.OnPush,
              preserveWhitespaces: true,
              template: `
                @if (show) {
                  <eager-cmp></eager-cmp>
                  <later-cmp></later-cmp>
                }
                @defer {
                  <span>no deps</span>
                }
                @defer {
                  <lazy-cmp></lazy-cmp>
                }
              `,
            })
            export class AppCmp {
              show = true;
            }

            @Component({
              selector: 'later-cmp',
              templateUrl: './app.html',
            })
            export class LaterCmp {}
            "#,
        ),
    ]);

    assert!(
        diagnostics.is_empty(),
        "unexpected diagnostics: {diagnostics:?}"
    );
    let app_code = &outputs["/src/app.ts"];

    // No ɵsetClassDebugInfo in partial mode
    assert!(
        !app_code.contains("ɵsetClassDebugInfo"),
        "no debug info:\n{app_code}"
    );
    // Block bumps minVersion to 17.0.0
    assert!(app_code.contains("i0.ɵɵngDeclareComponent({minVersion: '17.0.0', version: '0.0.0-PLACEHOLDER', type: AppCmp, isStandalone: true, selector: 'app-root', ngImport: i0, template: `"), "app cmp:\n{app_code}");
    assert!(
        app_code.contains("isInline: true"),
        "inline flag:\n{app_code}"
    );
    // Styles are UNSHIMMED in partial mode
    assert!(
        app_code.contains("styles: ['div { color: red; }']"),
        "unshimmed styles:\n{app_code}"
    );
    assert!(
        !app_code.contains("_ngcontent-%COMP%"),
        "must not shim styles:\n{app_code}"
    );
    // ForwardRef in imports wraps dependencies in i0.forwardRef
    assert!(app_code.contains("dependencies: [{kind: 'component', type: i0.forwardRef((): any => EagerCmp), selector: 'eager-cmp'}, {kind: 'component', type: i0.forwardRef((): any => LaterCmp), selector: 'later-cmp'}]"), "deps:\n{app_code}");
    // ChangeDetection & ViewEncapsulation & preserveWhitespaces
    assert!(
        app_code.contains("changeDetection: i0.ChangeDetectionStrategy.OnPush"),
        "cd:\n{app_code}"
    );
    assert!(
        app_code.contains("encapsulation: i0.ViewEncapsulation.ShadowDom"),
        "encap:\n{app_code}"
    );
    assert!(
        app_code.contains("preserveWhitespaces: true"),
        "preserveWhitespaces:\n{app_code}"
    );
    // deferBlockDependencies preserves null for first empty defer block, dynamic import for second
    assert!(
        app_code.contains("deferBlockDependencies: [null, (): any => ["),
        "deferBlockDependencies:\n{app_code}"
    );
    assert!(
        app_code.contains("import('./lazy').then((m: any): any => m.LazyCmp)"),
        "dynamic import:\n{app_code}"
    );
    // Async class metadata for component with deferred deps
    assert!(app_code.contains("i0.ɵɵngDeclareClassMetadataAsync({minVersion: '18.0.0', version: '0.0.0-PLACEHOLDER', ngImport: i0, type: AppCmp, resolveDeferredDeps:"), "async metadata:\n{app_code}");
    assert!(
        app_code.contains("resolveMetadata: (LazyCmp: any): any => ({decorators:"),
        "resolveMetadata:\n{app_code}"
    );
    // External templateUrl component omits `isInline` and omits default `Emulated` encapsulation
    assert!(app_code.contains("type: LaterCmp, isStandalone: true, selector: 'later-cmp', ngImport: i0, template: '<div>external template</div>'})"), "external template:\n{app_code}");
    // Static import of LazyCmp was elided
    assert!(
        !app_code.contains("import {LazyCmp} from './lazy'"),
        "deferred import elided:\n{app_code}"
    );
}

#[test]
fn retains_resolved_dependencies_with_unresolved_import_and_preserves_ctor_ts_ignore() {
    let (outputs, _diagnostics) = compile_partial_project(&[
        (
            "/src/dir.ts",
            r#"
            import {Directive, Pipe} from '@angular/core';
            @Directive({selector: '[knownDir]'})
            export class KnownDir {}
            @Pipe({name: 'knownPipe'})
            export class KnownPipe { transform(v: unknown) { return v; } }
            "#,
        ),
        (
            "/src/cmp.ts",
            r#"
            import {Component, Directive, forwardRef} from '@angular/core';
            import {KnownDir, KnownPipe} from './dir';
            import {MissingDep} from './does-not-exist';

            @Component({
              selector: 'mixed-cmp',
              imports: [KnownDir, KnownPipe, forwardRef(() => LaterDir), MissingDep],
              template: '<div knownDir laterDir>{{ 1 | knownPipe }}</div>',
            })
            export class MixedCmp {
              constructor(win: Window) {}
            }

            @Directive({selector: '[laterDir]'})
            export class LaterDir {}
            "#,
        ),
    ]);

    let code = &outputs["/src/cmp.ts"];
    assert!(code.contains("ɵɵngDeclareComponent"), "cmp:\n{code}");
    assert!(
        code.contains("type: i0.forwardRef((): any => KnownDir)"),
        "KnownDir:\n{code}"
    );
    assert!(
        code.contains("type: i0.forwardRef((): any => LaterDir)"),
        "LaterDir:\n{code}"
    );
    assert!(
        code.contains("type: i0.forwardRef((): any => KnownPipe)"),
        "KnownPipe:\n{code}"
    );
    assert!(
        !code.contains("ɵɵgetComponentDepsFactory"),
        "no RuntimeResolved in partial:\n{code}"
    );
    let meta_idx = code.find("ɵɵngDeclareClassMetadata").unwrap();
    let meta = &code[meta_idx..];
    assert!(meta.contains("ctorParameters:"), "ctorParameters:\n{meta}");
    assert!(
        meta.contains("/* @ts-ignore */"),
        "ts-ignore preserved:\n{meta}"
    );
    assert!(meta.contains("Window"), "Window type:\n{meta}");
}
