//! Phase: Strip Nonrequired Parentheses (port of upstream
//! `phases/strip_nonrequired_parentheses.ts`).
//!
//! Strips `OutputExpr::Parenthesized` wrappers except where required for valid JavaScript or
//! TypeScript output:
//! 1. Unary operators in the base of an exponentiation expression (`(-2) ** 3`, `(typeof a) ** 2`).
//! 2. Mixing nullish coalescing (`??`) with logical `&&`/`||` or ternary expressions (`a ?? (b && c)`,
//!    `(a ? b : c) ?? d`, `(a ?? b) && c`).
//! 3. Arrow function operands of binary operators (except rhs of assignment).
//! 4. Targets of property/keyed reads, function calls, and tagged templates whose inner expression
//!    is unary-like (`!`, `typeof`, `void`), an arrow function, or a numeric literal.

use std::collections::{HashMap, HashSet};

use crate::compilation::ComponentCompilationJob;
use crate::ir::{
    transform_expressions_in_expression, visit_expressions_in_expression, IrOp, OpArena,
    VisitorContextFlag,
};
use crate::output::{BinaryOperator, LiteralValue, OutputExpr, UnaryOperator};

pub fn phase_strip_nonrequired_parentheses(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.for_each_function_mut(|func| strip_op_list(&mut func.ops));
        strip_op_list(&mut unit.create);
        strip_op_list(&mut unit.update);
    }
}

fn strip_op_list<T: IrOp>(ops: &mut OpArena<T>) {
    ops.for_each_mut(|_, op| {
        let mut ptr_to_idx: HashMap<usize, usize> = HashMap::new();
        let mut required: HashSet<usize> = HashSet::new();
        let mut has_parens = false;
        let mut idx = 0usize;
        op.visit_expressions(
            &mut |expr, _flags| {
                if matches!(expr, OutputExpr::Parenthesized(_)) {
                    has_parens = true;
                }
                ptr_to_idx.insert(expr as *const OutputExpr as usize, idx);
                collect_required_parens(expr, &ptr_to_idx, &mut required);
                idx += 1;
            },
            VisitorContextFlag::NONE,
        );
        if !has_parens {
            return;
        }
        let mut idx = 0usize;
        op.transform_expressions(
            &mut |expr, _flags| {
                let current = idx;
                idx += 1;
                match expr {
                    OutputExpr::Parenthesized(inner) if !required.contains(&current) => *inner,
                    other => other,
                }
            },
            VisitorContextFlag::NONE,
        );
    });
}

/// Strips non-required parentheses from a standalone `OutputExpr` using the same two-pass
/// analysis as [`phase_strip_nonrequired_parentheses`].
pub fn strip_expr(mut expr: OutputExpr) -> OutputExpr {
    let mut ptr_to_idx: HashMap<usize, usize> = HashMap::new();
    let mut required: HashSet<usize> = HashSet::new();
    let mut has_parens = false;
    let mut idx = 0usize;
    visit_expressions_in_expression(
        &expr,
        &mut |e, _flags| {
            if matches!(e, OutputExpr::Parenthesized(_)) {
                has_parens = true;
            }
            ptr_to_idx.insert(e as *const OutputExpr as usize, idx);
            collect_required_parens(e, &ptr_to_idx, &mut required);
            idx += 1;
        },
        VisitorContextFlag::NONE,
    );
    if !has_parens {
        return expr;
    }
    let mut idx = 0usize;
    transform_expressions_in_expression(
        &mut expr,
        &mut |e, _flags| {
            let current = idx;
            idx += 1;
            match e {
                OutputExpr::Parenthesized(inner) if !required.contains(&current) => *inner,
                other => other,
            }
        },
        VisitorContextFlag::NONE,
    );
    expr
}

fn mark_required(
    target: &OutputExpr,
    ptr_to_idx: &HashMap<usize, usize>,
    required: &mut HashSet<usize>,
) {
    let target = target.unwrap_span();
    if let Some(&idx) = ptr_to_idx.get(&(target as *const OutputExpr as usize)) {
        required.insert(idx);
    }
}

fn collect_required_parens(
    expr: &OutputExpr,
    ptr_to_idx: &HashMap<usize, usize>,
    required: &mut HashSet<usize>,
) {
    match expr {
        OutputExpr::BinaryOperatorExpr { op, lhs, rhs } => {
            check_arrow_function_operand_parens(*op, lhs, rhs, ptr_to_idx, required);
            match op {
                BinaryOperator::Exponentiation => {
                    check_exponentiation_parens(lhs, ptr_to_idx, required);
                }
                BinaryOperator::NullishCoalesce => {
                    check_nullish_coalescing_parens(lhs, rhs, ptr_to_idx, required);
                }
                // These 2 cases can be dropped if the regression introduced in TS 5.9.2 is fixed;
                // see https://github.com/microsoft/TypeScript/issues/62307.
                BinaryOperator::And | BinaryOperator::Or => {
                    check_and_or_parens(lhs, ptr_to_idx, required);
                }
                _ => {}
            }
        }
        OutputExpr::ReadProp(prop) => {
            check_target_parens(&prop.receiver, ptr_to_idx, required);
        }
        OutputExpr::ReadKey(key) => {
            check_target_parens(&key.receiver, ptr_to_idx, required);
        }
        OutputExpr::InvokeFunctionExpr { fn_expr, .. } => {
            check_target_parens(fn_expr, ptr_to_idx, required);
        }
        OutputExpr::TaggedTemplateLiteral { tag, .. } => {
            check_target_parens(tag, ptr_to_idx, required);
        }
        _ => {}
    }
}

fn check_exponentiation_parens(
    lhs: &OutputExpr,
    ptr_to_idx: &HashMap<usize, usize>,
    required: &mut HashSet<usize>,
) {
    if let OutputExpr::Parenthesized(inner) = lhs.unwrap_span() {
        let inner = inner.unwrap_span();
        if is_unary_operator_expr(inner) || is_unary_like_expr(inner) {
            mark_required(lhs, ptr_to_idx, required);
        }
    }
}

fn check_nullish_coalescing_parens(
    lhs: &OutputExpr,
    rhs: &OutputExpr,
    ptr_to_idx: &HashMap<usize, usize>,
    required: &mut HashSet<usize>,
) {
    for operand in [lhs, rhs] {
        if let OutputExpr::Parenthesized(inner) = operand.unwrap_span() {
            let inner = inner.unwrap_span();
            if is_logical_and_or(inner) || matches!(inner, OutputExpr::ConditionalExpr { .. }) {
                mark_required(operand, ptr_to_idx, required);
            }
        }
    }
}

fn check_and_or_parens(
    lhs: &OutputExpr,
    ptr_to_idx: &HashMap<usize, usize>,
    required: &mut HashSet<usize>,
) {
    if let OutputExpr::Parenthesized(inner) = lhs.unwrap_span() {
        if matches!(
            inner.unwrap_span(),
            OutputExpr::BinaryOperatorExpr {
                op: BinaryOperator::NullishCoalesce,
                ..
            }
        ) {
            mark_required(lhs, ptr_to_idx, required);
        }
    }
}

fn check_target_parens(
    target: &OutputExpr,
    ptr_to_idx: &HashMap<usize, usize>,
    required: &mut HashSet<usize>,
) {
    if let OutputExpr::Parenthesized(inner) = target.unwrap_span() {
        let inner = inner.unwrap_span();
        if is_unary_like_expr(inner)
            || matches!(
                inner,
                OutputExpr::ArrowFunctionExpr { .. }
                    | OutputExpr::Literal(LiteralValue::Number(_))
            )
        {
            mark_required(target, ptr_to_idx, required);
        }
    }
}

fn check_arrow_function_operand_parens(
    op: BinaryOperator,
    lhs: &OutputExpr,
    rhs: &OutputExpr,
    ptr_to_idx: &HashMap<usize, usize>,
    required: &mut HashSet<usize>,
) {
    if let OutputExpr::Parenthesized(inner) = lhs.unwrap_span() {
        if matches!(inner.unwrap_span(), OutputExpr::ArrowFunctionExpr { .. }) {
            mark_required(lhs, ptr_to_idx, required);
        }
    }
    if !op.is_assignment() {
        if let OutputExpr::Parenthesized(inner) = rhs.unwrap_span() {
            if matches!(inner.unwrap_span(), OutputExpr::ArrowFunctionExpr { .. }) {
                mark_required(rhs, ptr_to_idx, required);
            }
        }
    }
}

fn is_logical_and_or(expr: &OutputExpr) -> bool {
    matches!(
        expr,
        OutputExpr::BinaryOperatorExpr {
            op: BinaryOperator::And | BinaryOperator::Or,
            ..
        }
    )
}

fn is_unary_operator_expr(expr: &OutputExpr) -> bool {
    matches!(
        expr,
        OutputExpr::UnaryOperator(u) if matches!(u.op, UnaryOperator::Minus | UnaryOperator::Plus)
    )
}

fn is_unary_like_expr(expr: &OutputExpr) -> bool {
    matches!(
        expr,
        OutputExpr::UnaryOperator(u)
            if matches!(
                u.op,
                UnaryOperator::Not | UnaryOperator::Typeof | UnaryOperator::Void
            )
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::{FnParam, SourceSpan, UnaryOperatorExpr};
    use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile, ParseSourceSpan};
    use std::sync::Arc;

    fn dummy_span() -> SourceSpan {
        let file = ParseSourceFile::new("test", "t.html");
        SourceSpan::new(ParseSourceSpan::new(
            ParseLocation::new(Arc::clone(&file), 0, 0, 0),
            ParseLocation::new(file, 4, 0, 4),
        ))
    }

    #[test]
    fn strips_unnecessary_binary_and_unary_parens() {
        let expr = OutputExpr::parenthesized(OutputExpr::binary(
            BinaryOperator::Plus,
            OutputExpr::variable("a"),
            OutputExpr::number(1.0),
        ));
        assert_eq!(
            strip_expr(expr),
            OutputExpr::binary(
                BinaryOperator::Plus,
                OutputExpr::variable("a"),
                OutputExpr::number(1.0),
            )
        );

        let unary = OutputExpr::parenthesized(OutputExpr::UnaryOperator(UnaryOperatorExpr {
            op: UnaryOperator::Minus,
            expr: Box::new(OutputExpr::number(2.0)),
            is_prefix: true,
        }));
        assert!(matches!(strip_expr(unary), OutputExpr::UnaryOperator(_)));
    }

    #[test]
    fn preserves_required_parens_for_all_five_upstream_rules() {
        // 1. Exponentiation base with unary / unary-like operator (even through WithSourceSpan).
        let exp = OutputExpr::binary(
            BinaryOperator::Exponentiation,
            OutputExpr::parenthesized(OutputExpr::UnaryOperator(UnaryOperatorExpr {
                op: UnaryOperator::Minus,
                expr: Box::new(OutputExpr::number(2.0)),
                is_prefix: true,
            }))
            .with_span(dummy_span()),
            OutputExpr::number(3.0),
        );
        let stripped = strip_expr(exp);
        let OutputExpr::BinaryOperatorExpr { lhs, .. } = &stripped else {
            panic!("expected binary expr");
        };
        assert!(matches!(lhs.unwrap_span(), OutputExpr::Parenthesized(_)));

        // 2. Nullish coalescing with && / || / conditional.
        let nc = OutputExpr::binary(
            BinaryOperator::NullishCoalesce,
            OutputExpr::parenthesized(OutputExpr::conditional(
                OutputExpr::variable("a"),
                OutputExpr::variable("b"),
                OutputExpr::variable("c"),
            )),
            OutputExpr::parenthesized(OutputExpr::binary(
                BinaryOperator::And,
                OutputExpr::variable("d"),
                OutputExpr::variable("e"),
            )),
        );
        let stripped = strip_expr(nc);
        let OutputExpr::BinaryOperatorExpr { lhs, rhs, .. } = &stripped else {
            panic!("expected binary expr");
        };
        assert!(matches!(lhs.unwrap_span(), OutputExpr::Parenthesized(_)));
        assert!(matches!(rhs.unwrap_span(), OutputExpr::Parenthesized(_)));

        // 3. && / || with ?? on lhs.
        let and_nc = OutputExpr::binary(
            BinaryOperator::And,
            OutputExpr::parenthesized(OutputExpr::binary(
                BinaryOperator::NullishCoalesce,
                OutputExpr::variable("a"),
                OutputExpr::variable("b"),
            )),
            OutputExpr::variable("c"),
        );
        let stripped = strip_expr(and_nc);
        let OutputExpr::BinaryOperatorExpr { lhs, .. } = &stripped else {
            panic!("expected binary expr");
        };
        assert!(matches!(lhs.unwrap_span(), OutputExpr::Parenthesized(_)));

        // 4. Arrow function operands of binary operators (kept on non-assignment, stripped on assignment rhs).
        let arrow = OutputExpr::arrow_function(vec![FnParam::new("x")], OutputExpr::variable("x"), None);
        let bin_or = OutputExpr::binary(
            BinaryOperator::Or,
            OutputExpr::parenthesized(arrow.clone()),
            OutputExpr::parenthesized(arrow.clone()),
        );
        let stripped = strip_expr(bin_or);
        let OutputExpr::BinaryOperatorExpr { lhs, rhs, .. } = &stripped else {
            panic!("expected binary expr");
        };
        assert!(matches!(lhs.unwrap_span(), OutputExpr::Parenthesized(_)));
        assert!(matches!(rhs.unwrap_span(), OutputExpr::Parenthesized(_)));

        let assign_arrow = OutputExpr::binary(
            BinaryOperator::Assign,
            OutputExpr::variable("f"),
            OutputExpr::parenthesized(arrow.clone()),
        );
        let stripped = strip_expr(assign_arrow);
        let OutputExpr::BinaryOperatorExpr { rhs, .. } = &stripped else {
            panic!("expected binary expr");
        };
        assert!(matches!(rhs.unwrap_span(), OutputExpr::ArrowFunctionExpr { .. }));

        // 5. Target parens: (!a).b, (1).toString(), (() => x)().
        let not_prop = OutputExpr::read_prop(
            OutputExpr::parenthesized(OutputExpr::UnaryOperator(UnaryOperatorExpr {
                op: UnaryOperator::Not,
                expr: Box::new(OutputExpr::variable("a")),
                is_prefix: true,
            })),
            "b",
        );
        let OutputExpr::ReadProp(rp) = strip_expr(not_prop) else {
            panic!("expected read prop");
        };
        assert!(matches!(rp.receiver.unwrap_span(), OutputExpr::Parenthesized(_)));

        let num_prop = OutputExpr::read_prop(OutputExpr::parenthesized(OutputExpr::number(1.0)), "toString");
        let OutputExpr::ReadProp(rp) = strip_expr(num_prop) else {
            panic!("expected read prop");
        };
        assert!(matches!(rp.receiver.unwrap_span(), OutputExpr::Parenthesized(_)));

        let call_arrow = OutputExpr::call(OutputExpr::parenthesized(arrow), vec![]);
        let OutputExpr::InvokeFunctionExpr { fn_expr, .. } = strip_expr(call_arrow) else {
            panic!("expected invoke");
        };
        assert!(matches!(fn_expr.unwrap_span(), OutputExpr::Parenthesized(_)));
    }
}
