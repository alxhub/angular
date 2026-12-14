//! The state shared by the whole type check block being generated (upstream
//! `typecheck/ops/context.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/context.ts

use std::cell::Cell;
use std::collections::HashMap;

use ng_template_parser::core::SchemaMetadata;
use ng_template_parser::render3::view::t2_api::BoundTarget;

use crate::api::{
    TcbDirectiveMetadata, TcbEnvironment, TcbPipeMetadata, TcbSpanOffsets, TypeCheckId,
};
use crate::oob::OutOfBandDiagnosticRecorder;
use crate::schema::DomSchemaChecker;

/// Controls how generics for the component context class will be handled during TCB generation
/// (upstream `TcbGenericContextBehavior`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcbGenericContextBehavior {
    /// References to generic parameter bounds will be emitted via the `TypeParameterEmitter`.
    ///
    /// The caller must verify that all parameter bounds are emittable in order to use this mode.
    UseEmitter,
    /// Generic parameter declarations will be copied directly from the `ts.ClassDeclaration` of
    /// the component class.
    ///
    /// The caller must only use the generated TCB code in a context where such copies will still
    /// be valid, such as an inline type check block.
    CopyClassNodes,
    /// Any generic parameters for the component context class will be set to `any`.
    ///
    /// Produces a less useful type, but is always safe to use.
    FallbackToAny,
}

/// Overall generation context for the type check block (upstream `Context`).
///
/// `Context` handles operations during code generation which are global with respect to the
/// whole block. It's responsible for variable name allocation and management of any imports
/// needed. It also contains the template metadata itself.
pub struct Context<'a> {
    next_id: Cell<usize>,
    pub env: &'a dyn TcbEnvironment,
    pub dom_schema_checker: &'a dyn DomSchemaChecker,
    pub oob_recorder: &'a dyn OutOfBandDiagnosticRecorder,
    pub id: TypeCheckId,
    pub bound_target: &'a dyn BoundTarget<'a, TcbDirectiveMetadata>,
    pipes: Option<&'a HashMap<String, TcbPipeMetadata>>,
    pub schemas: Vec<SchemaMetadata>,
    pub host_is_standalone: bool,
    pub host_preserve_whitespaces: bool,
    /// How span comments record offsets (see [`TcbSpanOffsets`]); not in upstream.
    pub span_offsets: &'a dyn TcbSpanOffsets,
}

impl<'a> Context<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        env: &'a dyn TcbEnvironment,
        dom_schema_checker: &'a dyn DomSchemaChecker,
        oob_recorder: &'a dyn OutOfBandDiagnosticRecorder,
        id: TypeCheckId,
        bound_target: &'a dyn BoundTarget<'a, TcbDirectiveMetadata>,
        pipes: Option<&'a HashMap<String, TcbPipeMetadata>>,
        schemas: Vec<SchemaMetadata>,
        host_is_standalone: bool,
        host_preserve_whitespaces: bool,
        span_offsets: &'a dyn TcbSpanOffsets,
    ) -> Self {
        Self {
            next_id: Cell::new(1),
            env,
            dom_schema_checker,
            oob_recorder,
            id,
            bound_target,
            pipes,
            schemas,
            host_is_standalone,
            host_preserve_whitespaces,
            span_offsets,
        }
    }

    /// Allocate a new variable name for use within the `Context`.
    ///
    /// Currently this uses a monotonically increasing counter, but in the future the variable
    /// name might change depending on the type of data being stored.
    pub fn allocate_id(&self) -> String {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        format!("_t{id}")
    }

    pub fn get_pipe_by_name(&self, name: &str) -> Option<&'a TcbPipeMetadata> {
        self.pipes?.get(name)
    }
}
