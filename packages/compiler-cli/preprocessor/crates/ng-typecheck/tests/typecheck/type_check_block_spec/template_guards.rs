//! `describe('template guards')` of `type_check_block_spec.ts`.

use ng_typecheck::api::TemplateGuardType;

use crate::testing::*;

fn ng_if(guard_type: TemplateGuardType) -> Vec<TestDeclaration> {
    vec![TestDirective {
        name: "NgIf",
        selector: Some("[ngIf]"),
        inputs: inputs(&[("ngIf", "ngIf")]),
        ng_template_guards: vec![guard("ngIf", guard_type)],
        ..Default::default()
    }
    .into()]
}

#[test]
fn should_emit_invocation_guards() {
    let directives = ng_if(TemplateGuardType::Invocation);
    let template = r#"<div *ngIf="person">{{person.name}}</div>"#;
    let block = tcb(template, &directives);
    assert_contains(
        &block,
        "if (i0.NgIf.ngTemplateGuard_ngIf(_t1, ((this).person)))",
    );
}

#[test]
fn should_emit_binding_guards() {
    let directives = ng_if(TemplateGuardType::Binding);
    let template = r#"<div *ngIf="person !== null">{{person.name}}</div>"#;
    let block = tcb(template, &directives);
    assert_contains(&block, "if ((((this).person)) !== (null))");
}

#[test]
fn should_not_emit_guards_when_the_child_scope_is_empty() {
    let directives = ng_if(TemplateGuardType::Invocation);
    let template = r#"<div *ngIf="person">static</div>"#;
    let block = tcb(template, &directives);
    assert_not_contains(&block, "NgIf.ngTemplateGuard_ngIf");
}
