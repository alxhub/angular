//! Phase: Generate Variables (port of upstream `phases/generate_variables.ts`).
//!
//! Generate a preamble sequence for each view creation block and listener function which declares
//! any variables that may be referenced in other operations in the block.
//!
//! Variables generated include:
//!   * a saved view context to be used to restore the current view in event listeners.
//!   * the context of the restored view within event listener handlers.
//!   * context variables from the current view as well as all parent views (including the root
//!     context if needed).
//!   * local references from elements within the current view and any lexical parents.
//!
//! Variables are generated here unconditionally, and may optimized away in future operations if it
//! turns out their values (and any side effects) are unused.

use crate::compilation::{ComponentCompilationJob, ContextVariableValue};
use crate::ir::{
    CreateOp, IrOp, SemanticVariable, SemanticVariableId, SemanticVariableKind, UpdateOp,
    VariableFlags, VariableOp, XrefId,
};
use crate::output::OutputExpr;

pub fn phase_generate_variables(job: &mut ComponentCompilationJob) {
    let root = job.root.xref;
    recursively_process_view(job, root, None);
}

/// Process the given view and generate preambles for it and any listeners that it declares.
///
/// `parent_scope` is the scope of the parent view, if any.
fn recursively_process_view(
    job: &mut ComponentCompilationJob,
    view: XrefId,
    parent_scope: Option<&Scope>,
) {
    // Extract a `Scope` from this view.
    let scope = get_scope_for_view(job, view, parent_scope);

    let create_ids = job.get_view(view).unwrap().create.ids();
    for id in create_ids {
        let Some(op) = job.get_view(view).unwrap().create.get(id) else {
            continue;
        };
        match op {
            CreateOp::ConditionalCreate { view_xref, .. }
            | CreateOp::ConditionalBranchCreate { view_xref, .. } => {
                // Descend into child embedded views.
                let child = *view_xref;
                recursively_process_view(job, child, Some(&scope));
            }
            CreateOp::DomTemplate { xref, .. } => {
                let child = *xref;
                recursively_process_view(job, child, Some(&scope));
            }
            CreateOp::Projection {
                fallback_view_xref: Some(fallback),
                ..
            } => {
                let fallback = *fallback;
                recursively_process_view(job, fallback, Some(&scope));
            }
            CreateOp::RepeaterCreate {
                item_view_xref,
                empty_view_xref,
                track_by_ops,
                ..
            } => {
                // Descend into child embedded views.
                let (item, empty, has_track_ops) =
                    (*item_view_xref, *empty_view_xref, track_by_ops.is_some());
                recursively_process_view(job, item, Some(&scope));
                if let Some(empty) = empty {
                    recursively_process_view(job, empty, Some(&scope));
                }
                if has_track_ops {
                    let ops = generate_variables_in_scope_for_view(job, view, &scope, false);
                    prepend_nested(job, view, id, ops);
                }
            }
            op if op.is_listener_like() => {
                // Prepend variables to listener handler functions.
                let ops = generate_variables_in_scope_for_view(job, view, &scope, true);
                prepend_nested(job, view, id, ops);
            }
            _ => {}
        }
    }

    // Prepend the declarations for all available variables in scope to the `update` block.
    let create_ops = generate_variables_in_scope_for_view(job, view, &scope, false);
    let update_ops = generate_variables_in_scope_for_view(job, view, &scope, false);
    let unit = job.get_view_mut(view).unwrap();
    unit.create.prepend(
        create_ops
            .into_iter()
            .map(CreateOp::from_variable)
            .collect(),
    );
    unit.update.prepend(
        update_ops
            .into_iter()
            .map(UpdateOp::from_variable)
            .collect(),
    );

    // Arrow functions get their own scope (upstream calls `getScopeForView` again for them).
    let function_count = job.get_view(view).unwrap().functions().len();
    let mut function_ops = Vec::with_capacity(function_count);
    for _ in 0..function_count {
        let function_scope = get_scope_for_view(job, view, parent_scope);
        function_ops.push(generate_variables_in_scope_for_view(
            job,
            view,
            &function_scope,
            true,
        ));
    }
    let mut function_ops = function_ops.into_iter();
    job.get_view_mut(view)
        .unwrap()
        .for_each_function_mut(|func| {
            let ops = function_ops.next().unwrap_or_default();
            func.ops
                .prepend(ops.into_iter().map(UpdateOp::from_variable).collect());
        });
}

/// Prepends variable ops to the nested op list (listener handler or `track` ops) of a create op.
fn prepend_nested(
    job: &mut ComponentCompilationJob,
    view: XrefId,
    id: crate::ir::OpId,
    ops: Vec<VariableOp>,
) {
    let unit = job.get_view_mut(view).unwrap();
    let nested = unit
        .create
        .get_mut(id)
        .and_then(|op| op.nested_ops_mut())
        .expect("op with nested ops");
    nested.prepend(ops.into_iter().map(UpdateOp::from_variable).collect());
}

/// Lexical scope of a view, including a reference to its parent view's scope, if any.
struct Scope<'p> {
    /// `XrefId` of the view to which this scope corresponds.
    view: XrefId,
    view_context_variable: SemanticVariableId,
    context_variables: Vec<(String, SemanticVariableId)>,
    aliases: Vec<SemanticVariableId>,
    boundary_variables: Vec<(XrefId, SemanticVariableId)>,
    /// Local references collected from elements within the view.
    references: Vec<Reference>,
    /// `@let` declarations collected from the view.
    let_declarations: Vec<LetDeclaration>,
    /// `Scope` of the parent view, if any.
    parent: Option<&'p Scope<'p>>,
}

/// Information needed about a local reference collected from an element within a view.
struct Reference {
    /// `XrefId` of the element-like node which this reference targets.
    ///
    /// The reference may be either to the element (or template) itself, or to a directive on it.
    target_id: XrefId,
    /// A generated offset of this reference among all the references on a specific element.
    offset: usize,
    variable: SemanticVariableId,
}

/// Information about `@let` declaration collected from a view.
struct LetDeclaration {
    /// `XrefId` of the `@let` declaration that the reference is pointing to.
    target_id: XrefId,
    /// Variable referring to the declaration.
    variable: SemanticVariableId,
}

/// Process a view and generate a `Scope` representing the variables available for reference within
/// that view.
fn get_scope_for_view<'p>(
    job: &mut ComponentCompilationJob,
    view: XrefId,
    parent: Option<&'p Scope<'p>>,
) -> Scope<'p> {
    let view_context_variable = job.variables.add(SemanticVariable::context(view));
    let mut scope = Scope {
        view,
        view_context_variable,
        context_variables: Vec::new(),
        aliases: Vec::new(),
        boundary_variables: Vec::new(),
        references: Vec::new(),
        let_declarations: Vec::new(),
        parent,
    };

    let identifiers: Vec<String> = job
        .get_view(view)
        .unwrap()
        .context_variables
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    for identifier in identifiers {
        let variable = job
            .variables
            .add(SemanticVariable::identifier(identifier.clone(), false));
        scope.context_variables.push((identifier, variable));
    }

    let mut new_aliases = Vec::new();
    let ops: Vec<_> = job
        .get_view(view)
        .unwrap()
        .create
        .iter()
        .filter_map(|op| match op {
            CreateOp::ElementStart {
                xref, local_refs, ..
            }
            | CreateOp::DomTemplate {
                xref, local_refs, ..
            } => Some(ScopeOp::LocalRefs(
                *xref,
                local_refs.iter().map(|(name, _)| name.clone()).collect(),
            )),
            CreateOp::BoundaryCreate { xref } => Some(ScopeOp::Boundary(*xref)),
            CreateOp::DeclareLet {
                xref,
                declared_name,
                ..
            } => Some(ScopeOp::DeclareLet(*xref, declared_name.clone())),
            CreateOp::ConditionalBranchCreate {
                boundary_error: Some(info),
                ..
            } => Some(ScopeOp::BoundaryError(
                info.boundary,
                info.context_variables.clone(),
            )),
            _ => None,
        })
        .collect();
    for op in ops {
        match op {
            ScopeOp::LocalRefs(target_id, names) => {
                for (offset, name) in names.into_iter().enumerate() {
                    let variable = job.variables.add(SemanticVariable::identifier(name, false));
                    scope.references.push(Reference {
                        target_id,
                        offset,
                        variable,
                    });
                }
            }
            ScopeOp::Boundary(boundary) => {
                let variable = job
                    .variables
                    .add(SemanticVariable::boundary_state(boundary));
                scope.boundary_variables.push((boundary, variable));
            }
            ScopeOp::DeclareLet(target_id, name) => {
                let variable = job.variables.add(SemanticVariable::identifier(name, false));
                scope.let_declarations.push(LetDeclaration {
                    target_id,
                    variable,
                });
            }
            ScopeOp::BoundaryError(boundary, context_variables) => {
                let error_prop = OutputExpr::boundary_state(boundary).prop("error");
                for (name, value) in context_variables {
                    if value == "$error" {
                        new_aliases.push(
                            job.variables
                                .add(SemanticVariable::alias(name, error_prop.clone())),
                        );
                    }
                }
            }
        }
    }
    let unit = job.get_view_mut(view).unwrap();
    unit.aliases.extend(new_aliases);
    scope.aliases = unit.aliases.clone();

    scope
}

/// The create ops a scope collects declarations from.
enum ScopeOp {
    LocalRefs(XrefId, Vec<String>),
    Boundary(XrefId),
    DeclareLet(XrefId, String),
    BoundaryError(XrefId, Vec<(String, String)>),
}

/// Generate declarations for all variables that are in scope for a given view.
///
/// This is a recursive process, as views inherit variables available from their parent view, which
/// itself may have inherited variables, etc.
fn generate_variables_in_scope_for_view(
    job: &mut ComponentCompilationJob,
    view: XrefId,
    scope: &Scope<'_>,
    is_callback: bool,
) -> Vec<VariableOp> {
    let mut new_ops = Vec::new();

    if scope.view != view {
        // Before generating variables for a parent view, we need to switch to the context of the
        // parent view with a `nextContext` expression. This context switching operation itself
        // declares a variable, because the context of the view may be referenced directly.
        new_ops.push(VariableOp::new(
            job.allocate_xref_id(),
            scope.view_context_variable,
            OutputExpr::NextContext { steps: 1 },
            VariableFlags::NONE,
        ));
    }

    // Add variables for all context variables available in this scope's view.
    let scope_view_variables = job.get_view(scope.view).unwrap().context_variables.clone();
    for (name, value) in scope_view_variables {
        let context = OutputExpr::context(scope.view);
        // We either read the context, or, if the variable is CTX_REF, use the context directly.
        let variable = match value {
            ContextVariableValue::CtxRef => context,
            ContextVariableValue::Index(index) => {
                OutputExpr::read_key(context, OutputExpr::number(index as f64))
            }
            ContextVariableValue::Property(property) => OutputExpr::read_prop(context, property),
        };
        let semantic = scope
            .context_variables
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| *v)
            .expect("context variable in scope");
        // Add the variable declaration.
        new_ops.push(VariableOp::new(
            job.allocate_xref_id(),
            semantic,
            variable,
            VariableFlags::NONE,
        ));
    }

    for &alias in &scope.aliases {
        let SemanticVariableKind::Alias { expression, .. } = &job.variables.get(alias).kind else {
            panic!("AssertionError: expected an alias variable");
        };
        let initializer = expression.clone();
        new_ops.push(VariableOp::new(
            job.allocate_xref_id(),
            alias,
            initializer,
            VariableFlags::ALWAYS_INLINE,
        ));
    }

    for &(boundary, variable) in &scope.boundary_variables {
        new_ops.push(VariableOp::new(
            job.allocate_xref_id(),
            variable,
            get_boundary(boundary),
            VariableFlags::NONE,
        ));
    }

    // Add variables for all local references declared for elements in this scope.
    for reference in &scope.references {
        new_ops.push(VariableOp::new(
            job.allocate_xref_id(),
            reference.variable,
            OutputExpr::Reference {
                target: reference.target_id,
                offset: reference.offset,
                slot: 0,
            },
            VariableFlags::NONE,
        ));
    }

    if scope.view != view || is_callback {
        for decl in &scope.let_declarations {
            new_ops.push(VariableOp::new(
                job.allocate_xref_id(),
                decl.variable,
                OutputExpr::ContextLetReference {
                    target: decl.target_id,
                    slot: 0,
                },
                VariableFlags::NONE,
            ));
        }
    }

    if let Some(parent) = scope.parent {
        // Recursively add variables from the parent scope.
        new_ops.extend(generate_variables_in_scope_for_view(
            job, view, parent, false,
        ));
    }
    new_ops
}

/// `ɵɵgetBoundary(slot)` (upstream `ng.getBoundary(new ir.SlotLiteralExpr(handle))`).
fn get_boundary(boundary: XrefId) -> OutputExpr {
    OutputExpr::call(
        OutputExpr::external("i0", "ɵɵgetBoundary"),
        vec![OutputExpr::SlotLiteral(boundary)],
    )
}
