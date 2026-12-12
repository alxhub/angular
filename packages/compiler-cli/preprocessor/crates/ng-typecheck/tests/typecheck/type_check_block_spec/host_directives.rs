//! `describe('host directives')` of `type_check_block_spec.ts`.

use crate::testing::*;

#[test]
fn should_generate_bindings_to_host_directive_inputs_outputs() {
    let template = r#"<div dir-a [hostInput]="1" (hostOutput)="handle($event)"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        host_directives: vec![TestHostDirective {
            directive: TestDirective {
                name: "HostDir",
                selector: Some(""),
                inputs: inputs(&[("hostInput", "hostInput")]),
                outputs: vec![("hostOutput", "hostOutput")],
                is_standalone: true,
                ..Default::default()
            },
            inputs: vec!["hostInput"],
            outputs: vec!["hostOutput"],
        }],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.HostDir");
    assert_contains(&block, "_t1.hostInput = (1)");
    assert_contains(&block, r#"_t1["hostOutput"].subscribe"#);
}

#[test]
fn should_generate_bindings_to_aliased_host_directive_inputs_outputs() {
    let template = r#"<div dir-a [inputAlias]="1" (outputAlias)="handle($event)"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        host_directives: vec![TestHostDirective {
            directive: TestDirective {
                name: "HostDir",
                selector: Some(""),
                inputs: inputs(&[("hostInput", "hostInput")]),
                outputs: vec![("hostOutput", "hostOutput")],
                is_standalone: true,
                ..Default::default()
            },
            inputs: vec!["hostInput: inputAlias"],
            outputs: vec!["hostOutput: outputAlias"],
        }],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.HostDir");
    assert_contains(&block, "_t1.hostInput = (1)");
    assert_contains(&block, r#"_t1["hostOutput"].subscribe"#);
}

#[test]
fn should_generate_bindings_to_an_input_from_a_multi_level_host_directive() {
    let template = r#"<div dir-a [multiLevelHostInput]="1"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        host_directives: vec![TestHostDirective {
            directive: TestDirective {
                name: "HostDir",
                selector: Some(""),
                is_standalone: true,
                host_directives: vec![TestHostDirective {
                    directive: TestDirective {
                        name: "MultiLevelHostDir",
                        selector: Some(""),
                        is_standalone: true,
                        inputs: inputs(&[("multiLevelHostInput", "multiLevelHostInput")]),
                        ..Default::default()
                    },
                    inputs: vec!["multiLevelHostInput"],
                    outputs: vec![],
                }],
                ..Default::default()
            },
            inputs: vec![],
            outputs: vec![],
        }],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.MultiLevelHostDir;");
    assert_contains(&block, "_t1.multiLevelHostInput = (1)");
}

#[test]
fn should_generate_references_to_host_directives() {
    let template = r#"<div dir-a #a="hostA" #b="hostB">{{a.propA}} {{b.propB}}</div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        host_directives: vec![
            TestHostDirective {
                directive: TestDirective {
                    name: "HostA",
                    selector: Some(""),
                    is_standalone: true,
                    export_as: Some(vec!["hostA"]),
                    ..Default::default()
                },
                ..Default::default()
            },
            TestHostDirective {
                directive: TestDirective {
                    name: "HostB",
                    selector: Some(""),
                    is_standalone: true,
                    export_as: Some(vec!["hostB"]),
                    ..Default::default()
                },
                ..Default::default()
            },
        ],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t2 = null! as i0.HostA;");
    assert_contains(&block, "var _t4 = null! as i0.HostB;");
    assert_contains(&block, "(((_t1).propA)) + (((_t3).propB))");
}

#[test]
fn should_generate_bindings_to_the_same_input_both_from_the_host_and_host_input() {
    let template = r#"<div dir-a [input]="1"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        inputs: inputs(&[("input", "input")]),
        host_directives: vec![TestHostDirective {
            directive: TestDirective {
                name: "HostDir",
                selector: Some(""),
                inputs: inputs(&[("input", "input")]),
                is_standalone: true,
                ..Default::default()
            },
            inputs: vec!["input"],
            outputs: vec![],
        }],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.HostDir");
    assert_contains(&block, "var _t2 = null! as i0.DirA;");
    assert_contains(&block, "_t1.input = (1)");
    assert_contains(&block, "_t2.input = (1)");
}

#[test]
fn should_not_generate_bindings_to_host_directive_inputs_outputs_that_have_not_been_exposed() {
    let template = r#"<div dir-a [hostInput]="1" (hostOutput)="handle($event)"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        host_directives: vec![TestHostDirective {
            directive: TestDirective {
                name: "HostDir",
                selector: Some(""),
                inputs: inputs(&[("hostInput", "hostInput")]),
                outputs: vec![("hostOutput", "hostOutput")],
                is_standalone: true,
                ..Default::default()
            },
            // Intentionally left blank.
            inputs: vec![],
            outputs: vec![],
        }],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_not_contains(&block, "var _t1 = null! i0.HostDir");
    assert_not_contains(&block, "_t1.hostInput = (1)");
    assert_not_contains(&block, r#"_t1["hostOutput"].subscribe"#);
    assert_contains(&block, r#"_t1.addEventListener("hostOutput""#);
}

#[test]
fn should_generate_bindings_to_aliased_host_directive_inputs_outputs_on_a_host_with_its_own_aliases(
) {
    let template = r#"<div dir-a [inputAlias]="1" (outputAlias)="handle($event)"></div>"#;
    let directives: Vec<TestDeclaration> = vec![TestDirective {
        name: "DirA",
        selector: Some("[dir-a]"),
        host_directives: vec![TestHostDirective {
            directive: TestDirective {
                name: "HostDir",
                selector: Some(""),
                inputs: inputs(&[("hostInput", "hostInputAlias")]),
                outputs: vec![("hostOutput", "hostOutputAlias")],
                is_standalone: true,
                ..Default::default()
            },
            inputs: vec!["hostInputAlias: inputAlias"],
            outputs: vec!["hostOutputAlias: outputAlias"],
        }],
        ..Default::default()
    }
    .into()];
    let block = tcb(template, &directives);
    assert_contains(&block, "var _t1 = null! as i0.HostDir");
    assert_contains(&block, "_t1.hostInput = (1)");
    assert_contains(&block, r#"_t1["hostOutput"].subscribe"#);
}
