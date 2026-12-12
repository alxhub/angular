//! Ops and translators for template expressions (upstream `typecheck/ops/expression.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/expression.ts

use ng_template_parser::expression_parser::ast::{
    is_assignment_operation, is_update_operation, unwrap_write_target, LiteralMap, PropertyRead,
    AST,
};
use ng_template_parser::r3_ast::LetDeclaration;
use ng_template_parser::render3::view::t2_api::{AstKey, TemplateEntity};

use crate::expression::{ast_to_tcb_expr, literal_map_to_tcb_expr};
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::references::LocalSymbol;
use crate::ops::scope::Scope;

/// `R3Identifiers.unwrapWritableSignal`.
const UNWRAP_WRITABLE_SIGNAL: (&str, &str) = ("@angular/core", "ɵunwrapWritableSignal");

/// Process an `AST` expression and convert it into a `TcbExpr`, generating references to the
/// correct identifiers in the current scope.
pub fn tcb_expression<'a>(
    ast: &AST,
    tcb: &Context<'a>,
    scope: &Scope<'_, 'a>,
) -> TcbResult<TcbExpr> {
    let translator = BaseTcbExpressionTranslator { tcb, scope };
    translator.translate(ast)
}

/// Wraps an expression in an `unwrapSignal` call which extracts the signal's value.
pub fn unwrap_writable_signal(expression: &TcbExpr, tcb: &Context<'_>) -> TcbExpr {
    let unwrap_ref = tcb
        .env
        .reference_external_symbol(UNWRAP_WRITABLE_SIGNAL.0, UNWRAP_WRITABLE_SIGNAL.1);
    TcbExpr::new(format!("{}({})", unwrap_ref.print(), expression.print()))
}

/// A `TcbOp` which renders an Angular expression (e.g. `{{foo() && bar.baz}}`) (upstream
/// `TcbExpressionOp`).
///
/// Executing this operation returns nothing.
pub struct TcbExpressionOp<'a> {
    expression: &'a AST,
}

impl<'a> TcbExpressionOp<'a> {
    pub fn new(expression: &'a AST) -> Self {
        Self { expression }
    }
}

impl<'a> TcbOp<'a> for TcbExpressionOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let expr = tcb_expression(self.expression, tcb, scope)?;
        scope.add_statement(expr);
        Ok(None)
    }
}

/// A `TcbOp` which renders an Angular expression inside a conditional context (upstream
/// `TcbConditionOp`). This is used for `@defer` triggers (`when`, `prefetch when`,
/// `hydrate when`) to enable TypeScript's TS2774 diagnostic for uninvoked functions/signals.
///
/// Executing this operation returns nothing.
pub struct TcbConditionOp<'a> {
    expression: &'a AST,
}

impl<'a> TcbConditionOp<'a> {
    pub fn new(expression: &'a AST) -> Self {
        Self { expression }
    }
}

impl<'a> TcbOp<'a> for TcbConditionOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let expr = tcb_expression(self.expression, tcb, scope)?;
        // Wrap in an if-statement to enable TS2774 for uninvoked signals/functions.
        scope.add_statement(TcbExpr::new(format!("if ({}) {{}}", expr.print())));
        Ok(None)
    }
}

/// Upstream `TcbExpressionTranslator`. Its subclasses implement this trait and override
/// [`TcbExpressionTranslator::resolve`] (calling [`default_resolve`] for `super.resolve`) or
/// [`TcbExpressionTranslator::is_valid_let_declaration_access`].
pub trait TcbExpressionTranslator<'a> {
    fn tcb(&self) -> &Context<'a>;
    fn scope(&self) -> &Scope<'_, 'a>;

    fn translate(&self, ast: &AST) -> TcbResult<TcbExpr> {
        // `astToTcbExpr` actually does the conversion. A special resolver `tcbResolve` is passed
        // which interprets specific expression nodes that interact with the `ImplicitReceiver`.
        // These nodes actually refer to identifiers within the current scope.
        ast_to_tcb_expr(
            ast,
            &|ast: &AST| self.resolve(ast),
            self.tcb().env.config(),
            self.scope().spans(),
        )
    }

    /// [`TcbExpressionTranslator::translate`] for a `LiteralMap` held outside an `AST`.
    fn translate_literal_map(&self, map: &LiteralMap) -> TcbResult<TcbExpr> {
        literal_map_to_tcb_expr(
            map,
            &|ast: &AST| self.resolve(ast),
            self.tcb().env.config(),
            self.scope().spans(),
        )
    }

    /// Resolve an `AST` expression within the given scope.
    ///
    /// Some `AST` expressions refer to top-level concepts (references, variables, the component
    /// context). This method assists in resolving those.
    fn resolve(&self, ast: &AST) -> TcbResult<Option<TcbExpr>> {
        default_resolve(self, ast)
    }

    fn get_target_node_expression(
        &self,
        target_node: TemplateEntity<'a>,
        expression_node: &AST,
    ) -> TcbResult<TcbExpr> {
        let expr = match target_node {
            TemplateEntity::ArrowFunctionIdentifierParameter(param) => {
                TcbExpr::new(param.name.clone())
            }
            TemplateEntity::Reference(r) => {
                self.scope().resolve(LocalSymbol::Reference(r), None)?
            }
            TemplateEntity::Variable(v) => self.scope().resolve(LocalSymbol::Variable(v), None)?,
            TemplateEntity::LetDeclaration(l) => {
                self.scope().resolve(LocalSymbol::LetDeclaration(l), None)?
            }
        };
        Ok(expr.with_parse_span_info(self.scope().spans().info(expression_node.source_span())))
    }

    fn is_valid_let_declaration_access(
        &self,
        target: &'a LetDeclaration,
        ast: &PropertyRead,
    ) -> bool {
        let target_start = target.source_span.start.offset;
        let target_end = target.source_span.end.offset;
        let ast_start = ast.source_span.start;

        // We only flag local references that occur before the declaration, because embedded
        // views are updated before the child views. In practice this means that something like
        // `<ng-template [ngIf]="true">{{value}}</ng-template> @let value = 1;` is valid.
        (target_start < ast_start && ast_start > target_end)
            || !self.scope().is_local(LocalSymbol::LetDeclaration(target))
    }
}

/// Upstream `TcbExpressionTranslator.resolve`, the behavior subclasses reach through
/// `super.resolve`.
pub fn default_resolve<'a, T: TcbExpressionTranslator<'a> + ?Sized>(
    translator: &T,
    ast: &AST,
) -> TcbResult<Option<TcbExpr>> {
    let tcb = translator.tcb();
    match ast {
        AST::PropertyRead(read) if read.receiver.is_implicit_receiver() => {
            // Try to resolve a bound target for this expression. If no such target is available,
            // then the expression is referencing the top-level component context. In that case,
            // `null` is returned here to let it fall through resolution so it will be caught when
            // the `ImplicitReceiver` is resolved in the branch below.
            let target = tcb.bound_target.get_expression_target(AstKey::of(ast));
            let target_expression = match target {
                Some(target) => Some(translator.get_target_node_expression(target, ast)?),
                None => None,
            };
            if let Some(TemplateEntity::LetDeclaration(target)) = target {
                if !translator.is_valid_let_declaration_access(target, read) {
                    tcb.oob_recorder
                        .let_used_before_definition(&tcb.id, read, target);
                    // Cast the expression to `any` so we don't produce additional diagnostics.
                    // We don't use `markIgnoreForDiagnostics` here, because it won't prevent
                    // duplicate diagnostics for nested accesses in cases like
                    // `@let value = value.foo.bar.baz`.
                    if let Some(target_expression) = &target_expression {
                        return Ok(Some(TcbExpr::new(format!(
                            "{} as any",
                            target_expression.print()
                        ))));
                    }
                }
            }

            Ok(target_expression)
        }
        AST::Binary(_) | AST::Unary(_) if is_write(ast) => {
            let (update, write_target, right) = match ast {
                AST::Unary(unary) => (Some(unary), &*unary.expr, None),
                AST::Binary(binary) => (None, &*binary.left, Some(&*binary.right)),
                _ => unreachable!("matched as a write"),
            };

            let read = unwrap_write_target(write_target);
            let AST::PropertyRead(read_node) = read else {
                return Ok(None);
            };
            if !matches!(
                *read_node.receiver,
                AST::ImplicitReceiver(_) | AST::ThisReceiver(_)
            ) {
                return Ok(None);
            }

            let Some(target) = tcb.bound_target.get_expression_target(AstKey::of(read)) else {
                return Ok(None);
            };
            if matches!(target, TemplateEntity::ArrowFunctionIdentifierParameter(_)) {
                return Ok(None);
            }

            let target_expression = translator.get_target_node_expression(target, read)?;
            let mut result = match (update, right) {
                (Some(update), _) => TcbExpr::new(if update.is_prefix {
                    format!("({}{})", update.operator, target_expression.print())
                } else {
                    format!("({}{})", target_expression.print(), update.operator)
                }),
                (None, Some(right)) => {
                    let expr = translator.translate(right)?;
                    TcbExpr::new(format!(
                        "({} = {})",
                        target_expression.print(),
                        expr.print()
                    ))
                }
                (None, None) => unreachable!("a binary write has a right-hand side"),
            };

            result.add_parse_span_info(translator.scope().spans().info(read_node.source_span));

            // Ignore diagnostics from TS produced for writes to `@let` and re-report them using
            // our own infrastructure. We can't rely on the TS reporting, because it includes
            // the name of the auto-generated TCB variable name.
            if let TemplateEntity::LetDeclaration(target) = target {
                result.mark_ignore_diagnostics();
                tcb.oob_recorder
                    .illegal_write_to_let_declaration(&tcb.id, read, target);
            }

            Ok(Some(result))
        }
        AST::ImplicitReceiver(_) | AST::ThisReceiver(_) => {
            // AST instances representing variables and references look very similar to property
            // reads or method calls from the component context: both have the shape
            // PropertyRead(ImplicitReceiver, 'propName') or Call(ImplicitReceiver, 'methodName').
            //
            // `translate` will first try to `resolve` the outer PropertyRead/Call. If this works,
            // it's because the `BoundTarget` found an expression target for the whole expression,
            // and therefore `translate` will never attempt to `resolve` the ImplicitReceiver of
            // that PropertyRead/Call.
            //
            // Therefore if `resolve` is called on an `ImplicitReceiver`, it's because no outer
            // PropertyRead/Call resolved to a variable or reference, and therefore this is a
            // property read or method call on the component context itself.
            Ok(Some(TcbExpr::new("this")))
        }
        AST::BindingPipe(pipe_ast) => {
            let expr = translator.translate(&pipe_ast.exp)?;
            let pipe = match tcb.get_pipe_by_name(&pipe_ast.name) {
                None => {
                    // No pipe by that name exists in scope. Record this as an error.
                    tcb.oob_recorder
                        .missing_pipe(&tcb.id, pipe_ast, tcb.host_is_standalone);

                    // Use an 'any' value to at least allow the rest of the expression to be
                    // checked.
                    TcbExpr::new("(0 as any)")
                }
                Some(pipe_meta) if pipe_meta.is_explicitly_deferred => {
                    let enclosing_blocks =
                        tcb.bound_target.get_defer_blocks_of_pipe(AstKey::of(ast));
                    let is_deferred = !enclosing_blocks.is_empty();
                    if !is_deferred {
                        tcb.oob_recorder
                            .deferred_pipe_used_eagerly(&tcb.id, pipe_ast, None, None);
                        TcbExpr::new("(0 as any)")
                    } else if let Some(deferred_blocks) = &pipe_meta.deferred_blocks {
                        let is_allowed_in_block = enclosing_blocks.iter().any(|b| {
                            b.defined_name
                                .as_ref()
                                .is_some_and(|name| deferred_blocks.contains(name))
                        });
                        if !is_allowed_in_block {
                            let current_block_name = enclosing_blocks[enclosing_blocks.len() - 1]
                                .defined_name
                                .as_deref()
                                .unwrap_or("unnamed");
                            let declared_blocks: Vec<String> =
                                deferred_blocks.iter().cloned().collect();
                            tcb.oob_recorder.deferred_pipe_used_eagerly(
                                &tcb.id,
                                pipe_ast,
                                Some(current_block_name),
                                Some(&declared_blocks),
                            );
                            TcbExpr::new("(0 as any)")
                        } else {
                            tcb.env.pipe_inst(pipe_meta)?
                        }
                    } else {
                        tcb.env.pipe_inst(pipe_meta)?
                    }
                }
                // Use a variable declared as the pipe's type.
                Some(pipe_meta) => tcb.env.pipe_inst(pipe_meta)?,
            };
            let args: Vec<String> = pipe_ast
                .args
                .iter()
                .map(|arg| Ok(translator.translate(arg)?.print()))
                .collect::<TcbResult<_>>()?;
            let mut method_access = TcbExpr::new(format!("{}.transform", pipe.print()))
                .with_parse_span_info(translator.scope().spans().info(pipe_ast.name_span));

            if !tcb.env.config().check_type_of_pipes {
                method_access = TcbExpr::new(format!("({} as any)", method_access.print()));
            }

            let mut call_args = vec![expr.print()];
            call_args.extend(args);
            let result = TcbExpr::new(format!(
                "{}({})",
                method_access.print(),
                call_args.join(", ")
            ));
            Ok(Some(result.with_parse_span_info(
                translator.scope().spans().info(pipe_ast.source_span),
            )))
        }
        AST::Call(_) | AST::SafeCall(_) => {
            let (receiver, args, source_span) = match ast {
                AST::Call(call) => (&*call.receiver, &call.args, call.source_span),
                AST::SafeCall(call) => (&*call.receiver, &call.args, call.source_span),
                _ => unreachable!("matched as a call"),
            };
            let (receiver_receiver, receiver_name, receiver_name_span) = match receiver {
                AST::PropertyRead(read) => (&*read.receiver, &read.name, read.name_span),
                AST::SafePropertyRead(read) => (&*read.receiver, &read.name, read.name_span),
                // This AST isn't special after all.
                _ => return Ok(None),
            };

            // Resolve the special `$safeNavigationMigration(expr)` syntax to evaluate as the
            // wrapped expression.
            // `$safeNavigationMigration(expr)` -> `expr`
            // In the TCB this magic function will not affect the emitted TS
            // as Safe avigation expressions already returned `undefined` instead of null
            // see bug https://github.com/angular/angular/issues/37622
            if receiver_receiver.is_implicit_receiver()
                && receiver_name == "$safeNavigationMigration"
                && args.len() == 1
            {
                let expr = translator.translate(&args[0])?;
                let result = TcbExpr::new(format!("({})", expr.print()));
                return Ok(Some(result.with_parse_span_info(
                    translator.scope().spans().info(source_span),
                )));
            }

            // Resolve the special `$any(expr)` syntax to insert a cast of the argument to type
            // `any`.
            // `$any(expr)` -> `expr as any`
            if receiver_receiver.is_implicit_receiver()
                && receiver_name == "$any"
                && args.len() == 1
            {
                let expr = translator.translate(&args[0])?;
                let result = TcbExpr::new(format!("({} as any)", expr.print()));
                return Ok(Some(result.with_parse_span_info(
                    translator.scope().spans().info(source_span),
                )));
            }

            // Attempt to resolve a bound target for the method, and generate the method call if a
            // target could be resolved. If no target is available, then the method is
            // referencing the top-level component context, in which case `null` is returned to
            // let the `ImplicitReceiver` being resolved to the component context.
            let Some(target) = tcb.bound_target.get_expression_target(AstKey::of(ast)) else {
                return Ok(None);
            };

            let method = translator
                .get_target_node_expression(target, ast)?
                .with_parse_span_info(translator.scope().spans().info(receiver_name_span))
                .wrapped_for_type_checker();
            let args: Vec<String> = args
                .iter()
                .map(|arg| Ok(translator.translate(arg)?.print()))
                .collect::<TcbResult<_>>()?;
            let node = TcbExpr::new(format!("{}({})", method.print(), args.join(", ")));
            Ok(Some(node.with_parse_span_info(
                translator.scope().spans().info(source_span),
            )))
        }
        // This AST isn't special after all.
        _ => Ok(None),
    }
}

/// `(ast instanceof Binary && Binary.isAssignmentOperation(ast.operation)) ||
/// (ast instanceof Unary && Unary.isUpdateOperation(ast.operator))`.
fn is_write(ast: &AST) -> bool {
    match ast {
        AST::Binary(binary) => is_assignment_operation(&binary.operation),
        AST::Unary(unary) => is_update_operation(&unary.operator),
        _ => false,
    }
}

/// The plain upstream `TcbExpressionTranslator`.
pub struct BaseTcbExpressionTranslator<'t, 's, 'a> {
    pub tcb: &'t Context<'a>,
    pub scope: &'t Scope<'s, 'a>,
}

impl<'a> TcbExpressionTranslator<'a> for BaseTcbExpressionTranslator<'_, '_, 'a> {
    fn tcb(&self) -> &Context<'a> {
        self.tcb
    }
    fn scope(&self) -> &Scope<'_, 'a> {
        self.scope
    }
}
