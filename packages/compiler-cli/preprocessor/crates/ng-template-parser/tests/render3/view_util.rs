//! Port of `packages/compiler/test/render3/view/util.ts`: `parseR3` and its mock schema
//! registry, and `findExpression`/`toStringExpression` for `binding_spec.ts`.

use ng_template_parser::binding_parser::BindingParser;
use ng_template_parser::core::{SchemaMetadata, SecurityContext};
use ng_template_parser::expression_parser::{Lexer, Parser, AST};
use ng_template_parser::i18n::meta::I18nMetaVisitor;
use ng_template_parser::ml_parser::html_whitespaces::{visit_all_with_siblings, WhitespaceVisitor};
use ng_template_parser::ml_parser::{HtmlParser, TokenizeOptions};
use ng_template_parser::r3_ast as a;
use ng_template_parser::render3::r3_template_transform::{
    html_ast_to_render3_ast, Render3ParseOptions, Render3ParseResult,
};
use ng_template_parser::render3::view::template::LEADING_TRIVIA_CHARS;
use ng_template_parser::schema::dom_element_schema_registry::DomElementSchemaRegistry;
use ng_template_parser::schema::element_schema_registry::{
    ElementSchemaRegistry, NormalizedStyleValue, StyleValue, ValidationResult,
};

/// Upstream `MockSchemaRegistry`.
pub struct MockSchemaRegistry {
    pub existing_properties: Vec<(&'static str, bool)>,
    pub attr_prop_mapping: Vec<(&'static str, &'static str)>,
    pub existing_elements: Vec<(&'static str, bool)>,
    pub invalid_properties: Vec<&'static str>,
    pub invalid_attributes: Vec<&'static str>,
    pub dom_schema: DomElementSchemaRegistry,
}

impl ElementSchemaRegistry for MockSchemaRegistry {
    fn has_property(&self, _tag_name: &str, property: &str, _schemas: &[SchemaMetadata]) -> bool {
        self.existing_properties
            .iter()
            .find(|(name, _)| *name == property)
            .is_none_or(|(_, value)| *value)
    }

    fn has_element(&self, tag_name: &str, _schema_metas: &[SchemaMetadata]) -> bool {
        let tag_name = tag_name.to_lowercase();
        self.existing_elements
            .iter()
            .find(|(name, _)| *name == tag_name)
            .is_none_or(|(_, value)| *value)
    }

    fn all_known_element_names(&self) -> Vec<&str> {
        self.existing_elements
            .iter()
            .map(|(name, _)| *name)
            .collect()
    }

    fn security_context(
        &self,
        _selector: &str,
        _property: &str,
        _is_attribute: bool,
    ) -> SecurityContext {
        SecurityContext::None
    }

    fn get_mapped_prop_name<'a>(&self, attr_name: &'a str) -> &'a str {
        self.attr_prop_mapping
            .iter()
            .find(|(name, _)| *name == attr_name)
            .map_or(attr_name, |(_, mapped)| mapped)
    }

    fn get_default_component_element_name(&self) -> &str {
        "ng-component"
    }

    fn validate_property(&self, name: &str) -> ValidationResult {
        if self.invalid_properties.contains(&name) {
            ValidationResult {
                error: true,
                msg: Some(format!(
                    "Binding to property '{name}' is disallowed for security reasons"
                )),
            }
        } else {
            self.dom_schema.validate_property(name)
        }
    }

    fn validate_attribute(&self, name: &str) -> ValidationResult {
        if self.invalid_attributes.contains(&name) {
            ValidationResult {
                error: true,
                msg: Some(format!(
                    "Binding to attribute '{name}' is disallowed for security reasons"
                )),
            }
        } else {
            self.dom_schema.validate_attribute(name)
        }
    }

    fn normalize_animation_style_property(&self, prop_name: &str) -> String {
        prop_name.to_string()
    }

    fn normalize_animation_style_value(
        &self,
        _camel_case_prop: &str,
        _user_provided_prop: &str,
        val: StyleValue<'_>,
    ) -> NormalizedStyleValue {
        NormalizedStyleValue {
            error: None,
            value: match val {
                StyleValue::String(s) => s.to_string(),
                StyleValue::Number(n) => {
                    ng_template_parser::expression_parser::lexer::js_number_to_string(n)
                }
            },
        }
    }
}

/// The options of upstream `parseR3`.
#[derive(Default, Clone)]
pub struct ParseR3Options {
    pub preserve_whitespaces: bool,
    pub leading_trivia_chars: Option<Vec<char>>,
    pub ignore_error: bool,
    pub selectorless_enabled: bool,
}

/// Upstream `parseR3`: parses an html string to IVY specific info. Upstream throws an `Error`
/// whose message joins the errors' `toString()`s; that is the `Err` here.
pub fn parse_r3_with(input: &str, options: ParseR3Options) -> Result<Render3ParseResult, String> {
    let html_parser = HtmlParser::new();
    let parse_result = html_parser.parse(
        input,
        "path:://to/template",
        Some(&TokenizeOptions {
            tokenize_expansion_forms: true,
            leading_trivia_chars: Some(
                options
                    .leading_trivia_chars
                    .clone()
                    .unwrap_or_else(|| LEADING_TRIVIA_CHARS.to_vec()),
            ),
            selectorless_enabled: options.selectorless_enabled,
            ..Default::default()
        }),
    );

    if !parse_result.errors.is_empty() && !options.ignore_error {
        let msg = parse_result
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        return Err(msg);
    }

    // Upstream `processI18nMeta`: `new I18nMetaVisitor(/* keepI18nAttrs */ false)`.
    let mut html_nodes = parse_result.root_nodes;
    I18nMetaVisitor::new(input, false, false, true, false).visit_all(&mut html_nodes);

    if !options.preserve_whitespaces {
        html_nodes = visit_all_with_siblings(
            &mut WhitespaceVisitor::new(
                true, /* preserveSignificantWhitespace */
                true, /* requireContext */
            ),
            &html_nodes,
        );
    }

    let schema_registry = MockSchemaRegistry {
        existing_properties: vec![("invalidProp", false)],
        attr_prop_mapping: vec![("mappedAttr", "mappedProp")],
        existing_elements: vec![("unknown", false), ("un-known", false)],
        invalid_properties: vec!["onEvent"],
        invalid_attributes: vec!["onEvent"],
        dom_schema: DomElementSchemaRegistry::new(),
    };
    let mut binding_parser = BindingParser::new(Parser::new(Lexer::new()), &schema_registry);
    let r3_result = html_ast_to_render3_ast(
        &html_nodes,
        &mut binding_parser,
        Render3ParseOptions {
            collect_comment_nodes: false,
        },
    );

    if !r3_result.errors.is_empty() && !options.ignore_error {
        let msg = r3_result
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        return Err(msg);
    }

    Ok(r3_result)
}

/// `parseR3(input)`, which must not throw.
pub fn parse_r3(input: &str) -> Render3ParseResult {
    parse_r3_with(input, ParseR3Options::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// `parseR3(input, options)`, which must not throw.
pub fn parse_r3_opts(input: &str, options: ParseR3Options) -> Render3ParseResult {
    parse_r3_with(input, options).unwrap_or_else(|e| panic!("{e}"))
}

/// Upstream `findExpression`: the first bound attribute, bound event or bound text expression
/// (searching inputs, then outputs, then children of each element-like node) whose
/// `toStringExpression` is `expr`.
pub fn find_expression<'a>(tmpl: &'a [a::Node], expr: &str) -> Option<&'a AST> {
    tmpl.iter()
        .find_map(|node| find_expression_in_node(node, expr))
}

fn find_expression_in_node<'a>(node: &'a a::Node, expr: &str) -> Option<&'a AST> {
    match node {
        a::Node::Element(n) => {
            find_expression_in_element_like(&n.inputs, &n.outputs, &n.children, expr)
        }
        a::Node::Template(n) => {
            find_expression_in_element_like(&n.inputs, &n.outputs, &n.children, expr)
        }
        a::Node::Component(n) => {
            find_expression_in_element_like(&n.inputs, &n.outputs, &n.children, expr)
        }
        a::Node::BoundText(n) => {
            (to_string_expression(&n.value.ast) == expr).then_some(&n.value.ast)
        }
        _ => None,
    }
}

/// `findExpression([...node.inputs, ...node.outputs, ...node.children], expr)`.
fn find_expression_in_element_like<'a>(
    inputs: &'a [a::BoundAttribute],
    outputs: &'a [a::BoundEvent],
    children: &'a [a::Node],
    expr: &str,
) -> Option<&'a AST> {
    inputs
        .iter()
        .find_map(|input| {
            (to_string_expression(&input.value.ast) == expr).then_some(&input.value.ast)
        })
        .or_else(|| {
            outputs.iter().find_map(|output| {
                (to_string_expression(&output.handler.ast) == expr).then_some(&output.handler.ast)
            })
        })
        .or_else(|| find_expression(children, expr))
}

/// Upstream `toStringExpression`, which throws (panics here) on unsupported expressions.
pub fn to_string_expression(expr: &AST) -> String {
    match expr {
        AST::PropertyRead(read) => match &*read.receiver {
            AST::ImplicitReceiver(_) | AST::ThisReceiver(_) => read.name.clone(),
            receiver => format!("{}.{}", to_string_expression(receiver), read.name),
        },
        AST::ImplicitReceiver(_) => String::new(),
        AST::Interpolation(interpolation) => {
            let mut str = String::from("{{");
            for (i, expression) in interpolation.expressions.iter().enumerate() {
                str += &interpolation.strings[i];
                str += &to_string_expression(expression);
            }
            str += interpolation.strings.last().map_or("", String::as_str);
            str += "}}";
            str
        }
        other => panic!("Unsupported type: {other:?}"),
    }
}
