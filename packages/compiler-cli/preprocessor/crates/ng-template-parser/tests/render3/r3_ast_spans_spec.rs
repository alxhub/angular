//! Port of `packages/compiler/test/render3/r3_ast_spans_spec.ts`.
//!
//! The spec's `R3AstSourceSpans` visitor flattens the Render3 AST into rows of the node kind and
//! its humanized source spans (`ParseSourceSpan.toString()`, the spanned text, or `<empty>` for an
//! absent span); here the rows are `serde_json` values, compared with `json!` literals of the
//! upstream expectations.

use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast as t;
use ng_template_parser::r3_ast::Visitor;
use serde_json::{json, Value};

use crate::view_util::{parse_r3, parse_r3_with, ParseR3Options};

/// Upstream `R3AstSourceSpans`.
#[derive(Default)]
struct R3AstSourceSpans {
    result: Vec<Value>,
}

impl R3AstSourceSpans {
    fn visit_attributes(&mut self, attributes: &[t::TextAttribute]) {
        attributes.iter().for_each(|a| self.visit_text_attribute(a));
    }
    fn visit_inputs(&mut self, inputs: &[t::BoundAttribute]) {
        inputs.iter().for_each(|a| self.visit_bound_attribute(a));
    }
    fn visit_outputs(&mut self, outputs: &[t::BoundEvent]) {
        outputs.iter().for_each(|e| self.visit_bound_event(e));
    }
    fn visit_directives(&mut self, directives: &[t::Directive]) {
        directives.iter().for_each(|d| self.visit_directive(d));
    }
    fn visit_references(&mut self, references: &[t::Reference]) {
        references.iter().for_each(|r| self.visit_reference(r));
    }
    fn visit_variables(&mut self, variables: &[t::Variable]) {
        variables.iter().for_each(|v| self.visit_variable(v));
    }
}

impl Visitor for R3AstSourceSpans {
    fn visit_element(&mut self, element: &t::Element) {
        self.result.push(json!([
            "Element",
            humanize_span(Some(&element.source_span)),
            humanize_span(Some(&element.start_source_span)),
            humanize_span(element.end_source_span.as_ref()),
        ]));
        self.visit_attributes(&element.attributes);
        self.visit_inputs(&element.inputs);
        self.visit_outputs(&element.outputs);
        self.visit_directives(&element.directives);
        self.visit_references(&element.references);
        self.visit_all(&element.children);
    }

    fn visit_template(&mut self, template: &t::Template) {
        self.result.push(json!([
            "Template",
            humanize_span(Some(&template.source_span)),
            humanize_span(Some(&template.start_source_span)),
            humanize_span(template.end_source_span.as_ref()),
        ]));
        self.visit_attributes(&template.attributes);
        self.visit_inputs(&template.inputs);
        self.visit_outputs(&template.outputs);
        self.visit_directives(&template.directives);
        for attr in &template.template_attrs {
            match attr {
                t::TemplateAttr::Bound(a) => self.visit_bound_attribute(a),
                t::TemplateAttr::Text(a) => self.visit_text_attribute(a),
            }
        }
        self.visit_references(&template.references);
        self.visit_variables(&template.variables);
        self.visit_all(&template.children);
    }

    fn visit_content(&mut self, content: &t::Content) {
        self.result.push(json!([
            "Content",
            humanize_span(Some(&content.source_span))
        ]));
        self.visit_attributes(&content.attributes);
        self.visit_all(&content.children);
    }

    fn visit_content_block(&mut self, block: &t::ContentBlock) {
        self.result.push(json!([
            "ContentBlock",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        self.visit_all(&block.children);
    }

    fn visit_variable(&mut self, variable: &t::Variable) {
        self.result.push(json!([
            "Variable",
            humanize_span(Some(&variable.source_span)),
            humanize_span(Some(&variable.key_span)),
            humanize_span(variable.value_span.as_ref()),
        ]));
    }

    fn visit_reference(&mut self, reference: &t::Reference) {
        self.result.push(json!([
            "Reference",
            humanize_span(Some(&reference.source_span)),
            humanize_span(Some(&reference.key_span)),
            humanize_span(reference.value_span.as_ref()),
        ]));
    }

    fn visit_text_attribute(&mut self, attribute: &t::TextAttribute) {
        self.result.push(json!([
            "TextAttribute",
            humanize_span(Some(&attribute.source_span)),
            humanize_span(attribute.key_span.as_ref()),
            humanize_span(attribute.value_span.as_ref()),
        ]));
    }

    fn visit_bound_attribute(&mut self, attribute: &t::BoundAttribute) {
        self.result.push(json!([
            "BoundAttribute",
            humanize_span(Some(&attribute.source_span)),
            humanize_span(Some(&attribute.key_span)),
            humanize_span(attribute.value_span.as_ref()),
        ]));
    }

    fn visit_bound_event(&mut self, event: &t::BoundEvent) {
        self.result.push(json!([
            "BoundEvent",
            humanize_span(Some(&event.source_span)),
            humanize_span(Some(&event.key_span)),
            humanize_span(Some(&event.handler_span)),
        ]));
    }

    fn visit_text(&mut self, text: &t::Text) {
        self.result
            .push(json!(["Text", humanize_span(Some(&text.source_span))]));
    }

    fn visit_bound_text(&mut self, text: &t::BoundText) {
        self.result
            .push(json!(["BoundText", humanize_span(Some(&text.source_span))]));
    }

    fn visit_icu(&mut self, icu: &t::Icu) {
        self.result
            .push(json!(["Icu", humanize_span(Some(&icu.source_span))]));
        for (_, var) in &icu.vars {
            self.result
                .push(json!(["Icu:Var", humanize_span(Some(&var.source_span))]));
        }
        for (_, placeholder) in &icu.placeholders {
            let span = match placeholder {
                t::IcuPlaceholder::Text(text) => &text.source_span,
                t::IcuPlaceholder::BoundText(text) => &text.source_span,
            };
            self.result
                .push(json!(["Icu:Placeholder", humanize_span(Some(span))]));
        }
    }

    fn visit_deferred_block(&mut self, deferred: &t::DeferredBlock) {
        self.result.push(json!([
            "DeferredBlock",
            humanize_span(Some(&deferred.source_span)),
            humanize_span(Some(&deferred.start_source_span)),
            humanize_span(deferred.end_source_span.as_ref()),
        ]));
        // `deferred.visitAll(this)`: hydrate, regular and prefetch triggers, children, then the
        // connected blocks.
        for (_, trigger) in deferred.hydrate_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in deferred.triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in deferred.prefetch_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        self.visit_all(&deferred.children);
        if let Some(placeholder) = &deferred.placeholder {
            self.visit_deferred_block_placeholder(placeholder);
        }
        if let Some(loading) = &deferred.loading {
            self.visit_deferred_block_loading(loading);
        }
        if let Some(error) = &deferred.error {
            self.visit_deferred_block_error(error);
        }
    }

    fn visit_switch_block(&mut self, block: &t::SwitchBlock) {
        self.result.push(json!([
            "SwitchBlock",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        block
            .groups
            .iter()
            .for_each(|g| self.visit_switch_block_case_group(g));
        if let Some(check) = &block.exhaustive_check {
            self.visit_switch_exhaustive_check(check);
        }
    }

    fn visit_switch_block_case(&mut self, block: &t::SwitchBlockCase) {
        self.result.push(json!([
            "SwitchBlockCase",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
        ]));
    }

    fn visit_switch_block_case_group(&mut self, block: &t::SwitchBlockCaseGroup) {
        self.result.push(json!([
            "SwitchBlockCaseGroup",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
        ]));
        block
            .cases
            .iter()
            .for_each(|c| self.visit_switch_block_case(c));
        self.visit_all(&block.children);
    }

    fn visit_switch_exhaustive_check(&mut self, block: &t::SwitchExhaustiveCheck) {
        self.result.push(json!([
            "SwitchExhaustiveCheck",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
        ]));
    }

    fn visit_for_loop_block(&mut self, block: &t::ForLoopBlock) {
        self.result.push(json!([
            "ForLoopBlock",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        self.visit_variable(&block.item);
        self.visit_variables(&block.context_variables);
        self.visit_all(&block.children);
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }

    fn visit_for_loop_block_empty(&mut self, block: &t::ForLoopBlockEmpty) {
        self.result.push(json!([
            "ForLoopBlockEmpty",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
        ]));
        self.visit_all(&block.children);
    }

    fn visit_if_block(&mut self, block: &t::IfBlock) {
        self.result.push(json!([
            "IfBlock",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        block
            .branches
            .iter()
            .for_each(|b| self.visit_if_block_branch(b));
    }

    fn visit_if_block_branch(&mut self, block: &t::IfBlockBranch) {
        self.result.push(json!([
            "IfBlockBranch",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
        ]));
        if let Some(alias) = &block.expression_alias {
            self.visit_variable(alias);
        }
        self.visit_all(&block.children);
    }

    fn visit_boundary_block(&mut self, block: &t::BoundaryBlock) {
        self.result.push(json!([
            "BoundaryBlock",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        self.visit_all(&block.children);
        block
            .error_blocks
            .iter()
            .for_each(|b| self.visit_boundary_error_block(b));
    }

    fn visit_boundary_error_block(&mut self, block: &t::BoundaryErrorBlock) {
        self.result.push(json!([
            "BoundaryErrorBlock",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
        ]));
        self.visit_all(&block.children);
    }

    fn visit_deferred_trigger(&mut self, trigger: &t::DeferredTrigger) {
        let name = match trigger {
            t::DeferredTrigger::Bound(_) => "BoundDeferredTrigger",
            t::DeferredTrigger::Immediate(_) => "ImmediateDeferredTrigger",
            t::DeferredTrigger::Hover(_) => "HoverDeferredTrigger",
            t::DeferredTrigger::Idle(_) => "IdleDeferredTrigger",
            t::DeferredTrigger::Timer(_) => "TimerDeferredTrigger",
            t::DeferredTrigger::Interaction(_) => "InteractionDeferredTrigger",
            t::DeferredTrigger::Viewport(_) => "ViewportDeferredTrigger",
            t::DeferredTrigger::Never(_) => "NeverDeferredTrigger",
        };
        self.result
            .push(json!([name, humanize_span(Some(trigger.source_span()))]));
    }

    fn visit_deferred_block_placeholder(&mut self, block: &t::DeferredBlockPlaceholder) {
        self.result.push(json!([
            "DeferredBlockPlaceholder",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        self.visit_all(&block.children);
    }

    fn visit_deferred_block_error(&mut self, block: &t::DeferredBlockError) {
        self.result.push(json!([
            "DeferredBlockError",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        self.visit_all(&block.children);
    }

    fn visit_deferred_block_loading(&mut self, block: &t::DeferredBlockLoading) {
        self.result.push(json!([
            "DeferredBlockLoading",
            humanize_span(Some(&block.source_span)),
            humanize_span(Some(&block.start_source_span)),
            humanize_span(block.end_source_span.as_ref()),
        ]));
        self.visit_all(&block.children);
    }

    fn visit_unknown_block(&mut self, block: &t::UnknownBlock) {
        self.result.push(json!([
            "UnknownBlock",
            humanize_span(Some(&block.source_span))
        ]));
    }

    fn visit_let_declaration(&mut self, decl: &t::LetDeclaration) {
        self.result.push(json!([
            "LetDeclaration",
            humanize_span(Some(&decl.source_span)),
            humanize_span(Some(&decl.name_span)),
            humanize_span(Some(&decl.value_span)),
        ]));
    }

    fn visit_component(&mut self, component: &t::Component) {
        self.result.push(json!([
            "Component",
            humanize_span(Some(&component.source_span)),
            humanize_span(Some(&component.start_source_span)),
            humanize_span(component.end_source_span.as_ref()),
        ]));
        self.visit_attributes(&component.attributes);
        self.visit_inputs(&component.inputs);
        self.visit_outputs(&component.outputs);
        self.visit_directives(&component.directives);
        self.visit_references(&component.references);
        self.visit_all(&component.children);
    }

    fn visit_directive(&mut self, directive: &t::Directive) {
        self.result.push(json!([
            "Directive",
            humanize_span(Some(&directive.source_span)),
            humanize_span(Some(&directive.start_source_span)),
            humanize_span(directive.end_source_span.as_ref()),
        ]));
        self.visit_attributes(&directive.attributes);
        self.visit_inputs(&directive.inputs);
        self.visit_outputs(&directive.outputs);
        self.visit_references(&directive.references);
    }
}

/// Upstream `humanizeSpan`.
fn humanize_span(span: Option<&ParseSourceSpan>) -> String {
    match span {
        None => "<empty>".to_string(),
        Some(span) => span.to_string(),
    }
}

/// Upstream `expectFromHtml(html, selectorlessEnabled = false)`.
fn expect_from_html(html: &str) -> Value {
    expect_from_html_with(html, false)
}

fn expect_from_html_with(html: &str, selectorless_enabled: bool) -> Value {
    let res = parse_r3_with(
        html,
        ParseR3Options {
            selectorless_enabled,
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| panic!("{e}"));
    expect_from_r3_nodes(&res.nodes)
}

/// Upstream `expectFromR3Nodes(nodes)`.
fn expect_from_r3_nodes(nodes: &[t::Node]) -> Value {
    let mut humanizer = R3AstSourceSpans::default();
    humanizer.visit_all(nodes);
    Value::Array(humanizer.result)
}

mod r3_ast_source_spans {
    use super::*;

    mod nodes_without_binding {
        use super::*;

        #[test]
        fn is_correct_for_text_nodes() {
            assert_eq!(expect_from_html("a"), json!([["Text", "a"]]));
        }

        #[test]
        fn is_correct_for_elements_with_attributes() {
            assert_eq!(
                expect_from_html(r#"<div a="b"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div a="b"></div>"#,
                        r#"<div a="b">"#,
                        "</div>"
                    ],
                    ["TextAttribute", r#"a="b""#, "a", "b"],
                ])
            );
        }

        #[test]
        fn is_correct_for_elements_with_attributes_without_value() {
            assert_eq!(
                expect_from_html("<div a></div>"),
                json!([
                    ["Element", "<div a></div>", "<div a>", "</div>"],
                    ["TextAttribute", "a", "a", "<empty>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_self_closing_elements_with_trailing_whitespace() {
            assert_eq!(
                expect_from_html("<input />\n  <span>\n</span>"),
                json!([
                    ["Element", "<input />", "<input />", "<input />"],
                    ["Element", "<span>\n</span>", "<span>", "</span>"],
                ])
            );
        }
    }

    mod bound_text_nodes {
        use super::*;

        #[test]
        fn is_correct_for_bound_text_nodes() {
            assert_eq!(expect_from_html("{{a}}"), json!([["BoundText", "{{a}}"]]));
        }
    }

    mod bound_attributes {
        use super::*;

        #[test]
        fn is_correct_for_bound_properties() {
            assert_eq!(
                expect_from_html(r#"<div [someProp]="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div [someProp]="v"></div>"#,
                        r#"<div [someProp]="v">"#,
                        "</div>"
                    ],
                    ["BoundAttribute", r#"[someProp]="v""#, "someProp", "v"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_properties_without_value() {
            assert_eq!(
                expect_from_html("<div [someProp]></div>"),
                json!([
                    [
                        "Element",
                        "<div [someProp]></div>",
                        "<div [someProp]>",
                        "</div>"
                    ],
                    ["BoundAttribute", "[someProp]", "someProp", "<empty>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_properties_via_bind() {
            assert_eq!(
                expect_from_html(r#"<div bind-prop="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div bind-prop="v"></div>"#,
                        r#"<div bind-prop="v">"#,
                        "</div>"
                    ],
                    ["BoundAttribute", r#"bind-prop="v""#, "prop", "v"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_properties_via_interpolation() {
            assert_eq!(
                expect_from_html(r#"<div prop="{{v}}"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div prop="{{v}}"></div>"#,
                        r#"<div prop="{{v}}">"#,
                        "</div>"
                    ],
                    ["BoundAttribute", r#"prop="{{v}}""#, "prop", "{{v}}"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_properties_via_data() {
            assert_eq!(
                expect_from_html(r#"<div data-prop="{{v}}"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div data-prop="{{v}}"></div>"#,
                        r#"<div data-prop="{{v}}">"#,
                        "</div>"
                    ],
                    [
                        "BoundAttribute",
                        r#"data-prop="{{v}}""#,
                        "data-prop",
                        "{{v}}"
                    ],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_properties_via_at() {
            assert_eq!(
                expect_from_html(r#"<div bind-@animation="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div bind-@animation="v"></div>"#,
                        r#"<div bind-@animation="v">"#,
                        "</div>"
                    ],
                    ["BoundAttribute", r#"bind-@animation="v""#, "animation", "v"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_properties_via_animation() {
            assert_eq!(
                expect_from_html(r#"<div bind-animate-animationName="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div bind-animate-animationName="v"></div>"#,
                        r#"<div bind-animate-animationName="v">"#,
                        "</div>",
                    ],
                    [
                        "BoundAttribute",
                        r#"bind-animate-animationName="v""#,
                        "animationName",
                        "v"
                    ],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_properties_via_at_without_value() {
            assert_eq!(
                expect_from_html("<div @animation></div>"),
                json!([
                    [
                        "Element",
                        "<div @animation></div>",
                        "<div @animation>",
                        "</div>"
                    ],
                    ["BoundAttribute", "@animation", "animation", "<empty>"],
                ])
            );
        }

        #[test]
        fn should_not_throw_off_span_of_value_in_bound_attribute_when_leading_spaces_are_present() {
            let assert_value_span = |template: &str, start: usize, end: usize| {
                let result = parse_r3(template);
                let t::Node::Element(element) = &result.nodes[0] else {
                    panic!("expected an element");
                };
                let bound_attribute = &element.inputs[0];
                let span = bound_attribute.value.ast.source_span();

                assert_eq!(span.start, start);
                assert_eq!(span.end, end);
            };

            assert_value_span(r#"<a [b]="helloWorld"></a>"#, 8, 18);
            assert_value_span(r#"<a [b]=" helloWorld"></a>"#, 9, 19);
            assert_value_span(r#"<a [b]="  helloWorld"></a>"#, 10, 20);
            assert_value_span(r#"<a [b]="   helloWorld"></a>"#, 11, 21);
            assert_value_span(r#"<a [b]="    helloWorld"></a>"#, 12, 22);
            assert_value_span(
                r#"<a [b]="                                          helloWorld"></a>"#,
                50,
                60,
            );
        }

        #[test]
        fn should_not_throw_off_span_of_value_in_template_attribute_when_leading_spaces_are_present(
        ) {
            let assert_value_span = |template: &str, start: usize, end: usize| {
                let result = parse_r3(template);
                let t::Node::Template(template) = &result.nodes[0] else {
                    panic!("expected a template");
                };
                let t::TemplateAttr::Bound(bound_attribute) = &template.template_attrs[0] else {
                    panic!("expected a bound attribute");
                };
                let span = bound_attribute.value.ast.source_span();

                assert_eq!(span.start, start);
                assert_eq!(span.end, end);
            };

            assert_value_span(r#"<ng-container *ngTemplateOutlet="helloWorld"/>"#, 33, 43);
            assert_value_span(r#"<ng-container *ngTemplateOutlet=" helloWorld"/>"#, 34, 44);
            assert_value_span(
                r#"<ng-container *ngTemplateOutlet="  helloWorld"/>"#,
                35,
                45,
            );
            assert_value_span(
                r#"<ng-container *ngTemplateOutlet="   helloWorld"/>"#,
                36,
                46,
            );
            assert_value_span(
                r#"<ng-container *ngTemplateOutlet="    helloWorld"/>"#,
                37,
                47,
            );
            assert_value_span(
                r#"<ng-container *ngTemplateOutlet="                    helloWorld"/>"#,
                53,
                63,
            );
        }
    }

    mod templates {
        use super::*;

        #[test]
        fn is_correct_for_star_directives() {
            assert_eq!(
                expect_from_html("<div *ngIf></div>"),
                json!([
                    ["Template", "<div *ngIf></div>", "<div *ngIf>", "</div>"],
                    ["TextAttribute", "ngIf", "ngIf", "<empty>"],
                    ["Element", "<div *ngIf></div>", "<div *ngIf>", "</div>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_ng_template() {
            assert_eq!(
                expect_from_html("<ng-template></ng-template>"),
                json!([[
                    "Template",
                    "<ng-template></ng-template>",
                    "<ng-template>",
                    "</ng-template>"
                ]])
            );
        }

        #[test]
        fn is_correct_for_reference_via_hash() {
            assert_eq!(
                expect_from_html("<ng-template #a></ng-template>"),
                json!([
                    [
                        "Template",
                        "<ng-template #a></ng-template>",
                        "<ng-template #a>",
                        "</ng-template>"
                    ],
                    ["Reference", "#a", "a", "<empty>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_reference_with_name() {
            assert_eq!(
                expect_from_html(r#"<ng-template #a="b"></ng-template>"#),
                json!([
                    [
                        "Template",
                        r#"<ng-template #a="b"></ng-template>"#,
                        r#"<ng-template #a="b">"#,
                        "</ng-template>",
                    ],
                    ["Reference", r##"#a="b""##, "a", "b"],
                ])
            );
        }

        #[test]
        fn is_correct_for_reference_via_ref() {
            assert_eq!(
                expect_from_html("<ng-template ref-a></ng-template>"),
                json!([
                    [
                        "Template",
                        "<ng-template ref-a></ng-template>",
                        "<ng-template ref-a>",
                        "</ng-template>"
                    ],
                    ["Reference", "ref-a", "a", "<empty>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_data_ref_attribute() {
            assert_eq!(
                expect_from_html("<ng-template data-ref-a></ng-template>"),
                json!([
                    [
                        "Template",
                        "<ng-template data-ref-a></ng-template>",
                        "<ng-template data-ref-a>",
                        "</ng-template>",
                    ],
                    ["TextAttribute", "data-ref-a", "data-ref-a", "<empty>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_variables_via_let() {
            assert_eq!(
                expect_from_html(r#"<ng-template let-a="b"></ng-template>"#),
                json!([
                    [
                        "Template",
                        r#"<ng-template let-a="b"></ng-template>"#,
                        r#"<ng-template let-a="b">"#,
                        "</ng-template>",
                    ],
                    ["Variable", r#"let-a="b""#, "a", "b"],
                ])
            );
        }

        #[test]
        fn is_correct_for_data_let_attribute() {
            assert_eq!(
                expect_from_html(r#"<ng-template data-let-a="b"></ng-template>"#),
                json!([
                    [
                        "Template",
                        r#"<ng-template data-let-a="b"></ng-template>"#,
                        r#"<ng-template data-let-a="b">"#,
                        "</ng-template>",
                    ],
                    ["TextAttribute", r#"data-let-a="b""#, "data-let-a", "b"],
                ])
            );
        }

        #[test]
        fn is_correct_for_attributes() {
            assert_eq!(
                expect_from_html(r#"<ng-template k1="v1"></ng-template>"#),
                json!([
                    [
                        "Template",
                        r#"<ng-template k1="v1"></ng-template>"#,
                        r#"<ng-template k1="v1">"#,
                        "</ng-template>",
                    ],
                    ["TextAttribute", r#"k1="v1""#, "k1", "v1"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_attributes() {
            assert_eq!(
                expect_from_html(r#"<ng-template [k1]="v1"></ng-template>"#),
                json!([
                    [
                        "Template",
                        r#"<ng-template [k1]="v1"></ng-template>"#,
                        r#"<ng-template [k1]="v1">"#,
                        "</ng-template>",
                    ],
                    ["BoundAttribute", r#"[k1]="v1""#, "k1", "v1"],
                ])
            );
        }
    }

    // TODO(joost): improve spans of nodes extracted from macrosyntax
    mod inline_templates {
        use super::*;

        #[test]
        fn is_correct_for_attribute_and_bound_attributes() {
            // Desugared form is
            // <ng-template ngFor [ngForOf]="items" let-item>
            //   <div></div>
            // </ng-template>
            assert_eq!(
                expect_from_html(r#"<div *ngFor="let item of items"></div>"#),
                json!([
                    [
                        "Template",
                        r#"<div *ngFor="let item of items"></div>"#,
                        r#"<div *ngFor="let item of items">"#,
                        "</div>",
                    ],
                    ["TextAttribute", "ngFor", "ngFor", "<empty>"],
                    ["BoundAttribute", "of items", "of", "items"],
                    ["Variable", "let item ", "item", "<empty>"],
                    [
                        "Element",
                        r#"<div *ngFor="let item of items"></div>"#,
                        r#"<div *ngFor="let item of items">"#,
                        "</div>",
                    ],
                ])
            );

            // Note that this test exercises an *incorrect* usage of the ngFor
            // directive. There is a missing 'let' in the beginning of the expression
            // which causes the template to be desugared into
            // <ng-template [ngFor]="item" [ngForOf]="items">
            //   <div></div>
            // </ng-template>
            assert_eq!(
                expect_from_html(r#"<div *ngFor="item of items"></div>"#),
                json!([
                    [
                        "Template",
                        r#"<div *ngFor="item of items"></div>"#,
                        r#"<div *ngFor="item of items">"#,
                        "</div>",
                    ],
                    ["BoundAttribute", r#"ngFor="item "#, "ngFor", "item"],
                    ["BoundAttribute", "of items", "of", "items"],
                    [
                        "Element",
                        r#"<div *ngFor="item of items"></div>"#,
                        r#"<div *ngFor="item of items">"#,
                        "</div>"
                    ],
                ])
            );

            assert_eq!(
                expect_from_html(r#"<div *ngFor="let item of items; trackBy: trackByFn"></div>"#),
                json!([
                    [
                        "Template",
                        r#"<div *ngFor="let item of items; trackBy: trackByFn"></div>"#,
                        r#"<div *ngFor="let item of items; trackBy: trackByFn">"#,
                        "</div>",
                    ],
                    ["TextAttribute", "ngFor", "ngFor", "<empty>"],
                    ["BoundAttribute", "of items; ", "of", "items"],
                    [
                        "BoundAttribute",
                        "trackBy: trackByFn",
                        "trackBy",
                        "trackByFn"
                    ],
                    ["Variable", "let item ", "item", "<empty>"],
                    [
                        "Element",
                        r#"<div *ngFor="let item of items; trackBy: trackByFn"></div>"#,
                        r#"<div *ngFor="let item of items; trackBy: trackByFn">"#,
                        "</div>",
                    ],
                ])
            );
        }

        #[test]
        fn is_correct_for_variables_via_let() {
            assert_eq!(
                expect_from_html(r#"<div *ngIf="let a=b"></div>"#),
                json!([
                    [
                        "Template",
                        r#"<div *ngIf="let a=b"></div>"#,
                        r#"<div *ngIf="let a=b">"#,
                        "</div>"
                    ],
                    ["TextAttribute", "ngIf", "ngIf", "<empty>"],
                    ["Variable", "let a=b", "a", "b"],
                    [
                        "Element",
                        r#"<div *ngIf="let a=b"></div>"#,
                        r#"<div *ngIf="let a=b">"#,
                        "</div>"
                    ],
                ])
            );
        }

        #[test]
        fn is_correct_for_variables_via_as() {
            assert_eq!(
                expect_from_html(r#"<div *ngIf="expr as local"></div>"#),
                json!([
                    [
                        "Template",
                        r#"<div *ngIf="expr as local"></div>"#,
                        r#"<div *ngIf="expr as local">"#,
                        "</div>"
                    ],
                    ["BoundAttribute", r#"ngIf="expr "#, "ngIf", "expr"],
                    ["Variable", r#"ngIf="expr as local"#, "local", "ngIf"],
                    [
                        "Element",
                        r#"<div *ngIf="expr as local"></div>"#,
                        r#"<div *ngIf="expr as local">"#,
                        "</div>"
                    ],
                ])
            );
        }
    }

    mod events {
        use super::*;

        #[test]
        fn is_correct_for_event_names_case_sensitive() {
            assert_eq!(
                expect_from_html(r#"<div (someEvent)="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div (someEvent)="v"></div>"#,
                        r#"<div (someEvent)="v">"#,
                        "</div>"
                    ],
                    ["BoundEvent", r#"(someEvent)="v""#, "someEvent", "v"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_events_via_on() {
            assert_eq!(
                expect_from_html(r#"<div on-event="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div on-event="v"></div>"#,
                        r#"<div on-event="v">"#,
                        "</div>"
                    ],
                    ["BoundEvent", r#"on-event="v""#, "event", "v"],
                ])
            );
        }

        #[test]
        fn is_correct_for_text_attribute_via_data_on() {
            assert_eq!(
                expect_from_html(r#"<div data-on-event="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div data-on-event="v"></div>"#,
                        r#"<div data-on-event="v">"#,
                        "</div>"
                    ],
                    [
                        "TextAttribute",
                        r#"data-on-event="v""#,
                        "data-on-event",
                        "v"
                    ],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_events_and_properties_via_banana_box() {
            assert_eq!(
                expect_from_html(r#"<div [(prop)]="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div [(prop)]="v"></div>"#,
                        r#"<div [(prop)]="v">"#,
                        "</div>"
                    ],
                    ["BoundAttribute", r#"[(prop)]="v""#, "prop", "v"],
                    ["BoundEvent", r#"[(prop)]="v""#, "prop", "v"],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_events_and_properties_via_bindon() {
            assert_eq!(
                expect_from_html(r#"<div bindon-prop="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div bindon-prop="v"></div>"#,
                        r#"<div bindon-prop="v">"#,
                        "</div>"
                    ],
                    ["BoundAttribute", r#"bindon-prop="v""#, "prop", "v"],
                    ["BoundEvent", r#"bindon-prop="v""#, "prop", "v"],
                ])
            );
        }

        #[test]
        fn is_correct_for_text_attribute_and_properties_via_data_bindon() {
            assert_eq!(
                expect_from_html(r#"<div data-bindon-prop="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div data-bindon-prop="v"></div>"#,
                        r#"<div data-bindon-prop="v">"#,
                        "</div>"
                    ],
                    [
                        "TextAttribute",
                        r#"data-bindon-prop="v""#,
                        "data-bindon-prop",
                        "v"
                    ],
                ])
            );
        }

        #[test]
        fn is_correct_for_bound_events_via_at() {
            assert_eq!(
                expect_from_html(r#"<div (@name.done)="v"></div>"#),
                json!([
                    [
                        "Element",
                        r#"<div (@name.done)="v"></div>"#,
                        r#"<div (@name.done)="v">"#,
                        "</div>"
                    ],
                    ["BoundEvent", r#"(@name.done)="v""#, "name.done", "v"],
                ])
            );
        }
    }

    mod references {
        use super::*;

        #[test]
        fn is_correct_for_references_via_hash() {
            assert_eq!(
                expect_from_html("<div #a></div>"),
                json!([
                    ["Element", "<div #a></div>", "<div #a>", "</div>"],
                    ["Reference", "#a", "a", "<empty>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_references_with_name() {
            assert_eq!(
                expect_from_html(r#"<div #a="b"></div>"#),
                json!([
                    [
                        "Element",
                        r##"<div #a="b"></div>"##,
                        r##"<div #a="b">"##,
                        "</div>"
                    ],
                    ["Reference", r##"#a="b""##, "a", "b"],
                ])
            );
        }

        #[test]
        fn is_correct_for_references_via_ref() {
            assert_eq!(
                expect_from_html("<div ref-a></div>"),
                json!([
                    ["Element", "<div ref-a></div>", "<div ref-a>", "</div>"],
                    ["Reference", "ref-a", "a", "<empty>"],
                ])
            );
        }
    }

    mod icu_expressions {
        use super::*;

        #[test]
        fn is_correct_for_variables_and_placeholders() {
            assert_eq!(
                expect_from_html(
                    "<span i18n>{item.var, plural, other { {{item.placeholder}} items } }</span>"
                ),
                json!([
                    [
                        "Element",
                        "<span i18n>{item.var, plural, other { {{item.placeholder}} items } }</span>",
                        "<span i18n>",
                        "</span>",
                    ],
                    [
                        "Icu",
                        "{item.var, plural, other { {{item.placeholder}} items } }"
                    ],
                    ["Icu:Var", "item.var"],
                    ["Icu:Placeholder", "{{item.placeholder}}"],
                ])
            );
        }

        #[test]
        fn is_correct_for_nested_icus() {
            assert_eq!(
                expect_from_html(
                    "<span i18n>{item.var, plural, other { {{item.placeholder}} {nestedVar, plural, other { {{nestedPlaceholder}} }}} }</span>"
                ),
                json!([
                    [
                        "Element",
                        "<span i18n>{item.var, plural, other { {{item.placeholder}} {nestedVar, plural, other { {{nestedPlaceholder}} }}} }</span>",
                        "<span i18n>",
                        "</span>",
                    ],
                    [
                        "Icu",
                        "{item.var, plural, other { {{item.placeholder}} {nestedVar, plural, other { {{nestedPlaceholder}} }}} }",
                    ],
                    ["Icu:Var", "nestedVar"],
                    ["Icu:Var", "item.var"],
                    ["Icu:Placeholder", "{{item.placeholder}}"],
                    ["Icu:Placeholder", "{{nestedPlaceholder}}"],
                ])
            );
        }
    }

    mod deferred_blocks {
        use super::*;

        #[test]
        fn is_correct_for_deferred_blocks() {
            let html = concat!(
                "@defer (when isVisible() && foo; on hover(button), timer(10s), idle, immediate, ",
                "interaction(button), viewport(container); prefetch on immediate; ",
                r#"prefetch when isDataLoaded(); hydrate on interaction; hydrate when isVisible(); hydrate on timer(1200)) {<calendar-cmp [date]="current"/>}"#,
                "@loading (minimum 1s; after 100ms) {Loading...}",
                "@placeholder (minimum 500) {Placeholder content!}",
                "@error {Loading failed :(}",
            );

            assert_eq!(
                expect_from_html(html),
                json!([
                    [
                        "DeferredBlock",
                        r#"@defer (when isVisible() && foo; on hover(button), timer(10s), idle, immediate, interaction(button), viewport(container); prefetch on immediate; prefetch when isDataLoaded(); hydrate on interaction; hydrate when isVisible(); hydrate on timer(1200)) {<calendar-cmp [date]="current"/>}@loading (minimum 1s; after 100ms) {Loading...}@placeholder (minimum 500) {Placeholder content!}@error {Loading failed :(}"#,
                        "@defer (when isVisible() && foo; on hover(button), timer(10s), idle, immediate, interaction(button), viewport(container); prefetch on immediate; prefetch when isDataLoaded(); hydrate on interaction; hydrate when isVisible(); hydrate on timer(1200)) {",
                        "}",
                    ],
                    ["InteractionDeferredTrigger", "hydrate on interaction"],
                    ["BoundDeferredTrigger", "hydrate when isVisible()"],
                    ["TimerDeferredTrigger", "hydrate on timer(1200)"],
                    ["BoundDeferredTrigger", "when isVisible() && foo"],
                    ["HoverDeferredTrigger", "on hover(button)"],
                    ["TimerDeferredTrigger", "timer(10s)"],
                    ["IdleDeferredTrigger", "idle"],
                    ["ImmediateDeferredTrigger", "immediate"],
                    ["InteractionDeferredTrigger", "interaction(button)"],
                    ["ViewportDeferredTrigger", "viewport(container)"],
                    ["ImmediateDeferredTrigger", "prefetch on immediate"],
                    ["BoundDeferredTrigger", "prefetch when isDataLoaded()"],
                    [
                        "Element",
                        r#"<calendar-cmp [date]="current"/>"#,
                        r#"<calendar-cmp [date]="current"/>"#,
                        r#"<calendar-cmp [date]="current"/>"#,
                    ],
                    ["BoundAttribute", r#"[date]="current""#, "date", "current"],
                    [
                        "DeferredBlockPlaceholder",
                        "@placeholder (minimum 500) {Placeholder content!}",
                        "@placeholder (minimum 500) {",
                        "}",
                    ],
                    ["Text", "Placeholder content!"],
                    [
                        "DeferredBlockLoading",
                        "@loading (minimum 1s; after 100ms) {Loading...}",
                        "@loading (minimum 1s; after 100ms) {",
                        "}",
                    ],
                    ["Text", "Loading..."],
                    [
                        "DeferredBlockError",
                        "@error {Loading failed :(}",
                        "@error {",
                        "}"
                    ],
                    ["Text", "Loading failed :("],
                ])
            );
        }
    }

    mod switch_blocks {
        use super::*;

        #[test]
        fn is_correct_for_switch_blocks() {
            let html = concat!(
                "@switch (cond.kind) {",
                "@case (x()) {X case}",
                "@case ('hello') {Y case}",
                "@case (42) {Z case}",
                "@default {No case matched}",
                "}",
            );

            assert_eq!(
                expect_from_html(html),
                json!([
                    [
                        "SwitchBlock",
                        "@switch (cond.kind) {@case (x()) {X case}@case ('hello') {Y case}@case (42) {Z case}@default {No case matched}}",
                        "@switch (cond.kind) {",
                        "}",
                    ],
                    ["SwitchBlockCaseGroup", "@case (x()) {X case}", "@case (x()) {"],
                    ["SwitchBlockCase", "@case (x()) {X case}", "@case (x()) {"],
                    ["Text", "X case"],
                    [
                        "SwitchBlockCaseGroup",
                        "@case ('hello') {Y case}",
                        "@case ('hello') {"
                    ],
                    [
                        "SwitchBlockCase",
                        "@case ('hello') {Y case}",
                        "@case ('hello') {"
                    ],
                    ["Text", "Y case"],
                    ["SwitchBlockCaseGroup", "@case (42) {Z case}", "@case (42) {"],
                    ["SwitchBlockCase", "@case (42) {Z case}", "@case (42) {"],
                    ["Text", "Z case"],
                    [
                        "SwitchBlockCaseGroup",
                        "@default {No case matched}",
                        "@default {"
                    ],
                    ["SwitchBlockCase", "@default {No case matched}", "@default {"],
                    ["Text", "No case matched"],
                ])
            );
        }

        #[test]
        fn is_correct_for_switch_blocks_with_consecutive_cases() {
            let html = concat!(
                "@switch (cond.kind) {",
                "@case (x()) @case ('hello') {X case}",
                "@default {No case matched}",
                "}",
            );

            assert_eq!(
                expect_from_html(html),
                json!([
                    [
                        "SwitchBlock",
                        "@switch (cond.kind) {@case (x()) @case ('hello') {X case}@default {No case matched}}",
                        "@switch (cond.kind) {",
                        "}",
                    ],
                    [
                        "SwitchBlockCaseGroup",
                        "@case (x()) @case ('hello') {X case}",
                        "@case (x()) @case ('hello') {",
                    ],
                    ["SwitchBlockCase", "@case (x()) ", "@case (x()) "],
                    [
                        "SwitchBlockCase",
                        "@case ('hello') {X case}",
                        "@case ('hello') {"
                    ],
                    ["Text", "X case"],
                    [
                        "SwitchBlockCaseGroup",
                        "@default {No case matched}",
                        "@default {"
                    ],
                    ["SwitchBlockCase", "@default {No case matched}", "@default {"],
                    ["Text", "No case matched"],
                ])
            );
        }

        #[test]
        fn is_correct_for_switch_blocks_with_exhaustive_checking() {
            let html = concat!(
                "@switch (cond.kind) {",
                "@case (x()) {X case}",
                "@default never;",
                "}"
            );

            assert_eq!(
                expect_from_html(html),
                json!([
                    [
                        "SwitchBlock",
                        "@switch (cond.kind) {@case (x()) {X case}@default never;}",
                        "@switch (cond.kind) {",
                        "}",
                    ],
                    [
                        "SwitchBlockCaseGroup",
                        "@case (x()) {X case}",
                        "@case (x()) {"
                    ],
                    ["SwitchBlockCase", "@case (x()) {X case}", "@case (x()) {"],
                    ["Text", "X case"],
                    [
                        "SwitchExhaustiveCheck",
                        "@default never;",
                        "@default never;"
                    ],
                ])
            );
        }
    }

    mod for_loop_blocks {
        use super::*;

        #[test]
        fn is_correct_for_loop_blocks() {
            let html = concat!(
                "@for (item of items.foo.bar; track item.id; let i = $index, _o_d_d_ = $odd) {<h1>{{ item }}</h1>}",
                "@empty {There were no items in the list.}",
            );

            assert_eq!(
                expect_from_html(html),
                json!([
                    [
                        "ForLoopBlock",
                        "@for (item of items.foo.bar; track item.id; let i = $index, _o_d_d_ = $odd) {<h1>{{ item }}</h1>}@empty {There were no items in the list.}",
                        "@for (item of items.foo.bar; track item.id; let i = $index, _o_d_d_ = $odd) {",
                        "}",
                    ],
                    ["Variable", "item", "item", "<empty>"],
                    ["Variable", "", "", "<empty>"],
                    ["Variable", "", "", "<empty>"],
                    ["Variable", "", "", "<empty>"],
                    ["Variable", "", "", "<empty>"],
                    ["Variable", "", "", "<empty>"],
                    ["Variable", "", "", "<empty>"],
                    ["Variable", "i = $index", "i", "$index"],
                    ["Variable", "_o_d_d_ = $odd", "_o_d_d_", "$odd"],
                    ["Element", "<h1>{{ item }}</h1>", "<h1>", "</h1>"],
                    ["BoundText", "{{ item }}"],
                    [
                        "ForLoopBlockEmpty",
                        "@empty {There were no items in the list.}",
                        "@empty {"
                    ],
                    ["Text", "There were no items in the list."],
                ])
            );
        }
    }

    mod if_blocks {
        use super::*;

        #[test]
        fn is_correct_for_if_blocks() {
            let html = concat!(
                "@if (cond.expr; as foo) {Main case was true!}",
                "@else if (other.expr) {Extra case was true!}",
                "@else {False case!}",
            );

            assert_eq!(
                expect_from_html(html),
                json!([
                    [
                        "IfBlock",
                        "@if (cond.expr; as foo) {Main case was true!}@else if (other.expr) {Extra case was true!}@else {False case!}",
                        "@if (cond.expr; as foo) {",
                        "}",
                    ],
                    [
                        "IfBlockBranch",
                        "@if (cond.expr; as foo) {Main case was true!}",
                        "@if (cond.expr; as foo) {",
                    ],
                    ["Variable", "foo", "foo", "<empty>"],
                    ["Text", "Main case was true!"],
                    [
                        "IfBlockBranch",
                        "@else if (other.expr) {Extra case was true!}",
                        "@else if (other.expr) {",
                    ],
                    ["Text", "Extra case was true!"],
                    ["IfBlockBranch", "@else {False case!}", "@else {"],
                    ["Text", "False case!"],
                ])
            );
        }
    }

    mod let_declaration {
        use super::*;

        #[test]
        fn is_correct_for_a_let_declaration() {
            assert_eq!(
                expect_from_html("@let foo = 123;"),
                json!([["LetDeclaration", "@let foo = 123;", "foo", "123"]])
            );
        }
    }

    mod component_tags {
        use super::*;

        #[test]
        fn is_correct_for_a_simple_component() {
            assert_eq!(
                expect_from_html_with("<MyComp></MyComp>", true),
                json!([["Component", "<MyComp></MyComp>", "<MyComp>", "</MyComp>"]])
            );
        }

        #[test]
        fn is_correct_for_a_self_closing_component() {
            assert_eq!(
                expect_from_html_with("<MyComp/>", true),
                json!([["Component", "<MyComp/>", "<MyComp/>", "<MyComp/>"]])
            );
        }

        #[test]
        fn is_correct_for_a_component_with_a_tag_name() {
            assert_eq!(
                expect_from_html_with("<MyComp:button></MyComp:button>", true),
                json!([[
                    "Component",
                    "<MyComp:button></MyComp:button>",
                    "<MyComp:button>",
                    "</MyComp:button>"
                ]])
            );
        }

        #[test]
        fn is_correct_for_a_component_with_attributes_and_directives() {
            assert_eq!(
                expect_from_html_with(
                    r#"<MyComp before="foo" @Dir middle @OtherDir([a]="a" (b)="b()") after="123">Hello</MyComp>"#,
                    true,
                ),
                json!([
                    [
                        "Component",
                        r#"<MyComp before="foo" @Dir middle @OtherDir([a]="a" (b)="b()") after="123">Hello</MyComp>"#,
                        r#"<MyComp before="foo" @Dir middle @OtherDir([a]="a" (b)="b()") after="123">"#,
                        "</MyComp>",
                    ],
                    ["TextAttribute", r#"before="foo""#, "before", "foo"],
                    ["TextAttribute", "middle", "middle", "<empty>"],
                    ["TextAttribute", r#"after="123""#, "after", "123"],
                    ["Directive", "@Dir", "@Dir", "<empty>"],
                    [
                        "Directive",
                        r#"@OtherDir([a]="a" (b)="b()")"#,
                        "@OtherDir(",
                        ")"
                    ],
                    ["BoundAttribute", r#"[a]="a""#, "a", "a"],
                    ["BoundEvent", r#"(b)="b()""#, "b", "b()"],
                    ["Text", "Hello"],
                ])
            );
        }

        #[test]
        fn is_correct_for_a_component_nested_inside_other_markup() {
            assert_eq!(
                expect_from_html_with(
                    "@if (expr) {<div>Hello: <MyComp><span><OtherComp/></span></MyComp></div>}",
                    true,
                ),
                json!([
                    [
                        "IfBlock",
                        "@if (expr) {<div>Hello: <MyComp><span><OtherComp/></span></MyComp></div>}",
                        "@if (expr) {",
                        "}",
                    ],
                    [
                        "IfBlockBranch",
                        "@if (expr) {<div>Hello: <MyComp><span><OtherComp/></span></MyComp></div>}",
                        "@if (expr) {",
                    ],
                    [
                        "Element",
                        "<div>Hello: <MyComp><span><OtherComp/></span></MyComp></div>",
                        "<div>",
                        "</div>",
                    ],
                    ["Text", "Hello: "],
                    [
                        "Component",
                        "<MyComp><span><OtherComp/></span></MyComp>",
                        "<MyComp>",
                        "</MyComp>"
                    ],
                    ["Element", "<span><OtherComp/></span>", "<span>", "</span>"],
                    ["Component", "<OtherComp/>", "<OtherComp/>", "<OtherComp/>"],
                ])
            );
        }
    }

    mod directives {
        use super::*;

        #[test]
        fn is_correct_for_a_directive_with_no_attributes() {
            assert_eq!(
                expect_from_html_with("<div @Dir></div>", true),
                json!([
                    ["Element", "<div @Dir></div>", "<div @Dir>", "</div>"],
                    ["Directive", "@Dir", "@Dir", "<empty>"],
                ])
            );
        }

        #[test]
        fn is_correct_for_a_directive_with_attributes() {
            assert_eq!(
                expect_from_html_with(r#"<div @Dir(a="1" [b]="two" (c)="c()")></div>"#, true),
                json!([
                    [
                        "Element",
                        r#"<div @Dir(a="1" [b]="two" (c)="c()")></div>"#,
                        r#"<div @Dir(a="1" [b]="two" (c)="c()")>"#,
                        "</div>",
                    ],
                    [
                        "Directive",
                        r#"@Dir(a="1" [b]="two" (c)="c()")"#,
                        "@Dir(",
                        ")"
                    ],
                    ["TextAttribute", r#"a="1""#, "a", "1"],
                    ["BoundAttribute", r#"[b]="two""#, "b", "two"],
                    ["BoundEvent", r#"(c)="c()""#, "c", "c()"],
                ])
            );
        }

        #[test]
        fn is_correct_for_directives_mixed_with_other_attributes() {
            assert_eq!(
                expect_from_html_with(
                    r#"<div before="foo" @Dir middle @OtherDir([a]="a" (b)="b()") after="123"></div>"#,
                    true,
                ),
                json!([
                    [
                        "Element",
                        r#"<div before="foo" @Dir middle @OtherDir([a]="a" (b)="b()") after="123"></div>"#,
                        r#"<div before="foo" @Dir middle @OtherDir([a]="a" (b)="b()") after="123">"#,
                        "</div>",
                    ],
                    ["TextAttribute", r#"before="foo""#, "before", "foo"],
                    ["TextAttribute", "middle", "middle", "<empty>"],
                    ["TextAttribute", r#"after="123""#, "after", "123"],
                    ["Directive", "@Dir", "@Dir", "<empty>"],
                    [
                        "Directive",
                        r#"@OtherDir([a]="a" (b)="b()")"#,
                        "@OtherDir(",
                        ")"
                    ],
                    ["BoundAttribute", r#"[a]="a""#, "a", "a"],
                    ["BoundEvent", r#"(b)="b()""#, "b", "b()"],
                ])
            );
        }
    }
}
