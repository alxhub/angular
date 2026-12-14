//! Phase: Expand Safe Reads (port of upstream `phases/expand_safe_reads.ts`).
//!
//! Safe read expressions such as `a?.b` have different semantics in Angular templates as compared
//! to JavaScript. In particular, they default to `null` instead of `undefined`. This phase finds
//! all unresolved safe read expressions, and converts them into the appropriate output AST reads,
//! guarded by null checks, when the legacy semantics apply (with `legacyOptionalChaining`, or
//! inside `$safeNavigationMigration(...)`). Otherwise safe reads stay native optional chains.
//! Temporaries are generated where needed so that guards are not evaluated twice.

use std::collections::HashSet;

use crate::compilation::{ComponentCompilationJob, XrefIdAllocator};
use crate::ir::{transform_expressions_in_expression, VisitorContextFlag, XrefId};
use crate::output::{BinaryOperator, OutputExpr, ReadKeyExpr, ReadPropExpr};

/// What the safe transform needs from the job (upstream `SafeTransformContext`).
struct SafeTransformContext<'a> {
    legacy_optional_chaining: bool,
    xref_ids: &'a mut XrefIdAllocator,
}

pub fn phase_expand_safe_reads(job: &mut ComponentCompilationJob) {
    let mut ctx = SafeTransformContext {
        legacy_optional_chaining: job.legacy_optional_chaining,
        xref_ids: &mut job.xref_ids,
    };
    for unit in std::iter::once(&mut job.root).chain(job.views.values_mut()) {
        // Upstream applies both transforms to each op of `unit.ops()` in turn; applying the safe
        // transform to every op and then the ternary transform to every op is equivalent, since
        // the transforms of one op don't depend on other ops.
        unit.transform_ops(
            &mut |e, flags| safe_transform(e, &mut ctx, flags),
            VisitorContextFlag::NONE,
        );
        unit.transform_ops(
            &mut |e, _flags| ternary_transform(e),
            VisitorContextFlag::NONE,
        );
    }
}

/// Upstream `needsTemporaryInSafeAccess`: whether a guard must be stored in a temporary to avoid
/// evaluating it twice.
fn needs_temporary_in_safe_access(e: &OutputExpr) -> bool {
    // TODO: We probably want to use an expression visitor to recursively visit all descendents.
    // However, that would potentially do a lot of extra work (because it cannot short circuit),
    // so we implement the logic ourselves for now.
    match e {
        OutputExpr::UnaryOperator(unary) => needs_temporary_in_safe_access(&unary.expr),
        OutputExpr::BinaryOperatorExpr { lhs, rhs, .. } => {
            needs_temporary_in_safe_access(lhs) || needs_temporary_in_safe_access(rhs)
        }
        OutputExpr::ConditionalExpr {
            condition,
            true_expr,
            false_expr,
        } => {
            needs_temporary_in_safe_access(false_expr)
                || needs_temporary_in_safe_access(condition)
                || needs_temporary_in_safe_access(true_expr)
        }
        OutputExpr::AssignTemporary { expr, .. } => needs_temporary_in_safe_access(expr),
        // A plain property or keyed read (a safe read, upstream's `SafePropertyReadExpr` and
        // `SafeKeyedReadExpr`, is a different expression kind and needs no temporary).
        OutputExpr::ReadProp(prop) if !prop.optional => {
            needs_temporary_in_safe_access(&prop.receiver)
        }
        OutputExpr::ReadKey(key) if !key.optional => {
            needs_temporary_in_safe_access(&key.receiver)
                || needs_temporary_in_safe_access(&key.index)
        }
        OutputExpr::Parenthesized(inner)
        | OutputExpr::SafeNavigationMigration(inner)
        | OutputExpr::WithSourceSpan { expr: inner, .. } => needs_temporary_in_safe_access(inner),
        OutputExpr::InvokeFunctionExpr { .. }
        | OutputExpr::LiteralArray(_)
        | OutputExpr::LiteralMap(_)
        | OutputExpr::PipeBind { .. } => true,
        _ => false,
    }
}

/// Upstream `temporariesIn`: the temporaries assigned in an expression.
fn temporaries_in(e: &mut OutputExpr) -> HashSet<XrefId> {
    let mut temporaries = HashSet::new();
    transform_expressions_in_expression(
        e,
        &mut |e, _flags| {
            if let OutputExpr::AssignTemporary { xref, .. } = &e {
                temporaries.insert(*xref);
            }
            e
        },
        VisitorContextFlag::NONE,
    );
    temporaries
}

/// Upstream `eliminateTemporaryAssignments`: in a copy of a guard, replaces the assignments of
/// temporaries already assigned in the guard with reads of them.
fn eliminate_temporary_assignments(e: &mut OutputExpr, tmps: &HashSet<XrefId>) {
    transform_expressions_in_expression(
        e,
        &mut |e, _flags| match e {
            OutputExpr::AssignTemporary { xref, .. } if tmps.contains(&xref) => {
                let read = OutputExpr::read_temporary(xref);
                OutputExpr::assign_temporary(read, xref)
            }
            other => other,
        },
        VisitorContextFlag::NONE,
    );
}

/// Creates a safe ternary expression, and creates a temporary variable if needed (upstream
/// `safeTernaryWithTemporary`).
fn safe_ternary_with_temporary(
    guard: OutputExpr,
    body: impl FnOnce(OutputExpr) -> OutputExpr,
    ctx: &mut SafeTransformContext<'_>,
) -> OutputExpr {
    let (guard, read) = if needs_temporary_in_safe_access(&guard) {
        let xref = ctx.xref_ids.allocate();
        (
            OutputExpr::assign_temporary(guard, xref),
            OutputExpr::read_temporary(xref),
        )
    } else {
        let mut guard = guard;
        let mut read = guard.clone();
        let tmps = temporaries_in(&mut guard);
        eliminate_temporary_assignments(&mut read, &tmps);
        (guard, read)
    };
    OutputExpr::safe_ternary(guard, body(read))
}

/// Whether an expression is an access (a read or a call) of its receiver (upstream
/// `isAccessExpression`).
fn is_access_expression(e: &OutputExpr) -> bool {
    matches!(
        e.unwrap_span(),
        OutputExpr::ReadProp(_) | OutputExpr::ReadKey(_) | OutputExpr::InvokeFunctionExpr { .. }
    )
}

/// An access of a receiver: a call, a property read or a keyed read.
enum Access {
    Call(Vec<OutputExpr>, crate::output::SourceSpan),
    Prop(String),
    Key(OutputExpr),
}

impl Access {
    /// The access applied to a new receiver (upstream `callFn` / `prop` / `key`).
    fn apply(self, receiver: OutputExpr) -> OutputExpr {
        match self {
            Access::Call(args, span) => OutputExpr::call(receiver, args).with_span(span),
            Access::Prop(name) => OutputExpr::read_prop(receiver, name),
            Access::Key(index) => OutputExpr::read_key(receiver, index),
        }
    }
}

/// Splits an access expression into its receiver, the access, and whether the access is safe
/// (upstream `isSafeAccessExpression`).
fn decompose_access(mut e: OutputExpr) -> (OutputExpr, Access, bool) {
    let mut span = crate::output::SourceSpan::default();
    while let OutputExpr::WithSourceSpan { expr, span: s } = e {
        if !span.is_some() {
            span = s;
        }
        e = *expr;
    }
    match e {
        OutputExpr::InvokeFunctionExpr {
            fn_expr,
            args,
            optional,
        } => (*fn_expr, Access::Call(args, span), optional),
        OutputExpr::ReadProp(ReadPropExpr {
            receiver,
            name,
            optional,
        }) => (*receiver, Access::Prop(name), optional),
        OutputExpr::ReadKey(ReadKeyExpr {
            receiver,
            index,
            optional,
        }) => (*receiver, Access::Key(*index), optional),
        _ => unreachable!("not an access expression"),
    }
}

/// The deepest safe ternary nested in the `expr` of a safe ternary (upstream
/// `deepestSafeTernary`, once the receiver is known to be a safe ternary).
fn deepest_safe_ternary(st: &mut OutputExpr) -> &mut OutputExpr {
    let is_deepest = match st {
        OutputExpr::SafeTernary { expr, .. } => !matches!(**expr, OutputExpr::SafeTernary { .. }),
        _ => unreachable!("not a safe ternary"),
    };
    if is_deepest {
        return st;
    }
    let OutputExpr::SafeTernary { expr, .. } = st else {
        unreachable!()
    };
    deepest_safe_ternary(expr)
}

/// Upstream `safeTransform`.
fn safe_transform(
    e: OutputExpr,
    ctx: &mut SafeTransformContext<'_>,
    flags: VisitorContextFlag,
) -> OutputExpr {
    if let OutputExpr::SafeNavigationMigration(inner) = e {
        return *inner;
    }

    if matches!(e.unwrap_span(), OutputExpr::SafeTernary { .. }) {
        let mut inner = e;
        while let OutputExpr::WithSourceSpan { expr, .. } = inner {
            inner = *expr;
        }
        return inner;
    }

    let use_null_semantics = ctx.legacy_optional_chaining
        || flags.contains(VisitorContextFlag::IN_SAFE_NAVIGATION_MIGRATION);
    if !use_null_semantics {
        // Safe reads stay native optional chains.
        return e;
    }

    if !is_access_expression(&e) {
        return e;
    }

    let (mut receiver, access, is_safe) = decompose_access(e);
    if matches!(receiver, OutputExpr::SafeTernary { .. }) {
        // Extend the deepest safe ternary of the receiver with this access, and return the
        // receiver.
        let dst = deepest_safe_ternary(&mut receiver);
        let OutputExpr::SafeTernary { expr: dst_expr, .. } = dst else {
            unreachable!()
        };
        let inner = std::mem::take(&mut **dst_expr);
        **dst_expr = if is_safe {
            safe_ternary_with_temporary(inner, |r| access.apply(r), ctx)
        } else {
            access.apply(inner)
        };
        return receiver;
    }

    if is_safe {
        return safe_ternary_with_temporary(receiver, |r| access.apply(r), ctx);
    }
    access.apply(receiver)
}

/// Upstream `ternaryTransform`: turns a safe ternary into a null check.
fn ternary_transform(e: OutputExpr) -> OutputExpr {
    let OutputExpr::SafeTernary { guard, expr } = e else {
        return e;
    };
    OutputExpr::parenthesized(OutputExpr::conditional(
        OutputExpr::binary(BinaryOperator::Equals, *guard, OutputExpr::null()),
        OutputExpr::null(),
        *expr,
    ))
}
