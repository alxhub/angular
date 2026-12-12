use ng_template_pipeline::output::{ConstantPool, OutputExpr, OutputStmt};
use ng_template_pipeline::phases::{
    phase_allocate_slots, phase_generate_advance, phase_transform_two_way_binding_set,
};
use ng_template_pipeline::{
    compile_component_template, ComponentCompilationJob, CreateOp, OpArena, UpdateOp, XrefId,
};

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

#[test]
fn test_compile_simple_element() {
    let template = "<div>Hello World</div>";
    let nodes = parse_template(template).expect("Failed to parse template");
    let mut pool = ConstantPool::new();

    let result = compile_component_template("AppComponent", &nodes, &mut pool)
        .expect("Failed to compile component template");

    assert_eq!(result.decls, 2);
    assert_eq!(result.vars, 0);
    assert!(result.consts.is_empty());

    let OutputExpr::FunctionExpr {
        name, params, body, ..
    } = &result.template_fn
    else {
        panic!("Expected FunctionExpr, got: {:?}", result.template_fn);
    };

    assert_eq!(name.as_deref(), Some("AppComponent_Template"));
    assert_eq!(params.len(), 2);
    assert_eq!(params[0].name, "rf");
    assert_eq!(params[1].name, "ctx");
    assert_eq!(body.len(), 1);

    let js = result.template_fn.to_js();

    let expected_js = "\
function AppComponent_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'div');
    i0.ɵɵtext(1, 'Hello World');
    i0.ɵɵelementEnd();
  }
}";

    assert_eq!(js, expected_js);
    assert!(js.contains("if (rf & 1) {"));
    assert!(js.contains("i0.ɵɵelementStart(0, 'div');"));
    assert!(js.contains("i0.ɵɵtext(1, 'Hello World');"));
    assert!(js.contains("i0.ɵɵelementEnd();"));
}

#[test]
fn test_compile_nested_elements() {
    let template = "<div><span>Text</span></div>";
    let nodes = parse_template(template).expect("Failed to parse nested template");
    let mut pool = ConstantPool::new();

    let result = compile_component_template("NestedComponent", &nodes, &mut pool)
        .expect("Failed to compile nested template");

    assert_eq!(result.decls, 3);
    assert_eq!(result.vars, 0);

    let js = result.template_fn.to_js();
    let expected_js = "\
function NestedComponent_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'div')(1, 'span');
    i0.ɵɵtext(2, 'Text');
    i0.ɵɵelementEnd()();
  }
}";

    assert_eq!(js, expected_js);
}

#[test]
fn test_compile_multiple_roots() {
    let template = "<h1>Title</h1><p>Body</p>";
    let nodes = parse_template(template).expect("Failed to parse multiple roots");
    let mut pool = ConstantPool::new();

    let result = compile_component_template("MultiRootComponent", &nodes, &mut pool)
        .expect("Failed to compile multiple roots");

    assert_eq!(result.decls, 4);
    assert_eq!(result.vars, 0);

    let js = result.template_fn.to_js();
    let expected_js = "\
function MultiRootComponent_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'h1');
    i0.ɵɵtext(1, 'Title');
    i0.ɵɵelementEnd();
    i0.ɵɵelementStart(2, 'p');
    i0.ɵɵtext(3, 'Body');
    i0.ɵɵelementEnd();
  }
}";

    assert_eq!(js, expected_js);
}

#[test]
fn test_compile_empty_template() {
    let template = "";
    let nodes = parse_template(template).expect("Failed to parse empty template");
    let mut pool = ConstantPool::new();

    let result = compile_component_template("EmptyComponent", &nodes, &mut pool)
        .expect("Failed to compile empty template");

    assert_eq!(result.decls, 0);
    assert_eq!(result.vars, 0);

    let js = result.template_fn.to_js();
    assert_eq!(
        js,
        "function EmptyComponent_Template(rf: number, ctx: any): any {}"
    );
}

#[test]
fn test_compile_multiple_siblings() {
    let template = "<div><h1>Header</h1><p>Paragraph</p></div>";
    let nodes = parse_template(template).expect("Failed to parse sibling template");
    let mut pool = ConstantPool::new();

    let result = compile_component_template("SiblingComponent", &nodes, &mut pool)
        .expect("Failed to compile sibling template");

    assert_eq!(result.decls, 5);
    assert_eq!(result.vars, 0);

    let js = result.template_fn.to_js();
    let expected_js = "\
function SiblingComponent_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'div')(1, 'h1');
    i0.ɵɵtext(2, 'Header');
    i0.ɵɵelementEnd();
    i0.ɵɵelementStart(3, 'p');
    i0.ɵɵtext(4, 'Paragraph');
    i0.ɵɵelementEnd()();
  }
}";

    assert_eq!(js, expected_js);
}

#[test]
fn test_compile_app_component_full() {
    let template = r#"
        <app-greeting
          [count]="1"
          [userName]="'User'"
          [title]="'Hello'"
          [name]="'Signal'"
          [greetingText]="'Hi'"
          [id]="123"
          (clicked)="handleClick()"
          (valueChanged)="handleChange($event)"
          (submitted)="handleSubmit($event)"
          (onCancel)="handleCancel()"
          [(value)]="value"
          [(isChecked)]="isChecked"
          [(selectedId)]="selectedId"
        ></app-greeting>
    "#;

    let nodes = parse_template(template).expect("Failed to parse AppComponent template");
    let mut pool = ConstantPool::new();
    let result = compile_component_template("AppComponent", &nodes, &mut pool)
        .expect("Failed to compile AppComponent template");

    assert_eq!(result.decls, 1);
    assert_eq!(result.vars, 9);
    assert_eq!(result.consts.len(), 1);

    // Verify consts array
    let OutputExpr::LiteralArray(items) = &result.consts[0] else {
        panic!("Expected LiteralArray for consts[0]");
    };

    assert_eq!(items[0], OutputExpr::number(3.0)); // Marker 3
    let const_strings: Vec<String> = items[1..]
        .iter()
        .map(|it| match it {
            OutputExpr::Literal(ng_template_pipeline::output::LiteralValue::SingleQuoteString(
                s,
            ))
            | OutputExpr::Literal(ng_template_pipeline::output::LiteralValue::String(s)) => {
                s.clone()
            }
            _ => panic!("Expected string in const array, got: {:?}", it),
        })
        .collect();

    assert_eq!(
        const_strings,
        vec![
            "clicked",
            "valueChanged",
            "submitted",
            "onCancel",
            "valueChange",
            "isCheckedChange",
            "selectedIdChange",
            "count",
            "userName",
            "title",
            "name",
            "greetingText",
            "id",
            "value",
            "isChecked",
            "selectedId",
        ]
    );

    let js = result.template_fn.to_js();

    // Verify ɵɵelementStart with const index 0
    assert!(js.contains("i0.ɵɵelementStart(0, 'app-greeting', 0);"));

    // Verify chained ɵɵlistener
    assert!(js.contains("i0.ɵɵlistener('clicked', function AppComponent_Template_app_greeting_clicked_0_listener(): any {\n      return ctx.handleClick();\n    })('valueChanged', function AppComponent_Template_app_greeting_valueChanged_0_listener($event: any): any {\n      return ctx.handleChange($event);\n    })('submitted', function AppComponent_Template_app_greeting_submitted_0_listener($event: any): any {\n      return ctx.handleSubmit($event);\n    })('onCancel', function AppComponent_Template_app_greeting_onCancel_0_listener(): any {\n      return ctx.handleCancel();\n    });"));

    // Verify chained ɵɵtwoWayListener
    assert!(js.contains("i0.ɵɵtwoWayListener('valueChange', function AppComponent_Template_app_greeting_valueChange_0_listener($event: any): any {\n      i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);\n      return $event;\n    })('isCheckedChange', function AppComponent_Template_app_greeting_isCheckedChange_0_listener($event: any): any {\n      i0.ɵɵtwoWayBindingSet(ctx.isChecked, $event) || (ctx.isChecked = $event);\n      return $event;\n    })('selectedIdChange', function AppComponent_Template_app_greeting_selectedIdChange_0_listener($event: any): any {\n      i0.ɵɵtwoWayBindingSet(ctx.selectedId, $event) || (ctx.selectedId = $event);\n      return $event;\n    });"));

    // Verify chained ɵɵproperty
    assert!(js.contains("i0.ɵɵproperty('count', 1)('userName', 'User')('title', 'Hello')('name', 'Signal')('greetingText', 'Hi')('id', 123);"));

    // Verify chained ɵɵtwoWayProperty
    assert!(js.contains("i0.ɵɵtwoWayProperty('value', ctx.value)('isChecked', ctx.isChecked)('selectedId', ctx.selectedId);"));

    // Verify elementEnd
    assert!(js.contains("i0.ɵɵelementEnd();"));
}

#[test]
fn test_compile_greeting_component_full() {
    let template = "<div>Hello, {{name()}}! Count: {{count}}</div>";
    let nodes = parse_template(template).expect("Failed to parse GreetingComponent template");
    let mut pool = ConstantPool::new();
    let result = compile_component_template("GreetingComponent", &nodes, &mut pool)
        .expect("Failed to compile GreetingComponent template");

    assert_eq!(result.decls, 2);
    assert_eq!(result.vars, 2);
    assert!(result.consts.is_empty());

    let js = result.template_fn.to_js();

    let expected_js = "\
function GreetingComponent_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'div');
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate2('Hello, ', ctx.name(), '! Count: ', ctx.count);
  }
}";

    assert_eq!(js, expected_js);
}

#[test]
fn test_advance_generation() {
    let pool = ConstantPool::new();
    let mut job = ComponentCompilationJob::new("TestAdvance", pool);

    let xref0 = XrefId(1);
    let xref1 = XrefId(2);
    let xref3 = XrefId(3);

    job.root
        .create
        .push_back(CreateOp::element_start(xref0, "div", None));
    job.root
        .create
        .push_back(CreateOp::element_start(xref1, "span", None));
    job.root
        .create
        .push_back(CreateOp::element_start(XrefId(4), "p", None)); // slot 2
    job.root
        .create
        .push_back(CreateOp::element_start(xref3, "b", None)); // slot 3

    // Update ops targeting slot 0, slot 1, slot 3
    job.root
        .update
        .push_back(UpdateOp::property(xref0, "prop0", OutputExpr::number(0.0)));
    job.root
        .update
        .push_back(UpdateOp::property(xref1, "prop1", OutputExpr::number(1.0)));
    job.root
        .update
        .push_back(UpdateOp::property(xref3, "prop3", OutputExpr::number(3.0)));

    phase_allocate_slots(&mut job);
    assert_eq!(job.root.slots[&xref0], 0);
    assert_eq!(job.root.slots[&xref1], 1);
    assert_eq!(job.root.slots[&xref3], 3);

    phase_generate_advance(&mut job);

    let ops: Vec<UpdateOp> = job.root.update.iter().cloned().collect();
    // Expected order:
    // - Property slot 0 (no advance on slot 0)
    // - Advance delta 1 (slot 0 -> 1)
    // - Property slot 1
    // - Advance delta 2 (slot 1 -> 3)
    // - Property slot 3
    assert_eq!(ops.len(), 5);
    assert!(matches!(ops[0], UpdateOp::Property { .. }));
    assert!(matches!(ops[1], UpdateOp::Advance { delta: 1, .. }));
    assert!(matches!(ops[2], UpdateOp::Property { .. }));
    assert!(matches!(ops[3], UpdateOp::Advance { delta: 2, .. }));
    assert!(matches!(ops[4], UpdateOp::Property { .. }));
}

#[test]
fn test_two_way_binding_transformation() {
    let pool = ConstantPool::new();
    let mut job = ComponentCompilationJob::new("TestTwoWay", pool);
    let target = XrefId(1);

    // The handler ops of a two-way listener, as ingest builds them (upstream
    // `makeTwoWayListenerHandlerOps`), after `$event` and the target have been resolved.
    let event = OutputExpr::variable("$event");
    let target_expr = OutputExpr::read_prop(OutputExpr::variable("ctx"), "value");
    let mut handler_ops = OpArena::new();
    handler_ops.push_back(UpdateOp::Statement(OutputStmt::expression(
        OutputExpr::TwoWayBindingSet {
            target: Box::new(target_expr),
            value: Box::new(event.clone()),
        },
    )));
    handler_ops.push_back(UpdateOp::Statement(OutputStmt::return_expr(event)));
    job.root.create.push_back(CreateOp::two_way_listener(
        target,
        "valueChange",
        "",
        handler_ops,
        true,
    ));

    phase_transform_two_way_binding_set(&mut job);

    let op = job.root.create.iter().next().unwrap();
    let CreateOp::TwoWayListener { handler_ops, .. } = op else {
        panic!("Expected TwoWayListener");
    };

    let stmts: Vec<&OutputStmt> = handler_ops
        .iter()
        .map(|op| match op {
            UpdateOp::Statement(stmt) => stmt,
            other => panic!("Expected a statement, got {:?}", other),
        })
        .collect();
    assert_eq!(stmts.len(), 2);
    assert_eq!(
        stmts[0].to_js().trim(),
        "i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);"
    );
    assert_eq!(stmts[1].to_js().trim(), "return $event;");
}

#[test]
fn test_compile_basic_if() {
    let template = "<div>{{message}}@if (value()) { hello }</div>";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 3);
    assert_eq!(res.vars, 2);
    assert_eq!(res.embedded_views.len(), 1);

    let child_js = res.embedded_views[0].to_js();
    assert!(child_js.contains("function MyApp_Conditional_2_Template(rf: number, ctx: any): any"));
    assert!(child_js.contains("i0.ɵɵtext(0, ' hello ');"));

    let root_js = res.template_fn.to_js();
    assert!(root_js.contains("i0.ɵɵconditionalCreate(2, MyApp_Conditional_2_Template, 1, 0);"));
    assert!(root_js.contains("i0.ɵɵconditional(ctx.value() ? 2 : -1);"));
}

#[test]
fn test_compile_basic_if_else() {
    let template = "<div>{{message}}@if (value()) { hello } @else { goodbye }</div>";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 4);
    assert_eq!(res.vars, 2);
    assert_eq!(res.embedded_views.len(), 2);

    let root_js = res.template_fn.to_js();
    assert!(root_js.contains("i0.ɵɵconditionalCreate(2, MyApp_Conditional_2_Template, 1, 0)(3, MyApp_Conditional_3_Template, 1, 0);"));
    assert!(root_js.contains("i0.ɵɵconditional(ctx.value() ? 2 : 3);"));
}

#[test]
fn test_compile_basic_for() {
    let template = "<div>{{message}}@for (item of items; track item) { {{item.name}} }</div>";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 4);
    assert_eq!(res.vars, 1);
    assert_eq!(res.embedded_views.len(), 1);

    let child_js = res.embedded_views[0].to_js();
    assert!(child_js.contains("function MyApp_For_3_Template(rf: number, ctx: any): any"));
    assert!(child_js.contains("const item_r1: any = ctx.$implicit;"));
    assert!(child_js.contains("i0.ɵɵtextInterpolate1(' ', item_r1.name, ' ');"));

    let root_js = res.template_fn.to_js();
    assert!(root_js.contains("i0.ɵɵrepeaterCreate(2, MyApp_For_3_Template, 1, 1, null, null, i0.ɵɵrepeaterTrackByIdentity);"));
    assert!(root_js.contains("i0.ɵɵrepeater(ctx.items);"));
}

#[test]
fn test_compile_basic_switch() {
    let template = "<div>{{message}}@switch (value()) { @case (0) { case 0 } @case (1) { case 1 } @case (2) { case 2 } @default { default } }</div>";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 6);
    assert_eq!(res.vars, 2);
    assert_eq!(res.embedded_views.len(), 4);

    let root_js = res.template_fn.to_js();
    assert!(root_js.contains("i0.ɵɵconditionalCreate(2, MyApp_Case_2_Template, 1, 0)(3, MyApp_Case_3_Template, 1, 0)(4, MyApp_Case_4_Template, 1, 0)(5, MyApp_Case_5_Template, 1, 0);"));
    assert!(root_js.contains("let tmp_1_0;"));
    assert!(root_js.contains("i0.ɵɵconditional((tmp_1_0 = ctx.value()) === 0 ? 2 : tmp_1_0 === 1 ? 3 : tmp_1_0 === 2 ? 4 : 5);"));
}

#[test]
fn test_compile_pipes_and_pipe_invocation() {
    let template = "0:{{name | myPipe}}1:{{name | myPipe:1}}2:{{name | myPipe:1:2}}3:{{name | myPipe:1:2:3}}4:{{name | myPipe:1:2:3:4}}";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 6);
    assert_eq!(res.vars, 27);

    let js = res.template_fn.to_js();
    assert!(js.contains("i0.ɵɵtext(0);"));
    assert!(js.contains("i0.ɵɵpipe(1, 'myPipe');"));
    assert!(js.contains("i0.ɵɵpipe(2, 'myPipe');"));
    assert!(js.contains("i0.ɵɵpipe(3, 'myPipe');"));
    assert!(js.contains("i0.ɵɵpipe(4, 'myPipe');"));
    assert!(js.contains("i0.ɵɵpipe(5, 'myPipe');"));

    assert!(js.contains("i0.ɵɵpipeBind1(1, 5, ctx.name)"));
    assert!(js.contains("i0.ɵɵpipeBind2(2, 7, ctx.name, 1)"));
    assert!(js.contains("i0.ɵɵpipeBind3(3, 10, ctx.name, 1, 2)"));
    assert!(js.contains("i0.ɵɵpipeBind4(4, 14, ctx.name, 1, 2, 3)"));
    assert!(js.contains("i0.ɵɵpipeBindV(5, 19, i0.ɵɵpureFunction1(25, _c0, ctx.name))"));

    assert_eq!(pool.statements.len(), 1);
    let pool_js = pool.statements[0].to_js();
    assert!(pool_js.contains("const _c0 = (a0: any): any => [a0, 1, 2, 3, 4];"));
}

#[test]
fn test_compile_content_projection() {
    let template =
        "<h3><ng-content select=\"title\"></ng-content></h3><div><ng-content></ng-content></div>";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("TestCmp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 4);
    assert_eq!(res.vars, 0);

    let js = res.template_fn.to_js();
    assert!(js.contains("i0.ɵɵprojectionDef(_c0);"));
    assert!(js.contains("i0.ɵɵelementStart(0, 'h3');"));
    assert!(js.contains("i0.ɵɵprojection(1);"));
    assert!(js.contains("i0.ɵɵelementEnd();"));
    assert!(js.contains("i0.ɵɵelementStart(2, 'div');"));
    assert!(js.contains("i0.ɵɵprojection(3, 1);"));
    assert!(js.contains("i0.ɵɵelementEnd();"));

    assert_eq!(pool.statements.len(), 2);
    let c0_js = pool.statements[0].to_js();
    assert!(c0_js.contains("const _c0 = [[['title']], '*'];"));
    let c1_js = pool.statements[1].to_js();
    assert!(c1_js.contains("const _c1 = ['title', '*'];"));

    assert_eq!(
        res.ng_content_selectors.map(|e| e.to_js()),
        Some("_c1".into())
    );
    assert_eq!(
        res.ng_content_selectors_raw,
        Some(vec!["title".into(), "*".into()])
    );
}

#[test]
fn test_compile_styling() {
    let template = "<div [style]=\"myStyleExp\" [class]=\"myClassExp\"></div>";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyComponent", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 1);
    assert_eq!(res.vars, 4);

    let js = res.template_fn.to_js();
    assert!(js.contains("i0.ɵɵelement(0, 'div');"));
    assert!(js.contains("i0.ɵɵstyleMap(ctx.myStyleExp);"));
    assert!(js.contains("i0.ɵɵclassMap(ctx.myClassExp);"));
}

#[test]
fn test_compile_defer_basic() {
    let template =
        "<div>{{message}} @defer {Deferred content} <p>Content after defer block</p></div>";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 7);
    assert_eq!(res.vars, 1);
    assert_eq!(res.embedded_views.len(), 1);

    let js = res.template_fn.to_js();
    assert!(js.contains("i0.ɵɵdomTemplate(2, MyApp_Defer_2_Template, 1, 0);"));
    assert!(js.contains("i0.ɵɵdefer(3, 2);"));
    assert!(js.contains("i0.ɵɵdeferOnIdle();"));
    assert!(js.contains("i0.ɵɵelementStart(5, 'p');"));

    let child_js = res.embedded_views[0].to_js();
    assert!(child_js.contains("function MyApp_Defer_2_Template(rf: number, ctx: any): any {"));
    assert!(child_js.contains("i0.ɵɵtext(0, 'Deferred content');"));
}

#[test]
fn test_compile_defer_secondary_blocks() {
    let template = r#"<div>
      {{message}}
      @defer {
        <button></button>
      } @loading {
        {{loadingMessage}}
      } @placeholder {
        <img src="loading.gif">
      } @error {
        Calendar failed to load <i>sad</i>
      }
    </div>"#;
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert_eq!(res.decls, 8);
    assert_eq!(res.vars, 1);
    assert_eq!(res.embedded_views.len(), 4);

    let js = res.template_fn.to_js();
    assert!(js.contains("i0.ɵɵdomTemplate(2, MyApp_Defer_2_Template, 1, 0)(3, MyApp_DeferLoading_3_Template, 1, 1)(4, MyApp_DeferPlaceholder_4_Template, 1, 0)(5, MyApp_DeferError_5_Template, 3, 0);"));
    assert!(js.contains("i0.ɵɵdefer(6, 2, null, 3, 4, 5);"));
    assert!(js.contains("i0.ɵɵdeferOnIdle();"));

    let loading_fn = res
        .embedded_views
        .iter()
        .map(|v| v.to_js())
        .find(|s| s.contains("MyApp_DeferLoading_3_Template"))
        .unwrap();
    assert!(loading_fn.contains("const ctx_r0: any = i0.ɵɵnextContext();"));
    assert!(loading_fn.contains("ctx_r0.loadingMessage"));

    let placeholder_fn = res
        .embedded_views
        .iter()
        .map(|v| v.to_js())
        .find(|s| s.contains("MyApp_DeferPlaceholder_4_Template"))
        .unwrap();
    assert!(placeholder_fn.contains("i0.ɵɵelement(0, 'img', 0);"));
}

#[test]
fn test_compile_defer_unresolved_triggers_no_placeholder() {
    let template = "@defer (on viewport; on hover; on interaction; prefetch on viewport; prefetch on hover; prefetch on interaction) {hello}";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    let js = res.template_fn.to_js();
    assert!(js.contains("i0.ɵɵdeferOnViewport(null);"), "js:\n{js}");
    assert!(js.contains("i0.ɵɵdeferOnHover(null);"), "js:\n{js}");
    assert!(js.contains("i0.ɵɵdeferOnInteraction(null);"), "js:\n{js}");
    assert!(
        js.contains("i0.ɵɵdeferPrefetchOnViewport(null);"),
        "js:\n{js}"
    );
    assert!(js.contains("i0.ɵɵdeferPrefetchOnHover(null);"), "js:\n{js}");
    assert!(
        js.contains("i0.ɵɵdeferPrefetchOnInteraction(null);"),
        "js:\n{js}"
    );
}

#[test]
fn test_compile_defer_unresolved_triggers_invalid_placeholder() {
    for template in [
        "@defer (on viewport) {hello} @placeholder {}",
        "@defer (on viewport) {hello} @placeholder {placeholder}",
    ] {
        let nodes = parse_template(template).unwrap();
        let mut pool = ConstantPool::new();
        let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

        let js = res.template_fn.to_js();
        assert!(
            js.contains("i0.ɵɵdeferOnViewport(null);"),
            "template `{template}` produced:\n{js}"
        );
    }
}

#[test]
fn test_compile_defer_unresolved_triggers_missing_and_cross_view_refs() {
    for template in [
        "@defer (on viewport(does_not_exist)) {Hello}",
        "@defer (on viewport(trigger)) {Hello} <ng-template><button #trigger></button></ng-template>",
    ] {
        let nodes = parse_template(template).unwrap();
        let mut pool = ConstantPool::new();
        let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

        let js = res.template_fn.to_js();
        assert!(
            js.contains("i0.ɵɵdeferOnViewport(null);"),
            "template `{template}` produced:\n{js}"
        );
    }
}

#[test]
fn test_compile_defer_viewport_options_with_unresolved_and_same_view_targets() {
    // Unresolved target with options must pass `(null, null, options)`.
    let unresolved = "@defer (on viewport({rootMargin: '10px'})) {hello}";
    let nodes = parse_template(unresolved).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();
    let js = res.template_fn.to_js();
    assert!(
        js.contains("i0.ɵɵdeferOnViewport(null, null, {rootMargin: '10px'});"),
        "js:\n{js}"
    );

    // Same-view target (`walk_step == 0`) with options must pass `(slot, null, options)` matching upstream.
    let same_view =
        "@defer (on viewport({trigger: target, rootMargin: '10px'})) {hello} <div #target></div>";
    let nodes = parse_template(same_view).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();
    let js = res.template_fn.to_js();
    assert!(
        js.contains("i0.ɵɵdeferOnViewport(3, null, {rootMargin: '10px'});"),
        "js:\n{js}"
    );
}

#[test]
fn test_compile_defer_hydrate_triggers_do_not_emit_target_args() {
    // Even when main view contains an element, hydrate triggers must never emit target/step args.
    let template = "@defer (on viewport; hydrate on viewport; hydrate on hover; hydrate on interaction) {<div>hello</div>}";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    let js = res.template_fn.to_js();
    assert!(js.contains("i0.ɵɵdeferOnViewport(null);"), "js:\n{js}");
    assert!(js.contains("i0.ɵɵdeferHydrateOnViewport();"), "js:\n{js}");
    assert!(js.contains("i0.ɵɵdeferHydrateOnHover();"), "js:\n{js}");
    assert!(
        js.contains("i0.ɵɵdeferHydrateOnInteraction();"),
        "js:\n{js}"
    );

    // Hydrate viewport with options emits only `(options)`, even when main view has an element.
    let with_opts = "@defer (hydrate on viewport({rootMargin: '10px'})) {<div>hello</div>}";
    let nodes = parse_template(with_opts).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();
    let js = res.template_fn.to_js();
    assert!(
        js.contains("i0.ɵɵdeferHydrateOnViewport({rootMargin: '10px'});"),
        "js:\n{js}"
    );
}

#[test]
fn test_compile_animate_custom_name_preserves_callback_and_listener_names() {
    let template = r#"<div [animate.exit]="'slide-out'" (animate.exit)="onExit($event)"></div>"#;
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    let js = res.template_fn.to_js();
    assert!(
        js.contains("function MyApp_Template_animateexit_cb()"),
        "expected animateexit callback name in:\n{js}"
    );
    assert!(
        js.contains("function MyApp_Template_div_animateexit_0_listener("),
        "expected animateexit listener name in:\n{js}"
    );
}

#[test]
fn test_regex_constant_uses_const_even_under_closure_mode() {
    let template = "{{ /foo/i.test(val) }}";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::with_closure_compiler(true);
    compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    let stmts: String = pool
        .statements
        .iter()
        .map(|s| s.to_js_single_quotes())
        .collect();
    assert!(
        stmts.contains("const _c0 = /foo/i;"),
        "expected `const _c0 = /foo/i;` under closure mode, got:\n{stmts}"
    );
}

#[test]
fn test_for_track_dedups_temporaries_and_parenthesized_expressions() {
    // Fix 2: identical safe-read track expressions under legacy optional chaining deduplicate
    // once ReadTemporary/AssignTemporary are lowered before pool deduplication.
    let template = "\
        @for (item of items; track getKey(item)?.id) { <div>{{item}}</div> }\
        @for (item of other; track getKey(item)?.id) { <span>{{item}}</span> }";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = ng_template_pipeline::compile_component_template_full(
        "MyApp",
        &nodes,
        &mut pool,
        "Template",
        true,
        true,
    )
    .unwrap();

    let track_stmts: Vec<String> = pool
        .statements
        .iter()
        .map(|s| s.to_js_single_quotes())
        .filter(|s| s.contains("_forTrack"))
        .collect();
    assert_eq!(
        track_stmts.len(),
        1,
        "expected single deduplicated _forTrack0, got:\n{:?}",
        track_stmts
    );
    assert!(
        track_stmts[0].contains("(tmp_0_0 = this.getKey($item)) == null ? null : tmp_0_0.id"),
        "expected parenthesized temporary assignment in:\n{}",
        track_stmts[0]
    );
    let js = res.template_fn.to_js();
    assert_eq!(
        js.matches("_forTrack0").count(),
        2,
        "expected both repeaters to reference _forTrack0:\n{js}"
    );

    // Fix 6: `(item.id + 1)` vs `item.id + 1` deduplicate after stripping non-required parens.
    let template2 = "\
        @for (item of items; track (item.id + 1)) { <div>{{item}}</div> }\
        @for (item of other; track item.id + 1) { <span>{{item}}</span> }";
    let nodes2 = parse_template(template2).unwrap();
    let mut pool2 = ConstantPool::new();
    let res2 = compile_component_template("MyApp", &nodes2, &mut pool2).unwrap();
    let track_stmts2: Vec<String> = pool2
        .statements
        .iter()
        .map(|s| s.to_js_single_quotes())
        .filter(|s| s.contains("_forTrack"))
        .collect();
    assert_eq!(
        track_stmts2.len(),
        1,
        "expected single deduplicated _forTrack0, got:\n{:?}",
        track_stmts2
    );
    assert_eq!(res2.template_fn.to_js().matches("_forTrack0").count(), 2);
}

#[test]
fn test_view_naming_does_not_leak_parent_collision_suffix() {
    let mut pool = ConstantPool::new();

    // First TestComponent claims TestComponent_Template and TestComponent_div_0_Template.
    let nodes1 = parse_template("<div *ngIf=\"a\">1</div>").unwrap();
    let res1 = compile_component_template("TestComponent", &nodes1, &mut pool).unwrap();
    let js1 = res1.template_fn.to_js();
    let views1: String = res1.embedded_views.iter().map(|v| v.to_js()).collect();
    assert!(js1.contains("function TestComponent_Template("), "{js1}");
    assert!(
        views1.contains("function TestComponent_div_0_Template("),
        "{views1}"
    );

    // Second TestComponent gets TestComponent_Template1, while its distinct child view gets
    // TestComponent_span_0_Template (NO `Template1` prefix leak!).
    let nodes2 = parse_template("<span *ngIf=\"b\">2</span>").unwrap();
    let res2 = compile_component_template("TestComponent", &nodes2, &mut pool).unwrap();
    let js2 = res2.template_fn.to_js();
    let views2: String = res2.embedded_views.iter().map(|v| v.to_js()).collect();
    assert!(js2.contains("function TestComponent_Template1("), "{js2}");
    assert!(
        views2.contains("function TestComponent_span_0_Template("),
        "expected TestComponent_span_0_Template without Template1 leak:\n{views2}"
    );
    assert!(
        !views2.contains("TestComponent_Template1_span"),
        "parent suffix leaked into child view name:\n{views2}"
    );

    // Third TestComponent collides on both root and div_0, so div_0 gets `1`, while its nested
    // child gets TestComponent_div_0_p_0_Template without leaking `Template1`.
    let nodes3 = parse_template("<div *ngIf=\"a\"><p *ngIf=\"b\">3</p></div>").unwrap();
    let res3 = compile_component_template("TestComponent", &nodes3, &mut pool).unwrap();
    let views3: String = res3.embedded_views.iter().map(|v| v.to_js()).collect();
    assert!(
        views3.contains("function TestComponent_div_0_Template1("),
        "{views3}"
    );
    assert!(
        views3.contains("function TestComponent_div_0_p_1_Template("),
        "grandchild leaked parent collision suffix:\n{views3}"
    );
}

#[test]
fn test_defer_loading_minimum_only_emits_null_second_element() {
    let template = "@defer { <div>main</div> } @loading (minimum 250ms) { <span>loading</span> }";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    assert!(
        res.consts.iter().any(|c| c.to_js() == "[250, null]"),
        "expected `[250, null]` in consts, got: {:?}",
        res.consts.iter().map(|c| c.to_js()).collect::<Vec<_>>()
    );
}

#[test]
fn test_cloned_arrow_function_ops_stay_synced_without_unnamed_variable_panic() {
    // Under legacy optional chaining, an arrow function used as the receiver of a safe read is
    // cloned into both the null-check guard and the read branch. Both clones must keep their
    // ops synced across optimization/naming phases so reification does not panic.
    let template = "@if (cond) { {{ (() => foo)?.toString() }} }";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = ng_template_pipeline::compile_component_template_full(
        "MyApp",
        &nodes,
        &mut pool,
        "Template",
        true,
        true,
    )
    .expect("cloned IrArrowFunction should compile without panicking");

    let all_views: String = res.embedded_views.iter().map(|v| v.to_js()).collect();
    assert!(
        all_views.contains("ɵɵarrowFunction("),
        "expected reified arrow function in:\n{all_views}"
    );
}

#[test]
fn test_conditional_branch_create_chaining_caps_at_256() {
    let mut template = String::from("@switch (val) {");
    for i in 0..260 {
        template.push_str(&format!("@case ({i}) {{ <span>{i}</span> }}"));
    }
    template.push('}');
    let nodes = parse_template(&template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    let js = res.template_fn.to_js();
    assert_eq!(
        js.matches("i0.ɵɵconditionalCreate(").count(),
        1,
        "expected 1 conditionalCreate call"
    );
    assert_eq!(
        js.matches("i0.ɵɵconditionalBranchCreate(").count(),
        1,
        "expected 2nd chain starting with ɵɵconditionalBranchCreate after 256 limit"
    );

    // Sibling @if blocks without @else must NOT chain two ɵɵconditionalCreate calls together.
    let two_ifs = "@if (a) { <div>1</div> } @if (b) { <span>2</span> }";
    let nodes_ifs = parse_template(two_ifs).unwrap();
    let mut pool_ifs = ConstantPool::new();
    let res_ifs = compile_component_template("MyApp", &nodes_ifs, &mut pool_ifs).unwrap();
    let js_ifs = res_ifs.template_fn.to_js();
    assert_eq!(
        js_ifs.matches("i0.ɵɵconditionalCreate(").count(),
        2,
        "two sibling @if blocks should emit two separate ɵɵconditionalCreate statements:\n{js_ifs}"
    );
}

#[test]
fn test_incremental_hydration_runtime_emitted_in_each_view_with_hydrating_defer() {
    let template = "\
        @defer (hydrate on idle) { \
            @defer (hydrate on interaction) { <span>inner1</span> } \
            @defer (hydrate on hover) { <span>inner2</span> } \
        }";
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();

    let root_js = res.template_fn.to_js();
    assert_eq!(
        root_js
            .matches("i0.ɵɵenableIncrementalHydrationRuntime();")
            .count(),
        1,
        "expected enableIncrementalHydrationRuntime once in root view:\n{root_js}"
    );

    let outer_defer_view = res
        .embedded_views
        .iter()
        .map(|v| v.to_js())
        .find(|js| js.contains("MyApp_Defer_0_Template"))
        .expect("expected outer defer view");
    assert_eq!(
        outer_defer_view
            .matches("i0.ɵɵenableIncrementalHydrationRuntime();")
            .count(),
        1,
        "expected enableIncrementalHydrationRuntime once in nested defer view:\n{outer_defer_view}"
    );
}

#[test]
fn test_animate_listeners_only_emit_event_param_when_used() {
    // Template animation listeners: no $event vs uses $event.
    let template = r#"<div (animate.enter)="onEnter()" (animate.leave)="onLeave($event)"></div>"#;
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();
    let js = res.template_fn.to_js();
    assert!(
        js.contains("function MyApp_Template_div_animateenter_0_listener(): any"),
        "expected no $event param when unused:\n{js}"
    );
    assert!(
        js.contains("function MyApp_Template_div_animateleave_0_listener($event: any): any"),
        "expected $event param when used:\n{js}"
    );

    // Host animation listeners: no $event vs uses $event.
    let file = ng_template_parser::parse_util::ParseSourceFile::new("", "test.ts");
    let loc = ng_template_parser::parse_util::ParseLocation::new(file, 0, 0, 0);
    let span = ng_template_parser::parse_util::ParseSourceSpan::new(loc.clone(), loc);
    let meta = ng_template_pipeline::ingest_host::R3HostMetadata {
        attributes: vec![],
        listeners: vec![
            ("animate.enter".to_string(), "onEnter()".to_string()),
            ("animate.leave".to_string(), "onLeave($event)".to_string()),
        ],
        properties: vec![],
    };
    let mut host_pool = ConstantPool::new();
    let host_res = ng_template_pipeline::compile_host_bindings(
        &meta,
        &span,
        "my-dir",
        "MyDir",
        &mut host_pool,
        false,
    )
    .unwrap();
    let host_js = host_res.host_bindings_fn.unwrap().to_js();
    assert!(
        host_js.contains("function MyDir_animateenter_HostBindingHandler(): any"),
        "expected no $event param in host animate.enter listener:\n{host_js}"
    );
    assert!(
        host_js.contains("function MyDir_animateleave_HostBindingHandler($event: any): any"),
        "expected $event param in host animate.leave listener:\n{host_js}"
    );
}

#[test]
fn test_i18n_icu_orders_array_index_placeholder_before_var_plural() {
    // An ICU plural whose placeholder map contains a canonical array index key ("0") alongside
    // "VAR_PLURAL" must ingest "0" before "VAR_PLURAL", matching JS
    // `Object.entries({...icu.vars, ...icu.placeholders})`.
    let template = r#"<div i18n>{count, plural, =0 {none} other {{{val // i18n(ph="0")}} items}}</div>"#;
    let nodes = parse_template(template).unwrap();
    let mut pool = ConstantPool::new();
    let res = compile_component_template("MyApp", &nodes, &mut pool).unwrap();
    let js = res.template_fn.to_js();
    assert!(
        js.contains("i0.ɵɵi18nExp(ctx.val)(ctx.count);"),
        "expected array-index placeholder (ctx.val) before VAR_PLURAL (ctx.count) in:\n{js}"
    );
}
