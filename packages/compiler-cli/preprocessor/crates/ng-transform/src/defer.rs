//! `@defer` dependency emit: ports of upstream's `compileDeferResolverFunction` and
//! `compileComponentMetadataAsyncResolver`, and of the TS pipeline's (`src/processor.ts`)
//! deferrable-import bookkeeping (`deferredImportOf`, `deferredDepKey`, `removeDeferredImports`,
//! `convertImportToTypeOnly`).

use std::collections::{HashMap, HashSet};

use ng_analyze::{ImportDeclarationMetadata, ReferenceMetadata};
use ng_template_pipeline::output::{FnParam, LeadingComment, OutputExpr};

use crate::transform::SourceEdit;

/// Upstream `R3DeferPerBlockDependency`.
#[derive(Clone, Debug, PartialEq)]
pub struct R3DeferPerBlockDependency {
    /// Reference to the dependency, used when it is not deferrable.
    pub type_reference: OutputExpr,
    pub symbol_name: String,
    pub is_deferrable: bool,
    pub import_path: Option<String>,
    pub is_default_import: bool,
}

/// Upstream `R3DeferPerComponentDependency`.
#[derive(Clone, Debug, PartialEq)]
pub struct R3DeferPerComponentDependency {
    pub symbol_name: String,
    pub import_path: String,
    pub is_default_import: bool,
}

/// Upstream `R3DeferResolverFunctionMetadata`.
pub enum R3DeferResolverFunctionMetadata<'a> {
    PerBlock(&'a [R3DeferPerBlockDependency]),
    PerComponent(&'a [R3DeferPerComponentDependency]),
}

/// `import('<path>').then((m) => m.<symbol>)`, with the `@ts-ignore` comment upstream attaches to
/// the call because the path may lack the extension TypeScript enforces.
pub(crate) fn dynamic_import_of(
    import_path: &str,
    symbol_name: &str,
    is_default_import: bool,
) -> OutputExpr {
    // Callback function, e.g. `m () => m.MyCmp;`. Default imports are always accessed through
    // the `default` property.
    let inner_fn = OutputExpr::arrow_function(
        vec![FnParam::with_type("m", "any")],
        OutputExpr::variable("m").prop(if is_default_import {
            "default"
        } else {
            symbol_name
        }),
        Some("any".to_string()),
    );
    // Dynamic import, e.g. `import('./a').then(...)`.
    OutputExpr::WithLeadingComments {
        expr: Box::new(OutputExpr::call(
            OutputExpr::DynamicImport(import_path.to_string()).prop("then"),
            vec![inner_fn],
        )),
        comments: vec![LeadingComment::ts_ignore()],
    }
}

/// Upstream `compileDeferResolverFunction`: the dependency function of a `@defer` block, or of
/// all of a component's blocks.
pub fn compile_defer_resolver_function(meta: R3DeferResolverFunctionMetadata<'_>) -> OutputExpr {
    let dep_expressions = match meta {
        R3DeferResolverFunctionMetadata::PerBlock(dependencies) => dependencies
            .iter()
            .map(|dep| match (&dep.import_path, dep.is_deferrable) {
                (Some(import_path), true) => {
                    dynamic_import_of(import_path, &dep.symbol_name, dep.is_default_import)
                }
                // Non-deferrable symbol, just use a reference to the type. Note that it's
                // important to go through `typeReference`, rather than `symbolName` in order to
                // preserve the original reference within the source file.
                _ => dep.type_reference.clone(),
            })
            .collect(),
        R3DeferResolverFunctionMetadata::PerComponent(dependencies) => dependencies
            .iter()
            .map(|dep| dynamic_import_of(&dep.import_path, &dep.symbol_name, dep.is_default_import))
            .collect(),
    };
    OutputExpr::arrow_function(
        Vec::new(),
        OutputExpr::array(dep_expressions),
        Some("any".to_string()),
    )
}

/// The file's import declarations, indexed by the local binding each introduces (the TS
/// pipeline's `importsByBinding`).
pub struct ImportsByBinding<'a> {
    declarations: &'a [ImportDeclarationMetadata],
    by_local: HashMap<&'a str, usize>,
}

impl<'a> ImportsByBinding<'a> {
    pub fn new(declarations: &'a [ImportDeclarationMetadata]) -> Self {
        let mut by_local = HashMap::new();
        for (index, decl) in declarations.iter().enumerate() {
            for binding in &decl.bindings {
                by_local.insert(binding.local.as_str(), index);
            }
        }
        Self {
            declarations,
            by_local,
        }
    }

    /// The declaration that introduced the local binding `local`.
    pub fn get(&self, local: &str) -> Option<&'a ImportDeclarationMetadata> {
        self.by_local
            .get(local)
            .map(|&index| &self.declarations[index])
    }
}

/// Port of `deferredImportOf` (`src/processor.ts`): the dynamic import that loads `r` in place of
/// its static import, or `None` when no import binding names an export to load (a reference
/// that is not an import binding, or a namespace import).
pub fn deferred_import_of(
    r: &ReferenceMetadata,
    imports_by_binding: &ImportsByBinding<'_>,
) -> Option<R3DeferPerComponentDependency> {
    let local = r.local_alias.as_deref()?;
    let decl = imports_by_binding.get(local)?;
    let binding = decl.bindings.iter().find(|b| b.local == local)?;
    let imported = binding.imported.as_deref()?;
    let is_default_import = imported == "default";
    Some(R3DeferPerComponentDependency {
        symbol_name: if is_default_import { local } else { imported }.to_string(),
        import_path: decl.specifier.clone(),
        is_default_import,
    })
}

/// Port of `deferredDepKey` (`src/processor.ts`): the identity of a deferrable dependency, for
/// collapsing the repeats that arise when one symbol is used by several `@defer` blocks of the
/// same component. The module is part of it: two modules may export symbols of the same name.
pub fn deferred_dep_key(import_path: &str, symbol_name: &str) -> (String, String) {
    (import_path.to_string(), symbol_name.to_string())
}

/// Whether every value binding of `decl` may be deferred in `remove_deferred_imports`.
fn can_defer_declaration(
    decl: &ImportDeclarationMetadata,
    deferred_only_names: &HashSet<String>,
    eagerly_bound_names: &HashSet<String>,
) -> bool {
    decl.bindings.iter().all(|binding| {
        binding.is_type
            || (deferred_only_names.contains(&binding.local)
                && !eagerly_bound_names.contains(&binding.local)
                && !binding.value_referenced)
    })
}

/// Port of `removeDeferredImports` (`src/processor.ts`): elide the runtime `import` declarations
/// that exist only to bring in symbols used inside `@defer` blocks, which reach them through the
/// dynamic `import()`s in their dependency resolver instead. Deferral is all-or-nothing per
/// declaration, matching ngtsc's `DeferredSymbolTracker`. A deferrable declaration with no
/// surviving reference is removed outright; one still referenced in a type annotation has its
/// non-type specifiers converted to `type` specifiers.
///
/// Returns the edits and the indices of the removed declarations (`removedDecls`).
pub fn remove_deferred_imports(
    content: &str,
    import_declarations: &[ImportDeclarationMetadata],
    deferred_only_names: &HashSet<String>,
    eagerly_bound_names: &HashSet<String>,
) -> (Vec<SourceEdit>, Vec<usize>) {
    let mut edits = Vec::new();
    let mut removed = Vec::new();
    if deferred_only_names.is_empty() {
        return (edits, removed);
    }
    for (index, decl) in import_declarations.iter().enumerate() {
        // A bare `import './side-effect'` or an already type-only declaration has no runtime
        // value bindings to defer.
        if !decl.bindings.iter().any(|binding| !binding.is_type) {
            continue;
        }
        if !can_defer_declaration(decl, deferred_only_names, eagerly_bound_names) {
            continue;
        }
        if decl
            .bindings
            .iter()
            .any(|binding| binding.eagerly_referenced)
        {
            convert_import_to_type_only(content, decl, &mut edits);
        } else {
            edits.push(SourceEdit {
                start: decl.removal_span.start as usize,
                end: decl.removal_span.end as usize,
                replacement: String::new(),
                mappings: Vec::new(),
            });
            removed.push(index);
        }
    }
    (edits, removed)
}

/// Port of `convertImportToTypeOnly` (`src/processor.ts`): convert all non-`type` specifiers of
/// `decl` into `type` specifiers, so the declaration stays valid for type annotations while
/// eliding the runtime module import.
fn convert_import_to_type_only(
    content: &str,
    decl: &ImportDeclarationMetadata,
    edits: &mut Vec<SourceEdit>,
) {
    let Some(first) = decl.bindings.first() else {
        return;
    };
    let insert_type = |edits: &mut Vec<SourceEdit>, at: u32| {
        edits.push(SourceEdit {
            start: at as usize,
            end: at as usize,
            replacement: "type ".to_string(),
            mappings: Vec::new(),
        })
    };
    let has_default_clause_with_named = decl.bindings.len() > 1
        && first.imported.as_deref() == Some("default")
        && !content[decl.span.start as usize..first.span.start as usize].contains('{');
    if has_default_clause_with_named {
        let brace_idx = content[first.span.end as usize..]
            .find('{')
            .map(|i| first.span.end as usize + i);
        if let Some(brace_idx) = brace_idx {
            edits.push(SourceEdit {
                start: first.span.start as usize,
                end: brace_idx + 1,
                replacement: format!("{{ type default as {},", first.local),
                mappings: Vec::new(),
            });
        }
        for binding in &decl.bindings[1..] {
            if !binding.is_type {
                insert_type(edits, binding.span.start);
            }
        }
        return;
    }
    for binding in &decl.bindings {
        if !binding.is_type {
            insert_type(edits, binding.span.start);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{transform_component_file_with_diagnostics, TransformOptions};

    fn transform_with_files(
        source: &str,
        file_name: &str,
        extra_files: &[(&str, &str)],
        options: TransformOptions,
        local_compilation: bool,
    ) -> crate::TransformOutput {
        let mut opts = options;
        for &(name, content) in extra_files {
            opts.external_resources
                .insert(name.to_string(), content.to_string());
        }
        transform_component_file_with_diagnostics(source, file_name, opts, local_compilation)
            .expect("transform failed")
    }

    #[test]
    fn deferred_imports_used_outside_defer_does_not_emit_ng8014() {
        let pipe_a = r#"
import { Pipe } from '@angular/core';
@Pipe({ name: 'deferredPipeA', standalone: true })
export class DeferredPipeA {
  transform(v: unknown) { return v; }
}
"#;
        let pipe_b = r#"
import { Pipe } from '@angular/core';
@Pipe({ name: 'deferredPipeB', standalone: true })
export class DeferredPipeB {
  transform(v: unknown) { return v; }
}
"#;
        let source = r#"
import { Component } from '@angular/core';
import { DeferredPipeA } from './deferred-pipe-a';
import { DeferredPipeB } from './deferred-pipe-b';

@Component({
  standalone: true,
  deferredImports: { block1: [DeferredPipeA, DeferredPipeB] },
  template: `
    {{ 'Eager' | deferredPipeA }}
    @defer (name block1) {
      {{ 'Deferred' | deferredPipeB }}
    }
  `,
})
export class AppCmp {}
"#;
        let mut opts = TransformOptions::default();
        opts.only_explicit_defer_dependency_imports = true;
        let output = transform_with_files(
            source,
            "test.ts",
            &[
                ("deferred-pipe-a.ts", pipe_a),
                ("deferred-pipe-b.ts", pipe_b),
            ],
            opts,
            false,
        );

        let ng8014: Vec<_> = output
            .diagnostics
            .iter()
            .filter(|d| d.code == 8014)
            .collect();
        assert!(
            ng8014.is_empty(),
            "expected no NG8014 diagnostics, got: {:?}",
            output.diagnostics
        );
        // DeferredPipeA fell back to an eager dependency so its static import must remain.
        assert!(
            output.code.contains("import { DeferredPipeA }"),
            "expected DeferredPipeA static import to be kept:\n{}",
            output.code
        );
        // DeferredPipeB is deferred so its static import is removed and dynamically loaded.
        assert!(
            !output.code.contains("import { DeferredPipeB }"),
            "expected DeferredPipeB static import to be removed:\n{}",
            output.code
        );
        assert!(
            output.code.contains("import('./deferred-pipe-b')"),
            "expected DeferredPipeB dynamic import:\n{}",
            output.code
        );
    }

    #[test]
    fn deferred_imports_block_mismatch_and_missing_name_do_not_emit_ng8014() {
        let cmps = r#"
import { Component } from '@angular/core';
@Component({ selector: 'cmp-a', template: 'CmpA!', standalone: true })
export class CmpA {}
@Component({ selector: 'cmp-b', template: 'CmpB!', standalone: true })
export class CmpB {}
"#;

        // 1. Block mismatch: CmpB declared under blockB, used inside blockA.
        let mismatch_source = r#"
import { Component } from '@angular/core';
import { CmpA, CmpB } from './cmps';

@Component({
  selector: 'test-cmp',
  standalone: true,
  deferredImports: {
    blockA: [CmpA],
    blockB: [CmpB],
  },
  template: `
    @defer (name blockA) {
      <cmp-b />
    }
  `,
})
export class TestCmp {}
"#;
        let output = transform_with_files(
            mismatch_source,
            "test.ts",
            &[("cmps.ts", cmps)],
            TransformOptions::default(),
            false,
        );
        let codes: Vec<u32> = output.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![8013], "got: {:?}", output.diagnostics);

        // 2. Missing block name: NG11100 only, no NG8014.
        let missing_name_source = r#"
import { Component } from '@angular/core';
import { CmpA } from './cmps';

@Component({
  selector: 'test-cmp',
  standalone: true,
  deferredImports: { blockA: [CmpA] },
  template: `@defer { <div></div> }`,
})
export class TestCmp {}
"#;
        let output = transform_with_files(
            missing_name_source,
            "test.ts",
            &[("cmps.ts", cmps)],
            TransformOptions::default(),
            false,
        );
        let codes: Vec<u32> = output.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![11100], "got: {:?}", output.diagnostics);

        // 3. Unknown block name: NG11101 only, no NG8014.
        let unknown_name_source = r#"
import { Component } from '@angular/core';
import { CmpA } from './cmps';

@Component({
  selector: 'test-cmp',
  standalone: true,
  deferredImports: { blockA: [CmpA] },
  template: `@defer (name blockUnknown) { <div></div> }`,
})
export class TestCmp {}
"#;
        let output = transform_with_files(
            unknown_name_source,
            "test.ts",
            &[("cmps.ts", cmps)],
            TransformOptions::default(),
            false,
        );
        let codes: Vec<u32> = output.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![11101], "got: {:?}", output.diagnostics);
    }

    #[test]
    fn local_compilation_multiple_deferrable_deps_from_same_file_has_no_errors() {
        let deps = r#"
import { Component } from '@angular/core';
@Component({ selector: 'deferred-cmp-a', template: 'A', standalone: true })
export class DeferredCmpA {}
@Component({ selector: 'deferred-cmp-b', template: 'B', standalone: true })
export class DeferredCmpB {}
"#;
        let source = r#"
import { Component } from '@angular/core';
import { DeferredCmpA, DeferredCmpB } from './deferred-deps';

@Component({
  standalone: true,
  deferredImports: { block1: [DeferredCmpA] },
  template: `
    @defer (name block1) {
      <deferred-cmp-a />
    }
  `,
})
export class AppCmpA {}

@Component({
  standalone: true,
  deferredImports: { block1: [DeferredCmpB] },
  template: `
    @defer (name block1) {
      <deferred-cmp-b />
    }
  `,
})
export class AppCmpB {}
"#;
        let output = transform_with_files(
            source,
            "test.ts",
            &[("deferred-deps.ts", deps)],
            TransformOptions::default(),
            true,
        );

        assert!(
            output.diagnostics.is_empty(),
            "expected no diagnostics, got: {:?}",
            output.diagnostics
        );
        assert!(
            !output.code.contains("from './deferred-deps'"),
            "expected eager static import to be removed:\n{}",
            output.code
        );
        assert!(
            output
                .code
                .contains("import('./deferred-deps').then((m: any): any => m.DeferredCmpA)"),
            "expected dynamic import for DeferredCmpA:\n{}",
            output.code
        );
        assert!(
            output
                .code
                .contains("import('./deferred-deps').then((m: any): any => m.DeferredCmpB)"),
            "expected dynamic import for DeferredCmpB:\n{}",
            output.code
        );
        assert!(
            output.code.contains("ɵsetClassMetadataAsync(AppCmpA,"),
            "expected async metadata for AppCmpA:\n{}",
            output.code
        );
        assert!(
            output.code.contains("ɵsetClassMetadataAsync(AppCmpB,"),
            "expected async metadata for AppCmpB:\n{}",
            output.code
        );
    }

    #[test]
    fn local_compilation_non_removable_shared_import_reports_ng8014_per_component() {
        let deps = r#"
import { Component } from '@angular/core';
@Component({ selector: 'deferred-cmp-a', template: 'A', standalone: true })
export class DeferredCmpA {}
@Component({ selector: 'deferred-cmp-b', template: 'B', standalone: true })
export class DeferredCmpB {}
export function utilityFn() {}
"#;
        let source = r#"
import { Component } from '@angular/core';
import { DeferredCmpA, DeferredCmpB, utilityFn } from './deferred-deps';

@Component({
  standalone: true,
  deferredImports: { block1: [DeferredCmpA] },
  template: `
    @defer (name block1) {
      <deferred-cmp-a />
    }
  `,
})
export class AppCmpA {
  ngOnInit() {
    utilityFn();
  }
}

@Component({
  standalone: true,
  deferredImports: { block1: [DeferredCmpB] },
  template: `
    @defer (name block1) {
      <deferred-cmp-b />
    }
  `,
})
export class AppCmpB {}

@Component({
  standalone: true,
  template: 'Component without any dependencies',
})
export class ComponentWithoutDeps {}
"#;
        let output = transform_with_files(
            source,
            "test.ts",
            &[("deferred-deps.ts", deps)],
            TransformOptions::default(),
            true,
        );

        let codes: Vec<u32> = output.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![8014, 8014], "got: {:?}", output.diagnostics);
        assert!(
            output.code.contains(
                "import { DeferredCmpA, DeferredCmpB, utilityFn } from './deferred-deps'"
            ),
            "expected non-removable static import to remain:\n{}",
            output.code
        );
    }

    #[test]
    fn shared_import_keeps_injected_symbol_and_defers_both() {
        let cmp = r#"
import { Component } from '@angular/core';
@Component({ selector: 'deferred-cmp', template: '', standalone: true })
export class DeferredCmp {}
@Component({ selector: 'injected-cmp', template: '', standalone: true })
export class InjectedCmp {}
"#;
        let source = r#"
import { Component } from '@angular/core';
import { DeferredCmp, InjectedCmp } from './cmp';

@Component({
  standalone: true,
  imports: [DeferredCmp, InjectedCmp],
  template: '@defer { <deferred-cmp /><injected-cmp /> }',
})
export class TestCmp {
  constructor(param: InjectedCmp) {}
}
"#;
        let output = transform_with_files(
            source,
            "test.ts",
            &[("cmp.ts", cmp)],
            TransformOptions::default(),
            false,
        );

        assert!(
            output.diagnostics.is_empty(),
            "expected no diagnostics, got: {:?}",
            output.diagnostics
        );
        // The static import must remain non-type-only so `ɵɵdirectiveInject(InjectedCmp)` stays
        // bound; `DeferredCmp` has no remaining runtime reference outside the shadowed async
        // metadata callback, so TypeScript elides `DeferredCmp` and keeps `import { InjectedCmp }`.
        assert!(
            output
                .code
                .contains("import { DeferredCmp, InjectedCmp } from './cmp';"),
            "expected shared value import to remain intact:\n{}",
            output.code
        );
        assert!(
            !output.code.contains("import { type "),
            "expected shared import not to be converted to type-only:\n{}",
            output.code
        );
        assert!(
            output.code.contains("ɵɵdirectiveInject(InjectedCmp)"),
            "expected constructor DI to inject InjectedCmp directly:\n{}",
            output.code
        );
        assert!(
            !output.code.contains("import * as i1"),
            "expected no synthesized namespace import:\n{}",
            output.code
        );
        assert!(
            output
                .code
                .contains("import('./cmp').then((m: any): any => m.DeferredCmp)"),
            "expected dynamic import for DeferredCmp:\n{}",
            output.code
        );
        assert!(
            output
                .code
                .contains("import('./cmp').then((m: any): any => m.InjectedCmp)"),
            "expected dynamic import for InjectedCmp:\n{}",
            output.code
        );
    }

    #[test]
    fn defers_symbol_used_only_in_types_and_retains_import_when_injected() {
        let cmp = r#"
import { Component } from '@angular/core';
@Component({ selector: 'cmp', template: 'Cmp!', standalone: true })
export class Cmp {}
"#;
        // 1. Used in type annotations AND injected in constructor: defer in template, retain value import.
        let injected_source = r#"
import { Component } from '@angular/core';
import { Cmp } from './cmp';

const topLevelConst: Cmp = null!;

@Component({
  standalone: true,
  imports: [Cmp],
  template: `@defer { <cmp #ref/> }`,
})
export class TestCmp {
  asType!: Cmp;
  constructor(param: Cmp) {}
}
"#;
        let output = transform_with_files(
            injected_source,
            "test.ts",
            &[("cmp.ts", cmp)],
            TransformOptions::default(),
            false,
        );
        assert!(
            output.diagnostics.is_empty(),
            "expected no diagnostics, got: {:?}",
            output.diagnostics
        );
        assert!(
            output
                .code
                .contains("import('./cmp').then((m: any): any => m.Cmp)"),
            "expected dynamic import for Cmp:\n{}",
            output.code
        );
        assert!(
            output.code.contains("import { Cmp } from './cmp';"),
            "expected static value import for Cmp to be retained:\n{}",
            output.code
        );
        assert!(
            !output.code.contains("import * as i1"),
            "expected no synthesized namespace import:\n{}",
            output.code
        );

        // 2. Used ONLY in type annotations (no constructor DI): defer and convert import to type-only.
        let type_only_source = r#"
import { Component } from '@angular/core';
import { Cmp } from './cmp';

const topLevelConst: Cmp = null!;

@Component({
  standalone: true,
  imports: [Cmp],
  template: `@defer { <cmp /> }`,
})
export class TestCmp {
  asType!: Cmp;
}
"#;
        let output = transform_with_files(
            type_only_source,
            "test.ts",
            &[("cmp.ts", cmp)],
            TransformOptions::default(),
            false,
        );
        assert!(
            output.diagnostics.is_empty(),
            "expected no diagnostics, got: {:?}",
            output.diagnostics
        );
        assert!(
            output
                .code
                .contains("import('./cmp').then((m: any): any => m.Cmp)"),
            "expected dynamic import for Cmp:\n{}",
            output.code
        );
        assert!(
            output.code.contains("import { type Cmp } from './cmp';"),
            "expected pure type-only import to be converted to type:\n{}",
            output.code
        );
    }
}
