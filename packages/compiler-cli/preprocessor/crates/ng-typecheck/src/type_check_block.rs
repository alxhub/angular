//! Composition of a type check block (upstream `typecheck/type_check_block.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/type_check_block.ts

use crate::api::{TcbComponentMetadata, TcbEnvironment, TcbTypeCheckBlockMetadata};
use crate::host_bindings::create_host_bindings_block_guard;
use crate::oob::OutOfBandDiagnosticRecorder;
use crate::ops::base::TcbResult;
use crate::ops::codegen::get_statements_block;
use crate::ops::context::Context;
use crate::ops::scope::{Scope, ScopedNodeArg};
use crate::schema::DomSchemaChecker;

/// Given a component and metadata, compose a "type check block" function.
///
/// * `env` - a `TcbEnvironment` into which type-checking code will be generated.
/// * `component` - metadata about the component class.
/// * `name` - Name of the generated function.
/// * `meta` - metadata about the component's template and the function being generated.
/// * `dom_schema_checker` - used to check and record errors regarding improper usage of DOM
///   elements and bindings.
/// * `oob_recorder` - used to record errors regarding template elements which could not be
///   correctly translated into types during TCB generation.
pub fn generate_type_check_block<'a>(
    env: &'a dyn TcbEnvironment,
    component: &TcbComponentMetadata,
    name: &str,
    meta: &TcbTypeCheckBlockMetadata<'a>,
    dom_schema_checker: &'a dyn DomSchemaChecker,
    oob_recorder: &'a dyn OutOfBandDiagnosticRecorder,
) -> TcbResult<String> {
    let tcb = Context::new(
        env,
        dom_schema_checker,
        oob_recorder,
        meta.id.clone(),
        meta.bound_target,
        meta.pipes,
        meta.schemas.clone(),
        meta.is_standalone,
        meta.preserve_whitespaces,
        meta.span_offsets,
    );
    let ctx_raw_type = env.reference_tcb_value(&component.r#ref)?;

    let type_params_str = match &component.type_parameters {
        Some(type_parameters)
            if env.config().use_context_generic_type && !type_parameters.is_empty() =>
        {
            format!(
                "<{}>",
                type_parameters
                    .iter()
                    .map(|p| p.representation.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        _ => String::new(),
    };
    let type_args_str = match &component.type_arguments {
        Some(type_arguments) if !type_arguments.is_empty() => {
            format!("<{}>", type_arguments.join(", "))
        }
        _ => String::new(),
    };

    let this_param_str = format!("this: {}{}", ctx_raw_type.print(), type_args_str);
    let mut statements: Vec<String> = Vec::new();

    // Add the template type checking code.
    if let Some(template) = tcb.bound_target.target().template {
        let template_scope =
            Scope::for_nodes(&tcb, None, None, Some(template), /* guard */ None)?;

        statements.push(render_block_statements(env, &template_scope, "true")?);
    }

    // Add the host bindings type checking code.
    if let Some(host) = &tcb.bound_target.target().host {
        let host_scope = Scope::for_nodes(
            &tcb,
            None,
            Some(ScopedNodeArg::HostElement(host.node)),
            None,
            None,
        )?;
        statements.push(render_block_statements(
            env,
            &host_scope,
            &create_host_bindings_block_guard(),
        )?);
    }

    let body_str = format!("{{\n{}\n}}", statements.join("\n"));
    let func_decl_str = format!("function {name}{type_params_str}({this_param_str}) {body_str}");

    Ok(format!("/*{}*/\n{}", meta.id, func_decl_str))
}

fn render_block_statements(
    env: &dyn TcbEnvironment,
    scope: &Scope<'_, '_>,
    wrapper_expression: &str,
) -> TcbResult<String> {
    // Note: this needs to be called first so that it can populate the prelude statements.
    let scope_statements = scope.render()?;
    let mut all_statements = env.get_prelude_statements();
    all_statements.extend(scope_statements);
    let statements = get_statements_block(&all_statements, false);

    // Wrap the body in an if statement. This serves two purposes:
    // 1. It allows us to distinguish between the sections of the block (e.g. host or template).
    // 2. It allows the `ts.Printer` to produce better-looking output.
    Ok(format!("if ({wrapper_expression}) {{\n{statements}\n}}"))
}
