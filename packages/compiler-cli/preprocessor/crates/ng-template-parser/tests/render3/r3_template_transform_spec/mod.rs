//! Port of `packages/compiler/test/render3/r3_template_transform_spec.ts`.
//!
//! The spec's `R3AstHumanizer` flattens the Render3 AST into rows of strings, numbers and nulls;
//! here the rows are `serde_json` values, compared with `json!` literals of the upstream
//! expectations. `BindingType` and `ParsedEventType` values are their numeric discriminants, as
//! upstream's enum values are (see [`bt`] and [`et`]).

use ng_template_parser::expression_parser::{BindingType, ParsedEventType};
use ng_template_parser::r3_ast as t;
use ng_template_parser::r3_ast::Visitor;
use serde_json::{json, Value};

use crate::expr_utils::unparser::unparse;
use crate::view_util::{parse_r3_with, ParseR3Options};

mod blocks_control_flow;
mod blocks_deferred;
mod nodes_and_bindings;

/// The numeric value of a `BindingType`, as the humanizer records it.
pub fn bt(binding_type: BindingType) -> u8 {
    binding_type as u8
}

/// The numeric value of a `ParsedEventType`, as the humanizer records it.
pub fn et(event_type: ParsedEventType) -> u8 {
    event_type as u8
}

/// JavaScript's number-to-string of the humanizer's template literals (`${block.minimumTime}`).
fn js_number(value: f64) -> String {
    ng_template_parser::expression_parser::lexer::js_number_to_string(value)
}

/// A JavaScript number as a JSON value: integral values as integers, so that they compare equal
/// to the integer literals of the expectations (as jasmine's `toEqual` compares numbers).
pub fn num(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9.0e15 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

/// Transform an IVY AST to a flat list of nodes to ease testing (upstream `R3AstHumanizer`).
#[derive(Default)]
pub struct R3AstHumanizer {
    pub result: Vec<Value>,
}

impl R3AstHumanizer {
    fn visit_attributes(&mut self, attributes: &[t::TextAttribute]) {
        attributes.iter().for_each(|a| self.visit_text_attribute(a));
    }
    fn visit_inputs(&mut self, inputs: &[t::BoundAttribute]) {
        inputs.iter().for_each(|a| self.visit_bound_attribute(a));
    }
    fn visit_outputs(&mut self, outputs: &[t::BoundEvent]) {
        outputs.iter().for_each(|a| self.visit_bound_event(a));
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

impl Visitor for R3AstHumanizer {
    fn visit_element(&mut self, element: &t::Element) {
        let mut res = vec![json!("Element"), json!(element.name)];
        if element.is_self_closing {
            res.push(json!("#selfClosing"));
        }
        self.result.push(Value::Array(res));
        self.visit_attributes(&element.attributes);
        self.visit_inputs(&element.inputs);
        self.visit_outputs(&element.outputs);
        self.visit_directives(&element.directives);
        self.visit_references(&element.references);
        self.visit_all(&element.children);
    }

    fn visit_template(&mut self, template: &t::Template) {
        let mut res = vec![json!("Template")];
        if template.is_self_closing {
            res.push(json!("#selfClosing"));
        }
        self.result.push(Value::Array(res));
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
        let mut res = vec![json!("Content"), json!(content.selector)];
        if content.is_self_closing {
            res.push(json!("#selfClosing"));
        }
        self.result.push(Value::Array(res));
        self.visit_attributes(&content.attributes);
        self.visit_all(&content.children);
    }

    fn visit_content_block(&mut self, block: &t::ContentBlock) {
        self.result.push(json!(["ContentBlock", block.name]));
        self.visit_variables(&block.variables);
        self.visit_all(&block.children);
    }

    fn visit_variable(&mut self, variable: &t::Variable) {
        self.result
            .push(json!(["Variable", variable.name, variable.value]));
    }

    fn visit_reference(&mut self, reference: &t::Reference) {
        self.result
            .push(json!(["Reference", reference.name, reference.value]));
    }

    fn visit_text_attribute(&mut self, attribute: &t::TextAttribute) {
        self.result
            .push(json!(["TextAttribute", attribute.name, attribute.value]));
    }

    fn visit_bound_attribute(&mut self, attribute: &t::BoundAttribute) {
        self.result.push(json!([
            "BoundAttribute",
            bt(attribute.type_),
            attribute.name,
            unparse(&attribute.value)
        ]));
    }

    fn visit_bound_event(&mut self, event: &t::BoundEvent) {
        self.result.push(json!([
            "BoundEvent",
            et(event.type_),
            event.name,
            event.target,
            unparse(&event.handler)
        ]));
    }

    fn visit_text(&mut self, text: &t::Text) {
        self.result.push(json!(["Text", text.value]));
    }

    fn visit_bound_text(&mut self, text: &t::BoundText) {
        self.result.push(json!(["BoundText", unparse(&text.value)]));
    }

    fn visit_icu(&mut self, _icu: &t::Icu) {}

    fn visit_deferred_block(&mut self, deferred: &t::DeferredBlock) {
        self.result.push(json!(["DeferredBlock"]));
        // `deferred.visitAll(this)`: hydrate, regular and prefetch triggers, children, then
        // the connected blocks.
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
        self.result
            .push(json!(["SwitchBlock", unparse(&block.expression)]));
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
            block.expression.as_ref().map(unparse)
        ]));
    }

    fn visit_switch_block_case_group(&mut self, block: &t::SwitchBlockCaseGroup) {
        self.result.push(json!(["SwitchBlockCaseGroup"]));
        block
            .cases
            .iter()
            .for_each(|c| self.visit_switch_block_case(c));
        self.visit_all(&block.children);
    }

    fn visit_switch_exhaustive_check(&mut self, _block: &t::SwitchExhaustiveCheck) {
        self.result.push(json!(["SwitchExhaustiveCheck"]));
    }

    fn visit_for_loop_block(&mut self, block: &t::ForLoopBlock) {
        let mut result = vec![json!("ForLoopBlock"), json!(unparse(&block.expression))];
        if let Some(track_by) = &block.track_by {
            result.push(json!(unparse(track_by)));
        }
        self.result.push(Value::Array(result));
        self.visit_variable(&block.item);
        self.visit_variables(&block.context_variables);
        self.visit_all(&block.children);
        if let Some(empty) = &block.empty {
            self.visit_for_loop_block_empty(empty);
        }
    }

    fn visit_for_loop_block_empty(&mut self, block: &t::ForLoopBlockEmpty) {
        self.result.push(json!(["ForLoopBlockEmpty"]));
        self.visit_all(&block.children);
    }

    fn visit_if_block(&mut self, block: &t::IfBlock) {
        self.result.push(json!(["IfBlock"]));
        block
            .branches
            .iter()
            .for_each(|b| self.visit_if_block_branch(b));
    }

    fn visit_if_block_branch(&mut self, block: &t::IfBlockBranch) {
        self.result.push(json!([
            "IfBlockBranch",
            block.expression.as_ref().map(unparse)
        ]));
        if let Some(alias) = &block.expression_alias {
            self.visit_variable(alias);
        }
        self.visit_all(&block.children);
    }

    fn visit_boundary_block(&mut self, block: &t::BoundaryBlock) {
        self.result.push(json!(["BoundaryBlock"]));
        self.visit_all(&block.children);
        block
            .error_blocks
            .iter()
            .for_each(|b| self.visit_boundary_error_block(b));
    }

    fn visit_boundary_error_block(&mut self, block: &t::BoundaryErrorBlock) {
        self.result.push(json!([
            "BoundaryErrorBlock",
            block.expression.as_ref().map(unparse)
        ]));
        self.visit_variables(&block.context_variables);
        self.visit_all(&block.children);
    }

    fn visit_deferred_trigger(&mut self, trigger: &t::DeferredTrigger) {
        let row = match trigger {
            t::DeferredTrigger::Bound(trigger) => {
                json!(["BoundDeferredTrigger", unparse(&trigger.value)])
            }
            t::DeferredTrigger::Immediate(_) => json!(["ImmediateDeferredTrigger"]),
            t::DeferredTrigger::Hover(trigger) => {
                json!(["HoverDeferredTrigger", trigger.reference])
            }
            t::DeferredTrigger::Idle(trigger) => match trigger.timeout {
                Some(timeout) => json!(["IdleDeferredTrigger", num(timeout)]),
                None => json!(["IdleDeferredTrigger"]),
            },
            t::DeferredTrigger::Timer(trigger) => {
                json!(["TimerDeferredTrigger", num(trigger.delay)])
            }
            t::DeferredTrigger::Interaction(trigger) => {
                json!(["InteractionDeferredTrigger", trigger.reference])
            }
            t::DeferredTrigger::Viewport(trigger) => {
                let mut result = vec![json!("ViewportDeferredTrigger"), json!(trigger.reference)];
                if let Some(options) = &trigger.options {
                    result.push(json!(unparse(
                        ng_template_parser::expression_parser::AST::LiteralMap(options.clone())
                    )));
                }
                Value::Array(result)
            }
            t::DeferredTrigger::Never(_) => json!(["NeverDeferredTrigger"]),
        };
        self.result.push(row);
    }

    fn visit_deferred_block_placeholder(&mut self, block: &t::DeferredBlockPlaceholder) {
        let mut result = vec![json!("DeferredBlockPlaceholder")];
        if let Some(minimum_time) = block.minimum_time {
            result.push(json!(format!("minimum {}ms", js_number(minimum_time))));
        }
        self.result.push(Value::Array(result));
        self.visit_all(&block.children);
    }

    fn visit_deferred_block_loading(&mut self, block: &t::DeferredBlockLoading) {
        let mut result = vec![json!("DeferredBlockLoading")];
        if let Some(after_time) = block.after_time {
            result.push(json!(format!("after {}ms", js_number(after_time))));
        }
        if let Some(minimum_time) = block.minimum_time {
            result.push(json!(format!("minimum {}ms", js_number(minimum_time))));
        }
        self.result.push(Value::Array(result));
        self.visit_all(&block.children);
    }

    fn visit_deferred_block_error(&mut self, block: &t::DeferredBlockError) {
        self.result.push(json!(["DeferredBlockError"]));
        self.visit_all(&block.children);
    }

    fn visit_unknown_block(&mut self, block: &t::UnknownBlock) {
        self.result.push(json!(["UnknownBlock", block.name]));
    }

    fn visit_let_declaration(&mut self, decl: &t::LetDeclaration) {
        self.result
            .push(json!(["LetDeclaration", decl.name, unparse(&decl.value)]));
    }

    fn visit_component(&mut self, component: &t::Component) {
        let mut res = vec![
            json!("Component"),
            json!(component.component_name),
            json!(component.tag_name),
            json!(component.full_name),
        ];
        if component.is_self_closing {
            res.push(json!("#selfClosing"));
        }
        self.result.push(Value::Array(res));
        self.visit_attributes(&component.attributes);
        self.visit_inputs(&component.inputs);
        self.visit_outputs(&component.outputs);
        self.visit_directives(&component.directives);
        self.visit_references(&component.references);
        self.visit_all(&component.children);
    }

    fn visit_directive(&mut self, directive: &t::Directive) {
        self.result.push(json!(["Directive", directive.name]));
        self.visit_attributes(&directive.attributes);
        self.visit_inputs(&directive.inputs);
        self.visit_outputs(&directive.outputs);
        self.visit_references(&directive.references);
    }
}

/// Upstream `expectFromHtml(html)`: the humanized nodes (the parse must not throw).
pub fn expect_from_html(html: &str) -> Value {
    expect_from_html_with(html, false, false)
}

/// Upstream `expectFromHtml(html, ignoreError, selectorlessEnabled)`.
pub fn expect_from_html_with(html: &str, ignore_error: bool, selectorless_enabled: bool) -> Value {
    let res = parse_r3_with(
        html,
        ParseR3Options {
            ignore_error,
            selectorless_enabled,
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| panic!("{e}"));
    expect_from_r3_nodes(&res.nodes)
}

/// Upstream `expectFromR3Nodes(nodes)`.
pub fn expect_from_r3_nodes(nodes: &[t::Node]) -> Value {
    let mut humanizer = R3AstHumanizer::default();
    humanizer.visit_all(nodes);
    Value::Array(humanizer.result)
}

/// Upstream `expectSpanFromHtml(html)`.
pub fn expect_span_from_html(html: &str) -> String {
    let res = parse_r3_with(html, ParseR3Options::default()).unwrap_or_else(|e| panic!("{e}"));
    res.nodes[0].source_span().to_string()
}

/// Upstream `expect(() => parse(html)).toThrowError(pattern)`: `pattern` is the upstream regular
/// expression's source (or the literal message, escaped with `regex::escape`).
#[track_caller]
pub fn expect_parse_error(html: &str, pattern: &str) {
    expect_parse_error_with(html, ParseR3Options::default(), pattern);
}

/// [`expect_parse_error`] with parse options.
#[track_caller]
pub fn expect_parse_error_with(html: &str, options: ParseR3Options, pattern: &str) {
    let regex = regex::Regex::new(pattern).expect("valid pattern");
    match parse_r3_with(html, options) {
        Ok(_) => panic!("expected {html:?} to throw an error matching {pattern:?}"),
        Err(message) => assert!(
            regex.is_match(&message),
            "expected error matching {pattern:?}, got:\n{message}"
        ),
    }
}

/// Upstream `expect(() => parse(html)).not.toThrow()`.
#[track_caller]
pub fn expect_no_parse_error(html: &str) {
    if let Err(message) = parse_r3_with(html, ParseR3Options::default()) {
        panic!("expected {html:?} to parse, got:\n{message}");
    }
}
