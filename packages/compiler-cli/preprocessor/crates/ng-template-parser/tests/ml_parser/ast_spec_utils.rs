//! Port of upstream `packages/compiler/test/ml_parser/ast_spec_utils.ts`.
//!
//! Upstream humanizes nodes into `any[]` rows whose first entry is the node class; here the rows
//! are [`serde_json::Value`] arrays whose first entry is the upstream class name as a string, so
//! the specs can copy the expected values verbatim.

use ng_template_parser::ml_parser::ast::{
    self as html, Attribute, Block, BlockParameter, Comment, Component, Directive, Element,
    Expansion, ExpansionCase, LetDeclaration, Text,
};
use ng_template_parser::ml_parser::ParseTreeResult;
use ng_template_parser::parse_util::{ParseLocation, ParseSourceSpan};
use serde_json::{json, Value};

pub fn humanize_dom(parse_result: &ParseTreeResult) -> Value {
    humanize_dom_with(parse_result, false)
}

/// Upstream `humanizeDom(parseResult, addSourceSpan)`.
pub fn humanize_dom_with(parse_result: &ParseTreeResult, add_source_span: bool) -> Value {
    if !parse_result.errors.is_empty() {
        let error_string = parse_result
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        panic!("Unexpected parse errors:\n{error_string}");
    }

    humanize_nodes(&parse_result.root_nodes, add_source_span)
}

pub fn humanize_dom_source_spans(parse_result: &ParseTreeResult) -> Value {
    humanize_dom_with(parse_result, true)
}

pub fn humanize_nodes(nodes: &[html::Node], add_source_span: bool) -> Value {
    let mut humanizer = Humanizer::new(add_source_span);
    html::visit_all(&mut humanizer, nodes);
    Value::Array(humanizer.result)
}

pub fn humanize_line_column(location: &ParseLocation) -> String {
    format!("{}:{}", location.line, location.col)
}

/// Upstream `_Humanizer`.
struct Humanizer {
    result: Vec<Value>,
    el_depth: usize,
    include_source_span: bool,
}

/// Upstream `token.parts` as a JSON array.
fn parts(parts: &[String]) -> Value {
    json!(parts)
}

/// Upstream `span?.toString() ?? null`.
fn opt_span(span: Option<&ParseSourceSpan>) -> Value {
    span.map_or(Value::Null, |span| Value::String(span.to_string()))
}

impl Humanizer {
    fn new(include_source_span: bool) -> Self {
        Self {
            result: Vec::new(),
            el_depth: 0,
            include_source_span,
        }
    }

    fn append_context(&self, source_span: &ParseSourceSpan, mut input: Vec<Value>) -> Vec<Value> {
        if !self.include_source_span {
            return input;
        }
        input.push(json!(source_span.to_string()));
        if source_span.full_start.offset != source_span.start.offset {
            input.push(json!(
                source_span.full_start.file.content
                    [source_span.full_start.offset..source_span.end.offset]
            ));
        }
        input
    }
}

impl html::Visitor for Humanizer {
    type Result = ();

    fn visit_element(&mut self, element: &Element) -> Option<()> {
        let mut res = self.append_context(
            &element.source_span,
            vec![json!("Element"), json!(element.name), json!(self.el_depth)],
        );
        self.el_depth += 1;
        if element.is_self_closing {
            res.push(json!("#selfClosing"));
        }
        if self.include_source_span {
            res.push(json!(element.start_source_span.to_string()));
            res.push(opt_span(element.end_source_span.as_ref()));
        }
        self.result.push(Value::Array(res));
        html::visit_all(self, &element.attrs);
        html::visit_all(self, &element.directives);
        html::visit_all(self, &element.children);
        self.el_depth -= 1;
        None
    }

    fn visit_attribute(&mut self, attribute: &Attribute) -> Option<()> {
        let mut input = vec![
            json!("Attribute"),
            json!(attribute.name),
            json!(attribute.value),
        ];
        input.extend(
            attribute
                .value_tokens
                .iter()
                .flatten()
                .map(|token| parts(&token.parts)),
        );
        let res = self.append_context(&attribute.source_span, input);
        self.result.push(Value::Array(res));
        None
    }

    fn visit_text(&mut self, text: &Text) -> Option<()> {
        let mut input = vec![json!("Text"), json!(text.value), json!(self.el_depth)];
        input.extend(text.tokens.iter().map(|token| parts(&token.parts)));
        let res = self.append_context(&text.source_span, input);
        self.result.push(Value::Array(res));
        None
    }

    fn visit_comment(&mut self, comment: &Comment) -> Option<()> {
        let res = self.append_context(
            &comment.source_span,
            vec![json!("Comment"), json!(comment.value), json!(self.el_depth)],
        );
        self.result.push(Value::Array(res));
        None
    }

    fn visit_expansion(&mut self, expansion: &Expansion) -> Option<()> {
        let res = self.append_context(
            &expansion.source_span,
            vec![
                json!("Expansion"),
                json!(expansion.switch_value),
                json!(expansion.type_),
                json!(self.el_depth),
            ],
        );
        self.el_depth += 1;
        self.result.push(Value::Array(res));
        html::visit_all(self, &expansion.cases);
        self.el_depth -= 1;
        None
    }

    fn visit_expansion_case(&mut self, expansion_case: &ExpansionCase) -> Option<()> {
        let res = self.append_context(
            &expansion_case.source_span,
            vec![
                json!("ExpansionCase"),
                json!(expansion_case.value),
                json!(self.el_depth),
            ],
        );
        self.result.push(Value::Array(res));
        None
    }

    fn visit_block(&mut self, block: &Block) -> Option<()> {
        let mut res = self.append_context(
            &block.source_span,
            vec![json!("Block"), json!(block.name), json!(self.el_depth)],
        );
        self.el_depth += 1;
        if self.include_source_span {
            res.push(json!(block.start_source_span.to_string()));
            res.push(opt_span(block.end_source_span.as_ref()));
        }
        self.result.push(Value::Array(res));
        html::visit_all(self, &block.parameters);
        html::visit_all(self, &block.children);
        self.el_depth -= 1;
        None
    }

    fn visit_block_parameter(&mut self, parameter: &BlockParameter) -> Option<()> {
        let res = self.append_context(
            &parameter.source_span,
            vec![json!("BlockParameter"), json!(parameter.expression)],
        );
        self.result.push(Value::Array(res));
        None
    }

    fn visit_let_declaration(&mut self, decl: &LetDeclaration) -> Option<()> {
        let mut res = self.append_context(
            &decl.source_span,
            vec![json!("LetDeclaration"), json!(decl.name), json!(decl.value)],
        );

        if self.include_source_span {
            res.push(json!(decl.name_span.to_string()));
            res.push(json!(decl.value_span.to_string()));
        }

        self.result.push(Value::Array(res));
        None
    }

    fn visit_component(&mut self, node: &Component) -> Option<()> {
        let mut res = self.append_context(
            &node.source_span,
            vec![
                json!("Component"),
                json!(node.component_name),
                json!(node.tag_name),
                json!(node.full_name),
                json!(self.el_depth),
            ],
        );
        self.el_depth += 1;
        if node.is_self_closing {
            res.push(json!("#selfClosing"));
        }
        if self.include_source_span {
            res.push(json!(node.start_source_span.to_string()));
            res.push(opt_span(node.end_source_span.as_ref()));
        }
        self.result.push(Value::Array(res));
        html::visit_all(self, &node.attrs);
        html::visit_all(self, &node.directives);
        html::visit_all(self, &node.children);
        self.el_depth -= 1;
        None
    }

    fn visit_directive(&mut self, directive: &Directive) -> Option<()> {
        let mut res = self.append_context(
            &directive.source_span,
            vec![json!("Directive"), json!(directive.name)],
        );
        if self.include_source_span {
            res.push(json!(directive.start_source_span.to_string()));
            res.push(opt_span(directive.end_source_span.as_ref()));
        }
        self.result.push(Value::Array(res));
        html::visit_all(self, &directive.attrs);
        None
    }
}
