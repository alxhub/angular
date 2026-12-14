//! Ops for `<ng-template>` contexts and bodies (upstream `typecheck/ops/template.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/template.ts

use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{BoundAttribute, Directive, Template, TemplateAttr};
use ng_template_parser::render3::view::t2_api::DirectiveOwner;

use crate::api::{TcbDirectiveMetadata, TemplateGuardType};
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::{declare_variable, get_statements_block, TcbExpr};
use crate::ops::context::Context;
use crate::ops::expression::tcb_expression;
use crate::ops::scope::{Scope, ScopedNodeArg};

/// A `TcbOp` which generates a variable for a `Template`'s context (upstream
/// `TcbTemplateContextOp`).
///
/// Executing this operation returns a reference to the template's context variable.
pub struct TcbTemplateContextOp;

impl<'a> TcbOp<'a> for TcbTemplateContextOp {
    // The declaration of the context variable is only needed when the context is actually
    // referenced.
    fn optional(&self) -> bool {
        true
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        // Allocate a template ctx variable and declare it with an 'any' type. The type of this
        // variable may be narrowed as a result of template guard conditions.
        let ctx = TcbExpr::new(tcb.allocate_id());
        scope.add_statement(declare_variable(&ctx, TcbExpr::new("any")));
        Ok(Some(ctx))
    }
}

/// The host of template guards (`Template | Directive`).
#[derive(Clone, Copy)]
enum GuardHost<'a> {
    Template(&'a Template),
    Directive(&'a Directive),
}

impl<'a> GuardHost<'a> {
    fn owner(self) -> DirectiveOwner<'a> {
        match self {
            GuardHost::Template(t) => DirectiveOwner::Template(t),
            GuardHost::Directive(d) => DirectiveOwner::Directive(d),
        }
    }

    fn inputs(self) -> &'a [BoundAttribute] {
        match self {
            GuardHost::Template(t) => &t.inputs,
            GuardHost::Directive(d) => &d.inputs,
        }
    }

    fn source_span(self) -> &'a ParseSourceSpan {
        match self {
            GuardHost::Template(t) => &t.source_span,
            GuardHost::Directive(d) => &d.source_span,
        }
    }
}

/// A `TcbOp` which descends into a `Template`'s children and generates type-checking code for
/// them (upstream `TcbTemplateBodyOp`).
///
/// This operation wraps the children's type-checking code in an `if` block, which may include
/// one or more type guard conditions that narrow types within the template body.
pub struct TcbTemplateBodyOp<'a> {
    template: &'a Template,
}

impl<'a> TcbTemplateBodyOp<'a> {
    pub fn new(template: &'a Template) -> Self {
        Self { template }
    }

    fn add_directive_guards(
        &self,
        tcb: &Context<'a>,
        scope: &Scope<'_, 'a>,
        guards: &mut Vec<TcbExpr>,
        host_node: GuardHost<'a>,
        directives: Option<&[&'a TcbDirectiveMetadata]>,
    ) -> TcbResult<()> {
        let Some(directives) = directives.filter(|d| !d.is_empty()) else {
            return Ok(());
        };

        for dir in directives {
            let dir_inst_id = scope.resolve(host_node.owner().into(), Some(dir))?;
            let dir_id = tcb.env.reference_tcb_value(&dir.r#ref)?;

            // There are two kinds of guards. Template guards (ngTemplateGuards) allow type
            // narrowing of the expression passed to an @Input of the directive. Scan the
            // directive to see if it has any template guards, and generate them if needed.
            for guard in &dir.ng_template_guards {
                // For each template guard function on the directive, look for a binding to that
                // input.
                let bound_input =
                    host_node
                        .inputs()
                        .iter()
                        .find(|i| i.name == guard.input_name)
                        .or_else(|| match host_node {
                            GuardHost::Template(template) => template
                                .template_attrs
                                .iter()
                                .find_map(|input| match input {
                                    TemplateAttr::Bound(input)
                                        if input.name == guard.input_name =>
                                    {
                                        Some(input)
                                    }
                                    _ => None,
                                }),
                            GuardHost::Directive(_) => None,
                        });
                let Some(bound_input) = bound_input else {
                    continue;
                };
                // If there is such a binding, generate an expression for it.
                let mut expr = tcb_expression(&bound_input.value.ast, tcb, scope)?;

                // The expression has already been checked in the type constructor invocation, so
                // it should be ignored when used within a template guard.
                expr.mark_ignore_diagnostics();

                if guard.r#type == TemplateGuardType::Binding {
                    // Use the binding expression itself as guard.
                    guards.push(expr);
                } else {
                    // Call the guard function on the directive with the directive instance and
                    // that expression.
                    let guard_invoke = TcbExpr::new(format!(
                        "{}.ngTemplateGuard_{}({}, {})",
                        dir_id.print(),
                        guard.input_name,
                        dir_inst_id.print(),
                        expr.print()
                    ))
                    .with_parse_span_info(scope.spans().info(bound_input.value.ast.source_span()));
                    guards.push(guard_invoke);
                }
            }

            // The second kind of guard is a template context guard. This guard narrows the
            // template rendering context variable `ctx`.
            if dir.has_ng_template_context_guard && tcb.env.config().apply_template_context_guards {
                let ctx = scope.resolve(host_node.owner().into(), None)?;
                let guard_invoke = TcbExpr::new(format!(
                    "{}.ngTemplateContextGuard({}, {})",
                    dir_id.print(),
                    dir_inst_id.print(),
                    ctx.print()
                ))
                .with_ignore_diagnostics()
                .with_parse_span_info(scope.spans().info(host_node.source_span()));
                guards.push(guard_invoke);
            }
        }
        Ok(())
    }
}

impl<'a> TcbOp<'a> for TcbTemplateBodyOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        // An `if` will be constructed, within which the template's children will be type checked.
        // The `if` is used for two reasons: it creates a new syntactic scope, isolating variables
        // declared in the template's TCB from the outer context, and it allows any directives on
        // the templates to perform type narrowing of either expressions or the template's
        // context.
        //
        // The guard is the `if` block's condition. It's usually set to `true` but directives that
        // exist on the template can trigger extra guard expressions that serve to narrow types
        // within the `if`. `guard` is calculated by starting with `true` and adding other
        // conditions as needed. Collect these into `guards` by processing the directives.

        // By default the guard is simply `true`.
        let mut guard: Option<TcbExpr> = None;
        let mut directive_guards: Vec<TcbExpr> = Vec::new();

        self.add_directive_guards(
            tcb,
            scope,
            &mut directive_guards,
            GuardHost::Template(self.template),
            tcb.bound_target
                .get_directives_of_node(DirectiveOwner::Template(self.template)),
        )?;

        for directive in &self.template.directives {
            self.add_directive_guards(
                tcb,
                scope,
                &mut directive_guards,
                GuardHost::Directive(directive),
                tcb.bound_target
                    .get_directives_of_node(DirectiveOwner::Directive(directive)),
            )?;
        }

        // If there are any guards from directives, use them instead.
        if let Some(last) = directive_guards.pop() {
            // Pop the first value and use it as the initializer to reduce(). This way, a single
            // guard will be used on its own, but two or more will be combined into binary AND
            // expressions.
            guard = Some(directive_guards.iter().fold(last, |expr, dir_guard| {
                TcbExpr::new(format!("{} && {}", expr.print(), dir_guard.print()))
            }));
        }

        // Create a new Scope for the template. This constructs the list of operations for the
        // template children, as well as tracks bindings within the template.
        let tmpl_scope = scope.create_child_scope(
            scope,
            Some(ScopedNodeArg::Template(self.template)),
            Some(&self.template.children),
            guard.clone(),
        )?;

        // Render the template's `Scope` into its statements.
        let statements = tmpl_scope.render()?;
        if statements.is_empty() {
            // As an optimization, don't generate the scope's block if it has no statements. This
            // is beneficial for templates that contain for example
            // `<span *ngIf="first"></span>`, in which case there's no need to render the `NgIf`
            // guard expression. This seems like a minor improvement, however it reduces the
            // number of flow-node antecedents that TypeScript needs to keep into account for such
            // cases, resulting in an overall reduction of type-checking time.
            return Ok(None);
        }

        let mut tmpl_block = format!("{{\n{}}}", get_statements_block(&statements, false));
        if let Some(guard) = guard {
            // The scope has a guard that needs to be applied, so wrap the template block into an
            // `if` statement containing the guard expression.
            tmpl_block = format!("if ({}) {}", guard.print(), tmpl_block);
        }
        scope.add_statement(TcbExpr::new(tmpl_block));

        Ok(None)
    }
}
