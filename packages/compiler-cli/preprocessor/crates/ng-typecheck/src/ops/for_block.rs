//! The op rendering `@for` blocks (upstream `typecheck/ops/for_block.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/for_block.ts

use std::collections::HashSet;

use ng_template_parser::expression_parser::ast::AST;
use ng_template_parser::r3_ast::{ForLoopBlock, Variable};
use ng_template_parser::render3::view::t2_api::{AstKey, TemplateEntity};

use crate::by_address::ByAddress;
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::{get_statements_block, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::{default_resolve, tcb_expression, TcbExpressionTranslator};
use crate::ops::references::LocalSymbol;
use crate::ops::scope::{Scope, ScopedNodeArg};

/// A `TcbOp` which renders a `for` block as a TypeScript `for...of` loop (upstream
/// `TcbForOfOp`).
///
/// Executing this operation returns nothing.
pub struct TcbForOfOp<'a> {
    block: &'a ForLoopBlock,
}

impl<'a> TcbForOfOp<'a> {
    pub fn new(block: &'a ForLoopBlock) -> Self {
        Self { block }
    }
}

impl<'a> TcbOp<'a> for TcbForOfOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let loop_scope = scope.create_child_scope(
            scope,
            Some(ScopedNodeArg::ForLoopBlock(self.block)),
            Some(if tcb.env.config().check_control_flow_bodies {
                &self.block.children
            } else {
                &[]
            }),
            None,
        )?;
        let initializer_id = loop_scope.resolve(LocalSymbol::Variable(&self.block.item), None)?;
        let initializer = TcbExpr::new(format!("const {}", initializer_id.print()))
            .with_parse_span_info(scope.spans().info(&self.block.item.key_span));

        // It's common to have a for loop over a nullable value (e.g. produced by the `async`
        // pipe). Add a non-null expression to allow such values to be assigned.
        let expr =
            tcb_expression(&self.block.expression.ast, tcb, scope)?.wrapped_for_type_checker();
        let expression = TcbExpr::new(format!("{}!", expr.print()))
            .with_parse_span_info(scope.spans().info(self.block.expression.ast.source_span()));

        let statements = match &self.block.track_by {
            None => loop_scope.render()?,
            Some(track_by) => {
                let track_translator = TcbForLoopTrackTranslator::new(tcb, &loop_scope, self.block);
                let track_expression = track_translator.translate(&track_by.ast)?;
                let mut statements = loop_scope.render()?;
                statements.push(track_expression);
                statements
            }
        };

        scope.add_statement(TcbExpr::new(format!(
            "for ({} of {}) {{\n{} }}",
            initializer.print(),
            expression.print(),
            get_statements_block(&statements, false)
        )));
        Ok(None)
    }
}

/// Upstream `TcbForLoopTrackTranslator`.
pub struct TcbForLoopTrackTranslator<'t, 's, 'a> {
    tcb: &'t Context<'a>,
    scope: &'t Scope<'s, 'a>,
    block: &'a ForLoopBlock,
    allowed_variables: HashSet<ByAddress<'a, Variable>>,
}

impl<'t, 's, 'a> TcbForLoopTrackTranslator<'t, 's, 'a> {
    pub fn new(tcb: &'t Context<'a>, scope: &'t Scope<'s, 'a>, block: &'a ForLoopBlock) -> Self {
        // Tracking expressions are only allowed to read the `$index`,
        // the item and properties off the component instance.
        let mut allowed_variables = HashSet::from([ByAddress(&block.item)]);
        for variable in &block.context_variables {
            if variable.value == "$index" {
                allowed_variables.insert(ByAddress(variable));
            }
        }
        Self {
            tcb,
            scope,
            block,
            allowed_variables,
        }
    }
}

impl<'a> TcbExpressionTranslator<'a> for TcbForLoopTrackTranslator<'_, '_, 'a> {
    fn tcb(&self) -> &Context<'a> {
        self.tcb
    }

    fn scope(&self) -> &Scope<'_, 'a> {
        self.scope
    }

    fn resolve(&self, ast: &AST) -> TcbResult<Option<TcbExpr>> {
        if let AST::PropertyRead(read) = ast {
            if matches!(
                *read.receiver,
                AST::ImplicitReceiver(_) | AST::ThisReceiver(_)
            ) {
                let target = self.tcb.bound_target.get_expression_target(AstKey::of(ast));

                if let Some(target) = target {
                    let is_allowed = matches!(
                        target,
                        TemplateEntity::ArrowFunctionIdentifierParameter(_)
                    ) || matches!(
                        target,
                        TemplateEntity::Variable(v) if self.allowed_variables.contains(&ByAddress(v))
                    );
                    if !is_allowed {
                        self.tcb.oob_recorder.illegal_for_loop_track_access(
                            &self.tcb.id,
                            self.block,
                            read,
                        );
                    }
                }
            }
        }

        default_resolve(self, ast)
    }
}
