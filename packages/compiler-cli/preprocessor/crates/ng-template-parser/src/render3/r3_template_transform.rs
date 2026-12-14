//! Conversion of the HTML AST into the Render3 template AST.
//!
//! Port of `@angular/compiler/src/render3/r3_template_transform.ts`
//! (https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_template_transform.ts).
//!
//! Upstream visits siblings with `html.visitAll(visitor, nodes, nodes)` so that `visitBlock` can
//! find the blocks connected to a block among its siblings; [`HtmlAstToIvyAst::visit_all`] does
//! the same, passing each block its index. Upstream's `processedNodes` set of node identities is
//! a set of node addresses here: the HTML AST is borrowed, unmoved, for the whole conversion.

use std::collections::{HashMap, HashSet};

use super::r3_boundaries::{create_boundary_block, is_connected_boundary_error_block};
use super::r3_content_blocks::create_content_block;
use super::r3_control_flow::{
    create_for_loop, create_if_block, create_switch_block, is_connected_for_loop_block,
    is_connected_if_loop_block,
};
use super::r3_deferred_blocks::{create_deferred_block, is_connected_defer_loop_block};
use crate::binding_parser::{BindingParser, NoTokens};
use crate::expression_parser::ast::{BindingType, ParsedEvent, ParsedProperty, ParsedVariable};
use crate::i18n::meta::I18N_ICU_VAR_PREFIX;
use crate::i18n::I18nMeta;
use crate::ml_parser::ast as html;
use crate::ml_parser::entities::NGSP_UNICODE;
use crate::ml_parser::html_whitespaces::replace_ngsp;
use crate::ml_parser::tags::{is_ng_template, split_ns_name};
use crate::parse_util::{ParseError, ParseErrorLevel, ParseSourceSpan};
use crate::render3::r3_ast as t;
use crate::template_preparser::{is_style_url_resolvable, preparse_element, PreparsedElementType};

/// The keyword prefixes of upstream's `BIND_NAME_REGEXP`
/// (`/^(?:(bind-)|(let-)|(ref-|#)|(on-)|(bindon-)|(@))(.*)$/`), in alternation order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindKeyword {
    /// Group 1 = "bind-"
    Bind,
    /// Group 2 = "let-"
    Let,
    /// Group 3 = "ref-/#"
    Ref,
    /// Group 4 = "on-"
    On,
    /// Group 5 = "bindon-"
    Bindon,
    /// Group 6 = "@"
    At,
}

/// Matches upstream's `BIND_NAME_REGEXP`: the keyword, its prefix text and group 7 (the
/// identifier after it).
fn match_bind_name(name: &str) -> Option<(BindKeyword, &str, &str)> {
    const PREFIXES: [(&str, BindKeyword); 7] = [
        ("bind-", BindKeyword::Bind),
        ("let-", BindKeyword::Let),
        ("ref-", BindKeyword::Ref),
        ("#", BindKeyword::Ref),
        ("on-", BindKeyword::On),
        ("bindon-", BindKeyword::Bindon),
        ("@", BindKeyword::At),
    ];
    let (prefix, keyword) = PREFIXES
        .iter()
        .find(|(prefix, _)| name.starts_with(prefix))?;
    let identifier = &name[prefix.len()..];
    // `(.*)$`: `.` does not match line terminators.
    if identifier.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some((*keyword, prefix, identifier))
}

/// Upstream `BINDING_DELIMS`.
struct BindingDelims {
    start: &'static str,
    end: &'static str,
}

const BANANA_BOX: BindingDelims = BindingDelims {
    start: "[(",
    end: ")]",
};
const PROPERTY: BindingDelims = BindingDelims {
    start: "[",
    end: "]",
};
const EVENT: BindingDelims = BindingDelims {
    start: "(",
    end: ")",
};

const TEMPLATE_ATTR_PREFIX: &str = "*";

// TODO(crisbeto): any other tag names that shouldn't be allowed here?
const UNSUPPORTED_SELECTORLESS_TAGS: [&str; 6] = [
    "link",
    "style",
    "script",
    "ng-template",
    "ng-container",
    "ng-content",
];

// TODO(crisbeto): any other attributes that should not be allowed here?
const UNSUPPORTED_SELECTORLESS_DIRECTIVE_ATTRS: [&str; 2] = ["ngProjectAs", "ngNonBindable"];

/// Result of the html AST to Ivy AST transformation.
#[derive(Debug, Clone)]
pub struct Render3ParseResult {
    pub nodes: Vec<t::Node>,
    pub errors: Vec<ParseError>,
    pub styles: Vec<String>,
    pub style_urls: Vec<String>,
    pub ng_content_selectors: Vec<String>,
    /// Will be defined if `Render3ParseOptions::collect_comment_nodes` is true.
    pub comment_nodes: Option<Vec<t::Comment>>,
}

/// Upstream `Render3ParseOptions`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Render3ParseOptions {
    pub collect_comment_nodes: bool,
}

/// The node (if any) and errors produced by a block creation function
/// (upstream `{node: T | null; errors: ParseError[]}`).
pub struct CreateResult<N> {
    pub node: Option<N>,
    pub errors: Vec<ParseError>,
}

/// Upstream `htmlAstToRender3Ast`.
pub fn html_ast_to_render3_ast(
    html_nodes: &[html::Node],
    binding_parser: &mut BindingParser<'_>,
    options: Render3ParseOptions,
) -> Render3ParseResult {
    let mut transformer = HtmlAstToIvyAst::new(binding_parser, options);
    let ivy_nodes = transformer.visit_all(html_nodes);

    // Errors might originate in either the binding parser or the html to ivy transformer.
    let HtmlAstToIvyAst {
        errors,
        styles,
        style_urls,
        ng_content_selectors,
        comment_nodes,
        binding_parser,
        ..
    } = transformer;
    let mut all_errors = binding_parser.errors.clone();
    all_errors.extend(errors);

    Render3ParseResult {
        nodes: ivy_nodes,
        errors: all_errors,
        style_urls,
        styles,
        ng_content_selectors,
        comment_nodes: options.collect_comment_nodes.then_some(comment_nodes),
    }
}

/// The attributes of an element sorted into their binding kinds (the result of upstream's
/// `prepareAttributes`).
struct PreparedAttributes {
    attributes: Vec<t::TextAttribute>,
    bound_events: Vec<t::BoundEvent>,
    references: Vec<t::Reference>,
    variables: Vec<t::Variable>,
    template_variables: Vec<t::Variable>,
    element_has_inline_template: bool,
    parsed_properties: Vec<ParsedProperty>,
    template_parsed_properties: Vec<ParsedProperty>,
    i18n_attrs_meta: Option<HashMap<String, I18nMeta>>,
}

/// Upstream `HtmlAstToIvyAst`.
pub struct HtmlAstToIvyAst<'p, 'r> {
    pub errors: Vec<ParseError>,
    pub styles: Vec<String>,
    pub style_urls: Vec<String>,
    pub ng_content_selectors: Vec<String>,
    /// This array will be populated if `Render3ParseOptions::collect_comment_nodes` is true.
    pub comment_nodes: Vec<t::Comment>,
    in_i18n_block: bool,

    /// Keeps track of the nodes that have been processed already when previous nodes were
    /// visited. These are typically blocks connected to other blocks or text nodes between
    /// connected blocks. Holds the addresses of the `html::Block`/`html::Text` nodes.
    processed_nodes: HashSet<usize>,

    binding_parser: &'p mut BindingParser<'r>,
    options: Render3ParseOptions,
}

/// The identity of a borrowed HTML node, for `processedNodes`.
fn node_identity<T>(node: &T) -> usize {
    node as *const T as usize
}

/// Upstream `isI18nRootNode` (template/pipeline/src/ingest.ts): whether the i18n meta is a root
/// `Message`.
pub fn is_i18n_root_node(meta: Option<&I18nMeta>) -> bool {
    matches!(meta, Some(I18nMeta::Message(_)))
}

impl<'p, 'r> HtmlAstToIvyAst<'p, 'r> {
    pub fn new(binding_parser: &'p mut BindingParser<'r>, options: Render3ParseOptions) -> Self {
        Self {
            errors: Vec::new(),
            styles: Vec::new(),
            style_urls: Vec::new(),
            ng_content_selectors: Vec::new(),
            comment_nodes: Vec::new(),
            in_i18n_block: false,
            processed_nodes: HashSet::new(),
            binding_parser,
            options,
        }
    }

    /// The binding parser upstream passes alongside the visitor to the block creators.
    pub fn binding_parser(&mut self) -> &mut BindingParser<'r> {
        self.binding_parser
    }

    /// Upstream `html.visitAll(this, nodes, nodes)`: visits siblings, dropping the null results.
    pub fn visit_all(&mut self, nodes: &[html::Node]) -> Vec<t::Node> {
        let mut result = Vec::new();
        for (index, node) in nodes.iter().enumerate() {
            let visited = match node {
                html::Node::Element(element) => self.visit_element(element),
                html::Node::Text(text) => self.visit_text(text),
                html::Node::Comment(comment) => self.visit_comment(comment),
                html::Node::Expansion(expansion) => {
                    self.visit_expansion(expansion).map(t::Node::Icu)
                }
                html::Node::Block(block) => self.visit_block(block, nodes, index),
                html::Node::LetDeclaration(decl) => {
                    Some(t::Node::LetDeclaration(self.visit_let_declaration(decl)))
                }
                html::Node::Component(component) => self.visit_component(component),
            };
            result.extend(visited);
        }
        result
    }

    // HTML visitor
    fn visit_element(&mut self, element: &html::Element) -> Option<t::Node> {
        let is_i18n_root_element = is_i18n_root_node(element.i18n.as_ref());
        if is_i18n_root_element {
            if self.in_i18n_block {
                self.report_error(
                    "Cannot mark an element as translatable inside of a translatable section. Please remove the nested i18n marker.",
                    &element.source_span,
                    ParseErrorLevel::Error,
                );
            }
            self.in_i18n_block = true;
        }
        let preparsed_element = preparse_element(element);
        if preparsed_element.element_type == PreparsedElementType::Script {
            return None;
        } else if preparsed_element.element_type == PreparsedElementType::Style {
            if let Some(contents) = text_contents(element) {
                self.styles.push(contents.to_string());
            }
            return None;
        } else if preparsed_element.element_type == PreparsedElementType::Stylesheet
            && is_style_url_resolvable(preparsed_element.href_attr.as_deref())
        {
            self.style_urls
                .push(preparsed_element.href_attr.clone().unwrap_or_default());
            return None;
        }

        // Whether the element is a `<ng-template>`
        let is_template_element = is_ng_template(&element.name);
        let PreparedAttributes {
            attributes,
            bound_events,
            references,
            variables,
            template_variables,
            element_has_inline_template,
            parsed_properties,
            template_parsed_properties,
            i18n_attrs_meta,
        } = self.prepare_attributes(&element.attrs, is_template_element);

        let directives = self.extract_directives(&element.directives, Some(&element.name));
        let children: Vec<t::Node> = if preparsed_element.non_bindable {
            // The `NonBindableVisitor` may need to return an array of nodes for blocks so we need
            // to flatten the array here.
            NonBindableVisitor.visit_all(&element.children)
        } else {
            self.visit_all(&element.children)
        };

        let mut parsed_element: t::Node;
        if preparsed_element.element_type == PreparsedElementType::NgContent {
            let selector = preparsed_element.select_attr.clone();
            let attrs: Vec<t::TextAttribute> = element
                .attrs
                .iter()
                .map(|attr| self.visit_attribute(attr))
                .collect();
            parsed_element = t::Node::Content(t::Content {
                selector: selector.clone(),
                attributes: attrs,
                children,
                is_self_closing: element.is_self_closing,
                source_span: element.source_span.clone(),
                start_source_span: element.start_source_span.clone(),
                end_source_span: element.end_source_span.clone(),
                i18n: element.i18n.clone(),
            });
            self.ng_content_selectors.push(selector);
        } else if is_template_element {
            // `<ng-template>`
            let attrs = self.categorize_property_attributes(
                Some(&element.name),
                parsed_properties,
                i18n_attrs_meta.as_ref(),
            );

            parsed_element = t::Node::Template(t::Template {
                tag_name: Some(element.name.clone()),
                attributes,
                inputs: attrs.bound,
                outputs: bound_events,
                directives,
                // No template attributes.
                template_attrs: Vec::new(),
                children,
                references,
                variables,
                is_self_closing: element.is_self_closing,
                source_span: element.source_span.clone(),
                start_source_span: element.start_source_span.clone(),
                end_source_span: element.end_source_span.clone(),
                i18n: element.i18n.clone(),
            });
        } else {
            let attrs = self.categorize_property_attributes(
                Some(&element.name),
                parsed_properties,
                i18n_attrs_meta.as_ref(),
            );

            if element.name == "ng-container" {
                for bound in &attrs.bound {
                    if bound.type_ == BindingType::Attribute {
                        self.report_error(
                            "Attribute bindings are not supported on ng-container. Use property bindings instead.",
                            &bound.source_span,
                            ParseErrorLevel::Error,
                        );
                    }
                }
            }

            parsed_element = t::Node::Element(t::Element {
                name: element.name.clone(),
                attributes,
                inputs: attrs.bound,
                outputs: bound_events,
                directives,
                children,
                references,
                is_self_closing: element.is_self_closing,
                source_span: element.source_span.clone(),
                start_source_span: element.start_source_span.clone(),
                end_source_span: element.end_source_span.clone(),
                is_void: element.is_void,
                i18n: element.i18n.clone(),
            });
        }

        if self.options.collect_comment_nodes {
            for comment in &element.comments {
                self.comment_nodes.push(t::Comment {
                    value: comment.value.clone(),
                    source_span: comment.source_span.clone(),
                });
            }
        }

        if element_has_inline_template {
            // If this node is an inline-template (e.g. has *ngFor) then we need to create a
            // template node that contains this node.
            parsed_element = self.wrap_in_template(
                parsed_element,
                template_parsed_properties,
                template_variables,
                i18n_attrs_meta.as_ref(),
                is_template_element,
                is_i18n_root_element,
            );
        }
        if is_i18n_root_element {
            self.in_i18n_block = false;
        }
        Some(parsed_element)
    }

    fn visit_attribute(&self, attribute: &html::Attribute) -> t::TextAttribute {
        text_attribute_from_html(attribute)
    }

    fn visit_text(&mut self, text: &html::Text) -> Option<t::Node> {
        if self.processed_nodes.contains(&node_identity(text)) {
            return None;
        }
        // `visit_text_with_interpolation` runs `replace_ngsp`, turning 3-byte UTF-8 `\u{E500}`
        // into 1-byte `" "`. Adjust any token carrying `\u{E500}` so `get_index_map_for_original_template`
        // computes decoded byte offsets matching `value_no_ngsp` while preserving original
        // template byte lengths (e.g. 6 bytes for `&ngsp;`).
        if text.value.contains(NGSP_UNICODE) {
            let adjusted_tokens: Vec<crate::ml_parser::tokens::Token> = text
                .tokens
                .iter()
                .map(|tok| {
                    if tok.parts.first().is_some_and(|p| p.contains(NGSP_UNICODE)) {
                        if tok.type_ == crate::ml_parser::tokens::TokenType::EncodedEntity {
                            let mut parts = tok.parts.clone();
                            parts[0] = replace_ngsp(&parts[0]);
                            crate::ml_parser::tokens::Token::new(
                                tok.type_,
                                parts,
                                tok.source_span.clone(),
                            )
                        } else {
                            crate::ml_parser::tokens::Token::new(
                                crate::ml_parser::tokens::TokenType::EncodedEntity,
                                vec![replace_ngsp(&tok.parts[0]), tok.parts[0].clone()],
                                tok.source_span.clone(),
                            )
                        }
                    } else {
                        tok.clone()
                    }
                })
                .collect();
            return Some(self.visit_text_with_interpolation(
                &text.value,
                &text.source_span,
                Some(&adjusted_tokens),
                text.i18n.clone(),
            ));
        }
        Some(self.visit_text_with_interpolation(
            &text.value,
            &text.source_span,
            Some(&text.tokens),
            text.i18n.clone(),
        ))
    }

    fn visit_expansion(&mut self, expansion: &html::Expansion) -> Option<t::Icu> {
        // Do not generate Icu in case it was created outside of i18n block in a template.
        let meta = expansion.i18n.as_ref()?;
        let I18nMeta::Message(message) = meta else {
            // Upstream throws: the i18n meta pass always attaches a `Message` to an ICU.
            panic!(
                "Invalid type \"{}\" for \"i18n\" property of {}. Expected a \"Message\"",
                "Node", expansion.source_span
            );
        };
        let mut vars: Vec<(String, t::BoundText)> = Vec::new();
        let mut placeholders: Vec<(String, t::IcuPlaceholder)> = Vec::new();
        // Extract VARs from ICUs - we process them separately while assembling resulting message
        // via goog.getMsg function, since we need to pass them to top-level goog.getMsg call.
        for (key, value) in message.placeholders.iter() {
            if key.starts_with(I18N_ICU_VAR_PREFIX) {
                // Currently when the `plural` or `select` keywords in an ICU contain trailing
                // spaces (e.g. `{count, select , ...}`), these spaces are also included into the
                // key names in ICU vars (e.g. "VAR_SELECT "). These trailing spaces are not
                // desirable, since they will later be converted into `_` symbols while
                // normalizing placeholder names, which might lead to mismatches at runtime (i.e.
                // placeholder will not be replaced with the correct value).
                let formatted_key = crate::util::js_trim(key).to_string();

                let ast = self
                    .binding_parser
                    .parse_interpolation_expression(&value.text, &value.source_span);

                js_object_set(
                    &mut vars,
                    formatted_key,
                    t::BoundText {
                        value: ast,
                        source_span: value.source_span.clone(),
                        i18n: None,
                    },
                );
            } else {
                let placeholder = match self.visit_text_with_interpolation::<NoTokens>(
                    &value.text,
                    &value.source_span,
                    None,
                    None,
                ) {
                    t::Node::BoundText(bound) => t::IcuPlaceholder::BoundText(bound),
                    t::Node::Text(text) => t::IcuPlaceholder::Text(text),
                    _ => unreachable!("_visitTextWithInterpolation returns Text or BoundText"),
                };
                js_object_set(&mut placeholders, key.to_string(), placeholder);
            }
        }
        Some(t::Icu {
            vars,
            placeholders,
            source_span: expansion.source_span.clone(),
            i18n: Some(meta.clone()),
        })
    }

    fn visit_comment(&mut self, comment: &html::Comment) -> Option<t::Node> {
        if self.options.collect_comment_nodes {
            self.comment_nodes.push(t::Comment {
                value: comment.value.clone().unwrap_or_default(),
                source_span: comment.source_span.clone(),
            });
        }
        None
    }

    fn visit_let_declaration(&mut self, decl: &html::LetDeclaration) -> t::LetDeclaration {
        let value = self.binding_parser.parse_binding(
            &decl.value,
            false,
            &decl.value_span,
            decl.value_span.start.offset,
        );

        if value.errors.is_empty() && value.ast.is_empty_expr() {
            self.report_error(
                "@let declaration value cannot be empty",
                &decl.value_span,
                ParseErrorLevel::Error,
            );
        }

        t::LetDeclaration {
            name: decl.name.clone(),
            value,
            source_span: decl.source_span.clone(),
            name_span: decl.name_span.clone(),
            value_span: decl.value_span.clone(),
        }
    }

    fn visit_component(&mut self, component: &html::Component) -> Option<t::Node> {
        let is_i18n_root_element = is_i18n_root_node(component.i18n.as_ref());
        if is_i18n_root_element {
            if self.in_i18n_block {
                self.report_error(
                    "Cannot mark a component as translatable inside of a translatable section. Please remove the nested i18n marker.",
                    &component.source_span,
                    ParseErrorLevel::Error,
                );
            }
            self.in_i18n_block = true;
        }

        if let Some(tag_name) = &component.tag_name {
            if UNSUPPORTED_SELECTORLESS_TAGS.contains(&tag_name.as_str()) {
                self.report_error(
                    &format!("Tag name \"{tag_name}\" cannot be used as a component tag"),
                    &component.start_source_span,
                    ParseErrorLevel::Error,
                );
                return None;
            }
        }

        let PreparedAttributes {
            attributes,
            bound_events,
            references,
            template_variables,
            element_has_inline_template,
            parsed_properties,
            template_parsed_properties,
            i18n_attrs_meta,
            ..
        } = self.prepare_attributes(&component.attrs, false);

        self.validate_selectorless_references(&references);

        let directives =
            self.extract_directives(&component.directives, component.tag_name.as_deref());
        let children: Vec<t::Node> = if component
            .attrs
            .iter()
            .any(|attr| attr.name == "ngNonBindable")
        {
            // The `NonBindableVisitor` may need to return an array of nodes for blocks so we need
            // to flatten the array here.
            NonBindableVisitor.visit_all(&component.children)
        } else {
            self.visit_all(&component.children)
        };

        let attrs = self.categorize_property_attributes(
            component.tag_name.as_deref(),
            parsed_properties,
            i18n_attrs_meta.as_ref(),
        );

        let mut node = t::Node::Component(t::Component {
            component_name: component.component_name.clone(),
            tag_name: component.tag_name.clone(),
            full_name: component.full_name.clone(),
            attributes,
            inputs: attrs.bound,
            outputs: bound_events,
            directives,
            children,
            references,
            is_self_closing: component.is_self_closing,
            source_span: component.source_span.clone(),
            start_source_span: component.start_source_span.clone(),
            end_source_span: component.end_source_span.clone(),
            i18n: component.i18n.clone(),
        });

        if self.options.collect_comment_nodes {
            for comment in &component.comments {
                self.comment_nodes.push(t::Comment {
                    value: comment.value.clone(),
                    source_span: comment.source_span.clone(),
                });
            }
        }

        if element_has_inline_template {
            node = self.wrap_in_template(
                node,
                template_parsed_properties,
                template_variables,
                i18n_attrs_meta.as_ref(),
                false,
                is_i18n_root_element,
            );
        }
        if is_i18n_root_element {
            self.in_i18n_block = false;
        }
        Some(node)
    }

    fn visit_block(
        &mut self,
        block: &html::Block,
        context: &[html::Node],
        index: usize,
    ) -> Option<t::Node> {
        // Connected blocks may have been processed as a part of the previous block.
        if self.processed_nodes.contains(&node_identity(block)) {
            return None;
        }

        let result: CreateResult<t::Node> = match block.name.as_str() {
            "defer" => {
                let connected =
                    self.find_connected_blocks(index, context, is_connected_defer_loop_block);
                map_result(
                    create_deferred_block(block, &connected, self),
                    t::Node::DeferredBlock,
                )
            }

            "switch" => map_result(create_switch_block(block, self), t::Node::SwitchBlock),

            "content" => map_result(create_content_block(block, self), t::Node::ContentBlock),

            "for" => {
                let connected =
                    self.find_connected_blocks(index, context, is_connected_for_loop_block);
                map_result(
                    create_for_loop(block, &connected, self),
                    t::Node::ForLoopBlock,
                )
            }

            "if" => {
                let connected =
                    self.find_connected_blocks(index, context, is_connected_if_loop_block);
                map_result(create_if_block(block, &connected, self), t::Node::IfBlock)
            }

            "boundary" => {
                let connected =
                    self.find_connected_blocks(index, context, is_connected_boundary_error_block);
                map_result(
                    create_boundary_block(block, &connected, self),
                    t::Node::BoundaryBlock,
                )
            }

            _ => {
                let error_message = if is_connected_boundary_error_block(&block.name) {
                    self.processed_nodes.insert(node_identity(block));
                    format!(
                        "@{} block can only be used after an @defer or @boundary block.",
                        block.name
                    )
                } else if is_connected_defer_loop_block(&block.name) {
                    self.processed_nodes.insert(node_identity(block));
                    format!(
                        "@{} block can only be used after an @defer block.",
                        block.name
                    )
                } else if is_connected_for_loop_block(&block.name) {
                    self.processed_nodes.insert(node_identity(block));
                    format!(
                        "@{} block can only be used after an @for block.",
                        block.name
                    )
                } else if is_connected_if_loop_block(&block.name) {
                    self.processed_nodes.insert(node_identity(block));
                    format!(
                        "@{} block can only be used after an @if or @else if block.",
                        block.name
                    )
                } else {
                    format!("Unrecognized block @{}.", block.name)
                };

                CreateResult {
                    node: Some(t::Node::UnknownBlock(t::UnknownBlock {
                        name: block.name.clone(),
                        source_span: block.source_span.clone(),
                        name_span: block.name_span.clone(),
                    })),
                    errors: vec![ParseError::new(block.source_span.clone(), error_message)],
                }
            }
        };

        self.errors.extend(result.errors);
        result.node
    }

    fn find_connected_blocks<'n>(
        &mut self,
        primary_block_index: usize,
        siblings: &'n [html::Node],
        predicate: fn(&str) -> bool,
    ) -> Vec<&'n html::Block> {
        let mut related_blocks: Vec<&html::Block> = Vec::new();

        for node in &siblings[primary_block_index + 1..] {
            match node {
                // Skip over comments.
                html::Node::Comment(_) => continue,
                // Ignore empty text nodes between blocks.
                html::Node::Text(text) if crate::util::js_trim(&text.value).is_empty() => {
                    // Add the text node to the processed nodes since we don't want
                    // it to be generated between the connected nodes.
                    self.processed_nodes.insert(node_identity(text));
                    continue;
                }
                // Stop searching as soon as we hit a non-block node or a block that is unrelated.
                html::Node::Block(block) if predicate(&block.name) => {
                    related_blocks.push(block);
                    self.processed_nodes.insert(node_identity(block));
                }
                _ => break,
            }
        }

        related_blocks
    }

    /// Splits up the property attributes depending on whether they're static or bound.
    fn categorize_property_attributes(
        &mut self,
        element_name: Option<&str>,
        properties: Vec<ParsedProperty>,
        i18n_props_meta: Option<&HashMap<String, I18nMeta>>,
    ) -> CategorizedAttributes {
        let mut bound: Vec<t::BoundAttribute> = Vec::new();
        let mut literal: Vec<t::TextAttribute> = Vec::new();

        for prop in properties {
            let i18n = i18n_props_meta.and_then(|m| m.get(&prop.name)).cloned();
            if prop.is_literal() {
                literal.push(t::TextAttribute {
                    name: prop.name.clone(),
                    value: prop.expression.source.clone().unwrap_or_default(),
                    source_span: prop.source_span.clone(),
                    key_span: Some(prop.key_span.clone()),
                    value_span: prop.value_span.clone(),
                    i18n,
                });
            } else {
                let is_attr = prop.name.starts_with("attr.");
                let attr_name = if is_attr {
                    &prop.name[5..]
                } else {
                    prop.name.as_str()
                };
                let (ns, ns_local_name) = split_ns_name(attr_name, false)
                    .expect("split_ns_name is infallible when not fatal");
                let local_name = match attr_name.rfind(':') {
                    Some(colon_idx) => &attr_name[colon_idx + 1..],
                    None => attr_name,
                };
                let is_colon_or_on = (is_attr && attr_name.starts_with(':'))
                    || (ns.is_none() && attr_name.starts_with(':'))
                    || (is_attr && local_name.to_lowercase().starts_with("on"))
                    || (ns.is_some() && ns_local_name.to_lowercase().starts_with("on"));
                let bep = self.binding_parser.create_bound_element_property(
                    element_name,
                    prop,
                    /* skip_validation */ !is_colon_or_on,
                    /* map_property_name */ false,
                );
                bound.push(t::BoundAttribute::from_bound_element_property(bep, i18n));
            }
        }

        CategorizedAttributes { bound, literal }
    }

    fn prepare_attributes(
        &mut self,
        attrs: &[html::Attribute],
        is_template_element: bool,
    ) -> PreparedAttributes {
        let mut parsed_properties: Vec<ParsedProperty> = Vec::new();
        let mut bound_events: Vec<t::BoundEvent> = Vec::new();
        let mut variables: Vec<t::Variable> = Vec::new();
        let mut references: Vec<t::Reference> = Vec::new();
        let mut attributes: Vec<t::TextAttribute> = Vec::new();
        let mut template_parsed_properties: Vec<ParsedProperty> = Vec::new();
        let mut template_variables: Vec<t::Variable> = Vec::new();
        let mut i18n_attrs_meta: Option<HashMap<String, I18nMeta>> = None;

        // Whether the element has any *-attribute
        let mut element_has_inline_template = false;

        for attribute in attrs {
            let starts_with_colon = match &attribute.key_span {
                Some(key_span) => key_span.to_string().starts_with(':'),
                None => {
                    attribute.name.starts_with(':')
                        && split_ns_name(&attribute.name, false)
                            .expect("split_ns_name is infallible when not fatal")
                            .0
                            .is_none()
                }
            };
            if starts_with_colon {
                // Attributes starting with a colon are already reported as errors by the HTML
                // parser. Skip them here to avoid duplicate errors or downstream failures in
                // `split_ns_name`.
                continue;
            }

            let mut has_binding = false;

            // `*attr` defines template bindings
            let mut is_template_binding = false;

            if let Some(i18n) = &attribute.i18n {
                i18n_attrs_meta
                    .get_or_insert_with(HashMap::new)
                    .insert(attribute.name.clone(), i18n.clone());
            }

            if let Some(template_key) = attribute.name.strip_prefix(TEMPLATE_ATTR_PREFIX) {
                // *-attributes
                if element_has_inline_template {
                    self.report_error(
                        "Can't have multiple template bindings on one element. Use only one attribute prefixed with *",
                        &attribute.source_span,
                        ParseErrorLevel::Error,
                    );
                }
                is_template_binding = true;
                element_has_inline_template = true;
                let template_value = &attribute.value;

                let mut parsed_variables: Vec<ParsedVariable> = Vec::new();
                let absolute_value_offset = match &attribute.value_span {
                    Some(value_span) => value_span.full_start.offset,
                    // If there is no value span the attribute does not have a value, like `attr`
                    // in `<div attr></div>`. In this case, point to one character beyond the last
                    // character of the attribute name.
                    None => attribute.source_span.full_start.offset + attribute.name.len(),
                };

                self.binding_parser.parse_inline_template_binding(
                    template_key,
                    template_value,
                    &attribute.source_span,
                    absolute_value_offset,
                    &mut Vec::new(),
                    &mut template_parsed_properties,
                    &mut parsed_variables,
                    /* is_ivy_ast */ true,
                );
                template_variables.extend(parsed_variables.into_iter().map(|v| t::Variable {
                    name: v.name,
                    value: v.value,
                    source_span: v.source_span,
                    key_span: v.key_span,
                    value_span: v.value_span,
                }));
            } else {
                // Check for variables, events, property bindings, interpolation
                has_binding = self.parse_attribute(
                    is_template_element,
                    attribute,
                    &mut Vec::new(),
                    &mut parsed_properties,
                    &mut bound_events,
                    &mut variables,
                    &mut references,
                );
            }

            if !has_binding && !is_template_binding {
                // Don't include the bindings as attributes as well in the AST.
                attributes.push(self.visit_attribute(attribute));
            }
        }

        PreparedAttributes {
            attributes,
            bound_events,
            references,
            variables,
            template_variables,
            element_has_inline_template,
            parsed_properties,
            template_parsed_properties,
            i18n_attrs_meta,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn parse_attribute(
        &mut self,
        is_template_element: bool,
        attribute: &html::Attribute,
        matchable_attributes: &mut Vec<(String, String)>,
        parsed_properties: &mut Vec<ParsedProperty>,
        bound_events: &mut Vec<t::BoundEvent>,
        variables: &mut Vec<t::Variable>,
        references: &mut Vec<t::Reference>,
    ) -> bool {
        let name = attribute.name.as_str();
        let value = attribute.value.as_str();
        let src_span = &attribute.source_span;
        let absolute_offset = match &attribute.value_span {
            Some(value_span) => value_span.full_start.offset,
            None => src_span.full_start.offset,
        };

        fn create_key_span(
            src_span: &ParseSourceSpan,
            prefix: &str,
            identifier: &str,
        ) -> ParseSourceSpan {
            // We need to adjust the start location for the keySpan to account for the removed
            // 'data-' prefix from `normalizeAttributeName`.
            let key_span_start = src_span.start.move_by(prefix.len() as isize);
            let key_span_end = key_span_start.move_by(identifier.len() as isize);
            ParseSourceSpan::with_full_start(
                key_span_start.clone(),
                key_span_end,
                key_span_start,
                Some(identifier.to_string()),
            )
        }

        if let Some((keyword, prefix, identifier)) = match_bind_name(name) {
            match keyword {
                BindKeyword::Bind => {
                    #[cfg(not(feature = "g3"))]
                    {
                        let key_span = create_key_span(src_span, prefix, identifier);
                        self.binding_parser.parse_property_binding(
                            identifier,
                            value,
                            false,
                            false,
                            src_span,
                            absolute_offset,
                            attribute.value_span.as_ref(),
                            matchable_attributes,
                            parsed_properties,
                            &key_span,
                        );
                    }
                }
                BindKeyword::Let => {
                    if is_template_element {
                        let key_span = create_key_span(src_span, prefix, identifier);
                        self.parse_variable(
                            identifier,
                            value,
                            src_span,
                            key_span,
                            attribute.value_span.clone(),
                            variables,
                        );
                    } else {
                        self.report_error(
                            "\"let-\" is only supported on ng-template elements.",
                            src_span,
                            ParseErrorLevel::Error,
                        );
                    }
                }
                BindKeyword::Ref => {
                    let key_span = create_key_span(src_span, prefix, identifier);
                    self.parse_reference(
                        identifier,
                        value,
                        src_span,
                        key_span,
                        attribute.value_span.clone(),
                        references,
                    );
                }
                BindKeyword::On => {
                    #[cfg(not(feature = "g3"))]
                    {
                        let mut events: Vec<ParsedEvent> = Vec::new();
                        let key_span = create_key_span(src_span, prefix, identifier);
                        self.binding_parser.parse_event(
                            identifier,
                            value,
                            /* is_assignment_event */ false,
                            src_span,
                            attribute.value_span.as_ref().unwrap_or(src_span),
                            matchable_attributes,
                            &mut events,
                            &key_span,
                        );
                        add_events(events, bound_events);
                    }
                }
                BindKeyword::Bindon => {
                    #[cfg(not(feature = "g3"))]
                    {
                        let key_span = create_key_span(src_span, prefix, identifier);
                        self.binding_parser.parse_property_binding(
                            identifier,
                            value,
                            false,
                            true,
                            src_span,
                            absolute_offset,
                            attribute.value_span.as_ref(),
                            matchable_attributes,
                            parsed_properties,
                            &key_span,
                        );
                        self.parse_assignment_event(
                            identifier,
                            value,
                            src_span,
                            attribute.value_span.as_ref(),
                            matchable_attributes,
                            bound_events,
                            &key_span,
                            absolute_offset,
                        );
                    }
                }
                BindKeyword::At => {
                    let key_span = create_key_span(src_span, "", name);
                    self.binding_parser.parse_literal_attr(
                        name,
                        Some(value),
                        src_span,
                        absolute_offset,
                        attribute.value_span.as_ref(),
                        matchable_attributes,
                        parsed_properties,
                        &key_span,
                    );
                }
            }
            return true;
        }

        // We didn't see a kw-prefixed property binding, but we have not yet checked
        // for the []/()/[()] syntax.
        let delims = if name.starts_with(BANANA_BOX.start) {
            Some(&BANANA_BOX)
        } else if name.starts_with(PROPERTY.start) {
            Some(&PROPERTY)
        } else if name.starts_with(EVENT.start) {
            Some(&EVENT)
        } else {
            None
        };
        if let Some(delims) = delims.filter(|delims| {
            // NOTE: older versions of the parser would match a start/end delimited
            // binding iff the property name was terminated by the ending delimiter
            // and the identifier in the binding was non-empty.
            // TODO(ayazhafiz): update this to handle malformed bindings.
            name.ends_with(delims.end) && name.len() > delims.start.len() + delims.end.len()
        }) {
            let identifier = &name[delims.start.len()..name.len() - delims.end.len()];
            let key_span = create_key_span(src_span, delims.start, identifier);
            if delims.start == BANANA_BOX.start {
                self.binding_parser.parse_property_binding(
                    identifier,
                    value,
                    false,
                    true,
                    src_span,
                    absolute_offset,
                    attribute.value_span.as_ref(),
                    matchable_attributes,
                    parsed_properties,
                    &key_span,
                );
                self.parse_assignment_event(
                    identifier,
                    value,
                    src_span,
                    attribute.value_span.as_ref(),
                    matchable_attributes,
                    bound_events,
                    &key_span,
                    absolute_offset,
                );
            } else if delims.start == PROPERTY.start {
                self.binding_parser.parse_property_binding(
                    identifier,
                    value,
                    false,
                    false,
                    src_span,
                    absolute_offset,
                    attribute.value_span.as_ref(),
                    matchable_attributes,
                    parsed_properties,
                    &key_span,
                );
            } else {
                let mut events: Vec<ParsedEvent> = Vec::new();
                self.binding_parser.parse_event(
                    identifier,
                    value,
                    /* is_assignment_event */ false,
                    src_span,
                    attribute.value_span.as_ref().unwrap_or(src_span),
                    matchable_attributes,
                    &mut events,
                    &key_span,
                );
                add_events(events, bound_events);
            }

            return true;
        }

        // No explicit binding found.
        let key_span = create_key_span(src_span, "" /* prefix */, name);
        self.binding_parser.parse_property_interpolation(
            name,
            value,
            src_span,
            attribute.value_span.as_ref(),
            matchable_attributes,
            parsed_properties,
            &key_span,
            attribute.value_tokens.as_deref(),
        )
    }

    fn extract_directives(
        &mut self,
        node_directives: &[html::Directive],
        element_name: Option<&str>,
    ) -> Vec<t::Directive> {
        let mut directives: Vec<t::Directive> = Vec::new();
        let mut seen_directives: HashSet<String> = HashSet::new();

        for directive in node_directives {
            let mut invalid = false;

            for attr in &directive.attrs {
                if attr.name.starts_with(TEMPLATE_ATTR_PREFIX) {
                    invalid = true;
                    self.report_error(
                        &format!(
                            "Shorthand template syntax \"{}\" is not supported inside a directive context",
                            attr.name
                        ),
                        &attr.source_span,
                        ParseErrorLevel::Error,
                    );
                } else if UNSUPPORTED_SELECTORLESS_DIRECTIVE_ATTRS.contains(&attr.name.as_str()) {
                    invalid = true;
                    self.report_error(
                        &format!(
                            "Attribute \"{}\" is not supported in a directive context",
                            attr.name
                        ),
                        &attr.source_span,
                        ParseErrorLevel::Error,
                    );
                }
            }

            if !invalid && seen_directives.contains(&directive.name) {
                invalid = true;
                self.report_error(
                    &format!(
                        "Cannot apply directive \"{}\" multiple times on the same element",
                        directive.name
                    ),
                    &directive.source_span,
                    ParseErrorLevel::Error,
                );
            }

            if invalid {
                continue;
            }

            let PreparedAttributes {
                attributes,
                parsed_properties,
                bound_events,
                references,
                i18n_attrs_meta,
                ..
            } = self.prepare_attributes(&directive.attrs, false);
            self.validate_selectorless_references(&references);

            let CategorizedAttributes { bound: inputs, .. } = self.categorize_property_attributes(
                element_name,
                parsed_properties,
                i18n_attrs_meta.as_ref(),
            );

            for input in &inputs {
                if input.type_ != BindingType::Property && input.type_ != BindingType::TwoWay {
                    invalid = true;
                    self.report_error(
                        "Binding is not supported in a directive context",
                        &input.source_span,
                        ParseErrorLevel::Error,
                    );
                }
            }

            if invalid {
                continue;
            }

            seen_directives.insert(directive.name.clone());
            directives.push(t::Directive {
                name: directive.name.clone(),
                attributes,
                inputs,
                outputs: bound_events,
                references,
                source_span: directive.source_span.clone(),
                start_source_span: directive.start_source_span.clone(),
                end_source_span: directive.end_source_span.clone(),
                i18n: None,
            });
        }

        directives
    }

    fn wrap_in_template(
        &mut self,
        node: t::Node,
        template_properties: Vec<ParsedProperty>,
        template_variables: Vec<t::Variable>,
        i18n_attrs_meta: Option<&HashMap<String, I18nMeta>>,
        is_template_element: bool,
        is_i18n_root_element: bool,
    ) -> t::Node {
        // We need to hoist the attributes of the node to the template for content projection
        // purposes.
        let attrs = self.categorize_property_attributes(
            Some("ng-template"),
            template_properties,
            i18n_attrs_meta,
        );
        let mut template_attrs: Vec<t::TemplateAttr> = Vec::new();
        template_attrs.extend(attrs.literal.into_iter().map(t::TemplateAttr::Text));
        template_attrs.extend(attrs.bound.into_iter().map(t::TemplateAttr::Bound));

        let mut hoisted_attributes: Vec<t::TextAttribute> = Vec::new();
        let mut hoisted_inputs: Vec<t::BoundAttribute> = Vec::new();
        let mut hoisted_outputs: Vec<t::BoundEvent> = Vec::new();

        let (node_attributes, node_inputs, node_outputs) = match &node {
            t::Node::Element(el) => (Some(&el.attributes), Some(&el.inputs), Some(&el.outputs)),
            t::Node::Component(c) => (Some(&c.attributes), Some(&c.inputs), Some(&c.outputs)),
            _ => (None, None, None),
        };
        if let (Some(attributes), Some(inputs), Some(outputs)) =
            (node_attributes, node_inputs, node_outputs)
        {
            hoisted_attributes.extend(filter_animation_attributes(attributes));
            hoisted_inputs.extend(filter_animation_inputs(inputs));
            hoisted_outputs.extend(outputs.iter().cloned());
        }

        let (node_i18n, source_span, start_source_span, end_source_span) = match &node {
            t::Node::Element(n) => (
                &n.i18n,
                &n.source_span,
                &n.start_source_span,
                &n.end_source_span,
            ),
            t::Node::Component(n) => (
                &n.i18n,
                &n.source_span,
                &n.start_source_span,
                &n.end_source_span,
            ),
            t::Node::Content(n) => (
                &n.i18n,
                &n.source_span,
                &n.start_source_span,
                &n.end_source_span,
            ),
            t::Node::Template(n) => (
                &n.i18n,
                &n.source_span,
                &n.start_source_span,
                &n.end_source_span,
            ),
            _ => unreachable!("wrapInTemplate wraps an Element, Component, Content or Template"),
        };

        // For <ng-template>s with structural directives on them, avoid passing i18n information
        // to the wrapping template to prevent unnecessary i18n instructions from being
        // generated. The necessary i18n meta information will be extracted from child elements.
        let i18n = if is_template_element && is_i18n_root_element {
            None
        } else {
            node_i18n.clone()
        };
        let name: Option<String> = match &node {
            t::Node::Component(c) => c.tag_name.clone(),
            t::Node::Template(_) => None,
            t::Node::Element(e) => Some(e.name.clone()),
            t::Node::Content(_) => Some(t::Content::NAME.to_string()),
            _ => None,
        };
        let source_span = source_span.clone();
        let start_source_span = start_source_span.clone();
        let end_source_span = end_source_span.clone();

        t::Node::Template(t::Template {
            tag_name: name,
            attributes: hoisted_attributes,
            inputs: hoisted_inputs,
            outputs: hoisted_outputs,
            // Do not copy over the directives.
            directives: Vec::new(),
            template_attrs,
            children: vec![node],
            // Do not copy over the references.
            references: Vec::new(),
            variables: template_variables,
            is_self_closing: false,
            source_span,
            start_source_span,
            end_source_span,
            i18n,
        })
    }

    fn visit_text_with_interpolation<T: crate::expression_parser::InterpolatedToken>(
        &mut self,
        value: &str,
        source_span: &ParseSourceSpan,
        interpolated_tokens: Option<&[T]>,
        i18n: Option<I18nMeta>,
    ) -> t::Node {
        let value_no_ngsp = replace_ngsp(value);
        let expr = self.binding_parser.parse_interpolation(
            &value_no_ngsp,
            source_span,
            interpolated_tokens,
        );
        match expr {
            Some(expr) => t::Node::BoundText(t::BoundText {
                value: expr,
                source_span: source_span.clone(),
                i18n,
            }),
            None => t::Node::Text(t::Text {
                value: value_no_ngsp,
                source_span: source_span.clone(),
            }),
        }
    }

    fn parse_variable(
        &mut self,
        identifier: &str,
        value: &str,
        source_span: &ParseSourceSpan,
        key_span: ParseSourceSpan,
        value_span: Option<ParseSourceSpan>,
        variables: &mut Vec<t::Variable>,
    ) {
        if identifier.contains('-') {
            self.report_error(
                "\"-\" is not allowed in variable names",
                source_span,
                ParseErrorLevel::Error,
            );
        } else if identifier.is_empty() {
            self.report_error(
                "Variable does not have a name",
                source_span,
                ParseErrorLevel::Error,
            );
        }

        variables.push(t::Variable {
            name: identifier.to_string(),
            value: value.to_string(),
            source_span: source_span.clone(),
            key_span,
            value_span,
        });
    }

    fn parse_reference(
        &mut self,
        identifier: &str,
        value: &str,
        source_span: &ParseSourceSpan,
        key_span: ParseSourceSpan,
        value_span: Option<ParseSourceSpan>,
        references: &mut Vec<t::Reference>,
    ) {
        if identifier.contains('-') {
            self.report_error(
                "\"-\" is not allowed in reference names",
                source_span,
                ParseErrorLevel::Error,
            );
        } else if identifier.is_empty() {
            self.report_error(
                "Reference does not have a name",
                source_span,
                ParseErrorLevel::Error,
            );
        } else if references
            .iter()
            .any(|reference| reference.name == identifier)
        {
            self.report_error(
                &format!("Reference \"#{identifier}\" is defined more than once"),
                source_span,
                ParseErrorLevel::Error,
            );
        }

        references.push(t::Reference {
            name: identifier.to_string(),
            value: value.to_string(),
            source_span: source_span.clone(),
            key_span,
            value_span,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn parse_assignment_event(
        &mut self,
        name: &str,
        expression: &str,
        source_span: &ParseSourceSpan,
        value_span: Option<&ParseSourceSpan>,
        target_matchable_attrs: &mut Vec<(String, String)>,
        bound_events: &mut Vec<t::BoundEvent>,
        key_span: &ParseSourceSpan,
        _absolute_offset: usize,
    ) {
        let mut events: Vec<ParsedEvent> = Vec::new();
        self.binding_parser.parse_event(
            &format!("{name}Change"),
            expression,
            /* is_assignment_event */ true,
            source_span,
            value_span.unwrap_or(source_span),
            target_matchable_attrs,
            &mut events,
            key_span,
        );
        add_events(events, bound_events);
    }

    fn validate_selectorless_references(&mut self, references: &[t::Reference]) {
        if references.is_empty() {
            return;
        }

        let mut seen_names: HashSet<&str> = HashSet::new();

        for reference in references {
            if !reference.value.is_empty() {
                self.report_error(
                    "Cannot specify a value for a local reference in this context",
                    reference
                        .value_span
                        .as_ref()
                        .unwrap_or(&reference.source_span),
                    ParseErrorLevel::Error,
                );
            } else if seen_names.contains(reference.name.as_str()) {
                self.report_error(
                    "Duplicate reference names are not allowed",
                    &reference.source_span,
                    ParseErrorLevel::Error,
                );
            } else {
                seen_names.insert(&reference.name);
            }
        }
    }

    fn report_error(
        &mut self,
        message: &str,
        source_span: &ParseSourceSpan,
        level: ParseErrorLevel,
    ) {
        self.errors
            .push(ParseError::with_level(source_span.clone(), message, level));
    }
}

/// The result of `categorizePropertyAttributes`.
struct CategorizedAttributes {
    bound: Vec<t::BoundAttribute>,
    literal: Vec<t::TextAttribute>,
}

fn map_result<N>(result: CreateResult<N>, wrap: fn(N) -> t::Node) -> CreateResult<t::Node> {
    CreateResult {
        node: result.node.map(wrap),
        errors: result.errors,
    }
}

fn filter_animation_attributes(attributes: &[t::TextAttribute]) -> Vec<t::TextAttribute> {
    attributes
        .iter()
        .filter(|a| !a.name.starts_with("animate."))
        .cloned()
        .collect()
}

fn filter_animation_inputs(attributes: &[t::BoundAttribute]) -> Vec<t::BoundAttribute> {
    attributes
        .iter()
        .filter(|a| a.type_ != BindingType::Animation)
        .cloned()
        .collect()
}

/// Upstream `obj[key] = value` on a plain object: replaces an existing key in place.
fn js_object_set<V>(entries: &mut Vec<(String, V)>, key: String, value: V) {
    match entries.iter_mut().find(|(k, _)| *k == key) {
        Some(entry) => entry.1 = value,
        None => entries.push((key, value)),
    }
}

fn text_attribute_from_html(attribute: &html::Attribute) -> t::TextAttribute {
    t::TextAttribute {
        name: attribute.name.clone(),
        value: attribute.value.clone(),
        source_span: attribute.source_span.clone(),
        key_span: attribute.key_span.clone(),
        value_span: attribute.value_span.clone(),
        i18n: attribute.i18n.clone(),
    }
}

/// Upstream `NonBindableVisitor`.
struct NonBindableVisitor;

impl NonBindableVisitor {
    /// `html.visitAll(NON_BINDABLE_VISITOR, nodes).flat(Infinity)`.
    fn visit_all(&self, nodes: &[html::Node]) -> Vec<t::Node> {
        let mut result = Vec::new();
        for node in nodes {
            match node {
                html::Node::Element(ast) => result.extend(self.visit_element(ast)),
                html::Node::Comment(_) | html::Node::Expansion(_) => {}
                html::Node::Text(text) => result.push(self.visit_text(text)),
                html::Node::Block(block) => result.extend(self.visit_block(block)),
                html::Node::LetDeclaration(decl) => result.push(self.visit_let_declaration(decl)),
                html::Node::Component(ast) => result.push(self.visit_component(ast)),
            }
        }
        result
    }

    fn visit_element(&self, ast: &html::Element) -> Option<t::Node> {
        let preparsed_element = preparse_element(ast);
        if matches!(
            preparsed_element.element_type,
            PreparsedElementType::Script
                | PreparsedElementType::Style
                | PreparsedElementType::Stylesheet
        ) {
            // Skipping <script> for security reasons
            // Skipping <style> and stylesheets as we already processed them
            // in the StyleCompiler
            return None;
        }

        let children = self.visit_all(&ast.children);
        Some(t::Node::Element(t::Element {
            name: ast.name.clone(),
            attributes: ast.attrs.iter().map(text_attribute_from_html).collect(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            directives: Vec::new(),
            children,
            references: Vec::new(),
            is_self_closing: ast.is_self_closing,
            source_span: ast.source_span.clone(),
            start_source_span: ast.start_source_span.clone(),
            end_source_span: ast.end_source_span.clone(),
            is_void: ast.is_void,
            i18n: None,
        }))
    }

    fn visit_text(&self, text: &html::Text) -> t::Node {
        t::Node::Text(t::Text {
            value: replace_ngsp(&text.value),
            source_span: text.source_span.clone(),
        })
    }

    fn visit_block(&self, block: &html::Block) -> Vec<t::Node> {
        // In an ngNonBindable context we treat the opening/closing tags of block as plain text.
        // This is the as if the `tokenizeBlocks` option was disabled.
        let mut nodes = vec![t::Node::Text(t::Text {
            value: block.start_source_span.to_string(),
            source_span: block.start_source_span.clone(),
        })];
        nodes.extend(self.visit_all(&block.children));

        if let Some(end_source_span) = &block.end_source_span {
            nodes.push(t::Node::Text(t::Text {
                value: end_source_span.to_string(),
                source_span: end_source_span.clone(),
            }));
        }

        nodes
    }

    fn visit_let_declaration(&self, decl: &html::LetDeclaration) -> t::Node {
        t::Node::Text(t::Text {
            value: format!("@let {} = {};", decl.name, decl.value),
            source_span: decl.source_span.clone(),
        })
    }

    fn visit_component(&self, ast: &html::Component) -> t::Node {
        let children = self.visit_all(&ast.children);
        t::Node::Element(t::Element {
            name: ast.full_name.clone(),
            attributes: ast.attrs.iter().map(text_attribute_from_html).collect(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            directives: Vec::new(),
            children,
            references: Vec::new(),
            is_self_closing: ast.is_self_closing,
            source_span: ast.source_span.clone(),
            start_source_span: ast.start_source_span.clone(),
            end_source_span: ast.end_source_span.clone(),
            is_void: false,
            i18n: None,
        })
    }
}

fn add_events(events: Vec<ParsedEvent>, bound_events: &mut Vec<t::BoundEvent>) {
    bound_events.extend(events.into_iter().map(t::BoundEvent::from_parsed_event));
}

/// Upstream `textContents`.
fn text_contents(node: &html::Element) -> Option<&str> {
    match node.children.as_slice() {
        [html::Node::Text(text)] => Some(&text.value),
        _ => None,
    }
}
