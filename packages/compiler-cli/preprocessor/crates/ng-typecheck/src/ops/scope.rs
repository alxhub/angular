//! Local scope within the type check block for a particular template (upstream
//! `typecheck/ops/scope.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/scope.ts

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use ng_template_parser::directive_matching::CssSelector;
use ng_template_parser::ml_parser::tags::{is_ng_template, split_ns_name};
use ng_template_parser::r3_ast::{
    BoundAttribute, BoundEvent, BoundaryErrorBlock, Component, DeferredBlock,
    DeferredBlockTriggers, DeferredTrigger, DeferredTriggerKind, Directive, Element, ForLoopBlock,
    HostElement, Icu, IcuPlaceholder, IfBlockBranch, LetDeclaration, Node, Reference, Template,
    Variable,
};
use ng_template_parser::render3::view::t2_api::{DirectiveOwner, MatchSource, ReferenceTarget};

use crate::api::{DiagnosticCategoryLabel, TcbDirectiveMetadata, TcbSpanFile};
use crate::by_address::ByAddress;
use crate::oob::UnclaimedBinding;
use crate::ops::base::{CircularFallback, TcbError, TcbOp, TcbResult};
use crate::ops::boundary::TcbBoundaryOp;
use crate::ops::codegen::{TcbExpr, TcbSpans};
use crate::ops::completions::TcbComponentContextCompletionOp;
use crate::ops::content_projection::TcbControlFlowContentProjectionOp;
use crate::ops::context::Context;
use crate::ops::directive_constructor::TcbDirectiveCtorOp;
use crate::ops::directive_type::{
    TcbGenericDirectiveTypeWithAnyParamsOp, TcbNonGenericDirectiveTypeOp,
};
use crate::ops::element::TcbElementOp;
use crate::ops::events::{TcbDirectiveOutputsOp, TcbUnclaimedOutputsOp};
use crate::ops::expression::{tcb_expression, TcbConditionOp, TcbExpressionOp};
use crate::ops::for_block::TcbForOfOp;
use crate::ops::host::TcbHostElementOp;
use crate::ops::if_block::TcbIfBlockOp;
use crate::ops::inputs::{TcbDirectiveInputsOp, TcbUnclaimedInputsOp};
use crate::ops::intersection_observer::TcbIntersectionObserverOp;
use crate::ops::r#let::TcbLetDeclarationOp;
use crate::ops::references::{
    LocalSymbol, ReferenceOpTarget, TcbInvalidReferenceOp, TcbReferenceOp,
};
use crate::ops::schema::{SchemaCheckedElement, TcbDomSchemaCheckerOp};
use crate::ops::selectorless::TcbComponentNodeOp;
use crate::ops::signal_forms::{
    get_custom_field_directive_type, is_form_control, is_native_field, CustomFormControlType,
    TcbNativeFieldOp, TcbNativeRadioButtonFieldOp,
};
use crate::ops::switch_block::TcbSwitchOp;
use crate::ops::template::{TcbTemplateBodyOp, TcbTemplateContextOp};
use crate::ops::variables::{
    TcbBlockImplicitVariableOp, TcbBlockVariableOp, TcbTemplateVariableOp,
};

/// An entry of the `opQueue`: an op yet to be executed, or the memoized result of executing it
/// (`TcbOp | TcbExpr | null`).
enum QueueEntry<'a> {
    Op(Box<dyn TcbOp<'a> + 'a>),
    Expr(TcbExpr),
    Null,
}

/// A value of the `varMap`: the index of the variable's op in the `opQueue`, or a pre-resolved
/// variable identifier (`number | TcbExpr`).
enum VarEntry {
    OpIndex(usize),
    Expr(TcbExpr),
}

/// The node providing the scope around a `Scope`'s children (the `scopedNode` parameter of
/// upstream's `Scope.forNodes`:
/// `Template | IfBlockBranch | ForLoopBlock | HostElement | BoundaryErrorBlock | null`).
#[derive(Clone, Copy)]
pub enum ScopedNodeArg<'a> {
    Template(&'a Template),
    IfBlockBranch(&'a IfBlockBranch),
    ForLoopBlock(&'a ForLoopBlock),
    HostElement(&'a HostElement),
    BoundaryErrorBlock(&'a BoundaryErrorBlock),
}

/// Element-like nodes whose inputs and outputs a scope appends (`Element | Template`).
#[derive(Clone, Copy)]
enum ElementOrTemplate<'a> {
    Element(&'a Element),
    Template(&'a Template),
}

impl<'a> ElementOrTemplate<'a> {
    fn owner(self) -> DirectiveOwner<'a> {
        match self {
            ElementOrTemplate::Element(e) => DirectiveOwner::Element(e),
            ElementOrTemplate::Template(t) => DirectiveOwner::Template(t),
        }
    }
}

/// Local scope within the type check block for a particular template (upstream `Scope`).
///
/// The top-level template and each nested `<ng-template>` have their own `Scope`, which exist in
/// a hierarchy. The structure of this hierarchy mirrors the syntactic scopes in the generated
/// type check block, where each nested template is encased in an `if` structure.
///
/// As a template's `TcbOp`s are executed in a given `Scope`, statements are added via
/// `add_statement()`. When this processing is complete, the `Scope` can be turned into a list of
/// statements via `render()`.
///
/// If a `TcbOp` requires the output of another, it can call `resolve()`.
///
/// The scope's tables live behind `RefCell`s, since executing an op re-enters the scope that
/// holds it; no borrow is held while an op executes.
pub struct Scope<'s, 'a> {
    tcb: &'s Context<'a>,
    parent: Option<&'s Scope<'s, 'a>>,
    guard: Option<TcbExpr>,

    /// A queue of operations which need to be performed to generate the TCB code for this scope.
    ///
    /// This array can contain either a `TcbOp` which has yet to be executed, or a `TcbExpr|null`
    /// representing the memoized result of executing the operation. As operations are executed,
    /// their results are written into the `opQueue`, overwriting the original operation.
    ///
    /// If an operation is in the process of being executed, it is temporarily overwritten here
    /// with its circular fallback. This way, if a cycle is encountered where an operation depends
    /// transitively on its own result, the inner operation will infer the least narrow type that
    /// fits instead. This has the same semantics as TypeScript itself when types are referenced
    /// circularly.
    op_queue: RefCell<Vec<QueueEntry<'a>>>,

    /// A map of `Element`s to the index of their `TcbElementOp` in the `opQueue`.
    element_op_map: RefCell<HashMap<ByAddress<'a, Element>, usize>>,

    /// A map of `HostElement`s to the index of their `TcbHostElementOp` in the `opQueue`.
    host_element_op_map: RefCell<HashMap<ByAddress<'a, HostElement>, usize>>,

    /// A map of `Component`s to the index of their `TcbComponentNodeOp` in the `opQueue`.
    component_node_op_map: RefCell<HashMap<ByAddress<'a, Component>, usize>>,

    /// A map of maps which tracks the index of `TcbDirectiveCtorOp`s in the `opQueue` for each
    /// directive on a `Element` or `Template` node.
    #[allow(clippy::type_complexity)]
    directive_op_map:
        RefCell<HashMap<DirectiveOwner<'a>, HashMap<ByAddress<'a, TcbDirectiveMetadata>, usize>>>,

    /// A map of `Reference`s to the index of their `TcbReferenceOp` in the `opQueue`.
    reference_op_map: RefCell<IndexMap<ByAddress<'a, Reference>, usize>>,

    /// Map of immediately nested <ng-template>s (within this `Scope`) represented by `Template`
    /// nodes to the index of their `TcbTemplateContextOp`s in the `opQueue`.
    template_ctx_op_map: RefCell<HashMap<ByAddress<'a, Template>, usize>>,

    /// Map of variables declared on the template that created this `Scope` (represented by
    /// `Variable` nodes) to the index of their `TcbVariableOp`s in the `opQueue`, or to
    /// pre-resolved variable identifiers.
    var_map: RefCell<IndexMap<ByAddress<'a, Variable>, VarEntry>>,

    /// A map of the names of `LetDeclaration`s to the index of their op in the `opQueue`.
    ///
    /// Assumes that there won't be duplicated `@let` declarations within the same scope.
    let_decl_op_map: RefCell<HashMap<String, (usize, &'a LetDeclaration)>>,

    /// Statements for this template.
    ///
    /// Executing the `TcbOp`s in the `opQueue` populates this array.
    statements: RefCell<Vec<TcbExpr>>,

    /// The text the spans of this scope's nodes point into: the class file for the host element's
    /// scope, the template otherwise. Not in upstream, whose spans need no conversion (see
    /// [`TcbSpans`]).
    span_file: TcbSpanFile,
}

/// Gets names of the for loop context variables and their types.
fn get_for_loop_context_variable_type(name: &str) -> Option<&'static str> {
    match name {
        "$first" | "$last" | "$even" | "$odd" => Some("boolean"),
        "$index" | "$count" => Some("number"),
        _ => None,
    }
}

impl<'s, 'a> Scope<'s, 'a> {
    fn new(
        tcb: &'s Context<'a>,
        parent: Option<&'s Scope<'s, 'a>>,
        guard: Option<TcbExpr>,
        span_file: TcbSpanFile,
    ) -> Self {
        Self {
            tcb,
            parent,
            guard,
            span_file,
            op_queue: RefCell::new(Vec::new()),
            element_op_map: RefCell::new(HashMap::new()),
            host_element_op_map: RefCell::new(HashMap::new()),
            component_node_op_map: RefCell::new(HashMap::new()),
            directive_op_map: RefCell::new(HashMap::new()),
            reference_op_map: RefCell::new(IndexMap::new()),
            template_ctx_op_map: RefCell::new(HashMap::new()),
            var_map: RefCell::new(IndexMap::new()),
            let_decl_op_map: RefCell::new(HashMap::new()),
            statements: RefCell::new(Vec::new()),
        }
    }

    /// The overall context of TCB generation.
    pub fn tcb(&self) -> &'s Context<'a> {
        self.tcb
    }

    /// Converts the spans of this scope's nodes into the offsets span comments record.
    pub fn spans(&self) -> TcbSpans<'s> {
        TcbSpans::new(self.tcb.span_offsets, self.span_file)
    }

    /// Constructs a `Scope` given either a `Template` or a list of `Node`s.
    ///
    /// * `tcb` - the overall context of TCB generation.
    /// * `parent_scope` - the `Scope` of the parent template (if any) or `None` if this is the
    ///   root `Scope`.
    /// * `scoped_node` - Node that provides the scope around the child nodes (e.g. a `Template`
    ///   node exposing variables to its children).
    /// * `children` - Child nodes that should be appended to the TCB.
    /// * `guard` - an expression that is applied to this scope for type narrowing purposes.
    pub fn for_nodes(
        tcb: &'s Context<'a>,
        parent_scope: Option<&'s Scope<'s, 'a>>,
        scoped_node: Option<ScopedNodeArg<'a>>,
        children: Option<&'a [Node]>,
        guard: Option<TcbExpr>,
    ) -> TcbResult<Self> {
        // The host element's bindings are parsed from the class's file; every other node, and any
        // scope nested in the host's, keeps its parent's text.
        let span_file = match (&scoped_node, parent_scope) {
            (Some(ScopedNodeArg::HostElement(_)), _) => TcbSpanFile::Class,
            (_, Some(parent)) => parent.span_file,
            (_, None) => TcbSpanFile::Template,
        };
        let scope = Scope::new(tcb, parent_scope, guard, span_file);

        if parent_scope.is_none() && tcb.env.config().enable_template_type_checker {
            // Add an autocompletion point for the component context.
            scope.push_op(TcbComponentContextCompletionOp);
        }

        // If given an actual `Template` instance, then process any additional information it
        // has.
        match scoped_node {
            Some(ScopedNodeArg::Template(template)) => {
                // The template's variable declarations need to be added as `TcbVariableOp`s.
                let mut var_map: HashMap<&str, &'a Variable> = HashMap::new();

                for v in &template.variables {
                    // Validate that variables on the `Template` are only declared once.
                    if let Some(first_decl) = var_map.get(v.name.as_str()) {
                        tcb.oob_recorder
                            .duplicate_template_var(&tcb.id, v, first_decl);
                    } else {
                        var_map.insert(&v.name, v);
                    }
                    Scope::register_variable(&scope, v, TcbTemplateVariableOp::new(template, v));
                }
            }
            Some(ScopedNodeArg::IfBlockBranch(branch)) => {
                if let (Some(expression), Some(expression_alias)) =
                    (&branch.expression, &branch.expression_alias)
                {
                    let initializer = tcb_expression(&expression.ast, tcb, &scope)?;
                    Scope::register_variable(
                        &scope,
                        expression_alias,
                        TcbBlockVariableOp::new(initializer, expression_alias),
                    );
                }
            }
            Some(ScopedNodeArg::BoundaryErrorBlock(block)) => {
                for variable in &block.context_variables {
                    let type_expr = match variable.value.as_str() {
                        "$error" => TcbExpr::new("(err as Error)"),
                        "$reset" => TcbExpr::new("(() => {})"),
                        _ => {
                            return Err(TcbError(format!(
                                "Unrecognized context variable {}",
                                variable.value
                            )))
                        }
                    };
                    Scope::register_variable(
                        &scope,
                        variable,
                        TcbBlockVariableOp::new(type_expr, variable),
                    );
                }
            }
            Some(ScopedNodeArg::ForLoopBlock(block)) => {
                // Register the variable for the loop so it can be resolved by
                // children. It'll be declared once the loop is created.
                let loop_initializer = TcbExpr::new(tcb.allocate_id())
                    .with_parse_span_info(scope.spans().info(&block.item.source_span));
                scope
                    .var_map
                    .borrow_mut()
                    .insert(ByAddress(&block.item), VarEntry::Expr(loop_initializer));

                for variable in &block.context_variables {
                    let Some(r#type) = get_for_loop_context_variable_type(&variable.value) else {
                        return Err(TcbError(format!(
                            "Unrecognized for loop context variable {}",
                            variable.name
                        )));
                    };

                    Scope::register_variable(
                        &scope,
                        variable,
                        TcbBlockImplicitVariableOp::new(TcbExpr::new(r#type), variable),
                    );
                }
            }
            Some(ScopedNodeArg::HostElement(host)) => {
                scope.append_node(NodeLike::HostElement(host))?;
            }
            None => {}
        }
        if let Some(children) = children {
            for node in children {
                scope.append_node(NodeLike::Node(node))?;
            }
        }
        // Once everything is registered, we need to check if there are `@let`
        // declarations that conflict with other local symbols defined after them.
        let variables: Vec<&'a Variable> = scope.var_map.borrow().keys().map(|k| k.0).collect();
        for variable in variables {
            Scope::check_conflicting_let(&scope, &variable.name);
        }
        let references: Vec<&'a Reference> = scope
            .reference_op_map
            .borrow()
            .keys()
            .map(|k| k.0)
            .collect();
        for r#ref in references {
            Scope::check_conflicting_let(&scope, &r#ref.name);
        }
        Ok(scope)
    }

    /// Registers a local variable with a scope.
    fn register_variable(scope: &Scope<'s, 'a>, variable: &'a Variable, op: impl TcbOp<'a> + 'a) {
        let op_index = scope.push_op(op);
        scope
            .var_map
            .borrow_mut()
            .insert(ByAddress(variable), VarEntry::OpIndex(op_index));
    }

    /// Pushes `op` onto the `opQueue`, returning its index.
    fn push_op(&self, op: impl TcbOp<'a> + 'a) -> usize {
        let mut queue = self.op_queue.borrow_mut();
        queue.push(QueueEntry::Op(Box::new(op)));
        queue.len() - 1
    }

    /// Look up a `TcbExpr` representing the value of some operation in the current `Scope`,
    /// including any parent scope(s). This method always returns a fresh copy of the expression
    /// with the comments cleared.
    ///
    /// `node` is the `Node` of the operation in question. The lookup performed will depend on
    /// the type of this node:
    ///
    /// Assuming `directive` is not present, then `resolve` will return:
    ///
    /// * `Element` - retrieve the expression for the element DOM node
    /// * `Template` - retrieve the template context variable
    /// * `Variable` - retrieve a template let- variable
    /// * `LetDeclaration` - retrieve a template `@let` declaration
    /// * `Reference` - retrieve variable created for the local ref
    ///
    /// `directive`, if present, is a directive type on a `Element` or `Template` to look up
    /// instead of the default for an element or template node.
    pub fn resolve(
        &self,
        node: LocalSymbol<'a>,
        directive: Option<&'a TcbDirectiveMetadata>,
    ) -> TcbResult<TcbExpr> {
        // Attempt to resolve the operation locally.
        if let Some(res) = self.resolve_local(node, directive)? {
            return Ok(res);
        }
        match self.parent {
            // Check with the parent.
            Some(parent) => parent.resolve(node, directive),
            None => Err(TcbError(format!(
                "Could not resolve {} / {}",
                node.describe(),
                directive.map_or("undefined", |d| d.name.as_str())
            ))),
        }
    }

    /// Add a statement to this scope.
    pub fn add_statement(&self, stmt: TcbExpr) {
        self.statements.borrow_mut().push(stmt);
    }

    /// Get the statements.
    pub fn render(&self) -> TcbResult<Vec<TcbExpr>> {
        let mut i = 0;
        while i < self.op_queue.borrow().len() {
            // Optional statements cannot be skipped when we are generating the TCB for use
            // by the TemplateTypeChecker.
            let skip_optional = !self.tcb.env.config().enable_template_type_checker;
            self.execute_op(i, skip_optional)?;
            i += 1;
        }
        Ok(self.statements.borrow().clone())
    }

    /// Returns an expression of all template guards that apply to this scope, including those of
    /// parent scopes. If no guards have been applied, `None` is returned.
    pub fn guards(&self) -> Option<TcbExpr> {
        // Start with the guards from the parent scope, if present.
        let parent_guards = self.parent.and_then(Scope::guards);

        match (&self.guard, parent_guards) {
            // This scope does not have a guard, so return the parent's guards as is.
            (None, parent_guards) => parent_guards,
            // There's no guards from the parent scope, so this scope's guard represents all
            // available guards.
            (Some(guard), None) => Some(guard.clone()),
            // Both the parent scope and this scope provide a guard, so create a combination of
            // the two. It is important that the parent guard is used as left operand, given that
            // it may provide narrowing that is required for this scope's guard to be valid.
            (Some(guard), Some(parent_guards)) => Some(TcbExpr::new(format!(
                "({}) && ({})",
                parent_guards.print(),
                guard.print()
            ))),
        }
    }

    /// Returns whether a template symbol is defined locally within the current scope
    /// (`Variable | LetDeclaration | Reference`).
    pub fn is_local(&self, node: LocalSymbol<'a>) -> bool {
        match node {
            LocalSymbol::Variable(v) => self.var_map.borrow().contains_key(&ByAddress(v)),
            LocalSymbol::LetDeclaration(l) => self.let_decl_op_map.borrow().contains_key(&l.name),
            LocalSymbol::Reference(r) => self.reference_op_map.borrow().contains_key(&ByAddress(r)),
            _ => false,
        }
    }

    /// Constructs a `Scope` given either a `Template` or a list of `Node`s.
    /// This is identical to `Scope::for_nodes`, which upstream can't reference in some ops due to
    /// circular dependencies.
    ///
    /// * `parent_scope` - the `Scope` of the parent template.
    /// * `scoped_node` - Node that provides the scope around the child nodes (e.g. a `Template`
    ///   node exposing variables to its children).
    /// * `children` - Child nodes that should be appended to the TCB.
    /// * `guard` - an expression that is applied to this scope for type narrowing purposes.
    pub fn create_child_scope<'c>(
        &self,
        parent_scope: &'c Scope<'c, 'a>,
        scoped_node: Option<ScopedNodeArg<'a>>,
        children: Option<&'a [Node]>,
        guard: Option<TcbExpr>,
    ) -> TcbResult<Scope<'c, 'a>>
    where
        's: 'c,
    {
        Scope::for_nodes(self.tcb, Some(parent_scope), scoped_node, children, guard)
    }

    fn resolve_local(
        &self,
        r#ref: LocalSymbol<'a>,
        directive: Option<&'a TcbDirectiveMetadata>,
    ) -> TcbResult<Option<TcbExpr>> {
        if let LocalSymbol::Reference(r) = r#ref {
            let index = self.reference_op_map.borrow().get(&ByAddress(r)).copied();
            if let Some(index) = index {
                return self.resolve_op(index).map(Some);
            }
        }
        if let LocalSymbol::LetDeclaration(l) = r#ref {
            let index = self.let_decl_op_map.borrow().get(&l.name).map(|(i, _)| *i);
            if let Some(index) = index {
                return self.resolve_op(index).map(Some);
            }
        }
        if let LocalSymbol::Variable(v) = r#ref {
            // Resolving a context variable for this template.
            // Execute the `TcbVariableOp` associated with the `Variable`.
            let entry = match self.var_map.borrow().get(&ByAddress(v)) {
                Some(VarEntry::OpIndex(index)) => Some(Ok(*index)),
                Some(VarEntry::Expr(expr)) => Some(Err(expr.print_ignoring_comments())),
                None => None,
            };
            match entry {
                Some(Ok(index)) => return self.resolve_op(index).map(Some),
                Some(Err(source)) => return Ok(Some(TcbExpr::new(source))),
                None => {}
            }
        }
        if let (LocalSymbol::Template(t), None) = (r#ref, directive) {
            // Resolving the context of the given sub-template.
            // Execute the `TcbTemplateContextOp` for the template.
            let index = self
                .template_ctx_op_map
                .borrow()
                .get(&ByAddress(t))
                .copied();
            if let Some(index) = index {
                return self.resolve_op(index).map(Some);
            }
        }
        if let (Some(owner), Some(directive)) = (r#ref.as_directive_owner(), directive) {
            // Resolving a directive on an element or sub-template.
            let dir_index = self
                .directive_op_map
                .borrow()
                .get(&owner)
                .map(|dir_map| dir_map.get(&ByAddress(directive)).copied());
            if let Some(dir_index) = dir_index {
                return match dir_index {
                    Some(index) => self.resolve_op(index).map(Some),
                    None => Ok(None),
                };
            }
        }
        if let LocalSymbol::Element(e) = r#ref {
            // Resolving the DOM node of an element in this template.
            let index = self.element_op_map.borrow().get(&ByAddress(e)).copied();
            if let Some(index) = index {
                return self.resolve_op(index).map(Some);
            }
        }
        if let LocalSymbol::Component(c) = r#ref {
            let index = self
                .component_node_op_map
                .borrow()
                .get(&ByAddress(c))
                .copied();
            if let Some(index) = index {
                return self.resolve_op(index).map(Some);
            }
        }
        if let LocalSymbol::HostElement(h) = r#ref {
            let index = self
                .host_element_op_map
                .borrow()
                .get(&ByAddress(h))
                .copied();
            if let Some(index) = index {
                return self.resolve_op(index).map(Some);
            }
        }
        Ok(None)
    }

    /// Like `execute_op`, but assert that the operation actually returned `TcbExpr`.
    fn resolve_op(&self, op_index: usize) -> TcbResult<TcbExpr> {
        match self.execute_op(op_index, /* skip_optional */ false)? {
            Some(res) => Ok(res),
            None => Err(TcbError("Error resolving operation, got null".to_string())),
        }
    }

    /// Execute a particular `TcbOp` in the `opQueue`.
    ///
    /// This method replaces the operation in the `opQueue` with the result of execution (once
    /// done) and also protects against a circular dependency from the operation to itself by
    /// temporarily setting the operation's result to a special expression.
    fn execute_op(&self, op_index: usize, skip_optional: bool) -> TcbResult<Option<TcbExpr>> {
        let op = {
            let mut queue = self.op_queue.borrow_mut();
            let entry = &mut queue[op_index];
            match entry {
                QueueEntry::Null => return Ok(None),
                QueueEntry::Expr(expr) => {
                    return Ok(Some(TcbExpr::new(expr.print_ignoring_comments())))
                }
                QueueEntry::Op(op) if skip_optional && op.optional() => return Ok(None),
                QueueEntry::Op(op) => {
                    // Set the result of the operation in the queue to its circular fallback. If
                    // executing this operation results in a circular dependency, this will
                    // prevent an infinite loop and allow for the resolution of such cycles.
                    let fallback = match op.circular_fallback() {
                        CircularFallback::Op(op) => QueueEntry::Op(op),
                        CircularFallback::Expr(expr) => QueueEntry::Expr(expr),
                    };
                    let QueueEntry::Op(op) = std::mem::replace(entry, fallback) else {
                        unreachable!("the entry was matched as an op");
                    };
                    op
                }
            }
        };

        let res = op
            .execute(self.tcb, self)?
            .map(|res| TcbExpr::new(res.print_ignoring_comments()));
        // Once the operation has finished executing, it's safe to cache the real result.
        self.op_queue.borrow_mut()[op_index] = match &res {
            Some(res) => QueueEntry::Expr(res.clone()),
            None => QueueEntry::Null,
        };
        Ok(res)
    }

    fn append_node(&self, node: NodeLike<'a>) -> TcbResult<()> {
        match node {
            NodeLike::Node(Node::Element(node)) => {
                let op_index = self.push_op(TcbElementOp::new(node));
                self.element_op_map
                    .borrow_mut()
                    .insert(ByAddress(node), op_index);
                if self
                    .tcb
                    .env
                    .config()
                    .control_flow_preventing_content_projection
                    != DiagnosticCategoryLabel::Suppress
                {
                    self.append_content_projection_check_op(ContentProjectionRoot::Element(node));
                }
                self.append_directives_and_inputs_of_element_like_node(ElementOrTemplate::Element(
                    node,
                ));
                self.append_outputs_of_element_like_node(
                    DirectiveOwner::Element(node),
                    Some(&node.inputs),
                    &node.outputs,
                );
                self.append_selectorless_directives(&node.directives);
                self.append_children(&node.children)?;
                self.check_and_append_references_of_node(
                    DirectiveOwner::Element(node),
                    &node.references,
                );
            }
            NodeLike::Node(Node::Template(node)) => {
                // Template children are rendered in a child scope.
                self.append_directives_and_inputs_of_element_like_node(
                    ElementOrTemplate::Template(node),
                );
                self.append_outputs_of_element_like_node(
                    DirectiveOwner::Template(node),
                    Some(&node.inputs),
                    &node.outputs,
                );
                self.append_selectorless_directives(&node.directives);
                let ctx_index = self.push_op(TcbTemplateContextOp);
                self.template_ctx_op_map
                    .borrow_mut()
                    .insert(ByAddress(node), ctx_index);
                if self.tcb.env.config().check_template_bodies {
                    self.push_op(TcbTemplateBodyOp::new(node));
                } else if self.tcb.env.config().always_check_schema_in_template_bodies {
                    self.append_deep_schema_checks(&node.children);
                }
                self.check_and_append_references_of_node(
                    DirectiveOwner::Template(node),
                    &node.references,
                );
            }
            NodeLike::Node(Node::Component(node)) => self.append_component_node(node)?,
            NodeLike::Node(Node::DeferredBlock(node)) => self.append_deferred_block(node)?,
            NodeLike::Node(Node::IfBlock(node)) => {
                self.push_op(TcbIfBlockOp::new(node));
            }
            NodeLike::Node(Node::BoundaryBlock(node)) => {
                self.push_op(TcbBoundaryOp::new(node));
            }
            NodeLike::Node(Node::SwitchBlock(node)) => {
                self.push_op(TcbSwitchOp::new(node));
            }
            NodeLike::Node(Node::ForLoopBlock(node)) => {
                self.push_op(TcbForOfOp::new(node));
                if let Some(empty) = &node.empty {
                    if self.tcb.env.config().check_control_flow_bodies {
                        self.append_children(&empty.children)?;
                    }
                }
            }
            NodeLike::Node(Node::BoundText(node)) => {
                self.push_op(TcbExpressionOp::new(&node.value.ast));
            }
            NodeLike::Node(Node::Icu(node)) => self.append_icu_expressions(node),
            NodeLike::Node(Node::Content(node)) => self.append_children(&node.children)?,
            NodeLike::Node(Node::LetDeclaration(node)) => {
                let op_index = self.push_op(TcbLetDeclarationOp::new(node));
                if self.is_local(LocalSymbol::LetDeclaration(node)) {
                    self.tcb
                        .oob_recorder
                        .conflicting_declaration(&self.tcb.id, node);
                } else {
                    self.let_decl_op_map
                        .borrow_mut()
                        .insert(node.name.clone(), (op_index, node));
                }
            }
            NodeLike::HostElement(node) => self.append_host_element(node),
            NodeLike::Node(
                Node::Comment(_) | Node::Text(_) | Node::UnknownBlock(_) | Node::ContentBlock(_),
            ) => {}
        }
        Ok(())
    }

    fn append_children(&self, children: &'a [Node]) -> TcbResult<()> {
        for child in children {
            self.append_node(NodeLike::Node(child))?;
        }
        Ok(())
    }

    fn check_and_append_references_of_node(
        &self,
        node: DirectiveOwner<'a>,
        references: &'a [Reference],
    ) {
        for r#ref in references {
            let target = self.tcb.bound_target.get_reference_target(r#ref);

            let ctx_index = match target {
                None => {
                    // The reference is invalid if it doesn't have a target, so report it as an
                    // error.
                    self.tcb
                        .oob_recorder
                        .missing_reference_target(&self.tcb.id, r#ref);

                    // Any usages of the invalid reference will be resolved to a variable of type
                    // any.
                    self.push_op(TcbInvalidReferenceOp)
                }
                Some(ReferenceTarget::Template(t)) => self.push_op(TcbReferenceOp::new(
                    r#ref,
                    node,
                    ReferenceOpTarget::Template(t),
                )),
                Some(ReferenceTarget::Element(e)) => self.push_op(TcbReferenceOp::new(
                    r#ref,
                    node,
                    ReferenceOpTarget::Element(e),
                )),
                Some(ReferenceTarget::Directive { directive, .. }) => self.push_op(
                    TcbReferenceOp::new(r#ref, node, ReferenceOpTarget::Directive(directive)),
                ),
            };
            self.reference_op_map
                .borrow_mut()
                .insert(ByAddress(r#ref), ctx_index);
        }
    }

    fn append_directives_and_inputs_of_element_like_node(&self, node: ElementOrTemplate<'a>) {
        // Collect all the inputs on the element.
        let mut claimed_inputs: HashSet<String> = HashSet::new();

        // Don't resolve directives when selectorless is enabled and treat all the inputs on the
        // element as unclaimed. In selectorless the inputs are defined either in component or
        // directive nodes.
        let directives = self
            .tcb
            .bound_target
            .get_directives_of_node(node.owner())
            .filter(|dirs| !dirs.is_empty());

        let Some(directives) = directives else {
            // If there are no directives, then all inputs are unclaimed inputs, so queue an
            // operation to add them if needed.
            if let ElementOrTemplate::Element(element) = node {
                self.push_op(TcbUnclaimedInputsOp::new(
                    &element.inputs,
                    LocalSymbol::Element(element),
                    Some(claimed_inputs.clone()),
                ));

                // Skip DOM schema checks for elements matched as foreign components.
                // An element can never match both an Angular directive and a foreign component
                // without throwing a fatal error, so we are guaranteed that directives is empty
                // and we only need to intercept in this directiveless block.
                let is_foreign = self
                    .tcb
                    .bound_target
                    .get_foreign_component(element)
                    .is_some();
                if !is_foreign {
                    self.push_op(TcbDomSchemaCheckerOp::new(
                        SchemaCheckedElement::Element(element),
                        /* check_element */ true,
                        Some(claimed_inputs),
                    ));
                }
            } else if let Some(template) = self.explicit_ng_template_to_check(node) {
                // `ng-template` has no DOM properties, so if no directive matched the node at
                // all, all of its bindings are reported against the schema (e.g. a directive
                // that is missing from the component's `imports`).
                self.push_op(TcbUnclaimedInputsOp::new(
                    &template.inputs,
                    LocalSymbol::Template(template),
                    Some(claimed_inputs.clone()),
                ));
                self.push_op(TcbDomSchemaCheckerOp::new(
                    SchemaCheckedElement::Template(template),
                    /* check_element */ false,
                    Some(claimed_inputs),
                ));
            }
            return;
        };
        let directives: Vec<&'a TcbDirectiveMetadata> = directives.to_vec();

        self.report_conflicting_bindings(node.owner());

        let enclosing_blocks = self.tcb.bound_target.get_defer_blocks_of_node(node.owner());
        let is_deferred = !enclosing_blocks.is_empty();

        for dir_meta in &directives {
            if !dir_meta.is_explicitly_deferred {
                continue;
            }

            if !is_deferred {
                // This node has directives/components that were defer-loaded (included into
                // `@Component.deferredImports`), but the node itself was used outside of a
                // `@defer` block, which is the error.
                self.tcb.oob_recorder.deferred_component_used_eagerly(
                    &self.tcb.id,
                    node.owner(),
                    dir_meta,
                    None,
                    None,
                );
            } else if let Some(deferred_blocks) = &dir_meta.deferred_blocks {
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
                    let declared_blocks: Vec<String> = deferred_blocks.iter().cloned().collect();
                    self.tcb.oob_recorder.deferred_component_used_eagerly(
                        &self.tcb.id,
                        node.owner(),
                        dir_meta,
                        Some(current_block_name),
                        Some(&declared_blocks),
                    );
                }
            }
        }

        if let ElementOrTemplate::Element(element) = node {
            let matched_components: Vec<String> = directives
                .iter()
                .filter(|dir| dir.is_component)
                .map(|dir| dir.name.clone())
                .collect();
            if matched_components.len() > 1 {
                self.tcb.oob_recorder.multiple_matching_components(
                    &self.tcb.id,
                    element,
                    &matched_components,
                );
            }
        }

        let mut dir_map = HashMap::new();
        for (i, dir) in directives.iter().enumerate() {
            self.append_directive_inputs(dir, node.owner(), &mut dir_map, &directives, Some(i));
        }
        self.directive_op_map
            .borrow_mut()
            .insert(node.owner(), dir_map);

        // After expanding the directives, we might need to queue an operation to check any
        // unclaimed inputs.
        let (inputs, target, schema_target) = match node {
            ElementOrTemplate::Element(element) => (
                &element.inputs,
                LocalSymbol::Element(element),
                SchemaCheckedElement::Element(element),
            ),
            ElementOrTemplate::Template(_) => {
                let Some(template) = self.explicit_ng_template_to_check(node) else {
                    return;
                };
                (
                    &template.inputs,
                    LocalSymbol::Template(template),
                    SchemaCheckedElement::Template(template),
                )
            }
        };

        // Go through the directives and remove any inputs that it claims from `elementInputs`.
        for dir in &directives {
            for property_name in dir.inputs.property_names() {
                claimed_inputs.insert(property_name.to_string());
            }
        }

        self.push_op(TcbUnclaimedInputsOp::new(
            inputs,
            target,
            Some(claimed_inputs.clone()),
        ));

        let mut schema_claimed_inputs = claimed_inputs;
        if let SchemaCheckedElement::Template(_) = schema_target {
            add_selector_claimed_attributes(&directives, &mut schema_claimed_inputs);
        }

        // Check the element against the DOM schema unless it is matched by an Angular component
        // or by a directive that explicitly targets the element's tag name (such as
        // `<router-outlet>`). Directives that only match attributes (like `[formControl]`) do not
        // claim the element name. Explicit `<ng-template>` nodes are never checked as elements.
        let check_element = match node {
            ElementOrTemplate::Element(element) => {
                self.requires_unknown_element_check(element, Some(&directives))
            }
            ElementOrTemplate::Template(_) => false,
        };
        self.push_op(TcbDomSchemaCheckerOp::new(
            schema_target,
            check_element,
            Some(schema_claimed_inputs),
        ));
    }

    /// The node as an explicitly written `<ng-template>` whose bindings are checked
    /// (`isExplicitNgTemplate(node) && this.tcb.env.config.checkTypeOfNgTemplateBindings`).
    fn explicit_ng_template_to_check(&self, node: ElementOrTemplate<'a>) -> Option<&'a Template> {
        let ElementOrTemplate::Template(template) = node else {
            return None;
        };
        (is_explicit_ng_template(template)
            && self.tcb.env.config().check_type_of_ng_template_bindings)
            .then_some(template)
    }

    fn append_outputs_of_element_like_node(
        &self,
        node: DirectiveOwner<'a>,
        bindings: Option<&'a [BoundAttribute]>,
        events: &'a [BoundEvent],
    ) {
        // Collect all the outputs on the element.
        let mut claimed_outputs: HashSet<String> = HashSet::new();

        // Don't resolve directives when selectorless is enabled and treat all the outputs on the
        // element as unclaimed. In selectorless the outputs are defined either in component or
        // directive nodes.
        let directives = self
            .tcb
            .bound_target
            .get_directives_of_node(node)
            .filter(|dirs| !dirs.is_empty());

        let Some(directives) = directives else {
            // If there are no directives, then all outputs are unclaimed outputs, so queue an
            // operation to add them if needed.
            if let DirectiveOwner::Element(element) = node {
                self.push_op(TcbUnclaimedOutputsOp::new(
                    LocalSymbol::Element(element),
                    events,
                    bindings,
                    Some(claimed_outputs),
                    false,
                    false,
                ));
            }
            return;
        };
        let directives: Vec<&'a TcbDirectiveMetadata> = directives.to_vec();

        // Queue operations for all directives to check the relevant outputs for a directive.
        for dir in &directives {
            self.push_op(TcbDirectiveOutputsOp::new(node, bindings, events, dir));
        }

        // After expanding the directives, we might need to queue an operation to check any
        // unclaimed outputs.
        let target = match node {
            DirectiveOwner::Element(e) => LocalSymbol::Element(e),
            DirectiveOwner::HostElement(h) => LocalSymbol::HostElement(h),
            _ => return,
        };
        // Go through the directives and register any outputs that it claims in
        // `claimedOutputs`.
        for dir in &directives {
            for output_property in dir.outputs.property_names() {
                claimed_outputs.insert(output_property.to_string());
            }
        }

        self.push_op(TcbUnclaimedOutputsOp::new(
            target,
            events,
            bindings,
            Some(claimed_outputs),
            /* has_directives */ true,
            /* has_component */ directives.iter().any(|dir| dir.is_component),
        ));
    }

    fn append_inputs_of_selectorless_node(&self, node: SelectorlessNode<'a>) {
        // Only resolve the directives that were brought in by this specific directive.
        let directives = self.tcb.bound_target.get_directives_of_node(node.owner());
        let mut claimed_inputs: HashSet<String> = HashSet::new();

        if let Some(directives) = directives.filter(|dirs| !dirs.is_empty()) {
            let directives: Vec<&'a TcbDirectiveMetadata> = directives.to_vec();
            let mut dir_map = HashMap::new();
            for (i, dir) in directives.iter().enumerate() {
                self.append_directive_inputs(dir, node.owner(), &mut dir_map, &directives, Some(i));

                for property_name in dir.inputs.property_names() {
                    claimed_inputs.insert(property_name.to_string());
                }
            }
            self.directive_op_map
                .borrow_mut()
                .insert(node.owner(), dir_map);
        }

        self.report_conflicting_bindings(node.owner());

        // In selectorless all directive inputs have to be claimed.
        match node {
            SelectorlessNode::Directive(directive) => {
                for input in &directive.inputs {
                    if !claimed_inputs.contains(&input.name) {
                        self.tcb.oob_recorder.unclaimed_directive_binding(
                            &self.tcb.id,
                            directive,
                            UnclaimedBinding::BoundAttribute(input),
                        );
                    }
                }

                for attr in &directive.attributes {
                    if !claimed_inputs.contains(&attr.name) {
                        self.tcb.oob_recorder.unclaimed_directive_binding(
                            &self.tcb.id,
                            directive,
                            UnclaimedBinding::TextAttribute(attr),
                        );
                    }
                }
            }
            SelectorlessNode::Component(component) => {
                let check_element = component.tag_name.is_some();
                self.push_op(TcbUnclaimedInputsOp::new(
                    &component.inputs,
                    LocalSymbol::Component(component),
                    Some(claimed_inputs.clone()),
                ));
                self.push_op(TcbDomSchemaCheckerOp::new(
                    SchemaCheckedElement::Component(component),
                    check_element,
                    Some(claimed_inputs),
                ));
            }
        }
    }

    fn append_outputs_of_selectorless_node(&self, node: SelectorlessNode<'a>) {
        // Only resolve the directives that were brought in by this specific directive.
        let directives = self.tcb.bound_target.get_directives_of_node(node.owner());
        let mut claimed_outputs: HashSet<String> = HashSet::new();
        let (inputs, outputs) = match node {
            SelectorlessNode::Component(c) => (&c.inputs, &c.outputs),
            SelectorlessNode::Directive(d) => (&d.inputs, &d.outputs),
        };

        if let Some(directives) = directives.filter(|dirs| !dirs.is_empty()) {
            for dir in directives {
                self.push_op(TcbDirectiveOutputsOp::new(
                    node.owner(),
                    Some(inputs),
                    outputs,
                    dir,
                ));

                for output_property in dir.outputs.property_names() {
                    claimed_outputs.insert(output_property.to_string());
                }
            }
        }

        // In selectorless all directive outputs have to be claimed.
        match node {
            SelectorlessNode::Directive(directive) => {
                for output in &directive.outputs {
                    if !claimed_outputs.contains(&output.name) {
                        self.tcb.oob_recorder.unclaimed_directive_binding(
                            &self.tcb.id,
                            directive,
                            UnclaimedBinding::BoundEvent(output),
                        );
                    }
                }
            }
            SelectorlessNode::Component(component) => {
                self.push_op(TcbUnclaimedOutputsOp::new(
                    LocalSymbol::Component(component),
                    &component.outputs,
                    Some(&component.inputs),
                    Some(claimed_outputs),
                    false,
                    false,
                ));
            }
        }
    }

    fn append_directive_inputs(
        &self,
        dir: &'a TcbDirectiveMetadata,
        node: DirectiveOwner<'a>,
        dir_map: &mut HashMap<ByAddress<'a, TcbDirectiveMetadata>, usize>,
        all_directive_matches: &[&'a TcbDirectiveMetadata],
        directive_index: Option<usize>,
    ) {
        let node_is_form_control = is_form_control(all_directive_matches);
        let custom_form_control_type = if node_is_form_control {
            get_custom_field_directive_type(dir)
        } else {
            None
        };

        let dir_index =
            self.push_directive_op(dir, node, custom_form_control_type, directive_index);
        dir_map.insert(ByAddress(dir), dir_index);

        if let Some(element) = is_native_field(dir, node, all_directive_matches) {
            // `node.attributes.find((attr) => attr.name === 'type')?.value || null`
            let input_type = if element.name == "input" {
                element
                    .attributes
                    .iter()
                    .find(|attr| attr.name == "type")
                    .map(|attr| attr.value.clone())
                    .filter(|value| !value.is_empty())
            } else {
                None
            };

            if input_type.as_deref() == Some("radio") {
                self.push_op(TcbNativeRadioButtonFieldOp::new(element));
            } else {
                self.push_op(TcbNativeFieldOp::new(element, input_type));
            }
        }

        self.push_op(TcbDirectiveInputsOp::new(
            node,
            dir,
            node_is_form_control,
            custom_form_control_type,
        ));
    }

    /// Upstream `getDirectiveOp`, pushing the op onto the `opQueue` and returning its index.
    fn push_directive_op(
        &self,
        dir: &'a TcbDirectiveMetadata,
        node: DirectiveOwner<'a>,
        custom_field_type: Option<CustomFormControlType>,
        directive_index: Option<usize>,
    ) -> usize {
        if !dir.is_generic {
            // The most common case is that when a directive is not generic, we use the normal
            // `TcbNonDirectiveTypeOp`.
            self.push_op(TcbNonGenericDirectiveTypeOp::new(
                node,
                dir,
                directive_index,
            ))
        } else if !dir.requires_inline_type_ctor
            || self.tcb.env.config().use_inline_type_constructors
        {
            // For generic directives, we use a type constructor to infer types. If a directive
            // requires an inline type constructor, then inlining must be available to use the
            // `TcbDirectiveCtorOp`. If not we, we fallback to using `any` – see below.
            self.push_op(TcbDirectiveCtorOp::new(
                node,
                dir,
                custom_field_type,
                directive_index,
            ))
        } else {
            // If inlining is not available, then we give up on inferring the generic params, and
            // use `any` type for the directive's generic parameters.
            self.push_op(TcbGenericDirectiveTypeWithAnyParamsOp::new(
                node,
                dir,
                directive_index,
            ))
        }
    }

    fn append_selectorless_directives(&self, directives: &'a [Directive]) {
        for directive in directives {
            // Check that the directive exists.
            if !self
                .tcb
                .bound_target
                .referenced_directive_exists(&directive.name)
            {
                self.tcb.oob_recorder.missing_named_template_dependency(
                    &self.tcb.id,
                    DirectiveOwner::Directive(directive),
                );
                continue;
            }

            // Check that the class is a directive class.
            let directives = self
                .tcb
                .bound_target
                .get_directives_of_node(DirectiveOwner::Directive(directive));
            let is_incorrect = match directives {
                None => true,
                Some(dirs) => {
                    dirs.is_empty()
                        || dirs
                            .iter()
                            .any(|dir| dir.is_component || !dir.is_standalone)
                }
            };
            if is_incorrect {
                self.tcb.oob_recorder.incorrect_template_dependency_type(
                    &self.tcb.id,
                    DirectiveOwner::Directive(directive),
                );
                continue;
            }

            self.append_inputs_of_selectorless_node(SelectorlessNode::Directive(directive));
            self.append_outputs_of_selectorless_node(SelectorlessNode::Directive(directive));
            self.check_and_append_references_of_node(
                DirectiveOwner::Directive(directive),
                &directive.references,
            );
        }
    }

    fn append_deep_schema_checks(&self, nodes: &'a [Node]) {
        for node in nodes {
            let children = match node {
                Node::Element(element) => {
                    let mut claimed_inputs: HashSet<String> = HashSet::new();
                    let mut directives: Option<Vec<&'a TcbDirectiveMetadata>> = self
                        .tcb
                        .bound_target
                        .get_directives_of_node(DirectiveOwner::Element(element))
                        .map(<[_]>::to_vec);

                    for dir_node in &element.directives {
                        let directive_results = self
                            .tcb
                            .bound_target
                            .get_directives_of_node(DirectiveOwner::Directive(dir_node));

                        if let Some(results) = directive_results.filter(|r| !r.is_empty()) {
                            directives
                                .get_or_insert_with(Vec::new)
                                .extend_from_slice(results);
                        }
                    }

                    if let Some(directives) = directives.as_ref().filter(|d| !d.is_empty()) {
                        for dir in directives {
                            for property_name in dir.inputs.property_names() {
                                claimed_inputs.insert(property_name.to_string());
                            }
                        }
                    }
                    let is_foreign = self
                        .tcb
                        .bound_target
                        .get_foreign_component(element)
                        .is_some();
                    if !is_foreign {
                        let check_element =
                            self.requires_unknown_element_check(element, directives.as_deref());
                        self.push_op(TcbDomSchemaCheckerOp::new(
                            SchemaCheckedElement::Element(element),
                            check_element,
                            Some(claimed_inputs),
                        ));
                    }
                    &element.children
                }
                Node::Template(template) => {
                    if is_explicit_ng_template(template)
                        && self.tcb.env.config().check_type_of_ng_template_bindings
                    {
                        let mut schema_claimed_inputs: HashSet<String> = HashSet::new();
                        let directives = self
                            .tcb
                            .bound_target
                            .get_directives_of_node(DirectiveOwner::Template(template))
                            .unwrap_or_default();
                        for dir in directives {
                            for property_name in dir.inputs.property_names() {
                                schema_claimed_inputs.insert(property_name.to_string());
                            }
                        }
                        add_selector_claimed_attributes(directives, &mut schema_claimed_inputs);
                        self.push_op(TcbDomSchemaCheckerOp::new(
                            SchemaCheckedElement::Template(template),
                            /* check_element */ false,
                            Some(schema_claimed_inputs),
                        ));
                    }
                    &template.children
                }
                _ => continue,
            };

            self.append_deep_schema_checks(children);
        }
    }

    fn append_icu_expressions(&self, node: &'a Icu) {
        for (_, variable) in &node.vars {
            self.push_op(TcbExpressionOp::new(&variable.value.ast));
        }
        for (_, placeholder) in &node.placeholders {
            if let IcuPlaceholder::BoundText(placeholder) = placeholder {
                self.push_op(TcbExpressionOp::new(&placeholder.value.ast));
            }
        }
    }

    fn append_content_projection_check_op(&self, root: ContentProjectionRoot<'a>) {
        let owner = match root {
            ContentProjectionRoot::Element(e) => DirectiveOwner::Element(e),
            ContentProjectionRoot::Component(c) => DirectiveOwner::Component(c),
        };
        let meta = self
            .tcb
            .bound_target
            .get_directives_of_node(owner)
            .and_then(|dirs| dirs.iter().find(|meta| meta.is_component).copied());

        let Some(meta) = meta else {
            return;
        };
        let Some(selectors) = meta.ng_content_selectors.as_ref().filter(|s| !s.is_empty()) else {
            return;
        };

        // We don't need to generate anything for components that don't have projection
        // slots, or they only have one catch-all slot (represented by `*`).
        if selectors.len() > 1 || (selectors.len() == 1 && selectors[0] != "*") {
            self.push_op(TcbControlFlowContentProjectionOp::new(
                self.tcb,
                root,
                selectors.clone(),
                meta.name.clone(),
            ));
        }
    }

    fn append_component_node(&self, node: &'a Component) -> TcbResult<()> {
        // TODO(crisbeto): should we still append the children if the component is invalid?
        // Check that the referenced class exists.
        if !self
            .tcb
            .bound_target
            .referenced_directive_exists(&node.component_name)
        {
            self.tcb
                .oob_recorder
                .missing_named_template_dependency(&self.tcb.id, DirectiveOwner::Component(node));
            return Ok(());
        }

        // Check that the class is a component.
        let directives = self
            .tcb
            .bound_target
            .get_directives_of_node(DirectiveOwner::Component(node));
        let is_incorrect = match directives {
            None => true,
            Some(dirs) => {
                dirs.is_empty()
                    || dirs
                        .iter()
                        .all(|dir| !dir.is_component || !dir.is_standalone)
            }
        };
        if is_incorrect {
            self.tcb
                .oob_recorder
                .incorrect_template_dependency_type(&self.tcb.id, DirectiveOwner::Component(node));
            return Ok(());
        }

        let op_index = self.push_op(TcbComponentNodeOp::new(node));
        self.component_node_op_map
            .borrow_mut()
            .insert(ByAddress(node), op_index);
        if self
            .tcb
            .env
            .config()
            .control_flow_preventing_content_projection
            != DiagnosticCategoryLabel::Suppress
        {
            self.append_content_projection_check_op(ContentProjectionRoot::Component(node));
        }
        self.append_inputs_of_selectorless_node(SelectorlessNode::Component(node));
        self.append_outputs_of_selectorless_node(SelectorlessNode::Component(node));
        self.append_selectorless_directives(&node.directives);
        self.append_children(&node.children)?;
        self.check_and_append_references_of_node(DirectiveOwner::Component(node), &node.references);
        Ok(())
    }

    fn append_deferred_block(&self, block: &'a DeferredBlock) -> TcbResult<()> {
        self.append_deferred_triggers(block, &block.triggers);
        self.append_deferred_triggers(block, &block.prefetch_triggers);

        // Only the `when` hydration trigger needs to be checked.
        if let Some(DeferredTrigger::Bound(when)) =
            block.hydrate_triggers.get(DeferredTriggerKind::When)
        {
            self.push_op(TcbConditionOp::new(&when.value.ast));
        }

        self.append_children(&block.children)?;

        if let Some(placeholder) = &block.placeholder {
            self.append_children(&placeholder.children)?;
        }

        if let Some(loading) = &block.loading {
            self.append_children(&loading.children)?;
        }

        if let Some(error) = &block.error {
            self.append_children(&error.children)?;
        }
        Ok(())
    }

    fn append_deferred_triggers(
        &self,
        block: &'a DeferredBlock,
        triggers: &'a DeferredBlockTriggers,
    ) {
        if let Some(DeferredTrigger::Bound(when)) = triggers.get(DeferredTriggerKind::When) {
            self.push_op(TcbConditionOp::new(&when.value.ast));
        }

        if let Some(DeferredTrigger::Viewport(viewport)) =
            triggers.get(DeferredTriggerKind::Viewport)
        {
            if let Some(options) = &viewport.options {
                self.push_op(TcbIntersectionObserverOp::new(options));
            }
        }

        if let Some(hover) = triggers.get(DeferredTriggerKind::Hover) {
            self.validate_reference_based_deferred_trigger(block, hover);
        }

        if let Some(interaction) = triggers.get(DeferredTriggerKind::Interaction) {
            self.validate_reference_based_deferred_trigger(block, interaction);
        }

        if let Some(viewport) = triggers.get(DeferredTriggerKind::Viewport) {
            self.validate_reference_based_deferred_trigger(block, viewport);
        }
    }

    fn append_host_element(&self, node: &'a HostElement) {
        let op_index = self.push_op(TcbHostElementOp::new(node));
        let directives = self
            .tcb
            .bound_target
            .get_directives_of_node(DirectiveOwner::HostElement(node));

        if let Some(directives) = directives.filter(|dirs| !dirs.is_empty()) {
            let mut directive_op_map = HashMap::new();

            for directive in directives {
                let index = self.push_directive_op(
                    directive,
                    DirectiveOwner::HostElement(node),
                    None,
                    None,
                );
                directive_op_map.insert(ByAddress(*directive), index);
            }

            self.directive_op_map
                .borrow_mut()
                .insert(DirectiveOwner::HostElement(node), directive_op_map);
        }

        self.host_element_op_map
            .borrow_mut()
            .insert(ByAddress(node), op_index);
        self.push_op(TcbUnclaimedInputsOp::new(
            &node.bindings,
            LocalSymbol::HostElement(node),
            None,
        ));
        self.push_op(TcbDomSchemaCheckerOp::new(
            SchemaCheckedElement::HostElement(node),
            false,
            None,
        ));
        self.append_outputs_of_element_like_node(
            DirectiveOwner::HostElement(node),
            None,
            &node.listeners,
        );
    }

    /// Upstream `validateReferenceBasedDeferredTrigger`, for a
    /// `HoverDeferredTrigger | InteractionDeferredTrigger | ViewportDeferredTrigger`.
    fn validate_reference_based_deferred_trigger(
        &self,
        block: &'a DeferredBlock,
        trigger: &'a DeferredTrigger,
    ) {
        let reference = match trigger {
            DeferredTrigger::Hover(t) => &t.reference,
            DeferredTrigger::Interaction(t) => &t.reference,
            DeferredTrigger::Viewport(t) => &t.reference,
            _ => return,
        };

        if reference.is_none() {
            let Some(placeholder) = &block.placeholder else {
                self.tcb
                    .oob_recorder
                    .defer_implicit_trigger_missing_placeholder(&self.tcb.id, trigger);
                return;
            };

            let mut root_node: Option<&Node> = None;

            for child in &placeholder.children {
                // Skip over empty text nodes if the host doesn't preserve whitespaces.
                if let Node::Text(text) = child {
                    if !self.tcb.host_preserve_whitespaces && text.value.trim().is_empty() {
                        continue;
                    }
                }

                // Capture the first root node.
                if root_node.is_none() {
                    root_node = Some(child);
                } else {
                    // More than one root node is invalid. Reset it and break
                    // the loop so the assertion below can flag it.
                    root_node = None;
                    break;
                }
            }

            if !matches!(root_node, Some(Node::Element(_))) {
                self.tcb
                    .oob_recorder
                    .defer_implicit_trigger_invalid_placeholder(&self.tcb.id, trigger);
            }
            return;
        }

        if self
            .tcb
            .bound_target
            .get_deferred_trigger_target(block, trigger)
            .is_none()
        {
            self.tcb
                .oob_recorder
                .inaccessible_deferred_trigger_element(&self.tcb.id, trigger);
        }
    }

    /// Reports a diagnostic if there are any `@let` declarations that conflict with a node
    /// (`Variable | Reference`), given its name.
    fn check_conflicting_let(scope: &Scope<'s, 'a>, name: &str) {
        let conflicting = scope
            .let_decl_op_map
            .borrow()
            .get(name)
            .map(|(_, node)| *node);
        if let Some(node) = conflicting {
            scope
                .tcb
                .oob_recorder
                .conflicting_declaration(&scope.tcb.id, node);
        }
    }

    fn report_conflicting_bindings(&self, node: DirectiveOwner<'a>) {
        let Some(conflicting_bindings) = self
            .tcb
            .bound_target
            .get_conflicting_host_directive_bindings(node)
        else {
            return;
        };

        for binding in conflicting_bindings {
            self.tcb.oob_recorder.conflicting_host_directive_binding(
                &self.tcb.id,
                node,
                &binding.directive.name,
                binding.kind,
                &binding.class_property_name,
                &binding.conflicting_aliases,
            );
        }
    }

    /// Checks the element against the DOM schema unless it is matched by an Angular component
    /// or by a directive that explicitly targets the element's tag name (such as
    /// `<router-outlet>`). Directives that only match attributes (like `[formControl]`) do not
    /// claim the element name.
    fn requires_unknown_element_check(
        &self,
        node: &Element,
        directives: Option<&[&'a TcbDirectiveMetadata]>,
    ) -> bool {
        let Some(directives) = directives.filter(|d| !d.is_empty()) else {
            return true;
        };

        if !self.tcb.env.config().check_unknown_elements {
            return false;
        }

        let has_component = directives.iter().any(|dir| dir.is_component);
        let has_directive_matching_tag = directives
            .iter()
            .any(|dir| matches_tag_name(dir.selector.as_deref(), &node.name));
        !has_component && !has_directive_matching_tag
    }
}

/// A node a scope appends: a template child or the host element of a host-bindings scope
/// (upstream's `appendNode` takes `Node`, which includes `HostElement`).
#[derive(Clone, Copy)]
enum NodeLike<'a> {
    Node(&'a Node),
    HostElement(&'a HostElement),
}

/// A selectorless node whose inputs and outputs a scope appends (`Component | Directive`).
#[derive(Clone, Copy)]
enum SelectorlessNode<'a> {
    Component(&'a Component),
    Directive(&'a Directive),
}

impl<'a> SelectorlessNode<'a> {
    fn owner(self) -> DirectiveOwner<'a> {
        match self {
            SelectorlessNode::Component(c) => DirectiveOwner::Component(c),
            SelectorlessNode::Directive(d) => DirectiveOwner::Directive(d),
        }
    }
}

/// The root of a content projection check (`Element | Component`).
#[derive(Clone, Copy)]
pub enum ContentProjectionRoot<'a> {
    Element(&'a Element),
    Component(&'a Component),
}

impl<'a> ContentProjectionRoot<'a> {
    pub fn children(self) -> &'a [Node] {
        match self {
            ContentProjectionRoot::Element(e) => &e.children,
            ContentProjectionRoot::Component(c) => &c.children,
        }
    }
}

fn matches_tag_name(selector: Option<&str>, tag_name: &str) -> bool {
    let Some(selector) = selector else {
        return false;
    };
    let Ok((_, local_name)) = split_ns_name(tag_name, false) else {
        return false;
    };
    let lower_tag = local_name.to_lowercase();
    match CssSelector::parse(selector) {
        Ok(selectors) => selectors.iter().any(|sel| {
            sel.element
                .as_ref()
                .is_some_and(|element| element.to_lowercase() == lower_tag)
        }),
        Err(_) => false,
    }
}

/// Adds the attribute names of the selectors of the directives matched by their selector to
/// `claimed`: a binding on an explicit `<ng-template>` that a directive's selector matches (such
/// as `[foobar]` for `@Directive({selector: '[foobar]'})`) is the directive's, even when the
/// directive has no input of that name.
fn add_selector_claimed_attributes(
    directives: &[&TcbDirectiveMetadata],
    claimed: &mut HashSet<String>,
) {
    for dir in directives {
        if dir.match_source != MatchSource::Selector {
            continue;
        }
        let Some(selector) = dir.selector.as_deref() else {
            continue;
        };
        let Ok(selectors) = CssSelector::parse(selector) else {
            continue;
        };
        for selector in &selectors {
            for name in selector.attrs.iter().step_by(2) {
                claimed.insert(name.clone());
            }
        }
    }
}

/// Identifies a node as an explicitly written `<ng-template>` element (as opposed to a structural
/// directive's microsyntax which also gets converted into a Template node). This check is robust
/// against implicit namespaces like `:svg:ng-template` (`isExplicitNgTemplate`).
fn is_explicit_ng_template(template: &Template) -> bool {
    template.tag_name.as_deref().is_some_and(is_ng_template)
}
