//! Phase: Reify
//!
//! Lowers IR creation and update operations into Output AST statements invoking Angular runtime instructions.

use std::collections::HashMap;

use crate::compilation::{ComponentCompilationJob, ViewKind};
use crate::ir::{
    AnimationValue, BindingKind, CreateOp, IrOp, OpArena, OpKind, SemanticVariables, UpdateOp,
    VariableOp, VisitorContextFlag, XrefId,
};
use crate::output::{
    BinaryOperator, ConstantPool, FnParam, IrArrowFunction, OutputExpr, OutputStmt,
    RestoreViewTarget, SourceSpan,
};

pub fn phase_reify(job: &mut ComponentCompilationJob) {
    let mut view_info = HashMap::new();
    for (xref, view) in &job.views {
        let fn_name = view.fn_name.clone().unwrap_or_default();
        view_info.insert(*xref, (fn_name, view.decls, view.vars, view.view_kind));
    }
    let has_directive_deps = job.has_directive_dependencies;
    let is_host = job.kind == crate::compilation::CompilationJobKind::Host;
    // Xrefs are unique in a job, so the slots of all units can be looked up together (upstream
    // shares each op's `SlotHandle` with the expressions referring to the op, such as references
    // to local refs of ancestor views).
    let all_slots: HashMap<XrefId, usize> = job
        .units()
        .flat_map(|unit| unit.slots.iter().map(|(xref, slot)| (*xref, *slot)))
        .collect();
    let variables = &job.variables;
    let pool = &mut job.pool;

    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        // 1. Reify creation operations
        let create_ids = unit.create.ids();
        for id in create_ids {
            // Upstream `reifyCreateOperations`: first reify the IR expressions of the op.
            {
                let mut cx = IrReifyContext {
                    slots: &all_slots,
                    variables,
                    pool: &mut *pool,
                };
                if let Some(op) = unit.create.get_mut(id) {
                    op.transform_expressions(
                        &mut |expr, _flags| reify_ir_expression(expr, &mut cx),
                        VisitorContextFlag::NONE,
                    );
                }
            }
            let Some(op) = unit.create.get(id).cloned() else {
                continue;
            };
            match op {
                CreateOp::Variable(var) => {
                    unit.create
                        .replace(id, CreateOp::Statement(reify_variable(var, variables)));
                }
                CreateOp::ElementStart {
                    xref,
                    tag,
                    const_index,
                    local_ref_index,
                    start_source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::single_quote_string(tag),
                    ];
                    if let Some(ref_idx) = local_ref_index {
                        if let Some(c_idx) = const_index {
                            args.push(OutputExpr::number(c_idx as f64));
                        } else {
                            args.push(OutputExpr::null());
                        }
                        args.push(OutputExpr::number(ref_idx as f64));
                    } else if let Some(idx) = const_index {
                        args.push(OutputExpr::number(idx as f64));
                    }
                    let fn_name = if !has_directive_deps {
                        "ɵɵdomElementStart"
                    } else {
                        "ɵɵelementStart"
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", fn_name), args)
                            .with_span(start_source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Element {
                    xref,
                    tag,
                    const_index,
                    local_ref_index,
                    whole_source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::single_quote_string(tag),
                    ];
                    if let Some(ref_idx) = local_ref_index {
                        if let Some(c_idx) = const_index {
                            args.push(OutputExpr::number(c_idx as f64));
                        } else {
                            args.push(OutputExpr::null());
                        }
                        args.push(OutputExpr::number(ref_idx as f64));
                    } else if let Some(idx) = const_index {
                        args.push(OutputExpr::number(idx as f64));
                    }
                    let fn_name = if !has_directive_deps {
                        "ɵɵdomElement"
                    } else {
                        "ɵɵelement"
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", fn_name), args)
                            .with_span(whole_source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeclareLet {
                    xref, source_span, ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵdeclareLet"),
                            vec![OutputExpr::number(slot as f64)],
                        )
                        .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ElementEnd { source_span, .. } => {
                    let fn_name = if !has_directive_deps {
                        "ɵɵdomElementEnd"
                    } else {
                        "ɵɵelementEnd"
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", fn_name), vec![])
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ProjectionDef { def } => {
                    let args = match def {
                        Some(expr) => vec![expr],
                        None => vec![],
                    };
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵprojectionDef"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Projection {
                    slot,
                    selector_index,
                    attributes: attrs,
                    fallback_view_xref,
                    source_span,
                    ..
                } => {
                    let args = if let Some(fallback_xref) = fallback_view_xref {
                        let (fn_name, decls, vars, _) =
                            view_info.get(&fallback_xref).cloned().unwrap_or_default();
                        let attrs_expr = attrs.unwrap_or_else(OutputExpr::null);
                        vec![
                            OutputExpr::number(slot as f64),
                            OutputExpr::number(selector_index as f64),
                            attrs_expr,
                            OutputExpr::variable(fn_name),
                            OutputExpr::number(decls as f64),
                            OutputExpr::number(vars as f64),
                        ]
                    } else if let Some(attrs_expr) = attrs {
                        vec![
                            OutputExpr::number(slot as f64),
                            OutputExpr::number(selector_index as f64),
                            attrs_expr,
                        ]
                    } else if selector_index == 0 {
                        vec![OutputExpr::number(slot as f64)]
                    } else {
                        vec![
                            OutputExpr::number(slot as f64),
                            OutputExpr::number(selector_index as f64),
                        ]
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵprojection"), args)
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Text {
                    xref,
                    initial_value,
                    source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let args = if initial_value.is_empty() {
                        vec![OutputExpr::number(slot as f64)]
                    } else {
                        vec![
                            OutputExpr::number(slot as f64),
                            OutputExpr::single_quote_string(initial_value),
                        ]
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵtext"), args)
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::BoundaryCreate { xref } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵboundaryCreate"),
                        vec![OutputExpr::number(slot as f64)],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Pipe { xref, name, .. } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵpipe"),
                        vec![
                            OutputExpr::number(slot as f64),
                            OutputExpr::single_quote_string(name),
                        ],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Listener {
                    name,
                    handler_name,
                    handler_ops,
                    has_event_param,
                    event_target,
                    is_legacy_animation_listener,
                    source_span,
                    ..
                } => {
                    let handler_fn = OutputExpr::FunctionExpr {
                        name: Some(handler_name),
                        params: if has_event_param {
                            vec![FnParam::with_type("$event", "any")]
                        } else {
                            vec![]
                        },
                        body: reify_handler_ops(handler_ops, variables),
                        return_type: Some("any".into()),
                    };
                    let is_legacy_animation = is_legacy_animation_listener;
                    // Host listeners never use `ɵɵdomListener`; a host legacy animation listener
                    // is a synthetic host listener (upstream `ng.listener(..., syntheticHost)`).
                    let fn_name = if is_host && is_legacy_animation {
                        "ɵɵsyntheticHostListener"
                    } else if is_host || is_legacy_animation || has_directive_deps {
                        "ɵɵlistener"
                    } else {
                        "ɵɵdomListener"
                    };
                    let mut args = vec![OutputExpr::single_quote_string(name), handler_fn];
                    if let Some(resolver) = event_target.as_deref().and_then(global_target_resolver)
                    {
                        args.push(resolver);
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", fn_name), args)
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::AnimateEnter {
                    value, source_span, ..
                } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵanimateEnter"),
                            vec![reify_animation_value(value, variables)],
                        )
                        .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::AnimateLeave {
                    value, source_span, ..
                } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵanimateLeave"),
                            vec![reify_animation_value(value, variables)],
                        )
                        .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::AnimateEnterListener {
                    handler_name,
                    handler_ops,
                    has_event_param,
                    source_span,
                    ..
                } => {
                    let handler_fn = OutputExpr::FunctionExpr {
                        name: Some(handler_name),
                        params: if has_event_param {
                            vec![FnParam::with_type("$event", "any")]
                        } else {
                            vec![]
                        },
                        body: reify_handler_ops(handler_ops, variables),
                        return_type: Some("any".into()),
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵanimateEnterListener"),
                            vec![handler_fn],
                        )
                        .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::AnimateLeaveListener {
                    handler_name,
                    handler_ops,
                    has_event_param,
                    source_span,
                    ..
                } => {
                    let handler_fn = OutputExpr::FunctionExpr {
                        name: Some(handler_name),
                        params: if has_event_param {
                            vec![FnParam::with_type("$event", "any")]
                        } else {
                            vec![]
                        },
                        body: reify_handler_ops(handler_ops, variables),
                        return_type: Some("any".into()),
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵanimateLeaveListener"),
                            vec![handler_fn],
                        )
                        .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::TwoWayListener {
                    name,
                    handler_name,
                    handler_ops,
                    has_event_param,
                    source_span,
                    ..
                } => {
                    let handler_fn = OutputExpr::FunctionExpr {
                        name: Some(handler_name),
                        params: if has_event_param {
                            vec![FnParam::with_type("$event", "any")]
                        } else {
                            vec![]
                        },
                        body: reify_handler_ops(handler_ops, variables),
                        return_type: Some("any".into()),
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵtwoWayListener"),
                            vec![OutputExpr::single_quote_string(name), handler_fn],
                        )
                        .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ConditionalCreate {
                    xref,
                    view_xref,
                    tag,
                    const_index,
                    source_span,
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let (fn_name, decls, vars, _) =
                        view_info.get(&view_xref).cloned().unwrap_or_default();
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::variable(fn_name),
                        OutputExpr::number(decls as f64),
                        OutputExpr::number(vars as f64),
                    ];
                    if let Some(idx) = const_index {
                        let tag_expr = tag
                            .map(OutputExpr::single_quote_string)
                            .unwrap_or_else(OutputExpr::null);
                        args.push(tag_expr);
                        args.push(OutputExpr::number(idx as f64));
                    } else if let Some(t) = tag {
                        args.push(OutputExpr::single_quote_string(t));
                    }
                    let expr =
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵconditionalCreate"), args)
                            .with_span(source_span);
                    let stmt = OutputStmt::ExpressionStmt(expr);
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ConditionalBranchCreate {
                    xref,
                    view_xref,
                    tag,
                    const_index,
                    source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let (fn_name, decls, vars, _) =
                        view_info.get(&view_xref).cloned().unwrap_or_default();
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::variable(fn_name),
                        OutputExpr::number(decls as f64),
                        OutputExpr::number(vars as f64),
                    ];
                    if let Some(idx) = const_index {
                        let tag_expr = tag
                            .map(OutputExpr::single_quote_string)
                            .unwrap_or_else(OutputExpr::null);
                        args.push(tag_expr);
                        args.push(OutputExpr::number(idx as f64));
                    } else if let Some(t) = tag {
                        args.push(OutputExpr::single_quote_string(t));
                    }
                    let expr = OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵconditionalBranchCreate"),
                        args,
                    )
                    .with_span(source_span);
                    let stmt = OutputStmt::ExpressionStmt(expr);
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::RepeaterCreate {
                    xref,
                    item_view_xref,
                    empty_view_xref,
                    tag,
                    const_index,
                    empty_tag,
                    empty_const_index,
                    track,
                    track_by_ops,
                    track_by_fn,
                    uses_component_instance: track_by_uses_component,
                    source_span,
                    ..
                } => {
                    let track_by = reify_track_by(
                        track,
                        track_by_ops,
                        track_by_fn,
                        track_by_uses_component,
                        variables,
                        pool,
                    );
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let (item_fn, item_decls, item_vars, _) =
                        view_info.get(&item_view_xref).cloned().unwrap_or_default();
                    let tag_expr = tag
                        .map(OutputExpr::single_quote_string)
                        .unwrap_or_else(OutputExpr::null);
                    let const_expr = const_index
                        .map(|idx| OutputExpr::number(idx as f64))
                        .unwrap_or_else(OutputExpr::null);
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::variable(item_fn),
                        OutputExpr::number(item_decls as f64),
                        OutputExpr::number(item_vars as f64),
                        tag_expr,
                        const_expr,
                        track_by,
                    ];
                    if let Some(empty_xref) = empty_view_xref {
                        let (empty_fn, empty_decls, empty_vars, _) =
                            view_info.get(&empty_xref).cloned().unwrap_or_default();
                        let empty_tag_expr = empty_tag
                            .as_deref()
                            .map(OutputExpr::single_quote_string)
                            .unwrap_or_else(OutputExpr::null);
                        let empty_const_expr = empty_const_index
                            .map(|idx| OutputExpr::number(idx as f64))
                            .unwrap_or_else(OutputExpr::null);
                        args.push(OutputExpr::bool(track_by_uses_component));
                        args.push(OutputExpr::variable(empty_fn));
                        args.push(OutputExpr::number(empty_decls as f64));
                        args.push(OutputExpr::number(empty_vars as f64));
                        if empty_tag.is_some() || empty_const_index.is_some() {
                            args.push(empty_tag_expr);
                        }
                        if empty_const_index.is_some() {
                            args.push(empty_const_expr);
                        }
                    } else if track_by_uses_component {
                        args.push(OutputExpr::bool(true));
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵrepeaterCreate"), args)
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DomTemplate {
                    xref,
                    slot,
                    tag,
                    const_index,
                    local_ref_index,
                    start_source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(slot);
                    let (fn_name, decls, vars, view_kind) =
                        view_info.get(&xref).cloned().unwrap_or_default();
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::variable(fn_name),
                        OutputExpr::number(decls as f64),
                        OutputExpr::number(vars as f64),
                    ];
                    let is_tag = tag.is_some();
                    if is_tag || const_index.is_some() || local_ref_index.is_some() {
                        let tag_expr = tag
                            .as_ref()
                            .map(|t| OutputExpr::single_quote_string(t.clone()))
                            .unwrap_or_else(OutputExpr::null);
                        args.push(tag_expr);
                        if let Some(idx) = const_index {
                            args.push(OutputExpr::number(idx as f64));
                        } else if local_ref_index.is_some() {
                            args.push(OutputExpr::null());
                        }
                    }
                    if let Some(lref_idx) = local_ref_index {
                        args.push(OutputExpr::number(lref_idx as f64));
                        args.push(OutputExpr::external("i0", "ɵɵtemplateRefExtractor"));
                    }
                    let is_defer_view = matches!(
                        view_kind,
                        ViewKind::Defer
                            | ViewKind::DeferLoading
                            | ViewKind::DeferPlaceholder
                            | ViewKind::DeferError
                    );
                    // Block templates (only `@defer` views here) can't have directives, so they
                    // are always DOM-only.
                    let inst_name = if !is_defer_view && has_directive_deps {
                        "ɵɵtemplate"
                    } else {
                        "ɵɵdomTemplate"
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", inst_name), args)
                            .with_span(start_source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ContainerStart {
                    xref,
                    slot,
                    const_index,
                    local_ref_index,
                    start_source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(slot);
                    let mut args = vec![OutputExpr::number(slot as f64)];
                    if let Some(ref_idx) = local_ref_index {
                        if let Some(c_idx) = const_index {
                            args.push(OutputExpr::number(c_idx as f64));
                        } else {
                            args.push(OutputExpr::null());
                        }
                        args.push(OutputExpr::number(ref_idx as f64));
                    } else if let Some(idx) = const_index {
                        args.push(OutputExpr::number(idx as f64));
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external(
                                "i0",
                                if has_directive_deps {
                                    "ɵɵelementContainerStart"
                                } else {
                                    "ɵɵdomElementContainerStart"
                                },
                            ),
                            args,
                        )
                        .with_span(start_source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Container {
                    xref,
                    slot,
                    const_index,
                    local_ref_index,
                    whole_source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(slot);
                    let mut args = vec![OutputExpr::number(slot as f64)];
                    if let Some(ref_idx) = local_ref_index {
                        if let Some(c_idx) = const_index {
                            args.push(OutputExpr::number(c_idx as f64));
                        } else {
                            args.push(OutputExpr::null());
                        }
                        args.push(OutputExpr::number(ref_idx as f64));
                    } else if let Some(idx) = const_index {
                        args.push(OutputExpr::number(idx as f64));
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external(
                                "i0",
                                if has_directive_deps {
                                    "ɵɵelementContainer"
                                } else {
                                    "ɵɵdomElementContainer"
                                },
                            ),
                            args,
                        )
                        .with_span(whole_source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ContainerEnd { source_span, .. } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external(
                                "i0",
                                if has_directive_deps {
                                    "ɵɵelementContainerEnd"
                                } else {
                                    "ɵɵdomElementContainerEnd"
                                },
                            ),
                            vec![],
                        )
                        .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::EnableIncrementalHydrationRuntime => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵenableIncrementalHydrationRuntime"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Defer {
                    slot,
                    main_slot,
                    loading_slot,
                    placeholder_slot,
                    error_slot,
                    resolver_fn,
                    loading_config_index,
                    placeholder_config_index,
                    enable_timer_scheduling,
                    flags,
                    ..
                } => {
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::number(main_slot as f64),
                    ];
                    let deps_arg = resolver_fn.unwrap_or_else(OutputExpr::null);
                    let loading_arg = loading_slot
                        .map(|s| OutputExpr::number(s as f64))
                        .unwrap_or_else(OutputExpr::null);
                    let placeholder_arg = placeholder_slot
                        .map(|s| OutputExpr::number(s as f64))
                        .unwrap_or_else(OutputExpr::null);
                    let error_arg = error_slot
                        .map(|s| OutputExpr::number(s as f64))
                        .unwrap_or_else(OutputExpr::null);
                    let loading_config_arg = loading_config_index
                        .map(|idx| OutputExpr::number(idx as f64))
                        .unwrap_or_else(OutputExpr::null);
                    let placeholder_config_arg = placeholder_config_index
                        .map(|idx| OutputExpr::number(idx as f64))
                        .unwrap_or_else(OutputExpr::null);
                    let timer_arg = if enable_timer_scheduling {
                        OutputExpr::external("i0", "ɵɵdeferEnableTimerScheduling")
                    } else {
                        OutputExpr::null()
                    };
                    let flags_arg = flags
                        .map(|f| OutputExpr::number(f as f64))
                        .unwrap_or_else(OutputExpr::null);

                    let extended_args = [
                        deps_arg,
                        loading_arg,
                        placeholder_arg,
                        error_arg,
                        loading_config_arg,
                        placeholder_config_arg,
                        timer_arg,
                        flags_arg,
                    ];
                    let has_extended = extended_args.iter().any(|arg| {
                        !matches!(arg, OutputExpr::Literal(crate::output::LiteralValue::Null))
                    });
                    if has_extended {
                        args.extend(extended_args);
                        while args.len() > 2
                            && matches!(
                                args.last(),
                                Some(OutputExpr::Literal(crate::output::LiteralValue::Null))
                            )
                        {
                            args.pop();
                        }
                    }
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdefer"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferOnIdle { delay } => {
                    let mut args = Vec::new();
                    if let Some(d) = delay {
                        args.push(OutputExpr::number(d as f64));
                    }
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferOnIdle"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferOnViewport {
                    target_slot,
                    walk_step,
                    options,
                    ..
                } => {
                    let args = reify_defer_target_args(target_slot, walk_step, options);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferOnViewport"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferOnInteraction {
                    target_slot,
                    walk_step,
                    ..
                } => {
                    let args = reify_defer_target_args(target_slot, walk_step, None);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferOnInteraction"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferOnHover {
                    target_slot,
                    walk_step,
                    ..
                } => {
                    let args = reify_defer_target_args(target_slot, walk_step, None);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferOnHover"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferOnImmediate => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferOnImmediate"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferOnTimer { delay } => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferOnTimer"),
                        vec![OutputExpr::number(delay as f64)],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferPrefetchOnIdle { delay } => {
                    let mut args = Vec::new();
                    if let Some(d) = delay {
                        args.push(OutputExpr::number(d as f64));
                    }
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferPrefetchOnIdle"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferPrefetchOnViewport {
                    target_slot,
                    walk_step,
                    options,
                    ..
                } => {
                    let args = reify_defer_target_args(target_slot, walk_step, options);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferPrefetchOnViewport"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferPrefetchOnInteraction {
                    target_slot,
                    walk_step,
                    ..
                } => {
                    let args = reify_defer_target_args(target_slot, walk_step, None);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferPrefetchOnInteraction"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferPrefetchOnHover {
                    target_slot,
                    walk_step,
                    ..
                } => {
                    let args = reify_defer_target_args(target_slot, walk_step, None);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferPrefetchOnHover"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferPrefetchOnImmediate => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferPrefetchOnImmediate"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferPrefetchOnTimer { delay } => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferPrefetchOnTimer"),
                        vec![OutputExpr::number(delay as f64)],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferHydrateOnIdle { delay } => {
                    let mut args = Vec::new();
                    if let Some(d) = delay {
                        args.push(OutputExpr::number(d as f64));
                    }
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferHydrateOnIdle"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferHydrateOnViewport { options, .. } => {
                    // `hydrate` triggers don't support targets.
                    let args = options.into_iter().collect();
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferHydrateOnViewport"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferHydrateOnInteraction { .. } => {
                    // `hydrate` triggers don't support targets.
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferHydrateOnInteraction"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferHydrateOnHover { .. } => {
                    // `hydrate` triggers don't support targets.
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferHydrateOnHover"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferHydrateOnImmediate => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferHydrateOnImmediate"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferHydrateOnTimer { delay } => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferHydrateOnTimer"),
                        vec![OutputExpr::number(delay as f64)],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DeferOnNever
                | CreateOp::DeferPrefetchOnNever
                | CreateOp::DeferHydrateNever => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdeferHydrateNever"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ControlCreate { source_span, .. } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵcontrolCreate"), vec![])
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::DisableBindings => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵdisableBindings"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::EnableBindings => {
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵenableBindings"),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::Namespace(ns) => {
                    let fn_name = match ns {
                        crate::ir::Namespace::Svg => "ɵɵnamespaceSVG",
                        crate::ir::Namespace::MathML => "ɵɵnamespaceMathML",
                        crate::ir::Namespace::Html => "ɵɵnamespaceHTML",
                    };
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", fn_name),
                        vec![],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::ForeignComponent {
                    slot,
                    const_index,
                    props,
                    ..
                } => {
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::number(const_index as f64),
                    ];
                    if !props.is_empty() {
                        args.push(OutputExpr::arrow_function(
                            vec![],
                            OutputExpr::LiteralMap(props),
                            Some("any".into()),
                        ));
                    }
                    let call =
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵforeignComponent"), args);
                    unit.create
                        .replace(id, CreateOp::Statement(OutputStmt::ExpressionStmt(call)));
                }
                CreateOp::SourceLocation {
                    template_path,
                    locations,
                } => {
                    let loc_elements = locations
                        .into_iter()
                        .map(|(slot, offset, line, col)| {
                            OutputExpr::LiteralArray(vec![
                                OutputExpr::number(slot as f64),
                                OutputExpr::number(offset as f64),
                                OutputExpr::number(line as f64),
                                OutputExpr::number(col as f64),
                            ])
                        })
                        .collect();
                    let args = vec![
                        OutputExpr::single_quote_string(template_path),
                        OutputExpr::LiteralArray(loc_elements),
                    ];
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵattachSourceLocations"),
                        args,
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::I18nStart {
                    xref,
                    const_index,
                    sub_template_index,
                    source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::number(const_index as f64),
                    ];
                    if let Some(sub_idx) = sub_template_index {
                        args.push(OutputExpr::number(sub_idx as f64));
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵi18nStart"), args)
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::I18nEnd { source_span, .. } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵi18nEnd"), vec![])
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::I18n {
                    xref,
                    const_index,
                    sub_template_index,
                    source_span,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let mut args = vec![
                        OutputExpr::number(slot as f64),
                        OutputExpr::number(const_index as f64),
                    ];
                    if let Some(sub_idx) = sub_template_index {
                        args.push(OutputExpr::number(sub_idx as f64));
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵi18n"), args)
                            .with_span(source_span),
                    );
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::I18nAttributes {
                    xref,
                    config_const_index,
                    ..
                } => {
                    let slot = unit.slots.get(&xref).copied().unwrap_or(0);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵi18nAttributes"),
                        vec![
                            OutputExpr::number(slot as f64),
                            OutputExpr::number(config_const_index as f64),
                        ],
                    ));
                    unit.create.replace(id, CreateOp::Statement(stmt));
                }
                CreateOp::I18nContext { .. }
                | CreateOp::I18nMessage(_)
                | CreateOp::IcuStart { .. }
                | CreateOp::IcuEnd { .. }
                | CreateOp::IcuPlaceholder { .. } => {
                    unit.create.remove(id);
                }
                CreateOp::Statement(_) => {}
                CreateOp::ExtractedAttribute(_) => panic!(
                    "AssertionError: Unsupported reification of create op {:?}",
                    OpKind::ExtractedAttribute
                ),
            }
        }

        // 2. Reify update operations
        let update_ids = unit.update.ids();
        for id in update_ids {
            // Upstream `reifyUpdateOperations`: first reify the IR expressions of the op.
            {
                let mut cx = IrReifyContext {
                    slots: &all_slots,
                    variables,
                    pool: &mut *pool,
                };
                if let Some(op) = unit.update.get_mut(id) {
                    op.transform_expressions(
                        &mut |expr, _flags| reify_ir_expression(expr, &mut cx),
                        VisitorContextFlag::NONE,
                    );
                }
            }
            let Some(op) = unit.update.get(id).cloned() else {
                continue;
            };
            match op {
                UpdateOp::Variable(var) => {
                    unit.update
                        .replace(id, UpdateOp::Statement(reify_variable(var, variables)));
                }
                UpdateOp::Advance { delta, source_span } => {
                    let args = if delta == 1 {
                        vec![]
                    } else {
                        vec![OutputExpr::number(delta as f64)]
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵadvance"), args)
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::Property {
                    name,
                    expression,
                    sanitizer,
                    binding_kind,
                    source_span,
                    ..
                } => {
                    let expr = match expression {
                        OutputExpr::Interpolation {
                            strings,
                            expressions,
                            ..
                        } => reify_value_interpolation(&strings, expressions, source_span.clone()),
                        other => other,
                    };
                    let (fn_name, args) = if matches!(
                        binding_kind,
                        BindingKind::LegacyAnimation | BindingKind::Animation
                    ) {
                        let mut a = vec![OutputExpr::single_quote_string(&name), expr];
                        if let Some(s) = sanitizer {
                            a.push(s);
                        }
                        ("ɵɵproperty", a)
                    } else if !has_directive_deps {
                        let remapped = remap_dom_property(&name);
                        let mut a = vec![OutputExpr::single_quote_string(remapped), expr];
                        if let Some(s) = sanitizer {
                            a.push(s);
                        }
                        ("ɵɵdomProperty", a)
                    } else if name.starts_with("aria-") {
                        let mut a = vec![OutputExpr::single_quote_string(&name), expr];
                        if let Some(s) = sanitizer {
                            a.push(s);
                        }
                        ("ɵɵariaProperty", a)
                    } else {
                        // Unlike `ɵɵdomProperty`, `ɵɵproperty` keeps the name as written; the
                        // runtime maps it (upstream `reifyProperty`).
                        let mut a = vec![OutputExpr::single_quote_string(&name), expr];
                        if let Some(s) = sanitizer {
                            a.push(s);
                        }
                        ("ɵɵproperty", a)
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", fn_name), args)
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::DomProperty {
                    name,
                    expression,
                    sanitizer,
                    binding_kind,
                    source_span,
                    ..
                } => {
                    let expr = match expression {
                        OutputExpr::Interpolation {
                            strings,
                            expressions,
                            ..
                        } => reify_value_interpolation(&strings, expressions, source_span.clone()),
                        other => other,
                    };
                    // A legacy animation binding on a host is a synthetic host property.
                    let stmt = if matches!(
                        binding_kind,
                        BindingKind::LegacyAnimation | BindingKind::Animation
                    ) {
                        OutputStmt::ExpressionStmt(
                            OutputExpr::invoke(
                                OutputExpr::external("i0", "ɵɵsyntheticHostProperty"),
                                vec![OutputExpr::single_quote_string(name), expr],
                            )
                            .with_span(source_span),
                        )
                    } else {
                        let remapped = remap_dom_property(&name);
                        let mut args = vec![OutputExpr::single_quote_string(remapped), expr];
                        if let Some(s) = sanitizer {
                            args.push(s);
                        }
                        OutputStmt::ExpressionStmt(
                            OutputExpr::invoke(OutputExpr::external("i0", "ɵɵdomProperty"), args)
                                .with_span(source_span),
                        )
                    };
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::Attribute {
                    name,
                    expression,
                    sanitizer,
                    namespace,
                    source_span,
                    ..
                } => {
                    let expr = match expression {
                        OutputExpr::Interpolation {
                            strings,
                            expressions,
                            ..
                        } => reify_value_interpolation(&strings, expressions, source_span.clone()),
                        other => other,
                    };
                    let mut args = vec![OutputExpr::single_quote_string(name), expr];
                    if sanitizer.is_some() || namespace.is_some() {
                        args.push(sanitizer.unwrap_or_else(OutputExpr::null));
                    }
                    if let Some(ns) = namespace {
                        args.push(OutputExpr::single_quote_string(ns));
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵattribute"), args)
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::Control { source_span, .. } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵcontrol"), vec![])
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::TwoWayProperty {
                    name,
                    expression,
                    sanitizer,
                    source_span,
                    ..
                } => {
                    let mut args = vec![OutputExpr::single_quote_string(name), expression];
                    if let Some(s) = sanitizer {
                        args.push(s);
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵtwoWayProperty"), args)
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::StyleMap {
                    expression,
                    source_span,
                    ..
                } => {
                    let expr = match expression {
                        OutputExpr::Interpolation {
                            strings,
                            expressions,
                            ..
                        } => reify_value_interpolation(&strings, expressions, source_span.clone()),
                        other => other,
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵstyleMap"), vec![expr])
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::ClassMap {
                    expression,
                    source_span,
                    ..
                } => {
                    let expr = match expression {
                        OutputExpr::Interpolation {
                            strings,
                            expressions,
                            ..
                        } => reify_value_interpolation(&strings, expressions, source_span.clone()),
                        other => other,
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵclassMap"), vec![expr])
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::StyleProp {
                    prop,
                    expression,
                    unit: style_unit,
                    source_span,
                    ..
                } => {
                    let expr = match expression {
                        OutputExpr::Interpolation {
                            strings,
                            expressions,
                            ..
                        } => reify_value_interpolation(&strings, expressions, source_span.clone()),
                        other => other,
                    };
                    let mut args = vec![OutputExpr::single_quote_string(prop), expr];
                    if let Some(u) = style_unit {
                        args.push(OutputExpr::single_quote_string(u));
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵstyleProp"), args)
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::ClassProp {
                    class_name,
                    expression,
                    source_span,
                    ..
                } => {
                    let expr = match expression {
                        OutputExpr::Interpolation {
                            strings,
                            expressions,
                            ..
                        } => reify_value_interpolation(&strings, expressions, source_span.clone()),
                        other => other,
                    };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵclassProp"),
                            vec![OutputExpr::single_quote_string(class_name), expr],
                        )
                        .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::InterpolateText {
                    strings,
                    expressions,
                    source_span,
                    ..
                } => {
                    let (fn_name, args) =
                        if expressions.len() == 1 && strings.iter().all(|s| s.is_empty()) {
                            (
                                "ɵɵtextInterpolate".to_string(),
                                vec![expressions[0].clone()],
                            )
                        } else {
                            let fn_name = if expressions.len() <= 8 {
                                format!("ɵɵtextInterpolate{}", expressions.len())
                            } else {
                                "ɵɵtextInterpolateV".to_string()
                            };
                            let mut args = Vec::new();
                            for (i, expr) in expressions.iter().enumerate() {
                                args.push(OutputExpr::single_quote_string(
                                    strings.get(i).cloned().unwrap_or_default(),
                                ));
                                args.push(expr.clone());
                            }
                            if let Some(last) = strings.get(expressions.len()) {
                                if !last.is_empty() {
                                    args.push(OutputExpr::single_quote_string(last.clone()));
                                }
                            }
                            let args = if fn_name == "ɵɵtextInterpolateV" {
                                vec![OutputExpr::LiteralArray(args)]
                            } else {
                                args
                            };
                            (fn_name, args)
                        };
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", fn_name), args)
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::Boundary {
                    target,
                    primary,
                    processed_expr,
                    ..
                } => {
                    let slot = unit.slots.get(&target).copied().unwrap_or(0);
                    let primary_slot = unit.slots.get(&primary).copied().unwrap_or(0);
                    let stmt = OutputStmt::ExpressionStmt(OutputExpr::invoke(
                        OutputExpr::external("i0", "ɵɵboundaryUpdate"),
                        vec![
                            OutputExpr::number(slot as f64),
                            processed_expr.unwrap_or_else(|| OutputExpr::number(-1.0)),
                            OutputExpr::number(primary_slot as f64),
                        ],
                    ));
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::Conditional {
                    processed,
                    context_value,
                    source_span,
                    ..
                } => {
                    let Some(processed) = processed else {
                        panic!("Conditional test was not set.");
                    };
                    let mut args = vec![processed];
                    if let Some(ctx_val) = context_value {
                        args.push(ctx_val);
                    }
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵconditional"), args)
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::Repeater {
                    collection,
                    source_span,
                    ..
                } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵrepeater"),
                            vec![collection],
                        )
                        .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::DeferWhen {
                    expr, source_span, ..
                } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(OutputExpr::external("i0", "ɵɵdeferWhen"), vec![expr])
                            .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::DeferPrefetchWhen {
                    expr, source_span, ..
                } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵdeferPrefetchWhen"),
                            vec![expr],
                        )
                        .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::DeferHydrateWhen {
                    expr, source_span, ..
                } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵdeferHydrateWhen"),
                            vec![expr],
                        )
                        .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::StoreLet { declared_name, .. } => {
                    panic!("AssertionError: unexpected storeLet {}", declared_name);
                }
                UpdateOp::I18nExpression {
                    expression,
                    source_span,
                    ..
                } => {
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵi18nExp"),
                            vec![expression],
                        )
                        .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::I18nApply {
                    target,
                    source_span,
                } => {
                    let slot = unit.slots.get(&target).copied().unwrap_or(0);
                    let stmt = OutputStmt::ExpressionStmt(
                        OutputExpr::invoke(
                            OutputExpr::external("i0", "ɵɵi18nApply"),
                            vec![OutputExpr::number(slot as f64)],
                        )
                        .with_span(source_span),
                    );
                    unit.update.replace(id, UpdateOp::Statement(stmt));
                }
                UpdateOp::Statement(_) => {}
                op @ (UpdateOp::Binding(_) | UpdateOp::AnimationBinding { .. }) => panic!(
                    "AssertionError: Unsupported reification of update op {:?}",
                    op.kind()
                ),
            }
        }
    }
}

fn reify_value_interpolation(
    strings: &[String],
    expressions: Vec<OutputExpr>,
    source_span: SourceSpan,
) -> OutputExpr {
    if expressions.is_empty() {
        return OutputExpr::single_quote_string(strings.join("")).with_span(source_span);
    }
    if expressions.len() == 1 && strings.iter().all(|s| s.is_empty()) {
        return OutputExpr::invoke(
            OutputExpr::external("i0", "ɵɵinterpolate"),
            vec![expressions.into_iter().next().unwrap()],
        )
        .with_span(source_span);
    }
    let n = expressions.len();
    if n <= 8 {
        let fn_name = format!("ɵɵinterpolate{}", n);
        let mut args = Vec::with_capacity(n * 2 + 1);
        for (i, expr) in expressions.into_iter().enumerate() {
            args.push(OutputExpr::single_quote_string(
                strings.get(i).cloned().unwrap_or_default(),
            ));
            args.push(expr);
        }
        if let Some(last) = strings.get(n) {
            if !last.is_empty() {
                args.push(OutputExpr::single_quote_string(last.clone()));
            }
        }
        OutputExpr::invoke(OutputExpr::external("i0", fn_name), args).with_span(source_span)
    } else {
        let mut elements = Vec::with_capacity(n * 2 + 1);
        for (i, expr) in expressions.into_iter().enumerate() {
            elements.push(OutputExpr::single_quote_string(
                strings.get(i).cloned().unwrap_or_default(),
            ));
            elements.push(expr);
        }
        if let Some(last) = strings.get(n) {
            if !last.is_empty() {
                elements.push(OutputExpr::single_quote_string(last.clone()));
            }
        }
        OutputExpr::invoke(
            OutputExpr::external("i0", "ɵɵinterpolateV"),
            vec![OutputExpr::array(elements)],
        )
        .with_span(source_span)
    }
}

fn remap_dom_property(name: &str) -> &str {
    match name {
        "class" => "className",
        "for" => "htmlFor",
        "formaction" => "formAction",
        "innerHtml" => "innerHTML",
        "readonly" => "readOnly",
        "tabindex" => "tabIndex",
        other => other,
    }
}

fn reify_defer_target_args(
    target_slot: Option<usize>,
    walk_step: Option<i32>,
    options: Option<OutputExpr>,
) -> Vec<OutputExpr> {
    // The target slot not being defined at this point is invalid (e.g. missing placeholder or
    // unresolved reference), which is caught during type checking. Pass `null` as the required
    // `triggerIndex` argument (matching upstream `reify.ts`) so the generated call still
    // type-checks.
    let mut args = vec![match target_slot {
        Some(slot) => OutputExpr::number(slot as f64),
        None => OutputExpr::null(),
    }];
    let step = walk_step.unwrap_or(0);
    if step != 0 {
        args.push(OutputExpr::number(step as f64));
    } else if options.is_some() {
        args.push(OutputExpr::null());
    }
    if let Some(opts) = options {
        args.push(opts);
    }
    args
}

/// The resolver of a listener's global event target (upstream `GLOBAL_TARGET_RESOLVERS`).
/// Ingestion rejects any other target, as upstream reify does.
pub(crate) fn global_target_resolver(target: &str) -> Option<OutputExpr> {
    let name = match target {
        "window" => "ɵɵresolveWindow",
        "document" => "ɵɵresolveDocument",
        "body" => "ɵɵresolveBody",
        _ => return None,
    };
    Some(OutputExpr::external("i0", name))
}

/// Upstream `reify` of a `VariableOp`: `const name = initializer;`.
fn reify_variable(var: VariableOp, variables: &SemanticVariables) -> OutputStmt {
    let Some(name) = variables.get(var.variable).name.clone() else {
        panic!("AssertionError: unnamed variable {}", var.xref);
    };
    OutputStmt::declare_const(name, var.initializer, Some("any".into()))
}

/// Reifies the ops of a nested op list (a listener handler, a `track` function or an arrow
/// function) into the statements of the function's body (upstream `reifyUpdateOperations`
/// followed by the extraction of the statements). The IR expressions of the ops have already been
/// reified as part of the op containing the list.
fn reify_handler_ops(ops: OpArena<UpdateOp>, variables: &SemanticVariables) -> Vec<OutputStmt> {
    ops.into_iter()
        .map(|op| match op {
            UpdateOp::Statement(stmt) => stmt,
            UpdateOp::Variable(var) => reify_variable(var, variables),
            other => panic!(
                "AssertionError: expected reified statements, but found op {:?}",
                other.kind()
            ),
        })
        .collect()
}

/// The argument of `ɵɵanimateEnter` / `ɵɵanimateLeave`.
fn reify_animation_value(value: AnimationValue, variables: &SemanticVariables) -> OutputExpr {
    match value {
        AnimationValue::String(expr) => expr,
        AnimationValue::Handler {
            fn_name,
            handler_ops,
        } => OutputExpr::FunctionExpr {
            name: fn_name,
            params: vec![],
            body: reify_handler_ops(handler_ops, variables),
            return_type: Some("any".into()),
        },
    }
}

/// What reifying IR expressions needs from the job and unit.
struct IrReifyContext<'a> {
    slots: &'a HashMap<XrefId, usize>,
    variables: &'a SemanticVariables,
    pool: &'a mut ConstantPool,
}

impl IrReifyContext<'_> {
    fn slot(&self, xref: XrefId) -> usize {
        match self.slots.get(&xref) {
            Some(slot) => *slot,
            None => panic!("AssertionError: no slot assigned to {}", xref),
        }
    }
}

/// Upstream `reifyIrExpression`: lowers an IR expression to the output AST.
fn reify_ir_expression(expr: OutputExpr, cx: &mut IrReifyContext<'_>) -> OutputExpr {
    let call = |name: &str, args: Vec<OutputExpr>| {
        OutputExpr::invoke(OutputExpr::external("i0", name), args)
    };
    match expr {
        OutputExpr::NextContext { steps } => call(
            "ɵɵnextContext",
            if steps == 1 {
                vec![]
            } else {
                vec![OutputExpr::number(steps as f64)]
            },
        ),
        OutputExpr::Reference { target, offset, .. } => call(
            "ɵɵreference",
            vec![OutputExpr::number((cx.slot(target) + 1 + offset) as f64)],
        ),
        OutputExpr::ContextLetReference { target, .. } => call(
            "ɵɵreadContextLet",
            vec![OutputExpr::number(cx.slot(target) as f64)],
        ),
        OutputExpr::ForeignContent {
            view,
            const_index,
            is_fn,
        } => call(
            if is_fn {
                "ɵɵforeignContentFn"
            } else {
                "ɵɵforeignContent"
            },
            vec![
                OutputExpr::number(cx.slot(view) as f64),
                OutputExpr::number(const_index as f64),
            ],
        ),
        OutputExpr::LexicalRead(name) => panic!("AssertionError: unresolved LexicalRead of {name}"),
        OutputExpr::TwoWayBindingSet { .. } => {
            panic!("AssertionError: unresolved TwoWayBindingSet")
        }
        OutputExpr::RestoreView(RestoreViewTarget::Static(_)) => {
            panic!("AssertionError: unresolved RestoreView")
        }
        OutputExpr::RestoreView(RestoreViewTarget::Dynamic(view)) => {
            call("ɵɵrestoreView", vec![*view])
        }
        OutputExpr::ResetView(inner) => call("ɵɵresetView", vec![*inner]),
        OutputExpr::GetCurrentView => call("ɵɵgetCurrentView", vec![]),
        OutputExpr::ReadVariable { xref, name } => match name {
            Some(name) => OutputExpr::variable(name),
            None => panic!("Read of unnamed variable {}", xref),
        },
        OutputExpr::ReadTemporary { xref, name } => OutputExpr::variable(
            name.unwrap_or_else(|| panic!("Read of unnamed temporary {}", xref)),
        ),
        OutputExpr::AssignTemporary { expr, xref, name } => OutputExpr::binary(
            BinaryOperator::Assign,
            OutputExpr::variable(
                name.unwrap_or_else(|| panic!("Assign of unnamed temporary {}", xref)),
            ),
            *expr,
        ),
        OutputExpr::StoreLet { value, .. } => call("ɵɵstoreLet", vec![*value]),
        OutputExpr::TrackContext(_) => OutputExpr::variable("this"),
        OutputExpr::SlotLiteral(xref) => OutputExpr::number(cx.slot(xref) as f64),
        OutputExpr::IrArrowFunction(func) => {
            let IrArrowFunction {
                params,
                ops,
                var_offset,
                ..
            } = *func;
            let Some(var_offset) = var_offset else {
                panic!("AssertionError: variable offset was not assigned to arrow function");
            };
            let factory = get_arrow_function_factory(params, ops, cx.variables);
            let reference = cx
                .pool
                .get_shared_function_reference(factory, "arrowFn", true);
            call(
                "ɵɵarrowFunction",
                vec![
                    OutputExpr::number(var_offset as f64),
                    reference,
                    OutputExpr::variable(super::resolve_contexts::CONTEXT_NAME),
                ],
            )
        }
        other => other,
    }
}

/// Upstream `getArrowFunctionFactory`: `(ctx, view) => (params) => body`.
fn get_arrow_function_factory(
    params: Vec<FnParam>,
    ops: OpArena<UpdateOp>,
    variables: &SemanticVariables,
) -> OutputExpr {
    let mut statements = reify_handler_ops(ops, variables);
    // If there's only one return statement as the body, we can turn it into a single-line
    // function.
    let body = if statements.len() == 1
        && matches!(statements[0], OutputStmt::ReturnStmt { value: Some(_), .. })
    {
        let Some(OutputStmt::ReturnStmt {
            value: Some(value), ..
        }) = statements.pop()
        else {
            unreachable!()
        };
        value
    } else {
        OutputExpr::Block(statements)
    };
    OutputExpr::arrow_function(
        vec![
            FnParam::with_type(IrArrowFunction::CONTEXT_NAME, "any"),
            FnParam::with_type(IrArrowFunction::CURRENT_VIEW_NAME, "any"),
        ],
        OutputExpr::arrow_function(params, body, Some("any".into())),
        Some("any".into()),
    )
}

/// Upstream `reifyTrackBy`: the function passed as the `trackBy` argument of `ɵɵrepeaterCreate`.
fn reify_track_by(
    track: OutputExpr,
    track_by_ops: Option<OpArena<UpdateOp>>,
    track_by_fn: Option<OutputExpr>,
    uses_component_instance: bool,
    variables: &SemanticVariables,
    pool: &mut ConstantPool,
) -> OutputExpr {
    // If the tracking function was created already, there's nothing left to do.
    if let Some(track_by_fn) = track_by_fn {
        return track_by_fn;
    }
    let params = vec![
        FnParam::with_type("$index", "number"),
        FnParam::with_type("$item", "any"),
    ];
    let function = match track_by_ops {
        // If there are no additional ops related to the tracking function, we just need to turn
        // it into a function that returns the result of the expression.
        None => {
            if uses_component_instance {
                OutputExpr::fn_expr_with_return_type(
                    None,
                    params,
                    vec![OutputStmt::return_expr(track)],
                    Some("any".into()),
                )
            } else {
                OutputExpr::arrow_function(params, track, Some("any".into()))
            }
        }
        // Otherwise first we need to reify the track-related ops.
        Some(ops) => {
            let mut statements = reify_handler_ops(ops, variables);
            // Afterwards we can create the function from those ops.
            if uses_component_instance
                || statements.len() != 1
                || !matches!(statements[0], OutputStmt::ReturnStmt { value: Some(_), .. })
            {
                OutputExpr::fn_expr_with_return_type(None, params, statements, Some("any".into()))
            } else {
                let Some(OutputStmt::ReturnStmt {
                    value: Some(value), ..
                }) = statements.pop()
                else {
                    unreachable!()
                };
                OutputExpr::arrow_function(params, value, Some("any".into()))
            }
        }
    };
    pool.get_shared_function_reference(function, "_forTrack", true)
}
