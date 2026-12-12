//! The unit of type check block code generation (upstream `typecheck/ops/base.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/base.ts

use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::scope::Scope;

/// The error a [`TcbOp`] fails with: upstream throws it, and the caller of
/// `generateTypeCheckBlock` reports it as a diagnostic on the component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcbError(pub String);

impl std::fmt::Display for TcbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for TcbError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

pub type TcbResult<T> = Result<T, TcbError>;

/// A code generation operation that's involved in the construction of a Type Check Block
/// (upstream `TcbOp`).
///
/// The generation of a TCB is non-linear. Bindings within a template may result in the need to
/// construct certain types earlier than they otherwise would be constructed. That is, if the
/// generation of a TCB for a template is broken down into specific operations (constructing a
/// directive, extracting a variable from a let- operation, etc), then it's possible for
/// operations earlier in the sequence to depend on operations which occur later in the sequence.
///
/// `TcbOp` abstracts the different types of operations which are required to convert a template
/// into a TCB. This allows for two phases of processing for the template, where 1) a linear
/// sequence of `TcbOp`s is generated, and then 2) these operations are executed, not necessarily
/// in linear order.
///
/// Each `TcbOp` may insert statements into the body of the TCB, and also optionally return a
/// `TcbExpr` which can be used to reference the operation's result.
///
/// Upstream ops hold the `Context` and the `Scope` that queues them; here both are passed to
/// [`TcbOp::execute`], since an op is only ever executed by the scope that holds it.
pub trait TcbOp<'a> {
    /// Set to true if this operation can be considered optional. Optional operations are only
    /// executed when depended upon by other operations, otherwise they are disregarded. This
    /// allows for less code to generate, parse and type-check, overall positively contributing
    /// to performance.
    fn optional(&self) -> bool;

    fn execute(&self, tcb: &Context<'a>, scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>>;

    /// Replacement value or operation used while this `TcbOp` is executing (i.e. to resolve
    /// circular references during its execution).
    ///
    /// This is usually a `null!` expression (which asks TS to infer an appropriate type), but
    /// another `TcbOp` can be returned in cases where additional code generation is necessary to
    /// deal with circular references.
    fn circular_fallback(&self) -> CircularFallback<'a> {
        // Value used to break a circular reference between `TcbOp`s.
        //
        // This value is returned whenever `TcbOp`s have a circular dependency. The
        // expression is a non-null assertion of the null value (in TypeScript, the
        // expression `null!`). This construction will infer the least narrow type
        // for whatever it's assigned to.
        CircularFallback::Expr(TcbExpr::new("null!"))
    }
}

/// What [`TcbOp::circular_fallback`] returns (`TcbOp | TcbExpr`).
pub enum CircularFallback<'a> {
    Op(Box<dyn TcbOp<'a> + 'a>),
    Expr(TcbExpr),
}
