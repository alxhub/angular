//! Generic traversal of the expressions held by IR operations (port of the visitor half of
//! upstream `ir/src/expression.ts`: `VisitorContextFlag`, `transformExpressionsInOp`,
//! `transformExpressionsInExpression`, `transformExpressionsInStatement` and
//! `visitExpressionsInOp`).
//!
//! Transforms are applied post-order: the children of an expression are transformed before the
//! expression itself is handed to the transform, exactly as upstream. Visits use the same order.

use super::arena::OpArena;
use super::ops::{CreateOp, UpdateOp};
use super::variable::VariableOp;
use crate::output::{OutputExpr, OutputLiteralMapEntry, OutputStmt, RestoreViewTarget};

/// Flags describing the context in which an expression is visited (upstream
/// `VisitorContextFlag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VisitorContextFlag(u8);

impl VisitorContextFlag {
    pub const NONE: Self = Self(0b0000);
    /// The expression is inside an op nested in another op (a listener handler, a `track`
    /// function or an arrow function), or inside a nested function.
    pub const IN_CHILD_OPERATION: Self = Self(0b0001);
    /// The expression is inside the ops of an extracted arrow function.
    pub const IN_ARROW_FUNCTION_OPERATION: Self = Self(0b0010);
    /// The expression is inside a `$safeNavigationMigration(...)` call.
    pub const IN_SAFE_NAVIGATION_MIGRATION: Self = Self(0b0100);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl std::ops::BitOr for VisitorContextFlag {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// A transform applied to every expression in an op (upstream `ExpressionTransform`).
pub type ExpressionTransform<'a> = dyn FnMut(OutputExpr, VisitorContextFlag) -> OutputExpr + 'a;

/// A visitor applied to every expression in an op. `'e` is the lifetime of the visited
/// expressions, so that a visitor may keep references to them.
pub type ExpressionVisitor<'a, 'e> = dyn FnMut(&'e OutputExpr, VisitorContextFlag) + 'a;

/// Transforms all expressions in the given expression tree, children first, returning nothing as
/// the root is replaced in place (upstream `transformExpressionsInExpression`).
/// Upstream `isStringLiteral`: the value of a string literal expression.
pub fn is_string_literal(expr: &OutputExpr) -> Option<&str> {
    match expr.unwrap_span() {
        OutputExpr::Literal(crate::output::LiteralValue::String(value))
        | OutputExpr::Literal(crate::output::LiteralValue::SingleQuoteString(value)) => Some(value),
        _ => None,
    }
}

pub fn transform_expressions_in_expression(
    expr: &mut OutputExpr,
    transform: &mut ExpressionTransform<'_>,
    flags: VisitorContextFlag,
) {
    transform_children(expr, transform, flags);
    let taken = std::mem::take(expr);
    *expr = transform(taken, flags);
}

fn transform_box(
    expr: &mut OutputExpr,
    transform: &mut ExpressionTransform<'_>,
    flags: VisitorContextFlag,
) {
    transform_expressions_in_expression(expr, transform, flags);
}

fn transform_children(
    expr: &mut OutputExpr,
    transform: &mut ExpressionTransform<'_>,
    flags: VisitorContextFlag,
) {
    match expr {
        OutputExpr::BinaryOperatorExpr { lhs, rhs, .. } => {
            transform_box(lhs, transform, flags);
            transform_box(rhs, transform, flags);
        }
        OutputExpr::UnaryOperator(unary) => transform_box(&mut unary.expr, transform, flags),
        OutputExpr::ReadProp(prop) => transform_box(&mut prop.receiver, transform, flags),
        OutputExpr::ReadKey(key) => {
            transform_box(&mut key.receiver, transform, flags);
            transform_box(&mut key.index, transform, flags);
        }
        OutputExpr::InvokeFunctionExpr { fn_expr, args, .. } => {
            transform_box(fn_expr, transform, flags);
            for arg in args {
                transform_expressions_in_expression(arg, transform, flags);
            }
        }
        OutputExpr::InstantiateExpr { class_expr, args } => {
            transform_box(class_expr, transform, flags);
            for arg in args {
                transform_expressions_in_expression(arg, transform, flags);
            }
        }
        OutputExpr::LiteralArray(entries) => {
            for entry in entries {
                transform_expressions_in_expression(entry, transform, flags);
            }
        }
        OutputExpr::LiteralMap(entries) => {
            for entry in entries {
                match entry {
                    OutputLiteralMapEntry::Property { value, .. } => {
                        transform_expressions_in_expression(value, transform, flags);
                    }
                    OutputLiteralMapEntry::Spread(value) => {
                        transform_expressions_in_expression(value, transform, flags);
                    }
                }
            }
        }
        OutputExpr::ConditionalExpr {
            condition,
            true_expr,
            false_expr,
        } => {
            transform_box(condition, transform, flags);
            transform_box(true_expr, transform, flags);
            transform_box(false_expr, transform, flags);
        }
        OutputExpr::TaggedTemplateLiteral { tag, template } => {
            transform_box(tag, transform, flags);
            // Upstream transforms the expressions of the template literal, not the literal itself.
            if let OutputExpr::TemplateLiteral { expressions, .. } = &mut **template {
                for e in expressions {
                    transform_expressions_in_expression(e, transform, flags);
                }
            } else {
                transform_box(template, transform, flags);
            }
        }
        OutputExpr::ArrowFunctionExpr { body, .. } => {
            transform_box(
                body,
                transform,
                flags | VisitorContextFlag::IN_CHILD_OPERATION,
            );
        }
        OutputExpr::TemplateLiteral { expressions, .. } => {
            for e in expressions {
                transform_expressions_in_expression(e, transform, flags);
            }
        }
        OutputExpr::Parenthesized(inner) | OutputExpr::Spread(inner) => {
            transform_box(inner, transform, flags);
        }
        OutputExpr::FunctionExpr { body, .. } => {
            for stmt in body {
                transform_expressions_in_statement(stmt, transform, flags);
            }
        }
        OutputExpr::Block(stmts) => {
            for stmt in stmts {
                transform_expressions_in_statement(
                    stmt,
                    transform,
                    flags | VisitorContextFlag::IN_CHILD_OPERATION,
                );
            }
        }
        // IR expressions (`transformInternalExpressions`).
        OutputExpr::StoreLet { value, .. } => transform_box(value, transform, flags),
        OutputExpr::RestoreView(RestoreViewTarget::Dynamic(view)) => {
            transform_box(view, transform, flags);
        }
        OutputExpr::ResetView(inner) => transform_box(inner, transform, flags),
        OutputExpr::TwoWayBindingSet { target, value } => {
            transform_box(target, transform, flags);
            transform_box(value, transform, flags);
        }
        OutputExpr::PureFunctionExpr { fn_expr, args, .. } => {
            if let Some(body) = fn_expr {
                transform_box(
                    body,
                    transform,
                    flags | VisitorContextFlag::IN_CHILD_OPERATION,
                );
            }
            for arg in args {
                transform_expressions_in_expression(arg, transform, flags);
            }
        }
        OutputExpr::PipeBind { exp, args, .. } => {
            transform_box(exp, transform, flags);
            for arg in args {
                transform_expressions_in_expression(arg, transform, flags);
            }
        }
        OutputExpr::PipeBindVariadic { args_expr, .. } => {
            transform_box(args_expr, transform, flags);
        }
        OutputExpr::SafeNavigationMigration(inner) => transform_box(
            inner,
            transform,
            flags | VisitorContextFlag::IN_SAFE_NAVIGATION_MIGRATION,
        ),
        OutputExpr::SafeTernary { guard, expr } => {
            transform_box(guard, transform, flags);
            transform_box(expr, transform, flags);
        }
        OutputExpr::AssignTemporary { expr, .. } => transform_box(expr, transform, flags),
        OutputExpr::ConstCollected(inner) => {
            // Upstream `ConstCollectedExpr` applies the transform to its direct child only.
            let taken = std::mem::take(&mut **inner);
            **inner = transform(taken, flags);
        }
        OutputExpr::IrArrowFunction(func) => {
            transform_expressions_in_op_list(
                &mut func.ops,
                transform,
                flags
                    | VisitorContextFlag::IN_CHILD_OPERATION
                    | VisitorContextFlag::IN_ARROW_FUNCTION_OPERATION,
            );
        }
        OutputExpr::Interpolation { expressions, .. } => {
            for e in expressions {
                transform_expressions_in_expression(e, transform, flags);
            }
        }
        OutputExpr::WithLeadingComments { expr, .. } => transform_box(expr, transform, flags),
        OutputExpr::WithSourceSpan { expr, .. } => transform_box(expr, transform, flags),
        OutputExpr::LocalizedString(loc) => {
            for e in &mut loc.expressions {
                transform_expressions_in_expression(e, transform, flags);
            }
        }
        OutputExpr::Empty
        | OutputExpr::DynamicImport(_)
        | OutputExpr::ReadVar(_)
        | OutputExpr::Literal(_)
        | OutputExpr::RegularExpression { .. }
        | OutputExpr::ExternalExpr { .. }
        | OutputExpr::WrappedNodeExpr(_)
        | OutputExpr::ContextLetReference { .. }
        | OutputExpr::Reference { .. }
        | OutputExpr::ReadTemporary { .. }
        | OutputExpr::LexicalRead(_)
        | OutputExpr::Context(_)
        | OutputExpr::BoundaryState(_)
        | OutputExpr::Invalid
        | OutputExpr::ReadVariable { .. }
        | OutputExpr::NextContext { .. }
        | OutputExpr::GetCurrentView
        | OutputExpr::RestoreView(RestoreViewTarget::Static(_))
        | OutputExpr::TrackContext(_)
        | OutputExpr::SlotLiteral(_)
        | OutputExpr::ForeignContent { .. } => {}
    }
}

/// Transforms all expressions in the given statement (upstream
/// `transformExpressionsInStatement`).
pub fn transform_expressions_in_statement(
    stmt: &mut OutputStmt,
    transform: &mut ExpressionTransform<'_>,
    flags: VisitorContextFlag,
) {
    match stmt {
        OutputStmt::ExpressionStmt(expr) => {
            transform_expressions_in_expression(expr, transform, flags);
        }
        OutputStmt::ReturnStmt { value, .. } => {
            if let Some(value) = value {
                transform_expressions_in_expression(value, transform, flags);
            }
        }
        OutputStmt::DeclareVarStmt { value, .. } => {
            if let Some(value) = value {
                transform_expressions_in_expression(value, transform, flags);
            }
        }
        OutputStmt::IfStmt {
            condition,
            true_case,
            false_case,
        } => {
            transform_expressions_in_expression(condition, transform, flags);
            for s in true_case {
                transform_expressions_in_statement(s, transform, flags);
            }
            for s in false_case {
                transform_expressions_in_statement(s, transform, flags);
            }
        }
        OutputStmt::DeclareFnStmt { body, .. } => {
            for s in body {
                transform_expressions_in_statement(s, transform, flags);
            }
        }
        OutputStmt::Comment(_) => {}
    }
}

/// Transforms the expressions of every op in a list.
pub fn transform_expressions_in_op_list<T: IrOp>(
    ops: &mut OpArena<T>,
    transform: &mut ExpressionTransform<'_>,
    flags: VisitorContextFlag,
) {
    ops.for_each_mut(|_, op| op.transform_expressions(transform, flags));
}

/// Visits all expressions in the given expression tree, children first.
pub fn visit_expressions_in_expression<'e>(
    expr: &'e OutputExpr,
    visitor: &mut ExpressionVisitor<'_, 'e>,
    flags: VisitorContextFlag,
) {
    visit_children(expr, visitor, flags);
    visitor(expr, flags);
}

fn visit_children<'e>(
    expr: &'e OutputExpr,
    visitor: &mut ExpressionVisitor<'_, 'e>,
    flags: VisitorContextFlag,
) {
    fn visit<'e>(e: &'e OutputExpr, f: VisitorContextFlag, v: &mut ExpressionVisitor<'_, 'e>) {
        visit_expressions_in_expression(e, v, f)
    }
    match expr {
        OutputExpr::BinaryOperatorExpr { lhs, rhs, .. } => {
            visit(lhs, flags, visitor);
            visit(rhs, flags, visitor);
        }
        OutputExpr::UnaryOperator(unary) => visit(&unary.expr, flags, visitor),
        OutputExpr::ReadProp(prop) => visit(&prop.receiver, flags, visitor),
        OutputExpr::ReadKey(key) => {
            visit(&key.receiver, flags, visitor);
            visit(&key.index, flags, visitor);
        }
        OutputExpr::InvokeFunctionExpr { fn_expr, args, .. } => {
            visit(fn_expr, flags, visitor);
            for arg in args {
                visit(arg, flags, visitor);
            }
        }
        OutputExpr::InstantiateExpr { class_expr, args } => {
            visit(class_expr, flags, visitor);
            for arg in args {
                visit(arg, flags, visitor);
            }
        }
        OutputExpr::LiteralArray(entries) => {
            for entry in entries {
                visit(entry, flags, visitor);
            }
        }
        OutputExpr::LiteralMap(entries) => {
            for entry in entries {
                match entry {
                    OutputLiteralMapEntry::Property { value, .. } => visit(value, flags, visitor),
                    OutputLiteralMapEntry::Spread(value) => visit(value, flags, visitor),
                }
            }
        }
        OutputExpr::ConditionalExpr {
            condition,
            true_expr,
            false_expr,
        } => {
            visit(condition, flags, visitor);
            visit(true_expr, flags, visitor);
            visit(false_expr, flags, visitor);
        }
        OutputExpr::TaggedTemplateLiteral { tag, template } => {
            visit(tag, flags, visitor);
            if let OutputExpr::TemplateLiteral { expressions, .. } = &**template {
                for e in expressions {
                    visit(e, flags, visitor);
                }
            } else {
                visit(template, flags, visitor);
            }
        }
        OutputExpr::ArrowFunctionExpr { body, .. } => {
            visit(
                body,
                flags | VisitorContextFlag::IN_CHILD_OPERATION,
                visitor,
            );
        }
        OutputExpr::TemplateLiteral { expressions, .. } => {
            for e in expressions {
                visit(e, flags, visitor);
            }
        }
        OutputExpr::Parenthesized(inner) | OutputExpr::Spread(inner) => {
            visit(inner, flags, visitor)
        }
        OutputExpr::FunctionExpr { body, .. } => {
            for stmt in body {
                visit_expressions_in_statement(stmt, visitor, flags);
            }
        }
        OutputExpr::Block(stmts) => {
            for stmt in stmts {
                visit_expressions_in_statement(
                    stmt,
                    visitor,
                    flags | VisitorContextFlag::IN_CHILD_OPERATION,
                );
            }
        }
        OutputExpr::StoreLet { value, .. } => visit(value, flags, visitor),
        OutputExpr::RestoreView(RestoreViewTarget::Dynamic(view)) => visit(view, flags, visitor),
        OutputExpr::ResetView(inner) => visit(inner, flags, visitor),
        OutputExpr::TwoWayBindingSet { target, value } => {
            visit(target, flags, visitor);
            visit(value, flags, visitor);
        }
        OutputExpr::PureFunctionExpr { fn_expr, args, .. } => {
            if let Some(body) = fn_expr {
                visit(
                    body,
                    flags | VisitorContextFlag::IN_CHILD_OPERATION,
                    visitor,
                );
            }
            for arg in args {
                visit(arg, flags, visitor);
            }
        }
        OutputExpr::PipeBind { exp, args, .. } => {
            visit(exp, flags, visitor);
            for arg in args {
                visit(arg, flags, visitor);
            }
        }
        OutputExpr::PipeBindVariadic { args_expr, .. } => visit(args_expr, flags, visitor),
        OutputExpr::SafeNavigationMigration(inner) => visit(
            inner,
            flags | VisitorContextFlag::IN_SAFE_NAVIGATION_MIGRATION,
            visitor,
        ),
        OutputExpr::SafeTernary { guard, expr } => {
            visit(guard, flags, visitor);
            visit(expr, flags, visitor);
        }
        OutputExpr::AssignTemporary { expr, .. } => visit(expr, flags, visitor),
        OutputExpr::ConstCollected(inner) => visitor(inner, flags),
        OutputExpr::IrArrowFunction(func) => {
            visit_expressions_in_op_list(
                &func.ops,
                visitor,
                flags
                    | VisitorContextFlag::IN_CHILD_OPERATION
                    | VisitorContextFlag::IN_ARROW_FUNCTION_OPERATION,
            );
        }
        OutputExpr::Interpolation { expressions, .. } => {
            for e in expressions {
                visit(e, flags, visitor);
            }
        }
        OutputExpr::WithLeadingComments { expr, .. } => visit(expr, flags, visitor),
        OutputExpr::WithSourceSpan { expr, .. } => visit(expr, flags, visitor),
        OutputExpr::LocalizedString(loc) => {
            for e in &loc.expressions {
                visit(e, flags, visitor);
            }
        }
        OutputExpr::Empty
        | OutputExpr::DynamicImport(_)
        | OutputExpr::ReadVar(_)
        | OutputExpr::Literal(_)
        | OutputExpr::RegularExpression { .. }
        | OutputExpr::ExternalExpr { .. }
        | OutputExpr::WrappedNodeExpr(_)
        | OutputExpr::ContextLetReference { .. }
        | OutputExpr::Reference { .. }
        | OutputExpr::ReadTemporary { .. }
        | OutputExpr::LexicalRead(_)
        | OutputExpr::Context(_)
        | OutputExpr::BoundaryState(_)
        | OutputExpr::Invalid
        | OutputExpr::ReadVariable { .. }
        | OutputExpr::NextContext { .. }
        | OutputExpr::GetCurrentView
        | OutputExpr::RestoreView(RestoreViewTarget::Static(_))
        | OutputExpr::TrackContext(_)
        | OutputExpr::SlotLiteral(_)
        | OutputExpr::ForeignContent { .. } => {}
    }
}

/// Visits all expressions in the given statement.
pub fn visit_expressions_in_statement<'e>(
    stmt: &'e OutputStmt,
    visitor: &mut ExpressionVisitor<'_, 'e>,
    flags: VisitorContextFlag,
) {
    match stmt {
        OutputStmt::ExpressionStmt(expr) => visit_expressions_in_expression(expr, visitor, flags),
        OutputStmt::ReturnStmt { value, .. } | OutputStmt::DeclareVarStmt { value, .. } => {
            if let Some(value) = value {
                visit_expressions_in_expression(value, visitor, flags);
            }
        }
        OutputStmt::IfStmt {
            condition,
            true_case,
            false_case,
        } => {
            visit_expressions_in_expression(condition, visitor, flags);
            for s in true_case.iter().chain(false_case) {
                visit_expressions_in_statement(s, visitor, flags);
            }
        }
        OutputStmt::DeclareFnStmt { body, .. } => {
            for s in body {
                visit_expressions_in_statement(s, visitor, flags);
            }
        }
        OutputStmt::Comment(_) => {}
    }
}

/// Visits the expressions of every op in a list.
pub fn visit_expressions_in_op_list<'e, T: IrOp>(
    ops: &'e OpArena<T>,
    visitor: &mut ExpressionVisitor<'_, 'e>,
    flags: VisitorContextFlag,
) {
    for op in ops.iter() {
        op.visit_expressions(visitor, flags);
    }
}

/// Operations shared by the create and update op enums, so that phases can be written once for
/// either list as upstream does with `ir.OpList<ir.CreateOp | ir.UpdateOp>`.
pub trait IrOp: Sized {
    /// Wraps a variable declaration in an op of this list.
    fn from_variable(op: VariableOp) -> Self;
    /// Wraps a statement in an op of this list.
    fn from_statement(stmt: OutputStmt) -> Self;
    fn as_variable(&self) -> Option<&VariableOp>;
    fn as_variable_mut(&mut self) -> Option<&mut VariableOp>;
    fn as_statement(&self) -> Option<&OutputStmt>;
    fn as_statement_mut(&mut self) -> Option<&mut OutputStmt>;
    /// The nested op list of a listener (its handler ops) or of a repeater (its `track` ops).
    fn nested_ops(&self) -> Option<&OpArena<UpdateOp>>;
    fn nested_ops_mut(&mut self) -> Option<&mut OpArena<UpdateOp>>;
    /// Whether this op is a listener (upstream `Listener`, `TwoWayListener`, `Animation` and
    /// `AnimationListener` ops), whose handler ops form their own lexical scope.
    fn is_listener_like(&self) -> bool;
    /// Upstream `transformExpressionsInOp`.
    fn transform_expressions(
        &mut self,
        transform: &mut ExpressionTransform<'_>,
        flags: VisitorContextFlag,
    );
    /// Upstream `visitExpressionsInOp`.
    fn visit_expressions<'e>(
        &'e self,
        visitor: &mut ExpressionVisitor<'_, 'e>,
        flags: VisitorContextFlag,
    );
}

fn transform_opt(
    expr: &mut Option<OutputExpr>,
    transform: &mut ExpressionTransform<'_>,
    flags: VisitorContextFlag,
) {
    if let Some(expr) = expr {
        transform_expressions_in_expression(expr, transform, flags);
    }
}

fn visit_opt<'e>(
    expr: &'e Option<OutputExpr>,
    visitor: &mut ExpressionVisitor<'_, 'e>,
    flags: VisitorContextFlag,
) {
    if let Some(expr) = expr {
        visit_expressions_in_expression(expr, visitor, flags);
    }
}

impl IrOp for CreateOp {
    fn from_variable(op: VariableOp) -> Self {
        CreateOp::Variable(op)
    }

    fn from_statement(stmt: OutputStmt) -> Self {
        CreateOp::Statement(stmt)
    }

    fn as_variable(&self) -> Option<&VariableOp> {
        match self {
            CreateOp::Variable(op) => Some(op),
            _ => None,
        }
    }

    fn as_variable_mut(&mut self) -> Option<&mut VariableOp> {
        match self {
            CreateOp::Variable(op) => Some(op),
            _ => None,
        }
    }

    fn as_statement(&self) -> Option<&OutputStmt> {
        match self {
            CreateOp::Statement(stmt) => Some(stmt),
            _ => None,
        }
    }

    fn as_statement_mut(&mut self) -> Option<&mut OutputStmt> {
        match self {
            CreateOp::Statement(stmt) => Some(stmt),
            _ => None,
        }
    }

    fn nested_ops(&self) -> Option<&OpArena<UpdateOp>> {
        match self {
            CreateOp::Listener { handler_ops, .. }
            | CreateOp::TwoWayListener { handler_ops, .. }
            | CreateOp::AnimateEnterListener { handler_ops, .. }
            | CreateOp::AnimateLeaveListener { handler_ops, .. }
            | CreateOp::AnimateEnter {
                value: super::ops::AnimationValue::Handler { handler_ops, .. },
                ..
            }
            | CreateOp::AnimateLeave {
                value: super::ops::AnimationValue::Handler { handler_ops, .. },
                ..
            } => Some(handler_ops),
            CreateOp::RepeaterCreate { track_by_ops, .. } => track_by_ops.as_ref(),
            _ => None,
        }
    }

    fn nested_ops_mut(&mut self) -> Option<&mut OpArena<UpdateOp>> {
        match self {
            CreateOp::Listener { handler_ops, .. }
            | CreateOp::TwoWayListener { handler_ops, .. }
            | CreateOp::AnimateEnterListener { handler_ops, .. }
            | CreateOp::AnimateLeaveListener { handler_ops, .. }
            | CreateOp::AnimateEnter {
                value: super::ops::AnimationValue::Handler { handler_ops, .. },
                ..
            }
            | CreateOp::AnimateLeave {
                value: super::ops::AnimationValue::Handler { handler_ops, .. },
                ..
            } => Some(handler_ops),
            CreateOp::RepeaterCreate { track_by_ops, .. } => track_by_ops.as_mut(),
            _ => None,
        }
    }

    fn is_listener_like(&self) -> bool {
        matches!(
            self,
            CreateOp::Listener { .. }
                | CreateOp::TwoWayListener { .. }
                | CreateOp::AnimateEnterListener { .. }
                | CreateOp::AnimateLeaveListener { .. }
                | CreateOp::AnimateEnter {
                    value: super::ops::AnimationValue::Handler { .. },
                    ..
                }
                | CreateOp::AnimateLeave {
                    value: super::ops::AnimationValue::Handler { .. },
                    ..
                }
        )
    }

    fn transform_expressions(
        &mut self,
        transform: &mut ExpressionTransform<'_>,
        flags: VisitorContextFlag,
    ) {
        use super::ops::AnimationValue;
        match self {
            CreateOp::Listener { handler_ops, .. }
            | CreateOp::TwoWayListener { handler_ops, .. }
            | CreateOp::AnimateEnterListener { handler_ops, .. }
            | CreateOp::AnimateLeaveListener { handler_ops, .. }
            | CreateOp::AnimateEnter {
                value: AnimationValue::Handler { handler_ops, .. },
                ..
            }
            | CreateOp::AnimateLeave {
                value: AnimationValue::Handler { handler_ops, .. },
                ..
            } => transform_expressions_in_op_list(
                handler_ops,
                transform,
                flags | VisitorContextFlag::IN_CHILD_OPERATION,
            ),
            CreateOp::AnimateEnter {
                value: AnimationValue::String(expr),
                ..
            }
            | CreateOp::AnimateLeave {
                value: AnimationValue::String(expr),
                ..
            } => transform_expressions_in_expression(expr, transform, flags),
            CreateOp::RepeaterCreate {
                track,
                track_by_ops,
                track_by_fn,
                ..
            } => {
                match track_by_ops {
                    None => transform_expressions_in_expression(track, transform, flags),
                    Some(ops) => transform_expressions_in_op_list(
                        ops,
                        transform,
                        flags | VisitorContextFlag::IN_CHILD_OPERATION,
                    ),
                }
                transform_opt(track_by_fn, transform, flags);
            }
            CreateOp::ForeignComponent { props, .. } => {
                for entry in props {
                    match entry {
                        OutputLiteralMapEntry::Property { value, .. }
                        | OutputLiteralMapEntry::Spread(value) => {
                            transform_expressions_in_expression(value, transform, flags);
                        }
                    }
                }
            }
            CreateOp::ExtractedAttribute(attr) => {
                transform_opt(&mut attr.expression, transform, flags);
                transform_opt(&mut attr.trusted_value_fn, transform, flags);
            }
            CreateOp::Statement(stmt) => transform_expressions_in_statement(stmt, transform, flags),
            CreateOp::Variable(op) => {
                transform_expressions_in_expression(&mut op.initializer, transform, flags);
            }
            CreateOp::I18nMessage(_)
            | CreateOp::ElementStart { .. }
            | CreateOp::Element { .. }
            | CreateOp::Namespace(_)
            | CreateOp::ControlCreate { .. }
            | CreateOp::DisableBindings
            | CreateOp::EnableBindings
            | CreateOp::DeclareLet { .. }
            | CreateOp::ElementEnd { .. }
            | CreateOp::ContainerStart { .. }
            | CreateOp::Container { .. }
            | CreateOp::ContainerEnd { .. }
            | CreateOp::Text { .. }
            | CreateOp::ProjectionDef { .. }
            | CreateOp::Projection { .. }
            | CreateOp::ConditionalCreate { .. }
            | CreateOp::ConditionalBranchCreate { .. }
            | CreateOp::BoundaryCreate { .. }
            | CreateOp::Pipe { .. }
            | CreateOp::DomTemplate { .. }
            | CreateOp::Defer { .. }
            | CreateOp::EnableIncrementalHydrationRuntime
            | CreateOp::DeferOnIdle { .. }
            | CreateOp::DeferOnViewport { .. }
            | CreateOp::DeferOnInteraction { .. }
            | CreateOp::DeferOnHover { .. }
            | CreateOp::DeferOnImmediate
            | CreateOp::DeferOnTimer { .. }
            | CreateOp::DeferPrefetchOnIdle { .. }
            | CreateOp::DeferPrefetchOnViewport { .. }
            | CreateOp::DeferPrefetchOnInteraction { .. }
            | CreateOp::DeferPrefetchOnHover { .. }
            | CreateOp::DeferPrefetchOnImmediate
            | CreateOp::DeferPrefetchOnTimer { .. }
            | CreateOp::DeferHydrateOnIdle { .. }
            | CreateOp::DeferHydrateOnViewport { .. }
            | CreateOp::DeferHydrateOnInteraction { .. }
            | CreateOp::DeferHydrateOnHover { .. }
            | CreateOp::DeferHydrateOnImmediate
            | CreateOp::DeferHydrateOnTimer { .. }
            | CreateOp::DeferOnNever
            | CreateOp::DeferPrefetchOnNever
            | CreateOp::DeferHydrateNever
            | CreateOp::SourceLocation { .. }
            | CreateOp::I18nStart { .. }
            | CreateOp::I18nEnd { .. }
            | CreateOp::I18n { .. }
            | CreateOp::I18nAttributes { .. }
            | CreateOp::I18nContext { .. }
            | CreateOp::IcuStart { .. }
            | CreateOp::IcuEnd { .. }
            | CreateOp::IcuPlaceholder { .. } => {
                // These operations contain no expressions.
            }
        }
    }

    fn visit_expressions<'e>(
        &'e self,
        visitor: &mut ExpressionVisitor<'_, 'e>,
        flags: VisitorContextFlag,
    ) {
        use super::ops::AnimationValue;
        match self {
            CreateOp::Listener { handler_ops, .. }
            | CreateOp::TwoWayListener { handler_ops, .. }
            | CreateOp::AnimateEnterListener { handler_ops, .. }
            | CreateOp::AnimateLeaveListener { handler_ops, .. }
            | CreateOp::AnimateEnter {
                value: AnimationValue::Handler { handler_ops, .. },
                ..
            }
            | CreateOp::AnimateLeave {
                value: AnimationValue::Handler { handler_ops, .. },
                ..
            } => visit_expressions_in_op_list(
                handler_ops,
                visitor,
                flags | VisitorContextFlag::IN_CHILD_OPERATION,
            ),
            CreateOp::AnimateEnter {
                value: AnimationValue::String(expr),
                ..
            }
            | CreateOp::AnimateLeave {
                value: AnimationValue::String(expr),
                ..
            } => visit_expressions_in_expression(expr, visitor, flags),
            CreateOp::RepeaterCreate {
                track,
                track_by_ops,
                track_by_fn,
                ..
            } => {
                match track_by_ops {
                    None => visit_expressions_in_expression(track, visitor, flags),
                    Some(ops) => visit_expressions_in_op_list(
                        ops,
                        visitor,
                        flags | VisitorContextFlag::IN_CHILD_OPERATION,
                    ),
                }
                visit_opt(track_by_fn, visitor, flags);
            }
            CreateOp::ForeignComponent { props, .. } => {
                for entry in props {
                    match entry {
                        OutputLiteralMapEntry::Property { value, .. }
                        | OutputLiteralMapEntry::Spread(value) => {
                            visit_expressions_in_expression(value, visitor, flags);
                        }
                    }
                }
            }
            CreateOp::ExtractedAttribute(attr) => {
                visit_opt(&attr.expression, visitor, flags);
                visit_opt(&attr.trusted_value_fn, visitor, flags);
            }
            CreateOp::Statement(stmt) => visit_expressions_in_statement(stmt, visitor, flags),
            CreateOp::Variable(op) => {
                visit_expressions_in_expression(&op.initializer, visitor, flags);
            }
            CreateOp::I18nMessage(_)
            | CreateOp::ElementStart { .. }
            | CreateOp::Element { .. }
            | CreateOp::Namespace(_)
            | CreateOp::ControlCreate { .. }
            | CreateOp::DisableBindings
            | CreateOp::EnableBindings
            | CreateOp::DeclareLet { .. }
            | CreateOp::ElementEnd { .. }
            | CreateOp::ContainerStart { .. }
            | CreateOp::Container { .. }
            | CreateOp::ContainerEnd { .. }
            | CreateOp::Text { .. }
            | CreateOp::ProjectionDef { .. }
            | CreateOp::Projection { .. }
            | CreateOp::ConditionalCreate { .. }
            | CreateOp::ConditionalBranchCreate { .. }
            | CreateOp::BoundaryCreate { .. }
            | CreateOp::Pipe { .. }
            | CreateOp::DomTemplate { .. }
            | CreateOp::Defer { .. }
            | CreateOp::EnableIncrementalHydrationRuntime
            | CreateOp::DeferOnIdle { .. }
            | CreateOp::DeferOnViewport { .. }
            | CreateOp::DeferOnInteraction { .. }
            | CreateOp::DeferOnHover { .. }
            | CreateOp::DeferOnImmediate
            | CreateOp::DeferOnTimer { .. }
            | CreateOp::DeferPrefetchOnIdle { .. }
            | CreateOp::DeferPrefetchOnViewport { .. }
            | CreateOp::DeferPrefetchOnInteraction { .. }
            | CreateOp::DeferPrefetchOnHover { .. }
            | CreateOp::DeferPrefetchOnImmediate
            | CreateOp::DeferPrefetchOnTimer { .. }
            | CreateOp::DeferHydrateOnIdle { .. }
            | CreateOp::DeferHydrateOnViewport { .. }
            | CreateOp::DeferHydrateOnInteraction { .. }
            | CreateOp::DeferHydrateOnHover { .. }
            | CreateOp::DeferHydrateOnImmediate
            | CreateOp::DeferHydrateOnTimer { .. }
            | CreateOp::DeferOnNever
            | CreateOp::DeferPrefetchOnNever
            | CreateOp::DeferHydrateNever
            | CreateOp::SourceLocation { .. }
            | CreateOp::I18nStart { .. }
            | CreateOp::I18nEnd { .. }
            | CreateOp::I18n { .. }
            | CreateOp::I18nAttributes { .. }
            | CreateOp::I18nContext { .. }
            | CreateOp::IcuStart { .. }
            | CreateOp::IcuEnd { .. }
            | CreateOp::IcuPlaceholder { .. } => {
                // These operations contain no expressions.
            }
        }
    }
}

impl IrOp for UpdateOp {
    fn from_variable(op: VariableOp) -> Self {
        UpdateOp::Variable(op)
    }

    fn from_statement(stmt: OutputStmt) -> Self {
        UpdateOp::Statement(stmt)
    }

    fn as_variable(&self) -> Option<&VariableOp> {
        match self {
            UpdateOp::Variable(op) => Some(op),
            _ => None,
        }
    }

    fn as_variable_mut(&mut self) -> Option<&mut VariableOp> {
        match self {
            UpdateOp::Variable(op) => Some(op),
            _ => None,
        }
    }

    fn as_statement(&self) -> Option<&OutputStmt> {
        match self {
            UpdateOp::Statement(stmt) => Some(stmt),
            _ => None,
        }
    }

    fn as_statement_mut(&mut self) -> Option<&mut OutputStmt> {
        match self {
            UpdateOp::Statement(stmt) => Some(stmt),
            _ => None,
        }
    }

    fn nested_ops(&self) -> Option<&OpArena<UpdateOp>> {
        None
    }

    fn nested_ops_mut(&mut self) -> Option<&mut OpArena<UpdateOp>> {
        None
    }

    fn is_listener_like(&self) -> bool {
        false
    }

    fn transform_expressions(
        &mut self,
        transform: &mut ExpressionTransform<'_>,
        flags: VisitorContextFlag,
    ) {
        match self {
            UpdateOp::StyleProp { expression, .. }
            | UpdateOp::StyleMap { expression, .. }
            | UpdateOp::ClassProp { expression, .. }
            | UpdateOp::ClassMap { expression, .. } => {
                transform_expressions_in_expression(expression, transform, flags);
            }
            UpdateOp::Property {
                expression,
                sanitizer,
                ..
            }
            | UpdateOp::DomProperty {
                expression,
                sanitizer,
                ..
            }
            | UpdateOp::Attribute {
                expression,
                sanitizer,
                ..
            }
            | UpdateOp::TwoWayProperty {
                expression,
                sanitizer,
                ..
            } => {
                transform_expressions_in_expression(expression, transform, flags);
                transform_opt(sanitizer, transform, flags);
            }
            UpdateOp::I18nExpression { expression, .. }
            | UpdateOp::AnimationBinding { expression, .. } => {
                transform_expressions_in_expression(expression, transform, flags);
            }
            UpdateOp::Binding(binding) => {
                transform_expressions_in_expression(&mut binding.expression, transform, flags);
            }
            UpdateOp::InterpolateText { expressions, .. } => {
                for e in expressions {
                    transform_expressions_in_expression(e, transform, flags);
                }
            }
            UpdateOp::Statement(stmt) => transform_expressions_in_statement(stmt, transform, flags),
            UpdateOp::Variable(op) => {
                transform_expressions_in_expression(&mut op.initializer, transform, flags);
            }
            UpdateOp::Conditional {
                conditions,
                processed,
                context_value,
                ..
            } => {
                for e in conditions.iter_mut().filter_map(|c| c.expr.as_mut()) {
                    transform_expressions_in_expression(e, transform, flags);
                }
                transform_opt(processed, transform, flags);
                transform_opt(context_value, transform, flags);
            }
            UpdateOp::Boundary {
                conditions,
                processed_expr,
                ..
            } => {
                for e in conditions.iter_mut().filter_map(|c| c.expr.as_mut()) {
                    transform_expressions_in_expression(e, transform, flags);
                }
                transform_opt(processed_expr, transform, flags);
            }
            UpdateOp::Repeater { collection, .. } => {
                transform_expressions_in_expression(collection, transform, flags);
            }
            UpdateOp::DeferWhen { expr, .. }
            | UpdateOp::DeferPrefetchWhen { expr, .. }
            | UpdateOp::DeferHydrateWhen { expr, .. } => {
                transform_expressions_in_expression(expr, transform, flags);
            }
            UpdateOp::StoreLet { value, .. } => {
                transform_expressions_in_expression(value, transform, flags);
            }
            UpdateOp::Advance { .. } | UpdateOp::Control { .. } | UpdateOp::I18nApply { .. } => {
                // These operations contain no expressions.
            }
        }
    }

    fn visit_expressions<'e>(
        &'e self,
        visitor: &mut ExpressionVisitor<'_, 'e>,
        flags: VisitorContextFlag,
    ) {
        match self {
            UpdateOp::StyleProp { expression, .. }
            | UpdateOp::StyleMap { expression, .. }
            | UpdateOp::ClassProp { expression, .. }
            | UpdateOp::ClassMap { expression, .. }
            | UpdateOp::I18nExpression { expression, .. }
            | UpdateOp::AnimationBinding { expression, .. } => {
                visit_expressions_in_expression(expression, visitor, flags);
            }
            UpdateOp::Binding(binding) => {
                visit_expressions_in_expression(&binding.expression, visitor, flags);
            }
            UpdateOp::Property {
                expression,
                sanitizer,
                ..
            }
            | UpdateOp::DomProperty {
                expression,
                sanitizer,
                ..
            }
            | UpdateOp::Attribute {
                expression,
                sanitizer,
                ..
            }
            | UpdateOp::TwoWayProperty {
                expression,
                sanitizer,
                ..
            } => {
                visit_expressions_in_expression(expression, visitor, flags);
                visit_opt(sanitizer, visitor, flags);
            }
            UpdateOp::InterpolateText { expressions, .. } => {
                for e in expressions {
                    visit_expressions_in_expression(e, visitor, flags);
                }
            }
            UpdateOp::Statement(stmt) => visit_expressions_in_statement(stmt, visitor, flags),
            UpdateOp::Variable(op) => {
                visit_expressions_in_expression(&op.initializer, visitor, flags);
            }
            UpdateOp::Conditional {
                conditions,
                processed,
                context_value,
                ..
            } => {
                for e in conditions.iter().filter_map(|c| c.expr.as_ref()) {
                    visit_expressions_in_expression(e, visitor, flags);
                }
                visit_opt(processed, visitor, flags);
                visit_opt(context_value, visitor, flags);
            }
            UpdateOp::Boundary {
                conditions,
                processed_expr,
                ..
            } => {
                for e in conditions.iter().filter_map(|c| c.expr.as_ref()) {
                    visit_expressions_in_expression(e, visitor, flags);
                }
                visit_opt(processed_expr, visitor, flags);
            }
            UpdateOp::Repeater { collection, .. } => {
                visit_expressions_in_expression(collection, visitor, flags);
            }
            UpdateOp::DeferWhen { expr, .. }
            | UpdateOp::DeferPrefetchWhen { expr, .. }
            | UpdateOp::DeferHydrateWhen { expr, .. } => {
                visit_expressions_in_expression(expr, visitor, flags);
            }
            UpdateOp::StoreLet { value, .. } => {
                visit_expressions_in_expression(value, visitor, flags);
            }
            UpdateOp::Advance { .. } | UpdateOp::Control { .. } | UpdateOp::I18nApply { .. } => {}
        }
    }
}
