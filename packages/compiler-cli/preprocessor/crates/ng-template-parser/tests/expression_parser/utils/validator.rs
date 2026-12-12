//! Port of `packages/compiler/test/expression_parser/utils/validator.ts`.

use ng_template_parser::expression_parser::*;

use super::unparser::unparse;
use super::AsAst;

/// Upstream `ASTValidator`.
///
/// Upstream overrides `visit` to reset `parentSpan` before dispatching, and each `visitX` (all
/// but `visitNonNullAssert`, `visitThisReceiver` and `visitEmptyExpr`) to
/// `this.validate(ast, () => super.visitX(ast, context))`. As `RecursiveAstVisitor` visits
/// children through `visit`, every node is validated with no parent span; this port keeps that
/// as is. The per-class `validate` wrapping is done in `visit` here, which is where the Rust
/// visitor dispatches to the `visit_*` methods.
#[derive(Default)]
struct AstValidator {
    parent_span: Option<ParseSpan>,
}

impl AstValidator {
    fn validate(&mut self, ast: &AST, cb: impl FnOnce(&mut Self)) {
        let span = ast.span();
        if !in_span(span, self.parent_span) {
            if let Some(parent_span) = self.parent_span {
                panic!(
                    "Invalid AST span [expected ({}, {}) to be in ({},  {}) for {}",
                    span.start,
                    span.end,
                    parent_span.start,
                    parent_span.end,
                    unparse(ast)
                );
            } else {
                panic!("Invalid root AST span for {}", unparse(ast));
            }
        }
        let old_parent = self.parent_span;
        self.parent_span = Some(span);
        cb(self);
        self.parent_span = old_parent;
    }
}

impl AstVisitor for AstValidator {
    fn visit(&mut self, ast: &AST) {
        self.parent_span = None;
        match ast {
            AST::NonNullAssert(_) | AST::ThisReceiver(_) | AST::EmptyExpr(_) => walk_ast(self, ast),
            _ => self.validate(ast, |this| walk_ast(this, ast)),
        }
    }
}

fn in_span(span: ParseSpan, parent_span: Option<ParseSpan>) -> bool {
    match parent_span {
        None => true,
        Some(parent_span) => span.start >= parent_span.start && span.end <= parent_span.end,
    }
}

/// Upstream `validate`.
pub fn validate<T: AsAst>(ast: T) -> T {
    AstValidator::default().visit(ast.as_ast());
    ast
}
