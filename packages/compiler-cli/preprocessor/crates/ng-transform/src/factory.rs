//! Factory compilation: a port of upstream `compileFactoryFunction` and `createFactoryType`
//! (packages/compiler/src/render3/r3_factory.ts), and of the TS pipeline's `buildDeps`
//! (`src/compiler-utils.ts`) and `compileFactoryField` (`src/processor.ts`), which build the
//! factory metadata from the analyzer's constructor parameters and print the `ɵfac` field.

use ng_analyze::{ConstructorParamMetadata, SpanMetadata};
use ng_template_pipeline::output::{
    expr_to_js_single_quotes, BinaryOperator, FnParam, OutputExpr, OutputStmt, VarModifier,
};

use crate::import_manager::ImportManager;

/// Upstream `FactoryTarget`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactoryTarget {
    Directive,
    Component,
    Injectable,
    Pipe,
    NgModule,
    Service,
}

/// Upstream `R3DependencyMetadata`.
#[derive(Clone, Debug, PartialEq)]
pub struct R3DependencyMetadata {
    /// The token to inject, or `None` when the dependency could not be resolved.
    pub token: Option<OutputExpr>,
    /// The literal type of an `@Attribute` name (or `unknown`), `None` without `@Attribute`.
    pub attribute_name_type: Option<OutputExpr>,
    pub host: bool,
    pub optional: bool,
    pub self_: bool,
    pub skip_self: bool,
}

/// Upstream `R3ConstructorFactoryMetadata.deps`: `R3DependencyMetadata[] | 'invalid' | null`.
#[derive(Clone, Debug, PartialEq)]
pub enum R3FactoryDeps {
    Valid(Vec<R3DependencyMetadata>),
    /// One or more parameters were not resolvable (`'invalid'`).
    Invalid,
    /// There is no constructor; the factory is inherited from the base class (`null`).
    Inherited,
}

/// Upstream `R3ConstructorFactoryMetadata`, with the `R3Reference` reduced to the expression the
/// TS pipeline passes as both its `value` and `type` (`o.variable(className)`).
pub struct R3ConstructorFactoryMetadata<'a> {
    pub name: &'a str,
    pub type_expr: OutputExpr,
    pub type_argument_count: usize,
    pub deps: &'a R3FactoryDeps,
    pub target: FactoryTarget,
}

/// Upstream `R3CompiledExpression` for a factory, with the type printed and the `pure` flag
/// `compileFactoryField` reads off the expression.
pub struct R3CompiledFactory {
    pub expression: OutputExpr,
    pub pure: bool,
    pub type_text: String,
}

// Upstream `InjectFlags` (packages/compiler/src/core.ts).
const INJECT_FLAGS_DEFAULT: u32 = 0;
const INJECT_FLAGS_HOST: u32 = 1;
const INJECT_FLAGS_SELF: u32 = 2;
const INJECT_FLAGS_SKIP_SELF: u32 = 4;
const INJECT_FLAGS_OPTIONAL: u32 = 8;
const INJECT_FLAGS_FOR_PIPE: u32 = 16;

fn core(imports: &mut ImportManager, name: &str) -> OutputExpr {
    OutputExpr::external(Some(imports.get_or_create_namespace("@angular/core")), name)
}

/// Upstream `compileFactoryFunction`, for the constructor factories the TS pipeline compiles
/// (it never passes delegated or expression factory metadata).
pub fn compile_factory_function(
    meta: &R3ConstructorFactoryMetadata,
    imports: &mut ImportManager,
) -> R3CompiledFactory {
    let t = OutputExpr::variable("__ngFactoryType__");
    let mut base_factory_var: Option<OutputExpr> = None;

    // The type to instantiate via constructor invocation: the type-to-create parameter provided
    // by the user (t) if specified, or the current type if not.
    let type_for_ctor = OutputExpr::binary(BinaryOperator::Or, t.clone(), meta.type_expr.clone());

    // A `@ts-ignore` on the statement lets code whose dependencies cannot be checked here still
    // compile and error at runtime instead.
    let factory_comments = match meta.deps {
        R3FactoryDeps::Valid(deps) if !deps.is_empty() => {
            vec![ng_template_pipeline::output::LeadingComment::ts_ignore()]
        }
        _ => Vec::new(),
    };

    let ctor_expr = match meta.deps {
        // There is a constructor (either explicitly or implicitly defined).
        R3FactoryDeps::Valid(deps) => Some(OutputExpr::instantiate(
            type_for_ctor.clone(),
            inject_dependencies(deps, meta.target, imports),
        )),
        R3FactoryDeps::Invalid => None,
        // There is no constructor, use the base class' factory to construct typeForCtor.
        R3FactoryDeps::Inherited => {
            let var = OutputExpr::variable(format!("ɵ{}_BaseFactory", meta.name));
            base_factory_var = Some(var.clone());
            Some(OutputExpr::call(var, vec![type_for_ctor.clone()]))
        }
    };

    let mut body: Vec<OutputStmt> = Vec::new();

    // Without a delegated or expression factory, the constructor expression is returned as is.
    match (ctor_expr, &base_factory_var) {
        // The expression cannot be formed so render an `ɵɵinvalidFactory()` call.
        (None, _) => body.push(OutputStmt::expression(OutputExpr::call(
            core(imports, "ɵɵinvalidFactory"),
            Vec::new(),
        ))),
        // This factory uses a base factory, so call `ɵɵgetInheritedFactory()` to compute it.
        (Some(_), Some(base_factory_var)) => {
            let get_inherited_factory_call = OutputExpr::call(
                core(imports, "ɵɵgetInheritedFactory"),
                vec![meta.type_expr.clone()],
            );
            // Memoize the base factoryFn: `baseFactory || (baseFactory = ɵɵgetInheritedFactory(...))`
            let base_factory = OutputExpr::binary(
                BinaryOperator::Or,
                base_factory_var.clone(),
                OutputExpr::binary(
                    BinaryOperator::Assign,
                    base_factory_var.clone(),
                    get_inherited_factory_call,
                ),
            );
            body.push(OutputStmt::return_expr(OutputExpr::call(
                base_factory,
                vec![type_for_ctor],
            )));
        }
        // This is straightforward factory, just return it.
        (Some(ret_expr), None) => {
            body.push(OutputStmt::return_with_comments(ret_expr, factory_comments))
        }
    }

    let mut factory_fn = OutputExpr::fn_expr_with_return_type(
        Some(format!("{}_Factory", meta.name)),
        vec![FnParam::with_type("__ngFactoryType__", "any")],
        body,
        Some("any".to_string()),
    );
    let mut pure = false;

    if let Some(OutputExpr::ReadVar(base_factory_name)) = &base_factory_var {
        // There is a base factory variable so wrap its declaration along with the factory
        // function into an IIFE.
        factory_fn = OutputExpr::call(
            OutputExpr::arrow_function(
                Vec::new(),
                OutputExpr::Block(vec![
                    OutputStmt::DeclareVarStmt {
                        name: base_factory_name.clone(),
                        value: None,
                        modifier: VarModifier::Let,
                        type_name: Some("any".to_string()),
                    },
                    OutputStmt::return_expr(factory_fn),
                ]),
                Some("any".to_string()),
            ),
            Vec::new(),
        );
        pure = true;
    }

    R3CompiledFactory {
        expression: factory_fn,
        pure,
        type_text: create_factory_type(meta, imports),
    }
}

/// Upstream `createFactoryType`, printed.
pub(crate) fn create_factory_type(
    meta: &R3ConstructorFactoryMetadata,
    imports: &mut ImportManager,
) -> String {
    let ctor_deps_type = match meta.deps {
        R3FactoryDeps::Valid(deps) => create_ctor_deps_type(deps),
        _ => None,
    };
    format!(
        "{}<{}, {}>",
        expr_to_js_single_quotes(&core(imports, "ɵɵFactoryDeclaration")),
        type_with_parameters(&meta.type_expr, meta.type_argument_count),
        ctor_deps_type.unwrap_or_else(|| "never".to_string())
    )
}

/// Upstream `typeWithParameters` (packages/compiler/src/render3/util.ts), printed.
pub fn type_with_parameters(type_expr: &OutputExpr, num_params: usize) -> String {
    let type_text = expr_to_js_single_quotes(type_expr);
    if num_params == 0 {
        return type_text;
    }
    format!("{}<{}>", type_text, vec!["any"; num_params].join(", "))
}

fn inject_dependencies(
    deps: &[R3DependencyMetadata],
    target: FactoryTarget,
    imports: &mut ImportManager,
) -> Vec<OutputExpr> {
    deps.iter()
        .enumerate()
        .map(|(index, dep)| compile_inject_dependency(dep, target, index, imports))
        .collect()
}

/// Upstream `compileInjectDependency`.
fn compile_inject_dependency(
    dep: &R3DependencyMetadata,
    target: FactoryTarget,
    index: usize,
    imports: &mut ImportManager,
) -> OutputExpr {
    // Interpret the dependency according to its resolved type.
    let Some(token) = &dep.token else {
        return OutputExpr::call(
            core(imports, "ɵɵinvalidFactoryDep"),
            vec![OutputExpr::number(index as f64)],
        );
    };
    if dep.attribute_name_type.is_some() {
        // An `@Attribute()` dependency. The generated code still uses the token, in case the
        // attribute name is not a string literal; the name type is only used for typings.
        return OutputExpr::call(core(imports, "ɵɵinjectAttribute"), vec![token.clone()]);
    }
    // Build up the injection flags according to the metadata.
    let flags = INJECT_FLAGS_DEFAULT
        | if dep.self_ { INJECT_FLAGS_SELF } else { 0 }
        | if dep.skip_self {
            INJECT_FLAGS_SKIP_SELF
        } else {
            0
        }
        | if dep.host { INJECT_FLAGS_HOST } else { 0 }
        | if dep.optional {
            INJECT_FLAGS_OPTIONAL
        } else {
            0
        }
        | if target == FactoryTarget::Pipe {
            INJECT_FLAGS_FOR_PIPE
        } else {
            0
        };

    // If this dependency is optional or otherwise has non-default flags, then additional
    // parameters describing how to inject the dependency must be passed to the inject function.
    let mut inject_args = vec![token.clone()];
    if flags != INJECT_FLAGS_DEFAULT || dep.optional {
        inject_args.push(OutputExpr::number(flags as f64));
    }
    OutputExpr::call(core(imports, get_inject_fn(target)), inject_args)
}

/// Upstream `createCtorDepsType`, printed; `None` for `NONE_TYPE` (printed `never`).
fn create_ctor_deps_type(deps: &[R3DependencyMetadata]) -> Option<String> {
    let mut has_types = false;
    let attribute_types: Vec<OutputExpr> = deps
        .iter()
        .map(|dep| match create_ctor_dep_type(dep) {
            Some(t) => {
                has_types = true;
                t
            }
            None => OutputExpr::null(),
        })
        .collect();
    has_types.then(|| expr_to_js_single_quotes(&OutputExpr::array(attribute_types)))
}

/// Upstream `createCtorDepType`.
fn create_ctor_dep_type(dep: &R3DependencyMetadata) -> Option<OutputExpr> {
    let mut entries: Vec<(&str, OutputExpr)> = Vec::new();
    if let Some(attribute_name_type) = &dep.attribute_name_type {
        entries.push(("attribute", attribute_name_type.clone()));
    }
    if dep.optional {
        entries.push(("optional", OutputExpr::bool(true)));
    }
    if dep.host {
        entries.push(("host", OutputExpr::bool(true)));
    }
    if dep.self_ {
        entries.push(("self", OutputExpr::bool(true)));
    }
    if dep.skip_self {
        entries.push(("skipSelf", OutputExpr::bool(true)));
    }
    (!entries.is_empty()).then(|| OutputExpr::map(entries))
}

/// Upstream `getInjectFn`.
fn get_inject_fn(target: FactoryTarget) -> &'static str {
    match target {
        FactoryTarget::Component | FactoryTarget::Directive | FactoryTarget::Pipe => {
            "ɵɵdirectiveInject"
        }
        FactoryTarget::NgModule | FactoryTarget::Injectable | FactoryTarget::Service => "ɵɵinject",
    }
}

/// What `buildDeps` computes: the factory dependencies, plus the spans of the DI parameter
/// decorators it strips from the source (`s.remove(decorator.decoratorSpan)`).
pub struct BuiltDeps {
    pub deps: R3FactoryDeps,
    pub removed_decorator_spans: Vec<SpanMetadata>,
}

/// Port of `buildDeps` (`src/compiler-utils.ts`): the factory dependencies of a class from its
/// constructor parameters, mirroring ngtsc's `getConstructorDependencies` and
/// `unwrapConstructorDependencies`.
pub fn build_deps(
    constructor_params: Option<&[ConstructorParamMetadata]>,
    uses_inheritance: bool,
) -> BuiltDeps {
    let mut removed_decorator_spans = Vec::new();
    let Some(constructor_params) = constructor_params else {
        return BuiltDeps {
            deps: if uses_inheritance {
                R3FactoryDeps::Inherited
            } else {
                R3FactoryDeps::Valid(Vec::new())
            },
            removed_decorator_spans,
        };
    };

    let mut has_invalid_dep = false;
    let deps = constructor_params
        .iter()
        .map(|param| {
            // Equivalent to ngtsc's `valueReferenceToExpression(param.typeValueReference)`: no
            // token when the type has no runtime value. The analyzer leaves `type_name` unset for
            // parameters without a runtime-referenceable type (primitives, unions, inline types,
            // no annotation), which ngtsc also treats as UNAVAILABLE (upstream c2772aa836).
            let type_name = if param.is_type_only {
                None
            } else {
                param.type_name.as_deref()
            };
            let mut token_resolved = type_name.is_some();
            // The type's own binding in this file, never a new namespace import (upstream
            // 7c64deacf4: namespace imports for DI tokens break google3 builds).
            let mut token = type_name.map_or_else(OutputExpr::null, OutputExpr::variable);
            let mut attribute_name_type = None;
            let mut host = false;
            let mut optional = false;
            let mut self_ = false;
            let mut skip_self = false;

            // Mirrors ngtsc's `getConstructorDependencies()` decorator loop. `@Inject` and
            // `@Attribute` provide explicit tokens that override the type reference, so even a
            // type-only parameter is valid if one of these decorators is present.
            for decorator in &param.decorators {
                let arg = decorator.args.as_ref().and_then(|args| args.first());
                let decorator_kind = decorator
                    .canonical_name
                    .as_deref()
                    .unwrap_or(&decorator.name);
                let arg_expr = |arg: &ng_analyze::DecoratorArg| {
                    if arg.is_literal {
                        OutputExpr::single_quote_string(arg.value.clone())
                    } else {
                        OutputExpr::wrapped(arg.value.clone())
                    }
                };
                let is_inject_decorator = match decorator_kind {
                    "Optional" => {
                        optional = true;
                        true
                    }
                    "Self" => {
                        self_ = true;
                        true
                    }
                    "SkipSelf" => {
                        skip_self = true;
                        true
                    }
                    "Host" => {
                        host = true;
                        true
                    }
                    "Inject" => {
                        if let Some(arg) = arg {
                            token = arg_expr(arg);
                            token_resolved = true;
                        }
                        true
                    }
                    "Attribute" => {
                        if let Some(arg) = arg {
                            token = arg_expr(arg);
                            attribute_name_type = Some(if arg.is_literal {
                                OutputExpr::single_quote_string(arg.value.clone())
                            } else {
                                OutputExpr::wrapped("unknown")
                            });
                            token_resolved = true;
                        }
                        true
                    }
                    _ => false,
                };
                if is_inject_decorator {
                    if let Some(span) = decorator.decorator_span {
                        removed_decorator_spans.push(span);
                    }
                }
            }

            // If no valid token was resolved, this parameter is invalid (ngtsc adds it to the
            // errors when `token === null`).
            if !token_resolved {
                has_invalid_dep = true;
            }

            R3DependencyMetadata {
                token: Some(token),
                attribute_name_type,
                host,
                optional,
                self_,
                skip_self,
            }
        })
        .collect();

    BuiltDeps {
        // `unwrapConstructorDependencies()`: one unavailable type without an `@Inject` or
        // `@Attribute` override makes the whole list invalid.
        deps: if has_invalid_dep {
            R3FactoryDeps::Invalid
        } else {
            R3FactoryDeps::Valid(deps)
        },
        removed_decorator_spans,
    }
}

/// Port of `compileFactoryField` (`src/processor.ts`): the printed `static ɵfac` member.
pub fn compile_factory_field(
    factory: &R3CompiledFactory,
    is_closure_compiler_enabled: bool,
) -> String {
    crate::module::create_static_field(
        "ɵfac",
        &expr_to_js_single_quotes(&factory.expression),
        Some(&factory.type_text),
        factory.pure,
        is_closure_compiler_enabled,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(deps: &R3FactoryDeps, target: FactoryTarget) -> (String, R3CompiledFactory) {
        let mut imports = ImportManager::new();
        let factory = compile_factory_function(
            &R3ConstructorFactoryMetadata {
                name: "Cmp",
                type_expr: OutputExpr::variable("Cmp"),
                type_argument_count: 1,
                deps,
                target,
            },
            &mut imports,
        );
        (expr_to_js_single_quotes(&factory.expression), factory)
    }

    fn dep(token: &str) -> R3DependencyMetadata {
        R3DependencyMetadata {
            token: Some(OutputExpr::variable(token)),
            attribute_name_type: None,
            host: false,
            optional: false,
            self_: false,
            skip_self: false,
        }
    }

    #[test]
    fn injects_constructor_dependencies_with_flags() {
        let optional = R3DependencyMetadata {
            optional: true,
            ..dep("Dep")
        };
        let attribute = R3DependencyMetadata {
            attribute_name_type: Some(OutputExpr::single_quote_string("name")),
            ..dep("'name'")
        };
        let deps = R3FactoryDeps::Valid(vec![optional, attribute]);
        let (code, factory) = compile(&deps, FactoryTarget::Pipe);
        assert!(code.contains(
            "return new (__ngFactoryType__ || Cmp)(i0.ɵɵdirectiveInject(Dep, 24), i0.ɵɵinjectAttribute('name'));"
        ));
        assert!(code.contains("/* @ts-ignore */"));
        assert!(!factory.pure);
        assert_eq!(
            factory.type_text,
            "i0.ɵɵFactoryDeclaration<Cmp<any>, [{optional: true}, {attribute: 'name'}]>"
        );
    }

    #[test]
    fn invalid_dependencies_give_an_invalid_factory() {
        let (code, factory) = compile(&R3FactoryDeps::Invalid, FactoryTarget::Injectable);
        assert!(code.contains("i0.ɵɵinvalidFactory();"));
        assert_eq!(
            factory.type_text,
            "i0.ɵɵFactoryDeclaration<Cmp<any>, never>"
        );
    }

    #[test]
    fn inherited_factories_memoize_the_base_factory() {
        let (code, factory) = compile(&R3FactoryDeps::Inherited, FactoryTarget::Directive);
        assert!(code.starts_with("((): any => {"));
        assert!(code.contains("let ɵCmp_BaseFactory: any;"));
        assert!(code.contains(
            "return (ɵCmp_BaseFactory || (ɵCmp_BaseFactory = i0.ɵɵgetInheritedFactory(Cmp)))(__ngFactoryType__ || Cmp);"
        ));
        assert!(factory.pure);
    }
}
