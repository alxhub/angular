//! Port of `packages/compiler/test/render3/r3_ast_visitor_spec.ts`.

mod recursive_visitor {
    use ng_template_parser::r3_ast as t;
    use ng_template_parser::r3_ast::Visitor;

    use crate::view_util::parse_r3;

    /// Upstream `new t.RecursiveVisitor()`: the `Visitor` trait's default methods.
    struct RecursiveVisitor;
    impl Visitor for RecursiveVisitor {}

    #[test]
    fn should_not_mutate_if_block_branch_children_when_visiting() {
        // Template with an @if block that has an alias.
        // The alias is key because `visitIfBlockBranch` previously pushed the alias
        // to the children array, causing mutation if the array wasn't cloned.
        let template = "@if (val; as alias) { <div></div> }";
        let result = parse_r3(template);

        // Structure:
        // result.nodes[0] is the IfBlock
        // IfBlock.branches[0] is the IfBlockBranch
        let t::Node::IfBlock(if_block) = &result.nodes[0] else {
            panic!("expected an IfBlock, got {:?}", result.nodes[0]);
        };

        let branch = &if_block.branches[0];

        // Verify initial state
        // Children should contain only the Element (<div></div>)
        assert_eq!(branch.children.len(), 1);
        let t::Node::Element(element) = &branch.children[0] else {
            panic!("expected an Element, got {:?}", branch.children[0]);
        };
        assert_eq!(element.name, "div");
        let element = element.clone();

        // Alias should exist
        assert!(branch.expression_alias.is_some());

        let mut visitor = RecursiveVisitor;

        // Visit the branch
        visitor.visit_if_block_branch(branch);

        // Verify post-visit state
        // The children array should STILL only contain the Element.
        // It should NOT contain the alias variable.
        assert_eq!(branch.children.len(), 1);
        assert_eq!(branch.children[0], t::Node::Element(element));
    }
}
