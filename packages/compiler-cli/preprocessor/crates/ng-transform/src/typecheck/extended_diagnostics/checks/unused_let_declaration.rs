//! Port of ngp's `src/extended_diagnostics/checks/unused_let_declaration.ts`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexSet;
use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::r3_ast::{LetDeclaration, Node};
use ng_template_parser::render3::view::t2_api::{AstKey, TemplateEntity};

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

/// The `@let` declarations of a component's template, by identity, in the order they are found.
#[derive(Default)]
struct ClassAnalysis<'a> {
    all_let_declarations: IndexSet<TemplateEntity<'a>>,
    used_let_declarations: HashSet<TemplateEntity<'a>>,
}

/// Ensures that all `@let` declarations in a template are used.
///
/// Mirrors `UnusedLetDeclarationCheck` in
/// `ngtsc/typecheck/extended/checks/unused_let_declaration/index.ts`.
#[derive(Default)]
struct UnusedLetDeclarationCheck<'a> {
    /// By the address of the component (upstream keys a `Map` by the component object).
    analysis: HashMap<usize, ClassAnalysis<'a>>,
}

impl<'a> UnusedLetDeclarationCheck<'a> {
    fn get_analysis(&mut self, component: &TcbTargetInput<'a>) -> &mut ClassAnalysis<'a> {
        self.analysis
            .entry(component as *const TcbTargetInput<'a> as usize)
            .or_default()
    }
}

impl<'a> TemplateCheck<'a> for UnusedLetDeclarationCheck<'a> {
    fn code(&self) -> ErrorCode {
        ErrorCode::UnusedLetDeclaration
    }

    fn run(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        template: &'a [Node],
    ) -> Vec<Diagnostic> {
        template_check_with_visitor_run(self, ctx, component, template);

        let mut diagnostics = Vec::new();
        let ClassAnalysis {
            all_let_declarations,
            used_let_declarations,
        } = self.get_analysis(component);

        for decl in all_let_declarations.iter() {
            let TemplateEntity::LetDeclaration(decl_node) = decl else {
                continue;
            };
            if !used_let_declarations.contains(decl) {
                diagnostics.push(ctx.make_template_diagnostic(
                    &decl_node.source_span,
                    format_extended_error(
                        ErrorCode::UnusedLetDeclaration,
                        Some(&format!(
                            "@let {} is declared but its value is never read.",
                            decl_node.name
                        )),
                    ),
                    None,
                ));
            }
        }

        self.analysis.clear();
        diagnostics
    }
}

impl<'a> TemplateCheckWithVisitor<'a> for UnusedLetDeclarationCheck<'a> {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        if let CombinedNode::LetDeclaration(node) = node {
            self.get_analysis(component)
                .all_let_declarations
                .insert(TemplateEntity::LetDeclaration(node as &LetDeclaration));
        } else if let Some(unwrapped_node) = ast_key(node) {
            let target = ctx.bound_target.get_expression_target(unwrapped_node);

            if let Some(target @ TemplateEntity::LetDeclaration(_)) = target {
                self.get_analysis(component)
                    .used_let_declarations
                    .insert(target);
            }
        }

        Vec::new()
    }
}

/// The key of an expression node (`node instanceof AST`), unwrapping an `ASTWithSource`.
fn ast_key(node: CombinedNode<'_>) -> Option<AstKey> {
    match node {
        CombinedNode::AstWithSource(ast) => Some(AstKey::of(&ast.ast)),
        CombinedNode::Ast(ast) => Some(AstKey::of(ast)),
        CombinedNode::TemplateLiteral(ast) => Some(AstKey::of_node(ast)),
        CombinedNode::TemplateLiteralElement(ast) => Some(AstKey::of_node(ast)),
        CombinedNode::LiteralMap(ast) => Some(AstKey::of_node(ast)),
        _ => None,
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::UnusedLetDeclaration,
    name: extended_template_diagnostic_name::UNUSED_LET_DECLARATION,
    create: |_| Some(Box::new(UnusedLetDeclarationCheck::default())),
};
