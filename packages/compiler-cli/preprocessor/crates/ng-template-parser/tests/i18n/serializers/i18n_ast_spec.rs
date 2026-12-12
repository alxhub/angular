//! Port of upstream `packages/compiler/test/i18n/serializers/i18n_ast_spec.ts`.
//!
//! The Rust i18n AST has no visitor classes: `CloneVisitor` is `Clone`, and the
//! `RecurseVisitor` case walks the AST with a local function that recurses as upstream's
//! `RecurseVisitor` does.

use ng_template_parser::i18n::digest::serialize_nodes;

use crate::i18n_parser_spec::extract;

mod clone_visitor {
    use super::*;

    #[test]
    fn should_clone_an_ast() {
        let messages = extract(
            r#"<div i18n="m|d">b{count, plural, =0 {{sex, select, male {m}}}}a</div>"#,
            &[],
            &[],
            true,
        );
        let nodes = &messages[0].nodes;
        let text = serialize_nodes(nodes).join("");
        assert_eq!(
            text,
            r#"b<ph icu name="ICU">{count, plural, =0 {[{sex, select, male {[m]}}]}}</ph>a"#
        );
        let clone_nodes = nodes.clone();
        assert_eq!(serialize_nodes(nodes), serialize_nodes(&clone_nodes));
        for (i, n) in nodes.iter().enumerate() {
            assert_eq!(*n, clone_nodes[i]);
            assert!(!std::ptr::eq(n, &clone_nodes[i]));
        }
    }
}

mod recurse_visitor {
    use oxc_span::Span;

    use ng_template_parser::i18n::ast::{
        Container, Icu, IcuPlaceholder, Node, Placeholder, TagPlaceholder, Text,
    };
    use ng_template_parser::i18n::JsMap;

    /// Upstream's test `RecurseVisitor`, which counts the texts, placeholders and ICU
    /// placeholders visited by `i18n.RecurseVisitor`.
    #[derive(Default)]
    struct RecurseVisitor {
        text_count: usize,
        ph_count: usize,
        icu_ph_count: usize,
    }

    impl RecurseVisitor {
        fn visit(&mut self, node: &Node) {
            match node {
                Node::Text(_) => self.text_count += 1,
                Node::Container(container) => container.children.iter().for_each(|c| self.visit(c)),
                Node::Icu(icu) => icu.cases.values().for_each(|c| self.visit(c)),
                Node::TagPlaceholder(ph) => ph.children.iter().for_each(|c| self.visit(c)),
                Node::Placeholder(_) => self.ph_count += 1,
                Node::IcuPlaceholder(_) => self.icu_ph_count += 1,
                Node::BlockPlaceholder(ph) => ph.children.iter().for_each(|c| self.visit(c)),
            }
        }
    }

    fn empty_icu() -> Icu {
        Icu {
            expression: String::new(),
            icu_type: String::new(),
            cases: JsMap::new(),
            span: Span::default(),
            source_span: None,
            expression_placeholder: None,
            name: None,
        }
    }

    #[test]
    fn should_visit_all_nodes() {
        let mut visitor = RecurseVisitor::default();
        let container = Node::Container(Container {
            children: vec![
                Node::Text(Text {
                    value: String::new(),
                    span: Span::default(),
                    source_span: None,
                }),
                Node::Placeholder(Placeholder {
                    value: String::new(),
                    name: String::new(),
                    span: Span::default(),
                    source_span: None,
                }),
                Node::IcuPlaceholder(IcuPlaceholder {
                    value: Box::new(empty_icu()),
                    name: String::new(),
                    span: Span::default(),
                    source_span: None,
                    previous_message: None,
                }),
            ],
            span: Span::default(),
            source_span: None,
        });
        let tag = Node::TagPlaceholder(TagPlaceholder {
            tag: String::new(),
            attrs: JsMap::new(),
            start_name: String::new(),
            close_name: String::new(),
            children: vec![container],
            is_void: false,
            span: Span::default(),
            start_span: None,
            end_span: None,
            source_span: None,
            start_source_span: None,
            end_source_span: None,
        });
        let mut cases = JsMap::new();
        cases.insert("tag", tag);
        let icu = Node::Icu(Icu {
            cases,
            ..empty_icu()
        });

        visitor.visit(&icu);
        assert_eq!(visitor.text_count, 1);
        assert_eq!(visitor.ph_count, 1);
        assert_eq!(visitor.icu_ph_count, 1);
    }
}
