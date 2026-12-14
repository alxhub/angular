use ng_template_pipeline::output::{ConstantPool, OutputExpr};

#[test]
fn test_constant_pool_add_and_dedup() {
    let mut pool = ConstantPool::new();

    let c1 = OutputExpr::array(vec![OutputExpr::string("a"), OutputExpr::number(1.0)]);
    let c2 = OutputExpr::array(vec![OutputExpr::string("a"), OutputExpr::number(1.0)]);
    let c3 = OutputExpr::string("different");

    let idx1 = pool.add_const(c1.clone());
    let idx2 = pool.add_const(c2);
    let idx3 = pool.add_const(c3);

    assert_eq!(idx1, 0);
    assert_eq!(idx2, 0); // deduplicated
    assert_eq!(idx3, 1);
    assert_eq!(pool.len(), 2);
    assert_eq!(pool.get_const(0), Some(&c1));
}

#[test]
fn test_constant_pool_unique_names() {
    let mut pool = ConstantPool::new();

    assert_eq!(pool.unique_name("_c"), "_c0");
    assert_eq!(pool.unique_name("_c"), "_c1");
    assert_eq!(pool.unique_name("_c"), "_c2");

    assert_eq!(pool.unique_name("fn"), "fn0");
    assert_eq!(pool.unique_name("fn"), "fn1");
}

#[test]
fn test_constant_pool_shared_constants() {
    let mut pool = ConstantPool::new();

    let arr = OutputExpr::array(vec![OutputExpr::string("header")]);
    let ref1 = pool.get_shared_constant("hdr", arr.clone());
    let ref2 = pool.get_shared_constant("hdr", arr);

    // Both should refer to the same variable name
    assert_eq!(ref1, OutputExpr::ReadVar("_c0".to_string()));
    assert_eq!(ref2, OutputExpr::ReadVar("_c0".to_string()));
    assert_eq!(pool.statements.len(), 1);
    assert_eq!(pool.statements[0].to_js(), "var _c0 = [\"header\"];\n");
}

#[test]
fn test_constant_pool_literal_lifting() {
    use ng_template_pipeline::output::ConstLiteral;
    let mut pool = ConstantPool::new();

    // Literals other than long strings stay inline, even when sharing is forced.
    let short_str = OutputExpr::string("short");
    let result = pool.get_const_literal(short_str.clone(), true);
    assert_eq!(result, ConstLiteral::Inline(short_str));
    assert!(pool.statements.is_empty());

    // A non-forced literal is not shared on first use...
    let arr = OutputExpr::array(vec![OutputExpr::number(1.0), OutputExpr::number(2.0)]);
    let first = pool.get_const_literal(arr.clone(), false);
    assert!(pool.statements.is_empty());
    assert_eq!(pool.resolve_const_literal(&first), arr);

    // ...but its second request shares it, and the first use now refers to the constant.
    let second = pool.get_const_literal(arr.clone(), false);
    assert_eq!(pool.statements.len(), 1);
    assert_eq!(
        pool.resolve_const_literal(&first),
        OutputExpr::ReadVar("_c0".to_string())
    );
    assert_eq!(
        pool.resolve_const_literal(&second),
        OutputExpr::ReadVar("_c0".to_string())
    );

    // Forced sharing declares the constant on first use.
    let long = OutputExpr::string("x".repeat(50));
    let forced = pool.get_const_literal(long, true);
    assert_eq!(
        pool.resolve_const_literal(&forced),
        OutputExpr::ReadVar("_c1".to_string())
    );
    assert_eq!(pool.statements.len(), 2);
}
