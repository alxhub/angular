//! Port of `packages/compiler/test/expression_parser/ast_spec.ts`.

use ng_template_parser::expression_parser::*;

use super::utils::span::get_fake_span;

mod recursive_ast_visitor {
    use super::*;

    #[test]
    fn should_visit_every_node() {
        let parser = Parser::new(Lexer::new());
        let ast = parser.parse_binding("x.y()", &get_fake_span(), 0 /* absoluteOffset */);
        let mut visitor = Visitor::default();
        visitor.visit(&ast.ast);
        let path = visitor.path;
        // If the visitor method of RecursiveAstVisitor is implemented correctly,
        // then we should have collected the full path from root to leaf.
        assert_eq!(path.len(), 4);
        let [call, y_read, x_read, implicit_receiver] = &path[..] else {
            unreachable!()
        };
        let AST::Call(call) = call else {
            panic!("expect {call:?} to be Call")
        };
        let AST::PropertyRead(y_read) = y_read else {
            panic!("expect {y_read:?} to be PropertyRead")
        };
        let AST::PropertyRead(x_read) = x_read else {
            panic!("expect {x_read:?} to be PropertyRead")
        };
        assert!(
            matches!(implicit_receiver, AST::ImplicitReceiver(_)),
            "expect {implicit_receiver:?} to be ImplicitReceiver"
        );
        assert_eq!(x_read.name, "x");
        assert_eq!(y_read.name, "y");
        assert!(call.args.is_empty());
    }

    /// Upstream `Visitor extends RecursiveAstVisitor`; the `path` context argument is a field
    /// here, holding copies of the visited nodes.
    #[derive(Default)]
    struct Visitor {
        path: Vec<AST>,
    }

    impl AstVisitor for Visitor {
        fn visit(&mut self, node: &AST) {
            self.path.push(node.clone());
            walk_ast(self, node);
        }
    }
}
