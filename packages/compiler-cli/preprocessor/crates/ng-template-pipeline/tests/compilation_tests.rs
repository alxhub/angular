use ng_template_pipeline::compilation::{
    CompilationJob, ComponentCompilationJob, ViewCompilationUnit,
};
use ng_template_pipeline::ir::{CreateOp, OpKind, UpdateOp, XrefId};
use ng_template_pipeline::output::{ConstantPool, OutputExpr, OutputStmt};

#[test]
fn test_view_compilation_unit_defaults() {
    let mut unit = ViewCompilationUnit::new(
        XrefId(0),
        None,
        ng_template_pipeline::compilation::ViewKind::Root,
    );
    assert_eq!(unit.xref, XrefId(0));
    assert_eq!(unit.parent, None);
    assert_eq!(unit.decls, 0);
    assert_eq!(unit.vars, 0);
    assert_eq!(unit.fn_name, None);
    assert!(unit.create.is_empty());
    assert!(unit.update.is_empty());

    // Push create ops
    let start_op = CreateOp::element_start(XrefId(1), "div", Some(0));
    assert_eq!(start_op.kind(), OpKind::ElementStart);
    assert_eq!(start_op.xref(), Some(XrefId(1)));

    let text_op = CreateOp::text(XrefId(2), "Welcome");
    assert_eq!(text_op.kind(), OpKind::Text);

    let end_op = CreateOp::element_end(XrefId(1));
    assert_eq!(end_op.kind(), OpKind::ElementEnd);

    unit.create.push_back(start_op);
    unit.create.push_back(text_op);
    unit.create.push_back(end_op);
    assert_eq!(unit.create.len(), 3);

    // Push update op
    let advance_op = UpdateOp::advance(1);
    assert_eq!(advance_op.kind(), OpKind::Advance);
    unit.update.push_back(advance_op);
    assert_eq!(unit.update.len(), 1);
}

#[test]
fn test_component_compilation_job() {
    let pool = ConstantPool::new();
    let mut job = ComponentCompilationJob::new("AppComponent", pool);

    assert_eq!(job.component_name, "AppComponent");
    assert_eq!(job.fn_suffix, "Template");
    assert_eq!(job.root.xref, XrefId(0));
    assert_eq!(job.views.len(), 0);

    // Allocate embedded view
    let child_xref = job.allocate_view(
        Some(job.root.xref),
        ng_template_pipeline::compilation::ViewKind::Conditional,
    );
    assert_eq!(child_xref, XrefId(1));
    assert_eq!(job.views.len(), 1);

    let child_view = job.get_view(child_xref).expect("child view should exist");
    assert_eq!(child_view.parent, Some(XrefId(0)));

    // Mutable view access
    let child_view_mut = job.get_view_mut(child_xref).unwrap();
    child_view_mut.fn_name = Some("AppComponent_Template_Child_0".to_string());
    assert_eq!(
        job.get_view(child_xref).unwrap().fn_name.as_deref(),
        Some("AppComponent_Template_Child_0")
    );

    // Add constants to job
    let c1 = OutputExpr::array(vec![OutputExpr::string("a")]);
    let c2 = OutputExpr::array(vec![OutputExpr::string("a")]);
    let idx1 = job.add_const(c1);
    let idx2 = job.add_const(c2);
    assert_eq!(idx1, 0);
    assert_eq!(idx2, 0); // deduplicated
    assert_eq!(job.consts.len(), 1);

    // Count units
    let units_count = job.units().count();
    assert_eq!(units_count, 2); // root + 1 child
}

#[test]
fn test_compilation_job_deref_and_ops() {
    let pool = ConstantPool::new();
    let mut job = CompilationJob::new_component("MyComp", pool);

    // Deref directly calls ComponentCompilationJob methods
    assert_eq!(job.component_name, "MyComp");
    let v1 = job.allocate_view(
        None,
        ng_template_pipeline::compilation::ViewKind::Conditional,
    );
    assert_eq!(v1, XrefId(1));

    // Access root create arena via deref
    let op = CreateOp::statement(OutputStmt::declare_var("v", Some(OutputExpr::number(1.0))));
    job.root.create.push_back(op);
    assert_eq!(job.root.create.len(), 1);
}
