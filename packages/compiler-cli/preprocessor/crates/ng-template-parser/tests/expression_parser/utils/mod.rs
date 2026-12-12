//! Port of `packages/compiler/test/expression_parser/utils/`.

pub mod span;
pub mod unparser;
pub mod validator;

use ng_template_parser::expression_parser::{ASTWithSource, AST};

/// What the upstream helpers accept as an `AST`: an expression or an `ASTWithSource`, whose
/// `visit` hands the visitor its inner `ast` (the helpers' visitors have no
/// `visitASTWithSource`).
pub trait AsAst {
    fn as_ast(&self) -> &AST;
}

impl AsAst for AST {
    fn as_ast(&self) -> &AST {
        self
    }
}

impl AsAst for ASTWithSource {
    fn as_ast(&self) -> &AST {
        &self.ast
    }
}

impl<T: AsAst + ?Sized> AsAst for &T {
    fn as_ast(&self) -> &AST {
        (**self).as_ast()
    }
}

/// JavaScript's `String.prototype.substring`: clamps both indices to the string and swaps them
/// if `start > end`.
pub fn js_substring(s: &str, start: usize, end: usize) -> String {
    let start = start.min(s.len());
    let end = end.min(s.len());
    let (start, end) = if start > end {
        (end, start)
    } else {
        (start, end)
    };
    s.get(start..end).unwrap_or("").to_string()
}
