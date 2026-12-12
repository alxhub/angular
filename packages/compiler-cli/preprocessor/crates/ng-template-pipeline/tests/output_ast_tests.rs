use ng_template_pipeline::output::{
    BinaryOperator, FnParam, OutputExpr, OutputStmt, UnaryOperator,
};

#[test]
fn test_literal_values_serialization() {
    assert_eq!(OutputExpr::null().to_js(), "null");
    assert_eq!(OutputExpr::undefined().to_js(), "undefined");
    assert_eq!(OutputExpr::bool(true).to_js(), "true");
    assert_eq!(OutputExpr::bool(false).to_js(), "false");
    assert_eq!(OutputExpr::number(0.0).to_js(), "0");
    assert_eq!(OutputExpr::number(42.0).to_js(), "42");
    assert_eq!(OutputExpr::number(3.5).to_js(), "3.5");
    assert_eq!(OutputExpr::string("hello world").to_js(), "\"hello world\"");
    assert_eq!(
        OutputExpr::string("with \"quotes\" and \n newline").to_js(),
        "\"with \\\"quotes\\\" and \\n newline\""
    );
}

#[test]
fn test_literal_array_and_map() {
    let arr = OutputExpr::array(vec![
        OutputExpr::number(1.0),
        OutputExpr::string("foo"),
        OutputExpr::bool(true),
    ]);
    assert_eq!(arr.to_js(), "[1, \"foo\", true]");

    let map = OutputExpr::map(vec![
        ("validId", OutputExpr::number(1.0)),
        ("invalid-key", OutputExpr::string("bar")),
    ]);
    assert_eq!(map.to_js(), "{validId: 1, \"invalid-key\": \"bar\"}");
}

#[test]
fn test_binary_operators_and_precedence() {
    // Bitwise AND: rf & 1
    let rf_and_1 = OutputExpr::binary(
        BinaryOperator::BitwiseAnd,
        OutputExpr::variable("rf"),
        OutputExpr::number(1.0),
    );
    assert_eq!(rf_and_1.to_js(), "rf & 1");

    // Parentheses when nested under higher precedence operator: (rf & 1) === 0
    let cmp = OutputExpr::binary(BinaryOperator::Identical, rf_and_1, OutputExpr::number(0.0));
    assert_eq!(cmp.to_js(), "(rf & 1) === 0");

    // Arithmetic precedence: a + b * c
    let mul = OutputExpr::binary(
        BinaryOperator::Multiply,
        OutputExpr::variable("b"),
        OutputExpr::variable("c"),
    );
    let add = OutputExpr::binary(BinaryOperator::Plus, OutputExpr::variable("a"), mul);
    assert_eq!(add.to_js(), "a + b * c");

    // Explicit parentheses: (a + b) * c
    let add_first = OutputExpr::binary(
        BinaryOperator::Plus,
        OutputExpr::variable("a"),
        OutputExpr::variable("b"),
    );
    let mul_add = OutputExpr::binary(
        BinaryOperator::Multiply,
        add_first,
        OutputExpr::variable("c"),
    );
    assert_eq!(mul_add.to_js(), "(a + b) * c");
}

#[test]
fn test_invoke_function_and_external_expr() {
    let ext = OutputExpr::external(Some("i0"), "ɵɵelementStart");
    assert_eq!(ext.to_js(), "i0.ɵɵelementStart");

    let call = OutputExpr::call(
        ext,
        vec![OutputExpr::number(0.0), OutputExpr::string("div")],
    );
    assert_eq!(call.to_js(), "i0.ɵɵelementStart(0, \"div\")");

    let ext_unqualified = OutputExpr::external(None::<&str>, "ɵɵelementEnd");
    assert_eq!(ext_unqualified.to_js(), "ɵɵelementEnd");
    assert_eq!(
        OutputExpr::call(ext_unqualified, vec![]).to_js(),
        "ɵɵelementEnd()"
    );
}

#[test]
fn test_wrapped_node_expr() {
    let raw = OutputExpr::wrapped("window.__customGlobal()");
    assert_eq!(raw.to_js(), "window.__customGlobal()");
}

#[test]
fn test_statements() {
    // Expression statement
    let expr_stmt = OutputStmt::expression(OutputExpr::call(
        OutputExpr::external(Some("i0"), "ɵɵelementEnd"),
        vec![],
    ));
    assert_eq!(expr_stmt.to_js(), "i0.ɵɵelementEnd();\n");

    // Declare variable
    let decl = OutputStmt::declare_var("x", Some(OutputExpr::number(10.0)));
    assert_eq!(decl.to_js(), "var x = 10;\n");

    let decl_empty = OutputStmt::declare_var("y", None);
    assert_eq!(decl_empty.to_js(), "var y;\n");

    // Return statement
    let ret = OutputStmt::return_expr(OutputExpr::variable("ctx"));
    assert_eq!(ret.to_js(), "return ctx;\n");

    let ret_void = OutputStmt::return_stmt(None);
    assert_eq!(ret_void.to_js(), "return;\n");

    // If statement with else
    let if_else = OutputStmt::if_stmt(
        OutputExpr::binary(
            BinaryOperator::BitwiseAnd,
            OutputExpr::variable("rf"),
            OutputExpr::number(1.0),
        ),
        vec![OutputStmt::expression(OutputExpr::call(
            OutputExpr::external(Some("i0"), "ɵɵelementStart"),
            vec![OutputExpr::number(0.0), OutputExpr::string("div")],
        ))],
        vec![OutputStmt::expression(OutputExpr::call(
            OutputExpr::external(Some("i0"), "ɵɵadvance"),
            vec![OutputExpr::number(1.0)],
        ))],
    );

    let expected = "\
if (rf & 1) {
  i0.ɵɵelementStart(0, \"div\");
} else {
  i0.ɵɵadvance(1);
}
";
    assert_eq!(if_else.to_js(), expected);
}

#[test]
fn test_full_template_function_emission() {
    // Mirrors:
    // function AppComponent_Template(rf, ctx) {
    //   if (rf & 1) {
    //     ɵɵelementStart(0, "div");
    //     ɵɵtext(1, "Hello");
    //     ɵɵelementEnd();
    //   }
    // }
    let fn_expr = OutputExpr::fn_expr(
        Some("AppComponent_Template".to_string()),
        vec![FnParam::new("rf"), FnParam::new("ctx")],
        vec![OutputStmt::if_then(
            OutputExpr::binary(
                BinaryOperator::BitwiseAnd,
                OutputExpr::variable("rf"),
                OutputExpr::number(1.0),
            ),
            vec![
                OutputStmt::expression(OutputExpr::call(
                    OutputExpr::external(None::<&str>, "ɵɵelementStart"),
                    vec![OutputExpr::number(0.0), OutputExpr::string("div")],
                )),
                OutputStmt::expression(OutputExpr::call(
                    OutputExpr::external(None::<&str>, "ɵɵtext"),
                    vec![OutputExpr::number(1.0), OutputExpr::string("Hello")],
                )),
                OutputStmt::expression(OutputExpr::call(
                    OutputExpr::external(None::<&str>, "ɵɵelementEnd"),
                    vec![],
                )),
            ],
        )],
    );

    let expected = "\
function AppComponent_Template(rf, ctx) {
  if (rf & 1) {
    ɵɵelementStart(0, \"div\");
    ɵɵtext(1, \"Hello\");
    ɵɵelementEnd();
  }
}";

    assert_eq!(fn_expr.to_js(), expected);
}

#[test]
fn test_read_prop_and_read_key() {
    let rec = OutputExpr::variable("ctx");
    let prop = OutputExpr::read_prop(rec.clone(), "name");
    assert_eq!(prop.to_js(), "ctx.name");

    let safe_prop = OutputExpr::safe_read_prop(rec.clone(), "name");
    assert_eq!(safe_prop.to_js(), "ctx?.name");

    let key = OutputExpr::read_key(rec.clone(), OutputExpr::number(0.0));
    assert_eq!(key.to_js(), "ctx[0]");

    let safe_key = OutputExpr::safe_read_key(rec.clone(), OutputExpr::number(0.0));
    assert_eq!(safe_key.to_js(), "ctx?.[0]");

    // Chaining
    let chained = OutputExpr::read_prop(OutputExpr::safe_read_prop(rec, "user"), "name");
    assert_eq!(chained.to_js(), "ctx?.user.name");
}

#[test]
fn test_unary_operators() {
    let minus = OutputExpr::unary(UnaryOperator::Minus, OutputExpr::number(5.0));
    assert_eq!(minus.to_js(), "-5");

    let not = OutputExpr::unary(UnaryOperator::Not, OutputExpr::variable("flag"));
    assert_eq!(not.to_js(), "!flag");

    let plus = OutputExpr::unary(UnaryOperator::Plus, OutputExpr::variable("val"));
    assert_eq!(plus.to_js(), "+val");
}

#[test]
fn test_parenthesized_and_safe_access() {
    let inner = OutputExpr::binary(
        BinaryOperator::Plus,
        OutputExpr::variable("a"),
        OutputExpr::variable("b"),
    );
    let paren = OutputExpr::parenthesized(inner);
    assert_eq!(paren.to_js(), "(a + b)");

    // Safe function call
    let safe_fn = OutputExpr::safe_call(
        OutputExpr::variable("callback"),
        vec![OutputExpr::number(1.0)],
    );
    assert_eq!(safe_fn.to_js(), "callback?.(1)");
}
