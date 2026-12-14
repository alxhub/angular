//! Port of `packages/compiler/test/render3/view/parse_template_options_spec.ts`.

mod collect_comment_nodes {
    use ng_template_parser::render3::view::template::{parse_template, ParseTemplateOptions};

    #[test]
    fn should_include_an_array_of_html_comment_nodes_on_the_returned_r3_ast() {
        let html = r#"
      <!-- eslint-disable-next-line -->
      <div *ngFor="let item of items">
        {{item.name}}
      </div>

      <div>
        <p>
          <!-- some nested comment -->
          <span>Text</span>
        </p>
        <div
        // some comment in the middle of an element
        /*some other comment*/
        /* some other comment with trailing space */
        ></div>
      </div>
    "#;

        let template_no_comments_option =
            parse_template(html, "", &ParseTemplateOptions::default());
        assert!(template_no_comments_option.comment_nodes.is_none());

        let template_comments_option_disabled = parse_template(
            html,
            "",
            &ParseTemplateOptions {
                collect_comment_nodes: false,
                ..Default::default()
            },
        );
        assert!(template_comments_option_disabled.comment_nodes.is_none());

        let template_comments_option_enabled = parse_template(
            html,
            "",
            &ParseTemplateOptions {
                collect_comment_nodes: true,
                ..Default::default()
            },
        );
        // `toBeInstanceOf(Comment)` / `toBeInstanceOf(ParseSourceSpan)` hold by type.
        let comment_nodes = template_comments_option_enabled.comment_nodes.unwrap();
        assert_eq!(comment_nodes.len(), 5);

        assert_eq!(comment_nodes[0].value, "eslint-disable-next-line");
        assert_eq!(
            comment_nodes[0].source_span.to_string(),
            "<!-- eslint-disable-next-line -->"
        );
        assert_eq!(comment_nodes[1].value, "some nested comment");
        assert_eq!(
            comment_nodes[1].source_span.to_string(),
            "<!-- some nested comment -->"
        );

        assert_eq!(
            comment_nodes[2].value,
            " some comment in the middle of an element"
        );
        assert_eq!(
            comment_nodes[2].source_span.to_string(),
            "// some comment in the middle of an element"
        );

        assert_eq!(comment_nodes[3].value, "some other comment");
        assert_eq!(
            comment_nodes[3].source_span.to_string(),
            "/*some other comment*/"
        );

        // This is capturing the trailing space behavior
        assert_eq!(
            comment_nodes[4].value,
            " some other comment with trailing space "
        );
        assert_eq!(
            comment_nodes[4].source_span.to_string(),
            "/* some other comment with trailing space */"
        );
    }
}
