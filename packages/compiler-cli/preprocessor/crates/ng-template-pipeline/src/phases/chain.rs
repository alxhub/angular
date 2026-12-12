//! Phase: Chain
//!
//! Chains consecutive calls to the same chainable instruction (`ɵɵlistener`, `ɵɵtwoWayListener`, `ɵɵproperty`, `ɵɵtwoWayProperty`).

use crate::compilation::ComponentCompilationJob;
use crate::ir::{CreateOp, OpArena, OpId, UpdateOp};
use crate::output::{OutputExpr, OutputStmt, SourceSpan};

pub fn phase_chain(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        chain_create_ops(&mut unit.create);
        chain_update_ops(&mut unit.update);
    }
}

const MAX_CHAIN_LENGTH: usize = 256;

fn chain_create_ops(arena: &mut OpArena<CreateOp>) {
    let mut current_chain: Option<(OpId, &'static str, usize)> = None;
    let ids = arena.ids();

    for id in ids {
        let Some(op) = arena.get(id).cloned() else {
            continue;
        };

        let CreateOp::Statement(stmt) = op else {
            current_chain = None;
            continue;
        };

        let Some((inst_name, args, span)) = get_chainable_call(&stmt) else {
            current_chain = None;
            continue;
        };

        if let Some((chain_id, chain_name, len)) = current_chain {
            if chain_compatible(chain_name, inst_name)
                && len < MAX_CHAIN_LENGTH
                && extend_create_chain(arena, chain_id, args.clone(), span)
            {
                arena.remove(id);
                current_chain = Some((chain_id, chain_name, len + 1));
                continue;
            }
        }
        current_chain = Some((id, inst_name, 1));
    }
}

fn extend_create_chain(
    arena: &mut OpArena<CreateOp>,
    chain_id: OpId,
    args: Vec<OutputExpr>,
    span: SourceSpan,
) -> bool {
    let Some(CreateOp::Statement(OutputStmt::ExpressionStmt(chain_expr))) = arena.get_mut(chain_id)
    else {
        return false;
    };
    let prev = std::mem::replace(chain_expr, OutputExpr::Empty);
    *chain_expr = OutputExpr::call(prev, args).with_span(span);
    true
}

fn chain_update_ops(arena: &mut OpArena<UpdateOp>) {
    let mut current_chain: Option<(OpId, &'static str, usize)> = None;
    let ids = arena.ids();

    for id in ids {
        let Some(op) = arena.get(id).cloned() else {
            continue;
        };

        let UpdateOp::Statement(stmt) = op else {
            current_chain = None;
            continue;
        };

        let Some((inst_name, args, span)) = get_chainable_call(&stmt) else {
            current_chain = None;
            continue;
        };

        if let Some((chain_id, chain_name, len)) = current_chain {
            if chain_compatible(chain_name, inst_name)
                && len < MAX_CHAIN_LENGTH
                && extend_update_chain(arena, chain_id, args.clone(), span)
            {
                arena.remove(id);
                current_chain = Some((chain_id, chain_name, len + 1));
                continue;
            }
        }
        current_chain = Some((id, inst_name, 1));
    }
}

fn extend_update_chain(
    arena: &mut OpArena<UpdateOp>,
    chain_id: OpId,
    args: Vec<OutputExpr>,
    span: SourceSpan,
) -> bool {
    let Some(UpdateOp::Statement(OutputStmt::ExpressionStmt(chain_expr))) = arena.get_mut(chain_id)
    else {
        return false;
    };
    let prev = std::mem::replace(chain_expr, OutputExpr::Empty);
    *chain_expr = OutputExpr::call(prev, args).with_span(span);
    true
}

fn chain_compatible(chain_inst: &str, next_inst: &str) -> bool {
    match chain_inst {
        "ɵɵconditionalCreate" => next_inst == "ɵɵconditionalBranchCreate",
        _ => chain_inst == next_inst,
    }
}

fn get_chainable_call(stmt: &OutputStmt) -> Option<(&'static str, Vec<OutputExpr>, SourceSpan)> {
    let OutputStmt::ExpressionStmt(expr) = stmt else {
        return None;
    };
    let span = SourceSpan::from_opt(expr.source_span().cloned());
    let OutputExpr::InvokeFunctionExpr { fn_expr, args, .. } = expr.unwrap_span() else {
        return None;
    };
    let OutputExpr::ExternalExpr { module, name } = fn_expr.unwrap_span() else {
        return None;
    };
    if module.as_deref() != Some("i0") {
        return None;
    }
    let inst_name = match name.as_str() {
        "ɵɵelement" => "ɵɵelement",
        "ɵɵdomElement" => "ɵɵdomElement",
        "ɵɵelementStart" => "ɵɵelementStart",
        "ɵɵdomElementStart" => "ɵɵdomElementStart",
        "ɵɵelementEnd" => "ɵɵelementEnd",
        "ɵɵdomElementEnd" => "ɵɵdomElementEnd",
        "ɵɵelementContainer" => "ɵɵelementContainer",
        "ɵɵelementContainerStart" => "ɵɵelementContainerStart",
        "ɵɵelementContainerEnd" => "ɵɵelementContainerEnd",
        "ɵɵdomElementContainer" => "ɵɵdomElementContainer",
        "ɵɵdomElementContainerStart" => "ɵɵdomElementContainerStart",
        "ɵɵdomElementContainerEnd" => "ɵɵdomElementContainerEnd",
        "ɵɵtemplate" => "ɵɵtemplate",
        "ɵɵdomTemplate" => "ɵɵdomTemplate",
        "ɵɵdeclareLet" => "ɵɵdeclareLet",
        "ɵɵconditionalCreate" => "ɵɵconditionalCreate",
        "ɵɵconditionalBranchCreate" => "ɵɵconditionalBranchCreate",
        "ɵɵlistener" => "ɵɵlistener",
        "ɵɵdomListener" => "ɵɵdomListener",
        "ɵɵtwoWayListener" => "ɵɵtwoWayListener",
        "ɵɵproperty" => "ɵɵproperty",
        "ɵɵdomProperty" => "ɵɵdomProperty",
        "ɵɵariaProperty" => "ɵɵariaProperty",
        "ɵɵattribute" => "ɵɵattribute",
        "ɵɵtwoWayProperty" => "ɵɵtwoWayProperty",
        "ɵɵstyleProp" => "ɵɵstyleProp",
        "ɵɵclassProp" => "ɵɵclassProp",
        "ɵɵi18nExp" => "ɵɵi18nExp",
        "ɵɵsyntheticHostListener" => "ɵɵsyntheticHostListener",
        "ɵɵsyntheticHostProperty" => "ɵɵsyntheticHostProperty",
        _ => return None,
    };
    Some((inst_name, args.clone(), span))
}
