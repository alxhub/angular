//! The interface of the recorder for diagnostics the type check block generator finds while
//! translating a template, rather than ones the type checker reports on the generated code
//! (upstream `typecheck/oob.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/oob.ts

use ng_template_parser::expression_parser::ast::{BindingPipe, PropertyRead, AST};
use ng_template_parser::r3_ast::{
    BoundAttribute, BoundEvent, BoundaryBlock, DeferredTrigger, Directive, Element, ForLoopBlock,
    ForLoopBlockEmpty, IfBlockBranch, LetDeclaration, Reference, SwitchBlockCase,
    SwitchBlockCaseGroup, TextAttribute, Variable,
};
use ng_template_parser::render3::view::t2_api::{DirectiveOwner, InputOrOutputKind};

use crate::api::TcbDirectiveMetadata;

/// Upstream `OutOfBandDiagnosticCategory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutOfBandDiagnosticCategory {
    Error,
    Warning,
}

/// The control flow node that prevents a node from being projected
/// (`IfBlockBranch | SwitchBlockCase | ForLoopBlock | ForLoopBlockEmpty | BoundaryBlock`).
/// Upstream's op passes the `SwitchBlockCaseGroup` it checked where the interface says
/// `SwitchBlockCase`, so both are variants.
#[derive(Debug, Clone, Copy)]
pub enum ControlFlowNode<'a> {
    IfBlockBranch(&'a IfBlockBranch),
    SwitchBlockCase(&'a SwitchBlockCase),
    SwitchBlockCaseGroup(&'a SwitchBlockCaseGroup),
    ForLoopBlock(&'a ForLoopBlock),
    ForLoopBlockEmpty(&'a ForLoopBlockEmpty),
    BoundaryBlock(&'a BoundaryBlock),
}

/// The output consumer of a split two-way binding
/// (`Pick<TcbDirectiveMetadata, 'name' | 'isComponent' | 'ref'> | Element`).
#[derive(Debug, Clone, Copy)]
pub enum OutputConsumer<'a> {
    Directive(&'a TcbDirectiveMetadata),
    Element(&'a Element),
}

/// A binding a directive can leave unclaimed (`BoundAttribute | TextAttribute | BoundEvent`).
#[derive(Debug, Clone, Copy)]
pub enum UnclaimedBinding<'a> {
    BoundAttribute(&'a BoundAttribute),
    TextAttribute(&'a TextAttribute),
    BoundEvent(&'a BoundEvent),
}

/// A binding a form field can't support (`BoundAttribute | TextAttribute`).
#[derive(Debug, Clone, Copy)]
pub enum FormFieldBinding<'a> {
    BoundAttribute(&'a BoundAttribute),
    TextAttribute(&'a TextAttribute),
}

/// Collects diagnostics on problems which occur in the template which aren't directly sourced
/// from Type Check Blocks (upstream `OutOfBandDiagnosticRecorder`).
///
/// During the creation of a Type Check Block, the template is traversed and the
/// `OutOfBandDiagnosticRecorder` is called to record cases when a correct interpretation for the
/// template cannot be found. These operations create diagnostics which are stored by the
/// recorder for later display. The methods take `&self`, so implementations collect behind
/// interior mutability.
///
/// Trigger parameters take the `DeferredTrigger` holding the upstream
/// `HoverDeferredTrigger | InteractionDeferredTrigger | ViewportDeferredTrigger`, and element
/// parameters typed `Element | Template | Component | Directive` take a [`DirectiveOwner`] that
/// is never a host element.
pub trait OutOfBandDiagnosticRecorder {
    /// Reports a `#ref="target"` expression in the template for which a target directive could
    /// not be found.
    fn missing_reference_target(&self, id: &str, r#ref: &Reference);

    /// Reports usage of a `| pipe` expression in the template for which the named pipe could not
    /// be found.
    fn missing_pipe(&self, id: &str, ast: &BindingPipe, is_standalone: bool);

    /// Reports usage of a pipe imported via `@Component.deferredImports` outside of a `@defer`
    /// block in a template.
    fn deferred_pipe_used_eagerly(
        &self,
        id: &str,
        ast: &BindingPipe,
        current_block_name: Option<&str>,
        declared_blocks: Option<&[String]>,
    );

    /// Reports usage of a component/directive imported via `@Component.deferredImports` outside
    /// of a `@defer` block in a template.
    fn deferred_component_used_eagerly(
        &self,
        id: &str,
        element: DirectiveOwner<'_>,
        dir_meta: &TcbDirectiveMetadata,
        current_block_name: Option<&str>,
        declared_blocks: Option<&[String]>,
    );

    /// Reports a duplicate declaration of a template variable.
    fn duplicate_template_var(&self, id: &str, variable: &Variable, first_decl: &Variable);

    fn suboptimal_type_inference(&self, id: &str, variables: &[&Variable]);

    /// Reports a split two way binding error message.
    fn split_two_way_binding(
        &self,
        id: &str,
        input: &BoundAttribute,
        output: &BoundEvent,
        input_consumer: &TcbDirectiveMetadata,
        output_consumer: OutputConsumer<'_>,
    );

    /// Reports required inputs that haven't been bound.
    fn missing_required_inputs(
        &self,
        id: &str,
        element: DirectiveOwner<'_>,
        directive_name: &str,
        is_component: bool,
        input_aliases: &[String],
    );

    /// Reports accesses of properties that aren't available in a `for` block's tracking
    /// expression.
    fn illegal_for_loop_track_access(&self, id: &str, block: &ForLoopBlock, access: &PropertyRead);

    /// Reports deferred triggers that cannot access the element they're referring to.
    fn inaccessible_deferred_trigger_element(&self, id: &str, trigger: &DeferredTrigger);

    /// Reports cases where control flow nodes prevent content projection.
    #[allow(clippy::too_many_arguments)]
    fn control_flow_preventing_content_projection(
        &self,
        id: &str,
        category: OutOfBandDiagnosticCategory,
        projection_node: DirectiveOwner<'_>,
        component_name: &str,
        slot_selector: &str,
        control_flow_node: ControlFlowNode<'_>,
        preserves_whitespaces: bool,
    );

    /// Reports cases where users are writing to `@let` declarations.
    fn illegal_write_to_let_declaration(&self, id: &str, node: &AST, target: &LetDeclaration);

    /// Reports cases where users are accessing an `@let` before it is defined.
    fn let_used_before_definition(&self, id: &str, node: &PropertyRead, target: &LetDeclaration);

    /// Reports a `@let` declaration that conflicts with another symbol in the same scope.
    fn conflicting_declaration(&self, id: &str, current: &LetDeclaration);

    /// Reports that a named template dependency (e.g. `<Missing/>`) is not available.
    fn missing_named_template_dependency(&self, id: &str, node: DirectiveOwner<'_>);

    /// Reports that a templace dependency of the wrong kind has been referenced at a specific
    /// position (e.g. `<SomeDirective/>`).
    fn incorrect_template_dependency_type(&self, id: &str, node: DirectiveOwner<'_>);

    /// Reports a binding inside directive syntax that does not match any of the inputs/outputs
    /// of the directive.
    fn unclaimed_directive_binding(
        &self,
        id: &str,
        directive: &Directive,
        node: UnclaimedBinding<'_>,
    );

    /// Reports that an implicit deferred trigger is set on a block that does not have a
    /// placeholder.
    fn defer_implicit_trigger_missing_placeholder(&self, id: &str, trigger: &DeferredTrigger);

    /// Reports that an implicit deferred trigger is set on a block whose placeholder is not
    /// set up correctly (e.g. more than one root node).
    fn defer_implicit_trigger_invalid_placeholder(&self, id: &str, trigger: &DeferredTrigger);

    /// Reports an unsupported binding on a form `FormField` node.
    fn form_field_unsupported_binding(&self, id: &str, node: FormFieldBinding<'_>);

    /// Reports that multiple components in the compilation scope match a single element.
    fn multiple_matching_components(&self, id: &str, element: &Element, component_names: &[String]);

    /// Reports host directive bindings exposed under conflicting aliases.
    fn conflicting_host_directive_binding(
        &self,
        id: &str,
        node: DirectiveOwner<'_>,
        directive_name: &str,
        kind: InputOrOutputKind,
        class_property_name: &str,
        aliases: &[String],
    );
}
