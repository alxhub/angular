//! Focused tests of the semantic variable phases (ports of upstream `generate_variables.ts`,
//! `resolve_names.ts`, `resolve_contexts.ts`, `naming.ts`, `temporary_variables.ts` and
//! `variable_optimization.ts`). Expected snippets mirror what `@angular/compiler` emits for the
//! same templates (see the `test/golden/variables_*` cases).

use ng_template_pipeline::compile_component_template;
use ng_template_pipeline::output::ConstantPool;

/// Parses `template` with upstream's `parseTemplate` defaults, failing on parse errors.
fn parse_template(template: &str) -> Result<Vec<ng_template_parser::r3_ast::Node>, String> {
    let parsed = ng_template_parser::parse_template(template, "", &Default::default());
    if !parsed.errors.is_empty() {
        return Err(parsed
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n"));
    }
    Ok(parsed.nodes)
}

/// Compiles `template` and returns the root template function followed by every embedded view
/// function, as JS.
fn compile(template: &str) -> (String, Vec<String>) {
    let nodes = parse_template(template).expect("template parses");
    let mut pool = ConstantPool::new();
    let res = compile_component_template("Cmp", &nodes, &mut pool).expect("template compiles");
    let views = res.embedded_views.iter().map(|v| v.to_js()).collect();
    (res.template_fn.to_js(), views)
}

#[test]
fn shadowed_template_variable_gets_one_declaration_per_view() {
    let (_, views) =
        compile(r#"<ng-template let-a><ng-template let-a="b">{{ a }}</ng-template></ng-template>"#);
    let inner = views
        .iter()
        .find(|v| v.contains("textInterpolate"))
        .expect("inner view");
    // The inner `a` shadows the outer one: a single declaration, read from the inner context.
    assert_eq!(inner.matches("const a_r").count(), 1, "{inner}");
    assert!(inner.contains("const a_r1: any = ctx.b;"), "{inner}");
}

#[test]
fn for_context_variables_resolve_through_next_context() {
    let (_, views) = compile(
        "@for (item of items; track item) { @if (show) { <span (click)=\"pick($index)\">{{ $index }}</span> } }",
    );
    let if_view = views
        .iter()
        .find(|v| v.contains("_Conditional_"))
        .expect("@if view");
    // `$index` is read from the parent `@for` view's context.
    assert!(if_view.contains("i0.ɵɵnextContext()"), "{if_view}");
    assert!(if_view.contains(".$index"), "{if_view}");
    assert!(!if_view.contains("(ctx.$index)"), "{if_view}");
    // The listener restores the view and reads the variable from the restored context.
    assert!(if_view.contains("i0.ɵɵrestoreView("), "{if_view}");
    assert!(if_view.contains("i0.ɵɵresetView("), "{if_view}");
}

#[test]
fn local_refs_in_sibling_branches_are_distinct_variables() {
    let (_, views) =
        compile("@if (c) { <input #box>{{ box.value }} } @else { <input #box>{{ box.value }} }");
    let names: Vec<String> = views
        .iter()
        .filter_map(|v| {
            let start = v.find("const box_r")? + "const ".len();
            let end = start + v[start..].find(':')?;
            Some(v[start..end].to_string())
        })
        .collect();
    assert_eq!(names.len(), 2, "{views:?}");
    assert_ne!(names[0], names[1], "{views:?}");
}

#[test]
fn local_ref_used_before_declaration_reads_the_reference() {
    let (root, _) = compile("{{ tpl }}<ng-template #tpl>content</ng-template>");
    assert!(root.contains("i0.ɵɵreference("), "{root}");
    assert!(!root.contains("ctx.tpl"), "{root}");
}

#[test]
fn listener_temporaries_are_declared_in_the_handler() {
    let (root, _) = compile(r#"<button (click)="$safeNavigationMigration(a?.b()?.c)"></button>"#);
    assert!(root.contains("let tmp_0_0;"), "{root}");
    assert!(
        root.contains("(tmp_0_0 = ctx.a.b()) == null ? null : tmp_0_0.c"),
        "{root}"
    );
}

#[test]
fn single_use_variables_are_inlined_and_unused_removed() {
    let (_, views) = compile(
        r#"<ng-template let-a let-unused="u"><button (click)="use(a)"></button></ng-template>"#,
    );
    let view = &views[0];
    // The restored view is read once, by the context variable `a`, so it is inlined into it.
    assert!(view.contains("i0.ɵɵrestoreView(_r1).$implicit"), "{view}");
    // `unused` is never read, so its declaration is removed.
    assert!(!view.contains("unused"), "{view}");
    assert!(!view.contains("ctx.u"), "{view}");
}

#[test]
fn update_ops_do_not_inline_variables() {
    // Upstream only inlines into variable and statement ops: a single read from an interpolation
    // keeps its declaration.
    let (_, views) = compile(r#"<ng-template let-a>{{ a }}</ng-template>"#);
    let view = &views[0];
    assert!(view.contains("const a_r1: any = ctx.$implicit;"), "{view}");
}

#[test]
fn multiply_used_variables_keep_their_declaration() {
    let (_, views) = compile(r#"<ng-template let-a>{{ a }} {{ a }}</ng-template>"#);
    let view = &views[0];
    assert!(view.contains("const a_r1: any = ctx.$implicit;"), "{view}");
}

#[test]
fn listener_without_scope_reads_skip_save_restore_view() {
    let (root, _) = compile(r#"<button (click)="go()"></button>"#);
    assert!(!root.contains("getCurrentView"), "{root}");
    assert!(!root.contains("restoreView"), "{root}");
    assert!(root.contains("return ctx.go();"), "{root}");
}
