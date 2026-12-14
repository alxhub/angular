//! Port of `packages/compiler/test/render3/view/binding_spec.ts`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher, SelectorlessMatcher};
use ng_template_parser::expression_parser::ast as e;
use ng_template_parser::property_mapping::{ClassPropertyMapping, InputOrOutput, MappedValue};
use ng_template_parser::r3_ast as a;
use ng_template_parser::render3::view::t2_api::{BoundTarget, Target};
use ng_template_parser::render3::view::t2_api::{
    DirectiveMeta, ForeignComponentMeta, LegacyAnimationTriggerNames, MatchSource, TemplateEntity,
};
use ng_template_parser::render3::view::t2_binder::{
    DirectiveMatcher, R3BoundTarget, R3TargetBinder,
};
use ng_template_parser::render3::view::template::{
    parse_template, ParseTemplateOptions, ParsedTemplate,
};

static KEY_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// The `DirectiveMeta` objects upstream's `makeDirectiveMeta` creates.
#[derive(Debug, Clone)]
struct TestDirectiveMeta {
    name: String,
    ref_key: String,
    export_as: Option<Vec<String>>,
    inputs: ClassPropertyMapping,
    outputs: ClassPropertyMapping,
    is_component: bool,
    is_structural: bool,
    selector: Option<String>,
    match_source: MatchSource,
}

impl DirectiveMeta for TestDirectiveMeta {
    type Input = InputOrOutput;

    fn name(&self) -> &str {
        &self.name
    }
    fn ref_key(&self) -> &str {
        &self.ref_key
    }
    fn selector(&self) -> Option<&str> {
        self.selector.as_deref()
    }
    fn is_component(&self) -> bool {
        self.is_component
    }
    fn inputs(&self) -> &ClassPropertyMapping {
        &self.inputs
    }
    fn outputs(&self) -> &ClassPropertyMapping {
        &self.outputs
    }
    fn export_as(&self) -> Option<&[String]> {
        self.export_as.as_deref()
    }
    fn is_structural(&self) -> bool {
        self.is_structural
    }
    fn ng_content_selectors(&self) -> Option<&[String]> {
        None
    }
    fn preserve_whitespaces(&self) -> bool {
        false
    }
    fn animation_trigger_names(&self) -> Option<&LegacyAnimationTriggerNames> {
        None
    }
    fn match_source(&self) -> MatchSource {
        self.match_source
    }
    fn with_inputs_and_outputs(
        &self,
        inputs: ClassPropertyMapping,
        outputs: ClassPropertyMapping,
    ) -> Self {
        TestDirectiveMeta {
            inputs,
            outputs,
            ..self.clone()
        }
    }
}

/// The `config` of upstream's `makeDirectiveMeta`.
#[derive(Default)]
struct DirectiveConfig<'c> {
    name: &'c str,
    selector: Option<&'c str>,
    inputs: &'c [(&'c str, &'c str)],
    outputs: &'c [(&'c str, &'c str)],
    export_as: Option<&'c [&'c str]>,
    is_component: bool,
    is_structural: bool,
    match_source: Option<MatchSource>,
}

/// `ClassPropertyMapping.fromMappedObject` of a `Record<string, string>`.
fn mapping(entries: &[(&str, &str)]) -> ClassPropertyMapping {
    ClassPropertyMapping::from_mapped_object(entries.iter().map(|(class, binding)| {
        (
            class.to_string(),
            MappedValue::BindingPropertyName(binding.to_string()),
        )
    }))
}

fn make_directive_meta(config: DirectiveConfig<'_>) -> TestDirectiveMeta {
    TestDirectiveMeta {
        name: config.name.to_string(),
        ref_key: format!(
            "{}#{}",
            config.name,
            KEY_COUNTER.fetch_add(1, Ordering::Relaxed)
        ),
        export_as: config
            .export_as
            .map(|e| e.iter().map(|s| s.to_string()).collect()),
        inputs: mapping(config.inputs),
        outputs: mapping(config.outputs),
        is_component: config.is_component,
        is_structural: config.is_structural,
        selector: config.selector.map(str::to_string),
        match_source: config.match_source.unwrap_or(MatchSource::Selector),
    }
}

fn parse_selector(selector: &str) -> Vec<CssSelector> {
    CssSelector::parse(selector).unwrap_or_else(|e| panic!("{e}"))
}

/// The directives upstream's `makeSelectorMatcher` registers, with the selectors they are
/// registered under. They are owned by the test, and `make_selector_matcher` borrows them.
fn make_selector_directives() -> Vec<(String, TestDirectiveMeta)> {
    let mut directives = vec![
        (
            "[ngFor][ngForOf]".to_string(),
            make_directive_meta(DirectiveConfig {
                name: "NgFor",
                inputs: &[("ngForOf", "ngForOf")],
                selector: Some("[ngFor][ngForOf]"),
                is_structural: true,
                ..Default::default()
            }),
        ),
        (
            "[dir]".to_string(),
            make_directive_meta(DirectiveConfig {
                name: "Dir",
                export_as: Some(&["dir"]),
                selector: Some("[dir]"),
                ..Default::default()
            }),
        ),
        (
            "[hasOutput]".to_string(),
            make_directive_meta(DirectiveConfig {
                name: "HasOutput",
                outputs: &[("outputBinding", "outputBinding")],
                selector: Some("[hasOutput]"),
                ..Default::default()
            }),
        ),
        (
            "[hasInput]".to_string(),
            make_directive_meta(DirectiveConfig {
                name: "HasInput",
                inputs: &[("inputBinding", "inputBinding")],
                selector: Some("[hasInput]"),
                ..Default::default()
            }),
        ),
        (
            "[sameSelectorAsInput]".to_string(),
            make_directive_meta(DirectiveConfig {
                name: "SameSelectorAsInput",
                inputs: &[("sameSelectorAsInput", "sameSelectorAsInput")],
                selector: Some("[sameSelectorAsInput]"),
                ..Default::default()
            }),
        ),
        (
            "comp".to_string(),
            make_directive_meta(DirectiveConfig {
                name: "Comp",
                is_component: true,
                selector: Some("comp"),
                ..Default::default()
            }),
        ),
    ];

    let simple_directives = ["a", "b", "c", "d", "e", "f"];
    let defer_block_directives = ["loading", "error", "placeholder"];
    for dir in simple_directives
        .iter()
        .chain(defer_block_directives.iter())
    {
        let name = format!("{}{}", dir[..1].to_uppercase(), dir[1..].to_lowercase());
        let selector = format!("[{dir}]");
        let meta = make_directive_meta(DirectiveConfig {
            name: &format!("Dir{name}"),
            is_structural: true,
            selector: Some(&selector),
            ..Default::default()
        });
        directives.push((selector.clone(), meta));
    }

    directives
}

/// Upstream `makeSelectorMatcher`, over the directives of `make_selector_directives`.
fn make_selector_matcher(
    directives: &[(String, TestDirectiveMeta)],
) -> SelectorMatcher<Vec<&TestDirectiveMeta>> {
    let mut matcher = SelectorMatcher::new();
    for (selector, directive) in directives {
        matcher.add_selectables(&parse_selector(selector), vec![directive]);
    }
    matcher
}

/// `new R3TargetBinder(matcher)` for a `SelectorMatcher`.
fn selector_binder<'a>(
    matcher: SelectorMatcher<Vec<&'a TestDirectiveMeta>>,
) -> R3TargetBinder<'a, TestDirectiveMeta> {
    R3TargetBinder::new(Some(DirectiveMatcher::SelectorMatcher(matcher)), None)
}

/// `binder.bind({template: template.nodes})`.
fn bind_template<'a>(
    binder: &'a R3TargetBinder<'a, TestDirectiveMeta>,
    template: &'a ParsedTemplate,
) -> R3BoundTarget<'a, TestDirectiveMeta> {
    binder.bind(Target {
        template: Some(&template.nodes),
        host: None,
    })
}

/// `parseTemplate(template, '')` and `parseTemplate(template, '', {})`.
fn parse(template: &str) -> ParsedTemplate {
    parse_template(template, "", &ParseTemplateOptions::default())
}

fn names(directives: &[&TestDirectiveMeta]) -> Vec<String> {
    directives.iter().map(|dir| dir.name.clone()).collect()
}

/// The entities of a scope in declaration order (upstream's `Set` keeps insertion order, which
/// is the order of the declarations in the source).
fn entity_names(entities: std::collections::HashSet<TemplateEntity<'_>>) -> Vec<&str> {
    let mut entities: Vec<TemplateEntity<'_>> = entities.into_iter().collect();
    entities.sort_by_key(|entity| entity.source_span_start());
    entities.into_iter().map(|entity| entity.name()).collect()
}

fn element(node: &a::Node) -> &a::Element {
    match node {
        a::Node::Element(el) => el,
        other => panic!("expected an Element, got {other:?}"),
    }
}

fn template_node(node: &a::Node) -> &a::Template {
    match node {
        a::Node::Template(tmpl) => tmpl,
        other => panic!("expected a Template, got {other:?}"),
    }
}

fn component(node: &a::Node) -> &a::Component {
    match node {
        a::Node::Component(c) => c,
        other => panic!("expected a Component, got {other:?}"),
    }
}

fn if_block(node: &a::Node) -> &a::IfBlock {
    match node {
        a::Node::IfBlock(block) => block,
        other => panic!("expected an IfBlock, got {other:?}"),
    }
}

fn deferred_block(node: &a::Node) -> &a::DeferredBlock {
    match node {
        a::Node::DeferredBlock(block) => block,
        other => panic!("expected a DeferredBlock, got {other:?}"),
    }
}

fn let_declaration(node: &a::Node) -> &a::LetDeclaration {
    match node {
        a::Node::LetDeclaration(decl) => decl,
        other => panic!("expected a LetDeclaration, got {other:?}"),
    }
}

/// `((node as a.BoundText).value.ast as e.Interpolation).expressions[0]`.
fn first_interpolated_expression(node: &a::Node) -> &ng_template_parser::expression_parser::AST {
    use ng_template_parser::expression_parser::AST;
    let a::Node::BoundText(text) = node else {
        panic!("expected a BoundText, got {node:?}");
    };
    let AST::Interpolation(interpolation) = &text.value.ast else {
        panic!("expected an Interpolation, got {:?}", text.value.ast);
    };
    &interpolation.expressions[0]
}

/// `expect(blocks).toEqual(expected)` for lists of the template's `@defer` blocks, compared by
/// identity.
fn assert_same_blocks(blocks: &[&a::DeferredBlock], expected: &[&a::DeferredBlock]) {
    assert_eq!(blocks.len(), expected.len(), "{blocks:?} != {expected:?}");
    for (block, expected) in blocks.iter().zip(expected) {
        assert!(std::ptr::eq(*block, *expected));
    }
}

mod find_matching_directives_and_pipes {
    use ng_template_parser::render3::view::t2_binder::{
        find_matching_directives_and_pipes, MatchingBuckets, MatchingDirectivesAndPipes,
    };

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn should_match_directives_and_detect_pipes_in_eager_and_deferrable_parts_of_a_template() {
        let template = r#"
      <div [title]="abc | uppercase"></div>
      @defer {
        <my-defer-cmp [label]="abc | lowercase" />
      } @placeholder {}
    "#;
        let directive_selectors = ["[title]", "my-defer-cmp", "not-matching"];
        let result = find_matching_directives_and_pipes(template, &directive_selectors);
        assert_eq!(
            result,
            MatchingDirectivesAndPipes {
                directives: MatchingBuckets {
                    regular: strings(&["[title]"]),
                    defer_candidates: strings(&["my-defer-cmp"]),
                },
                pipes: MatchingBuckets {
                    regular: strings(&["uppercase"]),
                    defer_candidates: strings(&["lowercase"]),
                },
            }
        );
    }

    #[test]
    fn should_return_empty_directive_list_if_no_selectors_are_provided() {
        let template = r#"
        <div [title]="abc | uppercase"></div>
        @defer {
          <my-defer-cmp [label]="abc | lowercase" />
        } @placeholder {}
      "#;
        let directive_selectors: [&str; 0] = [];
        let result = find_matching_directives_and_pipes(template, &directive_selectors);
        assert_eq!(
            result,
            MatchingDirectivesAndPipes {
                directives: MatchingBuckets {
                    regular: vec![],
                    defer_candidates: vec![],
                },
                // Expect pipes to be present still.
                pipes: MatchingBuckets {
                    regular: strings(&["uppercase"]),
                    defer_candidates: strings(&["lowercase"]),
                },
            }
        );
    }

    #[test]
    fn should_return_a_directive_and_a_pipe_only_once_either_as_a_regular_or_deferrable() {
        let template = r#"
        <my-defer-cmp [label]="abc | lowercase" [title]="abc | uppercase" />
        @defer {
          <my-defer-cmp [label]="abc | lowercase" [title]="abc | uppercase" />
        } @placeholder {}
      "#;
        let directive_selectors = ["[title]", "my-defer-cmp", "not-matching"];
        let result = find_matching_directives_and_pipes(template, &directive_selectors);
        assert_eq!(
            result,
            MatchingDirectivesAndPipes {
                directives: MatchingBuckets {
                    regular: strings(&["my-defer-cmp", "[title]"]),
                    // All directives/components are used eagerly.
                    defer_candidates: vec![],
                },
                pipes: MatchingBuckets {
                    regular: strings(&["lowercase", "uppercase"]),
                    // All pipes are used eagerly.
                    defer_candidates: vec![],
                },
            }
        );
    }

    #[test]
    fn should_handle_directives_on_elements_with_local_refs() {
        let template = r#"
        <input [(ngModel)]="name" #ctrl="ngModel" required />
        @defer {
          <my-defer-cmp [label]="abc | lowercase" [title]="abc | uppercase" />
          <input [(ngModel)]="name" #ctrl="ngModel" required />
        } @placeholder {}
      "#;
        let directive_selectors = [
            "[ngModel]:not([formControlName]):not([formControl])",
            "[title]",
            "my-defer-cmp",
            "not-matching",
        ];
        let result = find_matching_directives_and_pipes(template, &directive_selectors);
        assert_eq!(
            result,
            MatchingDirectivesAndPipes {
                directives: MatchingBuckets {
                    // `ngModel` is used both eagerly and in a defer block, thus it's located
                    // in the "regular" (eager) bucket.
                    regular: strings(&["[ngModel]:not([formControlName]):not([formControl])"]),
                    defer_candidates: strings(&["my-defer-cmp", "[title]"]),
                },
                pipes: MatchingBuckets {
                    regular: vec![],
                    defer_candidates: strings(&["lowercase", "uppercase"]),
                },
            }
        );
    }
}

mod t2_binding {
    use super::*;
    use crate::view_util::find_expression;
    use ng_template_parser::expression_parser::AST;
    use ng_template_parser::render3::view::t2_api::{
        AstKey, BindingConsumer, DirectiveOwner, ReferenceTarget, ScopedNode,
    };

    #[test]
    fn should_bind_a_simple_template() {
        let template = parse(r#"<div *ngFor="let item of items">{{item.name}}</div>"#);
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);

        let Some(AST::Interpolation(interpolation)) =
            find_expression(&template.nodes, "{{item.name}}")
        else {
            panic!("expected an Interpolation");
        };
        let AST::PropertyRead(item_binding) = &interpolation.expressions[0] else {
            panic!("expected a PropertyRead");
        };
        let item = &*item_binding.receiver;
        let item_target = res.get_expression_target(AstKey::of(item));
        let Some(TemplateEntity::Variable(item_target)) = item_target else {
            panic!("Expected item to point to a Variable");
        };
        assert_eq!(item_target.value, "$implicit");
        let item_template =
            res.get_definition_node_of_symbol(TemplateEntity::Variable(item_target));
        assert!(item_template.is_some());
        assert_eq!(res.get_nesting_level(item_template.unwrap()), 1);
    }

    #[test]
    fn should_match_directives_when_binding_a_simple_template() {
        let template = parse(r#"<div *ngFor="let item of items">{{item.name}}</div>"#);
        let dirs = make_selector_directives();
        let binder = selector_binder(make_selector_matcher(&dirs));
        let res = bind_template(&binder, &template);
        let tmpl = template_node(&template.nodes[0]);
        let directives = res
            .get_directives_of_node(DirectiveOwner::Template(tmpl))
            .expect("directives");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].name, "NgFor");
    }

    #[test]
    fn should_match_directives_on_namespaced_elements() {
        let template = parse("<svg><text dir>SVG</text></svg>");
        let dir = make_directive_meta(DirectiveConfig {
            name: "Dir",
            selector: Some("text[dir]"),
            ..Default::default()
        });
        let mut matcher = SelectorMatcher::new();
        matcher.add_selectables(&parse_selector("text[dir]"), vec![&dir]);
        let binder = selector_binder(matcher);
        let res = bind_template(&binder, &template);
        let svg_node = element(&template.nodes[0]);
        let text_node = element(&svg_node.children[0]);
        let directives = res
            .get_directives_of_node(DirectiveOwner::Element(text_node))
            .expect("directives");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].name, "Dir");
    }

    #[test]
    fn should_match_directives_on_ng_template_nested_in_namespaced_elements() {
        let template = parse(r#"<svg><ng-template [hasInput]="true"></ng-template></svg>"#);
        let dirs = make_selector_directives();
        let binder = selector_binder(make_selector_matcher(&dirs));
        let res = bind_template(&binder, &template);
        let svg_node = element(&template.nodes[0]);
        let tmpl_node = template_node(&svg_node.children[0]);
        let directives = res
            .get_directives_of_node(DirectiveOwner::Template(tmpl_node))
            .expect("directives");
        assert_eq!(directives.len(), 1);
        assert_eq!(directives[0].name, "HasInput");
    }

    #[test]
    fn should_not_match_directives_intended_for_an_element_on_a_microsyntax_template() {
        let template = parse(r#"<div *ngFor="let item of items" dir></div>"#);
        let dirs = make_selector_directives();
        let binder = selector_binder(make_selector_matcher(&dirs));
        let res = bind_template(&binder, &template);
        let tmpl = template_node(&template.nodes[0]);
        let tmpl_directives = res
            .get_directives_of_node(DirectiveOwner::Template(tmpl))
            .expect("directives");
        assert_eq!(tmpl_directives.len(), 1);
        assert_eq!(tmpl_directives[0].name, "NgFor");
        let el_directives = res
            .get_directives_of_node(DirectiveOwner::Element(element(&tmpl.children[0])))
            .expect("directives");
        assert_eq!(el_directives.len(), 1);
        assert_eq!(el_directives[0].name, "Dir");
    }

    #[test]
    fn should_get_let_declarations_when_resolving_entities_at_the_root() {
        let template = parse(
            r#"
        @let one = 1;
        @let two = 2;
        @let sum = one + two;
      "#,
        );
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let entities = res.get_entities_in_scope(None);

        assert_eq!(entity_names(entities), vec!["one", "two", "sum"]);
    }

    #[test]
    fn should_scope_let_declarations_to_their_current_view() {
        let template = parse(
            r#"
        @let one = 1;

        @if (true) {
          @let two = 2;
        }

        @if (true) {
          @let three = 3;
        }
      "#,
        );
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let root_entities = res.get_entities_in_scope(None);
        let first_branch_entities = res.get_entities_in_scope(Some(ScopedNode::IfBlockBranch(
            &if_block(&template.nodes[1]).branches[0],
        )));
        let second_branch_entities = res.get_entities_in_scope(Some(ScopedNode::IfBlockBranch(
            &if_block(&template.nodes[2]).branches[0],
        )));

        assert_eq!(entity_names(root_entities), vec!["one"]);
        assert_eq!(entity_names(first_branch_entities), vec!["one", "two"]);
        assert_eq!(entity_names(second_branch_entities), vec!["one", "three"]);
    }

    #[test]
    fn should_resolve_expressions_to_an_let_declaration() {
        let template = parse(
            r#"
        @let value = 1;
        {{value}}
      "#,
        );
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let property_read = first_interpolated_expression(&template.nodes[1]);
        let target = res.get_expression_target(AstKey::of(property_read));

        let Some(TemplateEntity::LetDeclaration(target)) = target else {
            panic!("expected a LetDeclaration, got {target:?}");
        };
        assert_eq!(target.name, "value");
    }

    #[test]
    fn should_not_resolve_a_this_access_to_a_template_reference() {
        let template = parse(
            r#"
        <input #value>
        {{this.value}}
      "#,
        );
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let property_read = first_interpolated_expression(&template.nodes[1]);
        let target = res.get_expression_target(AstKey::of(property_read));

        assert_eq!(target, None);
    }

    #[test]
    fn should_not_resolve_a_this_access_to_a_template_variable() {
        let template = parse("<ng-template let-value>{{this.value}}</ng-template>");
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let template_node = template_node(&template.nodes[0]);
        let property_read = first_interpolated_expression(&template_node.children[0]);
        let target = res.get_expression_target(AstKey::of(property_read));

        assert_eq!(target, None);
    }

    #[test]
    fn should_not_resolve_a_this_access_to_a_let_declaration() {
        let template = parse(
            r#"
        @let value = 1;
        {{this.value}}
      "#,
        );
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let property_read = first_interpolated_expression(&template.nodes[1]);
        let target = res.get_expression_target(AstKey::of(property_read));

        assert_eq!(target, None);
    }

    #[test]
    fn should_resolve_reads_of_arrow_function_parameters_to_the_parameter() {
        let template = parse(
            r#"
        @let value = 1;
        @let other = 2;
        {{fn((value) => value + other)}}
        {{value}}
      "#,
        );
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let a::Node::BoundText(bound_text) = &template.nodes[2] else {
            panic!("expected BoundText");
        };
        let e::AST::Interpolation(interp) = &bound_text.value.ast else {
            panic!("expected Interpolation");
        };
        let e::AST::Call(call) = &interp.expressions[0] else {
            panic!("expected Call");
        };
        let outside_read = &interp.expressions[1];
        let e::AST::ArrowFunction(arrow_fn) = &call.args[0] else {
            panic!("expected ArrowFunction");
        };
        let param = &arrow_fn.parameters[0];
        let e::AST::Binary(body) = &*arrow_fn.body else {
            panic!("expected Binary");
        };

        assert_eq!(
            res.get_expression_target(AstKey::of(&body.left)),
            Some(TemplateEntity::ArrowFunctionIdentifierParameter(param))
        );
        assert_eq!(
            res.get_definition_node_of_symbol(TemplateEntity::ArrowFunctionIdentifierParameter(
                param
            )),
            Some(ScopedNode::ArrowFunction(arrow_fn))
        );
        assert!(matches!(
            res.get_expression_target(AstKey::of(&body.right)),
            Some(TemplateEntity::LetDeclaration(_))
        ));
        assert!(matches!(
            res.get_expression_target(AstKey::of(outside_read)),
            Some(TemplateEntity::LetDeclaration(_))
        ));

        let entities = res.get_entities_in_scope(Some(ScopedNode::ArrowFunction(arrow_fn)));
        assert!(entities.contains(&TemplateEntity::ArrowFunctionIdentifierParameter(param)));
        let mut names: Vec<&str> = entities.iter().map(|entity| entity.name()).collect();
        names.sort();
        assert_eq!(names, vec!["other", "value"]);
    }

    #[test]
    fn should_resolve_the_definition_node_of_let_declarations() {
        let template = parse(
            r#"
        @if (true) {
          @let one = 1;
        }

        @if (true) {
          @let two = 2;
        }
      "#,
        );
        let binder = selector_binder(SelectorMatcher::new());
        let res = bind_template(&binder, &template);
        let first_branch = &if_block(&template.nodes[0]).branches[0];
        let first_let = let_declaration(&first_branch.children[0]);
        let second_branch = &if_block(&template.nodes[1]).branches[0];
        let second_let = let_declaration(&second_branch.children[0]);

        assert_eq!(
            res.get_definition_node_of_symbol(TemplateEntity::LetDeclaration(first_let)),
            Some(ScopedNode::IfBlockBranch(first_branch))
        );
        assert_eq!(
            res.get_definition_node_of_symbol(TemplateEntity::LetDeclaration(second_let)),
            Some(ScopedNode::IfBlockBranch(second_branch))
        );
    }

    #[test]
    fn should_resolve_an_element_reference_without_a_directive_matcher() {
        let template = parse("<div #foo></div>");
        let binder: R3TargetBinder<'_, TestDirectiveMeta> = R3TargetBinder::new(None, None);
        let res = bind_template(&binder, &template);
        let node = element(&template.nodes[0]);
        let reference = &node.references[0];
        let result = res.get_reference_target(reference);
        let Some(ReferenceTarget::Element(result)) = result else {
            panic!("expected an Element, got {result:?}");
        };
        assert_eq!(result.name, "div");
    }

    mod matching_inputs_to_consuming_directives {
        use super::*;
        use ng_template_parser::render3::view::t2_api::BindingNode;

        #[test]
        fn should_work_for_bound_attributes() {
            let template = parse(r#"<div hasInput [inputBinding]="myValue"></div>"#);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            let el = element(&template.nodes[0]);
            let attr = &el.inputs[0];
            let consumer = res.get_consumer_of_binding(BindingNode::BoundAttribute(attr));
            let Some(BindingConsumer::Directive(consumer)) = consumer else {
                panic!("expected a directive, got {consumer:?}");
            };
            assert_eq!(consumer.name, "HasInput");
        }

        #[test]
        fn should_work_for_text_attributes_on_elements() {
            let template = parse(r#"<div hasInput inputBinding="text"></div>"#);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            let el = element(&template.nodes[0]);
            let attr = &el.attributes[1];
            let consumer = res.get_consumer_of_binding(BindingNode::TextAttribute(attr));
            let Some(BindingConsumer::Directive(consumer)) = consumer else {
                panic!("expected a directive, got {consumer:?}");
            };
            assert_eq!(consumer.name, "HasInput");
        }

        #[test]
        fn should_work_for_text_attributes_on_templates() {
            let template = parse(r#"<ng-template hasInput inputBinding="text"></ng-template>"#);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            let el = template_node(&template.nodes[0]);
            let attr = &el.attributes[1];
            let consumer = res.get_consumer_of_binding(BindingNode::TextAttribute(attr));
            let Some(BindingConsumer::Directive(consumer)) = consumer else {
                panic!("expected a directive, got {consumer:?}");
            };
            assert_eq!(consumer.name, "HasInput");
        }

        #[test]
        fn should_not_match_directives_on_attribute_bindings_with_the_same_name_as_an_input() {
            let template = parse(r#"<ng-template [attr.sameSelectorAsInput]="123"></ng-template>"#);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            let el = template_node(&template.nodes[0]);
            let input = &el.inputs[0];
            let consumer = res.get_consumer_of_binding(BindingNode::BoundAttribute(input));
            assert_eq!(consumer, Some(BindingConsumer::Template(el)));
        }

        #[test]
        fn should_bind_to_the_encompassing_node_when_no_directive_input_is_matched() {
            let template = parse("<span dir></span>");
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            let el = element(&template.nodes[0]);
            let attr = &el.attributes[0];
            let consumer = res.get_consumer_of_binding(BindingNode::TextAttribute(attr));
            assert_eq!(consumer, Some(BindingConsumer::Element(el)));
        }
    }

    mod matching_outputs_to_consuming_directives {
        use super::*;
        use ng_template_parser::render3::view::t2_api::BindingNode;

        #[test]
        fn should_work_for_bound_events() {
            let template = parse(r#"<div hasOutput (outputBinding)="myHandler($event)"></div>"#);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            let el = element(&template.nodes[0]);
            let attr = &el.outputs[0];
            let consumer = res.get_consumer_of_binding(BindingNode::BoundEvent(attr));
            let Some(BindingConsumer::Directive(consumer)) = consumer else {
                panic!("expected a directive, got {consumer:?}");
            };
            assert_eq!(consumer.name, "HasOutput");
        }

        #[test]
        fn should_bind_to_the_encompassing_node_when_no_directive_output_is_matched() {
            let template = parse(r#"<span dir (fakeOutput)="myHandler($event)"></span>"#);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            let el = element(&template.nodes[0]);
            let attr = &el.outputs[0];
            let consumer = res.get_consumer_of_binding(BindingNode::BoundEvent(attr));
            assert_eq!(consumer, Some(BindingConsumer::Element(el)));
        }
    }

    mod extracting_defer_blocks_info {
        use super::*;
        use ng_template_parser::expression_parser::{AstVisitor, BindingPipe};
        use ng_template_parser::r3_ast::{DeferredTriggerKind, Visitor};

        /// `binder.bind(...)` and `block.triggers.viewport!` of the template's first `@defer`
        /// block, resolved with `getDeferredTriggerTarget`.
        fn viewport_trigger_target_name(template: &str) -> Option<String> {
            let template = parse(template);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);
            let block = bound.get_defer_blocks()[0];
            let trigger = block
                .triggers
                .get(DeferredTriggerKind::Viewport)
                .expect("viewport trigger");
            bound
                .get_deferred_trigger_target(block, trigger)
                .map(|el| el.name.clone())
        }

        #[test]
        fn should_extract_top_level_defer_blocks() {
            let template = parse(
                r#"
            @defer {<cmp-a />}
            @defer {<cmp-b />}
            <cmp-c />
          "#,
            );
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);
            let defer_blocks = bound.get_defer_blocks();
            assert_eq!(defer_blocks.len(), 2);
        }

        #[test]
        fn should_extract_nested_defer_blocks_and_associated_pipes() {
            let template = parse(
                r#"
            @defer {
              {{ name | pipeA }}
              @defer {
                {{ name | pipeB }}
              }
            } @loading {
              @defer {
                {{ name | pipeC }}
              }
              {{ name | loading }}
            } @placeholder {
              @defer {
                {{ name | pipeD }}
              }
              {{ name | placeholder }}
            } @error {
              @defer {
                {{ name | pipeE }}
              }
              {{ name | error }}
            }
            {{ name | pipeF }}
          "#,
            );
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);
            let defer_blocks = bound.get_defer_blocks();

            assert_eq!(defer_blocks.len(), 5);

            // Record all pipes used within :placeholder, :loading and :error sub-blocks,
            // also record pipes used outside of any defer blocks.
            assert_eq!(
                bound.get_eagerly_used_pipes(),
                vec!["placeholder", "loading", "error", "pipeF"]
            );

            // Record *all* pipes from the template, including the ones from defer blocks.
            assert_eq!(
                bound.get_used_pipes(),
                vec![
                    "pipeA",
                    "pipeB",
                    "pipeD",
                    "placeholder",
                    "pipeC",
                    "loading",
                    "pipeE",
                    "error",
                    "pipeF",
                ]
            );
        }

        #[test]
        fn should_identify_pipes_used_after_a_nested_defer_block_as_being_lazy() {
            let template = parse(
                r#"
          @defer {
            {{ name | pipeA }}
            @defer {
              {{ name | pipeB }}
            }
            {{ name | pipeC }}
          }
          "#,
            );
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);

            assert_eq!(bound.get_used_pipes(), vec!["pipeA", "pipeB", "pipeC"]);
            assert_eq!(bound.get_eagerly_used_pipes(), Vec::<String>::new());
        }

        #[test]
        fn should_extract_nested_defer_blocks_and_associated_directives() {
            let template = parse(
                r#"
            @defer {
              <img *a />
              @defer {
                <img *b />
              }
            } @loading {
              @defer {
                <img *c />
              }
              <img *loading />
            } @placeholder {
              @defer {
                <img *d />
              }
              <img *placeholder />
            } @error {
              @defer {
                <img *e />
              }
              <img *error />
            }
            <img *f />
          "#,
            );
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);
            let defer_blocks = bound.get_defer_blocks();

            assert_eq!(defer_blocks.len(), 5);

            // Record all directives used within placeholder, loading and error sub-blocks,
            // also record directives used outside of any defer blocks.
            let eager_dirs = bound.get_eagerly_used_directives();
            assert_eq!(eager_dirs.len(), 4);
            assert_eq!(
                names(&eager_dirs),
                vec!["DirPlaceholder", "DirLoading", "DirError", "DirF"]
            );

            // Record *all* directives from the template, including the ones from defer blocks.
            let all_dirs = bound.get_used_directives();
            assert_eq!(all_dirs.len(), 9);
            assert_eq!(
                names(&all_dirs),
                vec![
                    "DirA",
                    "DirB",
                    "DirD",
                    "DirPlaceholder",
                    "DirC",
                    "DirLoading",
                    "DirE",
                    "DirError",
                    "DirF",
                ]
            );
        }

        #[test]
        fn should_identify_directives_used_after_a_nested_defer_block_as_being_lazy() {
            let template = parse(
                r#"
          @defer {
            <img *a />
            @defer {<img *b />}
            <img *c />
          }
          "#,
            );
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);
            let all_dirs = names(&bound.get_used_directives());
            let eager_dirs = names(&bound.get_eagerly_used_directives());

            assert_eq!(all_dirs, vec!["DirA", "DirB", "DirC"]);
            assert_eq!(eager_dirs, Vec::<String>::new());
        }

        #[test]
        fn should_track_enclosing_defer_blocks_for_pipes() {
            let template = parse(
                r#"
          {{ 'outside' | pipeA }}
          @defer (name blockA) {
            {{ 'in A' | pipeB }}
            @defer (name blockB) {
              {{ 'in B' | pipeC }}
            }
          }
        "#,
            );
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);
            let defer_blocks = bound.get_defer_blocks();
            assert_eq!(defer_blocks.len(), 2);

            #[derive(Default)]
            struct PipeCollector {
                pipes: Vec<(String, AstKey)>,
            }
            impl AstVisitor for PipeCollector {
                fn visit_pipe(&mut self, ast: &BindingPipe) {
                    self.pipes.push((ast.name.clone(), AstKey::of_node(ast)));
                    self.visit(&ast.exp);
                    self.visit_all(&ast.args);
                }
            }
            struct TemplateVisitor {
                ast_visitor: PipeCollector,
            }
            impl Visitor for TemplateVisitor {
                fn visit_bound_text(&mut self, text: &a::BoundText) {
                    self.ast_visitor.visit(&text.value.ast);
                }
            }
            let mut template_visitor = TemplateVisitor {
                ast_visitor: PipeCollector::default(),
            };
            template_visitor.visit_all(&template.nodes);
            let pipes = template_visitor.ast_visitor.pipes;
            let pipe = |name: &str| {
                pipes
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, key)| *key)
                    .expect("pipe")
            };

            let pipe_a = pipe("pipeA");
            let pipe_b = pipe("pipeB");
            let pipe_c = pipe("pipeC");

            assert_same_blocks(&bound.get_defer_blocks_of_pipe(pipe_a), &[]);
            assert_same_blocks(&bound.get_defer_blocks_of_pipe(pipe_b), &[defer_blocks[0]]);
            assert_same_blocks(
                &bound.get_defer_blocks_of_pipe(pipe_c),
                &[defer_blocks[0], defer_blocks[1]],
            );
        }

        #[test]
        fn should_track_enclosing_defer_blocks_for_element_and_template_nodes() {
            let template = parse(
                r#"
          <div id="outside"></div>
          @defer (name blockA) {
            <div id="insideA"></div>
            <div *a id="templateInsideA"></div>
            @defer (name blockB) {
              <div id="insideB"></div>
            }
          }
        "#,
            );
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let bound = bind_template(&binder, &template);
            let defer_blocks = bound.get_defer_blocks();
            assert_eq!(defer_blocks.len(), 2);

            let div_outside = element(&template.nodes[0]);
            let block_a = deferred_block(&template.nodes[1]);
            let div_inside_a = element(&block_a.children[0]);
            let template_inside_a = template_node(&block_a.children[1]);
            let block_b = deferred_block(&block_a.children[2]);
            let div_inside_b = element(&block_b.children[0]);

            assert_same_blocks(
                &bound.get_defer_blocks_of_node(DirectiveOwner::Element(div_outside)),
                &[],
            );
            assert_same_blocks(
                &bound.get_defer_blocks_of_node(DirectiveOwner::Element(div_inside_a)),
                &[defer_blocks[0]],
            );
            assert_same_blocks(
                &bound.get_defer_blocks_of_node(DirectiveOwner::Template(template_inside_a)),
                &[defer_blocks[0]],
            );
            assert_same_blocks(
                &bound.get_defer_blocks_of_node(DirectiveOwner::Element(div_inside_b)),
                &[defer_blocks[0], defer_blocks[1]],
            );
        }

        #[test]
        fn should_identify_a_trigger_element_that_is_a_parent_of_the_deferred_block() {
            let trigger_el = viewport_trigger_target_name(
                r#"
          <div #trigger>
            @defer (on viewport(trigger)) {}
          </div>
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("div"));
        }

        #[test]
        fn should_identify_a_trigger_element_outside_of_the_deferred_block() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            <div>
              @defer (on viewport(trigger)) {}
            </div>

            <div>
              <div>
                <button #trigger></button>
              </div>
            </div>
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("button"));
        }

        #[test]
        fn should_identify_a_trigger_element_in_a_parent_embedded_view() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            <div *ngFor="let item of items">
              <button #trigger></button>

              <div *ngFor="let child of item.children">
                <div *ngFor="let grandchild of child.children">
                  @defer (on viewport(trigger)) {}
                </div>
              </div>
            </div>
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("button"));
        }

        #[test]
        fn should_identify_a_trigger_element_inside_the_placeholder() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            @defer (on viewport(trigger)) {
              main
            } @placeholder {
              <button #trigger></button>
            }
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("button"));
        }

        #[test]
        fn should_not_identify_a_trigger_inside_the_main_content_block() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            @defer (on viewport(trigger)) {<button #trigger></button>}
          "#,
            );
            assert_eq!(trigger_el, None);
        }

        #[test]
        fn should_identify_a_trigger_element_on_a_component() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            @defer (on viewport(trigger)) {}

            <comp #trigger/>
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("comp"));
        }

        #[test]
        fn should_identify_a_trigger_element_on_a_directive() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            @defer (on viewport(trigger)) {}

            <button dir #trigger="dir"></button>
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("button"));
        }

        #[test]
        fn should_identify_an_implicit_trigger_inside_the_placeholder_block() {
            let trigger_el = viewport_trigger_target_name(
                r#"
          <div #trigger>
            @defer (on viewport) {} @placeholder {<button></button>}
          </div>
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("button"));
        }

        #[test]
        fn should_identify_an_implicit_trigger_inside_the_placeholder_block_with_comments() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            @defer (on viewport) {
              main
            } @placeholder {
              <!-- before -->
              <button #trigger></button>
              <!-- after -->
            }
          "#,
            );
            assert_eq!(trigger_el.as_deref(), Some("button"));
        }

        #[test]
        fn should_not_identify_an_implicit_trigger_if_the_placeholder_has_multiple_root_nodes() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            <div #trigger>
              @defer (on viewport) {} @placeholder {<button></button><div></div>}
            </div>
            "#,
            );
            assert_eq!(trigger_el, None);
        }

        #[test]
        fn should_not_identify_an_implicit_trigger_if_there_is_no_placeholder() {
            let trigger_el = viewport_trigger_target_name(
                r#"
          <div #trigger>
            @defer (on viewport) {}
            <button></button>
          </div>
          "#,
            );
            assert_eq!(trigger_el, None);
        }

        #[test]
        fn should_not_identify_an_implicit_trigger_if_the_placeholder_has_a_single_root_text_node()
        {
            let trigger_el = viewport_trigger_target_name(
                r#"
              <div #trigger>
                @defer (on viewport) {} @placeholder {hello}
              </div>
              "#,
            );
            assert_eq!(trigger_el, None);
        }

        #[test]
        fn should_not_identify_a_trigger_inside_a_sibling_embedded_view() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            <div *ngIf="cond">
              <button #trigger></button>
            </div>

            @defer (on viewport(trigger)) {}
          "#,
            );
            assert_eq!(trigger_el, None);
        }

        #[test]
        fn should_not_identify_a_trigger_element_in_an_embedded_view_inside_the_placeholder() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            @defer (on viewport(trigger)) {
              main
            } @placeholder {
              <div *ngIf="cond"><button #trigger></button></div>
            }
          "#,
            );
            assert_eq!(trigger_el, None);
        }

        #[test]
        fn should_not_identify_a_trigger_element_inside_the_a_deferred_block_within_the_placeholder(
        ) {
            let trigger_el = viewport_trigger_target_name(
                r#"
                @defer (on viewport(trigger)) {
                  main
                } @placeholder {
                  @defer {
                    <button #trigger></button>
                  }
                }
              "#,
            );
            assert_eq!(trigger_el, None);
        }

        #[test]
        fn should_not_identify_a_trigger_element_on_a_template() {
            let trigger_el = viewport_trigger_target_name(
                r#"
            @defer (on viewport(trigger)) {}

            <ng-template #trigger></ng-template>
          "#,
            );
            assert_eq!(trigger_el, None);
        }
    }

    mod used_pipes {
        use super::*;

        fn used_pipes(template: &str) -> Vec<String> {
            let template = parse(template);
            let dirs = make_selector_directives();
            let binder = selector_binder(make_selector_matcher(&dirs));
            let res = bind_template(&binder, &template);
            res.get_used_pipes()
        }

        #[test]
        fn should_record_pipes_used_in_interpolations() {
            assert_eq!(used_pipes("{{value|date}}"), vec!["date"]);
        }

        #[test]
        fn should_record_pipes_used_in_bound_attributes() {
            assert_eq!(
                used_pipes(r#"<person [age]="age|number"></person>"#),
                vec!["number"]
            );
        }

        #[test]
        fn should_record_pipes_used_in_bound_template_attributes() {
            assert_eq!(
                used_pipes(r#"<ng-template [ngIf]="obs|async"></ng-template>"#),
                vec!["async"]
            );
        }

        #[test]
        fn should_record_pipes_used_in_icus() {
            assert_eq!(
                used_pipes(
                    r#"<span i18n>{count|number, plural,
            =1 { {{value|date}} }
          }</span>"#
                ),
                vec!["number", "date"]
            );
        }
    }

    mod selectorless {
        use super::*;

        fn options() -> ParseTemplateOptions {
            ParseTemplateOptions {
                enable_selectorless: true,
                ..Default::default()
            }
        }

        fn parse_selectorless(template: &str) -> ParsedTemplate {
            parse_template(template, "", &options())
        }

        /// An entry of upstream's `makeSelectorlessMatcher`: a single directive, or a root with
        /// additional directives.
        enum SelectorlessEntry<'d> {
            Single(&'d TestDirectiveMeta),
            WithAdditional {
                root: &'d TestDirectiveMeta,
                additional_directives: Vec<&'d TestDirectiveMeta>,
            },
        }

        fn make_selectorless_matcher<'d>(
            directives: Vec<SelectorlessEntry<'d>>,
        ) -> SelectorlessMatcher<&'d TestDirectiveMeta> {
            let mut registry: HashMap<String, Vec<&'d TestDirectiveMeta>> = HashMap::new();

            for dir in directives {
                match dir {
                    SelectorlessEntry::Single(dir) => {
                        registry.insert(dir.name.clone(), vec![dir]);
                    }
                    SelectorlessEntry::WithAdditional {
                        root,
                        additional_directives,
                    } => {
                        let mut dirs = vec![root];
                        dirs.extend(additional_directives);
                        registry.insert(root.name.clone(), dirs);
                    }
                }
            }

            SelectorlessMatcher::new(registry)
        }

        fn selectorless_binder<'a>(
            matcher: SelectorlessMatcher<&'a TestDirectiveMeta>,
        ) -> R3TargetBinder<'a, TestDirectiveMeta> {
            R3TargetBinder::new(Some(DirectiveMatcher::SelectorlessMatcher(matcher)), None)
        }

        fn dir(name: &str) -> TestDirectiveMeta {
            make_directive_meta(DirectiveConfig {
                name,
                selector: None,
                ..Default::default()
            })
        }

        fn comp(name: &str) -> TestDirectiveMeta {
            make_directive_meta(DirectiveConfig {
                name,
                selector: None,
                is_component: true,
                ..Default::default()
            })
        }

        #[test]
        fn should_resolve_directives_applied_on_a_component_node() {
            let template = parse_selectorless("<MyComp @Dir @OtherDir/>");
            let my_comp = comp("MyComp");
            let my_host_dir = dir("MyHostDir");
            let dir_meta = dir("Dir");
            let other_dir = dir("OtherDir");
            let binder = selectorless_binder(make_selectorless_matcher(vec![
                SelectorlessEntry::WithAdditional {
                    root: &my_comp,
                    additional_directives: vec![&my_host_dir],
                },
                SelectorlessEntry::Single(&dir_meta),
                SelectorlessEntry::Single(&other_dir),
            ]));
            let res = bind_template(&binder, &template);
            let node = component(&template.nodes[0]);
            assert_eq!(
                res.get_directives_of_node(DirectiveOwner::Component(node))
                    .map(names),
                Some(vec!["MyComp".to_string(), "MyHostDir".to_string()])
            );
        }

        #[test]
        fn should_resolve_directives_applied_on_a_directive_node() {
            let template = parse_selectorless("<MyComp @Dir @OtherDir/>");
            let my_comp = comp("MyComp");
            let dir_meta = dir("Dir");
            let host_dir = dir("HostDir");
            let other_dir = dir("OtherDir");
            let binder = selectorless_binder(make_selectorless_matcher(vec![
                SelectorlessEntry::Single(&my_comp),
                SelectorlessEntry::WithAdditional {
                    root: &dir_meta,
                    additional_directives: vec![&host_dir],
                },
                SelectorlessEntry::Single(&other_dir),
            ]));
            let res = bind_template(&binder, &template);
            let dirs = &component(&template.nodes[0]).directives;
            assert_eq!(
                res.get_directives_of_node(DirectiveOwner::Directive(&dirs[0]))
                    .map(names),
                Some(vec!["Dir".to_string(), "HostDir".to_string()])
            );
            assert_eq!(
                res.get_directives_of_node(DirectiveOwner::Directive(&dirs[1]))
                    .map(names),
                Some(vec!["OtherDir".to_string()])
            );
        }

        #[test]
        fn should_not_apply_selectorless_directives_on_an_element_node() {
            let template = parse_selectorless("<div @Dir @OtherDir></div>");
            let dir_meta = dir("Dir");
            let other_dir = dir("OtherDir");
            let binder = selectorless_binder(make_selectorless_matcher(vec![
                SelectorlessEntry::Single(&dir_meta),
                SelectorlessEntry::Single(&other_dir),
            ]));
            let res = bind_template(&binder, &template);
            let node = element(&template.nodes[0]);
            assert!(res
                .get_directives_of_node(DirectiveOwner::Element(node))
                .is_none());
        }

        #[test]
        fn should_resolve_a_reference_on_a_component_node_to_the_component() {
            let template = parse_selectorless("<MyComp #foo/>");
            let my_comp = comp("MyComp");
            let binder =
                selectorless_binder(make_selectorless_matcher(vec![SelectorlessEntry::Single(
                    &my_comp,
                )]));
            let res = bind_template(&binder, &template);
            let node = component(&template.nodes[0]);
            let reference = &node.references[0];
            let result = res.get_reference_target(reference);
            let Some(ReferenceTarget::Directive {
                directive,
                node: result_node,
            }) = result
            else {
                panic!("expected a directive target, got {result:?}");
            };
            assert_eq!(result_node, DirectiveOwner::Component(node));
            assert_eq!(directive.name, "MyComp");
        }

        #[test]
        fn should_resolve_a_reference_on_a_directive_node_to_the_component() {
            let template = parse_selectorless("<div @Dir(#foo)></div>");
            let dir_meta = dir("Dir");
            let binder =
                selectorless_binder(make_selectorless_matcher(vec![SelectorlessEntry::Single(
                    &dir_meta,
                )]));
            let res = bind_template(&binder, &template);
            let node = element(&template.nodes[0]);
            let directive_node = &node.directives[0];
            let reference = &directive_node.references[0];
            let result = res.get_reference_target(reference);
            let Some(ReferenceTarget::Directive {
                directive,
                node: result_node,
            }) = result
            else {
                panic!("expected a directive target, got {result:?}");
            };
            assert_eq!(result_node, DirectiveOwner::Directive(directive_node));
            assert_eq!(directive.name, "Dir");
        }

        #[test]
        fn should_resolve_a_reference_on_an_element_when_using_a_selectorless_matcher() {
            let template = parse_selectorless("<div #foo></div>");
            let binder = selectorless_binder(make_selectorless_matcher(vec![]));
            let res = bind_template(&binder, &template);
            let node = element(&template.nodes[0]);
            let reference = &node.references[0];
            let result = res.get_reference_target(reference);
            let Some(ReferenceTarget::Element(result)) = result else {
                panic!("expected an Element, got {result:?}");
            };
            assert_eq!(result.name, "div");
        }

        #[test]
        fn should_get_consumer_of_component_bindings() {
            use ng_template_parser::render3::view::t2_api::BindingNode;

            let template = parse_selectorless(
                r#"<MyComp [input]="value" static="value" (output)="doStuff()" [doesNotExist]="value" [attr.input]="value"/>"#,
            );
            let my_comp = make_directive_meta(DirectiveConfig {
                name: "MyComp",
                selector: None,
                is_component: true,
                inputs: &[("input", "input"), ("static", "static")],
                outputs: &[("output", "output")],
                ..Default::default()
            });
            let binder =
                selectorless_binder(make_selectorless_matcher(vec![SelectorlessEntry::Single(
                    &my_comp,
                )]));
            let res = bind_template(&binder, &template);
            let node = component(&template.nodes[0]);
            let input = &node.inputs[0];
            let static_attr = &node.attributes[0];
            let output = &node.outputs[0];
            let does_not_exist = &node.inputs[1];
            let attr_binding = node.attributes.get(1);

            let consumer_name = |binding| match res.get_consumer_of_binding(binding) {
                Some(BindingConsumer::Directive(dir)) => Some(dir.name.clone()),
                Some(other) => panic!("expected a directive, got {other:?}"),
                None => None,
            };
            assert_eq!(
                consumer_name(BindingNode::BoundAttribute(input)).as_deref(),
                Some("MyComp")
            );
            assert_eq!(
                consumer_name(BindingNode::TextAttribute(static_attr)).as_deref(),
                Some("MyComp")
            );
            assert_eq!(
                consumer_name(BindingNode::BoundEvent(output)).as_deref(),
                Some("MyComp")
            );
            assert_eq!(
                res.get_consumer_of_binding(BindingNode::BoundAttribute(does_not_exist)),
                None
            );
            // Upstream reads `node.attributes[1]`, which is `undefined` (`[attr.input]` is a
            // bound attribute), and `getConsumerOfBinding(undefined)` is `null`.
            if let Some(attr_binding) = attr_binding {
                assert_eq!(
                    res.get_consumer_of_binding(BindingNode::TextAttribute(attr_binding)),
                    None
                );
            }
        }

        #[test]
        fn should_get_consumer_of_directive_bindings() {
            use ng_template_parser::render3::view::t2_api::BindingNode;

            let template = parse_selectorless(
                r#"<div @Dir([input]="value" static="value" (output)="doStuff()" [doesNotExist]="value")></div>"#,
            );
            let dir_meta = make_directive_meta(DirectiveConfig {
                name: "Dir",
                selector: None,
                inputs: &[("input", "input"), ("static", "static")],
                outputs: &[("output", "output")],
                ..Default::default()
            });
            let binder =
                selectorless_binder(make_selectorless_matcher(vec![SelectorlessEntry::Single(
                    &dir_meta,
                )]));
            let res = bind_template(&binder, &template);
            let node = element(&template.nodes[0]);
            let directive = &node.directives[0];
            let input = &directive.inputs[0];
            let static_attr = &directive.attributes[0];
            let output = &directive.outputs[0];
            let does_not_exist = &directive.inputs[1];

            let consumer_name = |binding| match res.get_consumer_of_binding(binding) {
                Some(BindingConsumer::Directive(dir)) => Some(dir.name.clone()),
                Some(other) => panic!("expected a directive, got {other:?}"),
                None => None,
            };
            assert_eq!(
                consumer_name(BindingNode::BoundAttribute(input)).as_deref(),
                Some("Dir")
            );
            assert_eq!(
                consumer_name(BindingNode::TextAttribute(static_attr)).as_deref(),
                Some("Dir")
            );
            assert_eq!(
                consumer_name(BindingNode::BoundEvent(output)).as_deref(),
                Some("Dir")
            );
            assert_eq!(
                res.get_consumer_of_binding(BindingNode::BoundAttribute(does_not_exist)),
                None
            );
        }

        #[test]
        fn should_get_eagerly_used_selectorless_directives() {
            let template = parse_selectorless("<MyComp @Dir @OtherDir/>");
            let my_comp = comp("MyComp");
            let dir_meta = dir("Dir");
            let other_dir = dir("OtherDir");
            let unused_dir = dir("UnusedDir");
            let binder = selectorless_binder(make_selectorless_matcher(vec![
                SelectorlessEntry::Single(&my_comp),
                SelectorlessEntry::Single(&dir_meta),
                SelectorlessEntry::Single(&other_dir),
                SelectorlessEntry::Single(&unused_dir),
            ]));
            let res = bind_template(&binder, &template);
            assert_eq!(
                names(&res.get_used_directives()),
                vec!["MyComp", "Dir", "OtherDir"]
            );
            assert_eq!(
                names(&res.get_eagerly_used_directives()),
                vec!["MyComp", "Dir", "OtherDir"]
            );
        }

        #[test]
        fn should_get_deferred_selectorless_directives() {
            let template = parse_selectorless("@defer {<MyComp @Dir @OtherDir/>}");
            let my_comp = comp("MyComp");
            let dir_meta = dir("Dir");
            let other_dir = dir("OtherDir");
            let binder = selectorless_binder(make_selectorless_matcher(vec![
                SelectorlessEntry::Single(&my_comp),
                SelectorlessEntry::Single(&dir_meta),
                SelectorlessEntry::Single(&other_dir),
            ]));
            let res = bind_template(&binder, &template);
            assert_eq!(
                names(&res.get_used_directives()),
                vec!["MyComp", "Dir", "OtherDir"]
            );
            assert_eq!(
                names(&res.get_eagerly_used_directives()),
                Vec::<String>::new()
            );
        }

        #[test]
        fn should_get_selectorless_directives_nested_in_other_code() {
            let template = parse_selectorless(
                r#"
        <section>
          @if (someCond) {
            <MyComp>
              <div>
                <h1>
                  <span @Dir></span>
                </h1>
              </div>
            </MyComp>
          }
        </section>
      "#,
            );
            let my_comp = comp("MyComp");
            let dir_meta = dir("Dir");
            let unused_dir = dir("UnusedDir");
            let binder = selectorless_binder(make_selectorless_matcher(vec![
                SelectorlessEntry::Single(&my_comp),
                SelectorlessEntry::Single(&dir_meta),
                SelectorlessEntry::Single(&unused_dir),
            ]));
            let res = bind_template(&binder, &template);
            assert_eq!(names(&res.get_used_directives()), vec!["MyComp", "Dir"]);
            assert_eq!(
                names(&res.get_eagerly_used_directives()),
                vec!["MyComp", "Dir"]
            );
        }

        #[test]
        fn should_check_whether_a_referenced_directive_exists() {
            let template = parse_selectorless("<MyComp @MissingDir/><MissingComp @Dir/>");
            let my_comp = comp("MyComp");
            let dir_meta = dir("Dir");
            let binder = selectorless_binder(make_selectorless_matcher(vec![
                SelectorlessEntry::Single(&my_comp),
                SelectorlessEntry::Single(&dir_meta),
            ]));
            let res = bind_template(&binder, &template);
            assert!(res.referenced_directive_exists("MyComp"));
            assert!(res.referenced_directive_exists("Dir"));
            assert!(!res.referenced_directive_exists("MissingDir"));
            assert!(!res.referenced_directive_exists("MissingComp"));
        }
    }

    mod directive_de_duplication {
        use super::*;
        use ng_template_parser::render3::view::t2_api::InputOrOutputKind;

        fn format_matches(matches: &[&TestDirectiveMeta]) -> Vec<String> {
            matches
                .iter()
                .map(|dir| format!("{}:{:?}", dir.name, dir.match_source))
                .collect()
        }

        fn host_dir() -> TestDirectiveMeta {
            make_directive_meta(DirectiveConfig {
                name: "HostDir",
                selector: None,
                match_source: Some(MatchSource::HostDirective),
                ..Default::default()
            })
        }

        fn one_and_two_dirs() -> (TestDirectiveMeta, TestDirectiveMeta) {
            (
                make_directive_meta(DirectiveConfig {
                    name: "OneDir",
                    selector: Some("[dir]"),
                    ..Default::default()
                }),
                make_directive_meta(DirectiveConfig {
                    name: "TwoDir",
                    selector: Some("[dir]"),
                    ..Default::default()
                }),
            )
        }

        /// `{...hostDir, inputs: ClassPropertyMapping.fromMappedObject(inputs)}`.
        fn with_inputs(dir: &TestDirectiveMeta, inputs: &[(&str, &str)]) -> TestDirectiveMeta {
            TestDirectiveMeta {
                inputs: mapping(inputs),
                ..dir.clone()
            }
        }

        /// `{...hostDir, outputs: ClassPropertyMapping.fromMappedObject(outputs)}`.
        fn with_outputs(dir: &TestDirectiveMeta, outputs: &[(&str, &str)]) -> TestDirectiveMeta {
            TestDirectiveMeta {
                outputs: mapping(outputs),
                ..dir.clone()
            }
        }

        /// `res.getDirectivesOfNode(element)?.find((d) => d.name === 'HostDir')!`.
        fn merged_host<'a>(
            res: &R3BoundTarget<'a, TestDirectiveMeta>,
            element: &'a a::Element,
        ) -> &'a TestDirectiveMeta {
            res.get_directives_of_node(DirectiveOwner::Element(element))
                .and_then(|dirs| dirs.iter().copied().find(|d| d.name == "HostDir"))
                .expect("HostDir")
        }

        #[test]
        fn should_give_precedence_to_the_template_matched_directive_over_a_host_directive_based_match(
        ) {
            let template = parse("<div dir></div>");
            let host_dir = make_directive_meta(DirectiveConfig {
                name: "HostDir",
                selector: Some("[dir]"),
                match_source: Some(MatchSource::HostDirective),
                ..Default::default()
            });
            let host_dir_selector = TestDirectiveMeta {
                match_source: MatchSource::Selector,
                ..host_dir.clone()
            };
            let dir = make_directive_meta(DirectiveConfig {
                name: "Dir",
                selector: Some("[dir]"),
                ..Default::default()
            });
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&host_dir_selector]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&dir, &host_dir]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let directives = res
                .get_directives_of_node(DirectiveOwner::Element(element))
                .expect("directives");

            assert_eq!(
                format_matches(directives),
                vec!["HostDir:Selector", "Dir:Selector"]
            );
        }

        #[test]
        fn should_de_duplicate_directives_that_match_multiple_times_as_host_directives() {
            let template = parse("<div dir></div>");
            let host_dir = host_dir();
            let (one_dir, two_dir) = one_and_two_dirs();
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&one_dir, &host_dir]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&two_dir, &host_dir]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let directives = res
                .get_directives_of_node(DirectiveOwner::Element(element))
                .expect("directives");

            assert_eq!(
                format_matches(directives),
                vec![
                    "OneDir:Selector",
                    "HostDir:HostDirective",
                    "TwoDir:Selector"
                ]
            );
        }

        #[test]
        fn should_merge_the_inputs_of_duplicated_host_directives() {
            let template = parse("<div dir></div>");
            let host_dir = host_dir();
            let (one_dir, two_dir) = one_and_two_dirs();
            let host_one = with_inputs(&host_dir, &[("one", "one")]);
            let host_two = with_inputs(&host_dir, &[("two", "twoAlias")]);
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&one_dir, &host_one]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&two_dir, &host_two]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let merged_host = merged_host(&res, element);

            assert_eq!(merged_host.match_source, MatchSource::HostDirective);
            assert_eq!(
                merged_host.inputs.to_direct_mapped_object(),
                vec![("one", "one"), ("two", "twoAlias")]
            );
            assert!(res
                .get_conflicting_host_directive_bindings(DirectiveOwner::Element(element))
                .is_none());
        }

        #[test]
        fn should_merge_the_outputs_of_duplicated_host_directives() {
            let template = parse("<div dir></div>");
            let host_dir = host_dir();
            let (one_dir, two_dir) = one_and_two_dirs();
            let host_one = with_outputs(&host_dir, &[("one", "one")]);
            let host_two = with_outputs(&host_dir, &[("two", "twoAlias")]);
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&one_dir, &host_one]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&two_dir, &host_two]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let merged_host = merged_host(&res, element);

            assert_eq!(merged_host.match_source, MatchSource::HostDirective);
            assert_eq!(
                merged_host.outputs.to_direct_mapped_object(),
                vec![("one", "one"), ("two", "twoAlias")]
            );
            assert!(res
                .get_conflicting_host_directive_bindings(DirectiveOwner::Element(element))
                .is_none());
        }

        #[test]
        fn should_capture_conflicting_input_bindings_in_host_directives() {
            let template = parse("<div dir></div>");
            let host_dir = host_dir();
            let (one_dir, two_dir) = one_and_two_dirs();
            let host_one = with_inputs(&host_dir, &[("one", "one")]);
            let host_two = with_inputs(&host_dir, &[("one", "oneAlias")]);
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&one_dir, &host_one]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&two_dir, &host_two]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let merged_host = merged_host(&res, element);
            let conflict = &res
                .get_conflicting_host_directive_bindings(DirectiveOwner::Element(element))
                .expect("conflicts")[0];

            assert_eq!(merged_host.match_source, MatchSource::HostDirective);
            assert_eq!(
                merged_host.inputs.to_direct_mapped_object(),
                vec![("one", "one")]
            );
            assert_eq!(conflict.kind, InputOrOutputKind::Input);
            assert_eq!(conflict.class_property_name, "one");
            assert_eq!(conflict.conflicting_aliases, vec!["one", "oneAlias"]);
        }

        #[test]
        fn should_not_capture_conflicting_input_bindings_if_they_are_equivalent() {
            let template = parse("<div dir></div>");
            let host_dir = host_dir();
            let (one_dir, two_dir) = one_and_two_dirs();
            let host_one = with_inputs(&host_dir, &[("one", "oneAlias")]);
            let host_two = with_inputs(&host_dir, &[("one", "oneAlias")]);
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&one_dir, &host_one]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&two_dir, &host_two]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let merged_host = merged_host(&res, element);

            assert_eq!(merged_host.match_source, MatchSource::HostDirective);
            assert_eq!(
                merged_host.inputs.to_direct_mapped_object(),
                vec![("one", "oneAlias")]
            );
            assert!(res
                .get_conflicting_host_directive_bindings(DirectiveOwner::Element(element))
                .is_none());
        }

        #[test]
        fn should_capture_conflicting_output_bindings_in_host_directives() {
            let template = parse("<div dir></div>");
            let host_dir = host_dir();
            let (one_dir, two_dir) = one_and_two_dirs();
            let host_one = with_outputs(&host_dir, &[("one", "one")]);
            let host_two = with_outputs(&host_dir, &[("one", "oneAlias")]);
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&one_dir, &host_one]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&two_dir, &host_two]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let merged_host = merged_host(&res, element);
            let conflict = &res
                .get_conflicting_host_directive_bindings(DirectiveOwner::Element(element))
                .expect("conflicts")[0];

            assert_eq!(merged_host.match_source, MatchSource::HostDirective);
            assert_eq!(
                merged_host.outputs.to_direct_mapped_object(),
                vec![("one", "one")]
            );
            assert_eq!(conflict.kind, InputOrOutputKind::Output);
            assert_eq!(conflict.class_property_name, "one");
            assert_eq!(conflict.conflicting_aliases, vec!["one", "oneAlias"]);
        }

        #[test]
        fn should_not_capture_conflicting_output_bindings_if_they_are_equivalent() {
            let template = parse("<div dir></div>");
            let host_dir = host_dir();
            let (one_dir, two_dir) = one_and_two_dirs();
            let host_one = with_outputs(&host_dir, &[("one", "oneAlias")]);
            let host_two = with_outputs(&host_dir, &[("one", "oneAlias")]);
            let mut matcher = SelectorMatcher::new();
            matcher.add_selectables(&parse_selector("[dir]"), vec![&one_dir, &host_one]);
            matcher.add_selectables(&parse_selector("[dir]"), vec![&two_dir, &host_two]);

            let binder = selector_binder(matcher);
            let res = bind_template(&binder, &template);
            let element = element(&template.nodes[0]);
            let merged_host = merged_host(&res, element);

            assert_eq!(merged_host.match_source, MatchSource::HostDirective);
            assert_eq!(
                merged_host.outputs.to_direct_mapped_object(),
                vec![("one", "oneAlias")]
            );
            assert!(res
                .get_conflicting_host_directive_bindings(DirectiveOwner::Element(element))
                .is_none());
        }

        #[test]
        fn should_match_foreign_components_by_tag_name() {
            let template = parse("<FancyButton></FancyButton>");
            let mut registry: HashMap<String, Vec<ForeignComponentMeta>> = HashMap::new();
            registry.insert(
                "FancyButton".to_string(),
                vec![ForeignComponentMeta {
                    name: "FancyButton".to_string(),
                }],
            );
            let foreign_matcher = SelectorlessMatcher::new(registry);

            let binder: R3TargetBinder<'_, TestDirectiveMeta> = R3TargetBinder::new(
                Some(DirectiveMatcher::SelectorMatcher(SelectorMatcher::new())),
                Some(foreign_matcher),
            );
            let res = bind_template(&binder, &template);

            let el = element(&template.nodes[0]);
            let foreign_comp = res.get_foreign_component(el);
            assert!(foreign_comp.is_some());
            assert_eq!(foreign_comp.map(|c| c.name.as_str()), Some("FancyButton"));
        }

        #[test]
        #[should_panic(
            expected = "Conflict: Element 'comp' matches both an Angular directive and a foreign component."
        )]
        fn should_throw_an_error_when_tag_matches_both_directive_and_foreign_component() {
            let template = parse("<comp></comp>");
            let mut registry: HashMap<String, Vec<ForeignComponentMeta>> = HashMap::new();
            registry.insert(
                "comp".to_string(),
                vec![ForeignComponentMeta {
                    name: "comp".to_string(),
                }],
            );
            let foreign_matcher = SelectorlessMatcher::new(registry);

            let dirs = make_selector_directives();
            let binder = R3TargetBinder::new(
                Some(DirectiveMatcher::SelectorMatcher(make_selector_matcher(
                    &dirs,
                ))),
                Some(foreign_matcher),
            );

            bind_template(&binder, &template);
        }
    }
}
