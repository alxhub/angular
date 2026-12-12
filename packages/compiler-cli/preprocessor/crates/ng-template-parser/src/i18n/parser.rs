//! Converts HTML AST nodes into i18n messages, mirroring Angular's `i18n/i18n_parser.ts`.

use std::sync::Arc;

use oxc_span::Span;

use super::ast::{
    BlockPlaceholder, Container, I18nMeta, Icu, IcuPlaceholder, JsMap, Message, MessagePlaceholder,
    MessageSpan, Node, Placeholder, TagPlaceholder, Text,
};
use super::placeholder::PlaceholderRegistry;
use crate::ml_parser::ast as html;
use crate::ml_parser::html_tags::get_html_tag_definition;
use crate::ml_parser::tokens::{Token, TokenType};
use crate::parse_util::ParseSourceSpan;

/// Creates i18n messages from HTML nodes (`createI18nMessageFactory` / `_I18nVisitor`).
pub struct I18nMessageFactory<'s> {
    source: &'s str,
    retain_empty_tokens: bool,
    /// When false, interpolation expressions are normalized by parsing and re-serializing them
    /// (`normalizeExpression`), which makes message ids durable to insignificant whitespace.
    preserve_expression_whitespace: bool,
    /// The url of the template file `source` is the content of, when messages should record
    /// where they come from (upstream `Message.sources`, read from `sourceSpan.start.file.url`).
    source_url: Option<String>,
}

struct Context {
    is_icu: bool,
    icu_depth: usize,
    registry: PlaceholderRegistry,
    placeholder_to_content: JsMap<MessagePlaceholder>,
    placeholder_to_message: JsMap<Arc<Message>>,
    /// Whether to attach the created i18n nodes to the visited HTML nodes (the `setI18nRefs`
    /// visit function used by the `I18nMetaVisitor`).
    set_refs: bool,
}

impl Context {
    fn new(is_icu: bool, set_refs: bool) -> Self {
        Self {
            is_icu,
            icu_depth: 0,
            registry: PlaceholderRegistry::new(),
            placeholder_to_content: JsMap::new(),
            placeholder_to_message: JsMap::new(),
            set_refs,
        }
    }
}

impl<'s> I18nMessageFactory<'s> {
    /// Creates a message, recording the template source covered by its nodes.
    fn new_message(
        &self,
        nodes: Vec<Node>,
        ctx: Context,
        meaning: &str,
        description: &str,
        custom_id: &str,
    ) -> Message {
        let nodes_source: String = nodes.iter().map(|n| self.slice(n.span())).collect();
        let sources = self.message_sources(&nodes);
        let mut message = Message::new(
            nodes,
            ctx.placeholder_to_content,
            ctx.placeholder_to_message,
            meaning.to_string(),
            description.to_string(),
            custom_id.to_string(),
        );
        message.nodes_source = nodes_source;
        message.sources = sources;
        message
    }

    /// Upstream `Message`'s `sources`: the span from the first node's start to the last node's
    /// end, when the template's url is known.
    fn message_sources(&self, nodes: &[Node]) -> Vec<MessageSpan> {
        let (Some(url), Some(first), Some(last)) = (&self.source_url, nodes.first(), nodes.last())
        else {
            return Vec::new();
        };
        let (start_line, start_col) = self.line_and_col(first.span().start as usize);
        let (end_line, _) = self.line_and_col(last.span().end as usize);
        vec![MessageSpan {
            file_path: url.clone(),
            start_line: start_line + 1,
            start_col: start_col + 1,
            end_line: end_line + 1,
            end_col: start_col + 1,
        }]
    }

    /// The 0-based line and column of the byte `offset` into the source, as the HTML lexer's
    /// cursor counts them: a line feed starts a line, a carriage return does not advance the
    /// column, and columns count UTF-16 code units.
    fn line_and_col(&self, offset: usize) -> (usize, usize) {
        let before = self.source.get(..offset).unwrap_or(self.source);
        let line = before.bytes().filter(|&b| b == b'\n').count();
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        let col = before[line_start..]
            .chars()
            .filter(|&c| c != '\r')
            .map(char::len_utf16)
            .sum();
        (line, col)
    }

    pub fn new(
        source: &'s str,
        retain_empty_tokens: bool,
        preserve_expression_whitespace: bool,
    ) -> Self {
        Self {
            source,
            retain_empty_tokens,
            preserve_expression_whitespace,
            source_url: None,
        }
    }

    /// Records `url` as the file of every message created, in its `sources`.
    pub fn with_source_file(mut self, url: impl Into<String>) -> Self {
        self.source_url = Some(url.into());
        self
    }

    fn slice(&self, span: Span) -> String {
        self.source
            .get(span.start as usize..span.end as usize)
            .unwrap_or_default()
            .to_string()
    }

    /// Converts `nodes` into a message (`toI18nMessage`). `parent_name` is the full (namespaced)
    /// name of the element containing `nodes`, used for namespace inheritance of element
    /// placeholder names. When `set_refs` is true, the created i18n nodes are attached to the
    /// visited HTML nodes.
    pub fn to_i18n_message(
        &self,
        nodes: &mut [html::Node],
        meaning: &str,
        description: &str,
        custom_id: &str,
        set_refs: bool,
        parent_name: Option<&str>,
    ) -> Message {
        let is_icu = nodes.len() == 1 && matches!(nodes[0], html::Node::Expansion(_));
        let mut ctx = Context::new(is_icu, set_refs);
        let i18n_nodes = self.visit_all(nodes, &mut ctx, parent_name);
        self.new_message(i18n_nodes, ctx, meaning, description, custom_id)
    }

    /// Converts a single attribute into a message (`toI18nMessage([attr])`).
    pub fn attribute_to_i18n_message(
        &self,
        attr: &html::Attribute,
        meaning: &str,
        description: &str,
        custom_id: &str,
    ) -> Message {
        let mut ctx = Context::new(false, false);
        let node = self.visit_attribute(attr, &mut ctx);
        self.new_message(vec![node], ctx, meaning, description, custom_id)
    }

    /// Converts a single ICU expansion into a message (`toI18nMessage([expansion])`).
    pub fn expansion_to_i18n_message(
        &self,
        expansion: &mut html::Expansion,
        meaning: &str,
        description: &str,
        custom_id: &str,
        parent_name: Option<&str>,
    ) -> Message {
        let mut ctx = Context::new(true, false);
        let node = self.visit_expansion(expansion, &mut ctx, parent_name);
        self.new_message(vec![node], ctx, meaning, description, custom_id)
    }

    fn visit_all(
        &self,
        nodes: &mut [html::Node],
        ctx: &mut Context,
        parent_name: Option<&str>,
    ) -> Vec<Node> {
        nodes
            .iter_mut()
            .filter_map(|n| self.visit(n, ctx, parent_name))
            .collect()
    }

    fn visit(
        &self,
        node: &mut html::Node,
        ctx: &mut Context,
        parent_name: Option<&str>,
    ) -> Option<Node> {
        match node {
            html::Node::Element(el) => Some(self.visit_element(el, ctx, parent_name)),
            html::Node::Text(text) => Some(self.visit_text(text, ctx)),
            html::Node::Comment(_) | html::Node::LetDeclaration(_) => None,
            // The selectorless syntax is not enabled when parsing templates.
            // TODO: port `_visitElementLike` for components.
            html::Node::Component(_) => None,
            html::Node::Expansion(exp) => Some(self.visit_expansion(exp, ctx, parent_name)),
            html::Node::Block(block) => Some(self.visit_block(block, ctx, parent_name)),
        }
    }

    fn visit_element(
        &self,
        el: &mut html::Element,
        ctx: &mut Context,
        parent_name: Option<&str>,
    ) -> Node {
        let node_name = element_full_name(&el.name, parent_name);
        let children = self.visit_all(&mut el.children, ctx, Some(&node_name));

        let mut attrs = JsMap::new();
        for attr in &el.attrs {
            // Do not visit the attributes, translatable ones are top-level ASTs.
            attrs.insert(attr.name.clone(), attr.value.clone());
        }
        let is_void = get_html_tag_definition(&node_name).is_void;

        let start_ph_name = ctx
            .registry
            .get_start_tag_placeholder_name(&node_name, &attrs, is_void);
        let start_span = el.start_source_span.to_oxc_span();
        let end_span = el
            .end_source_span
            .as_ref()
            .map(ParseSourceSpan::to_oxc_span);
        let span = el.source_span.to_oxc_span();
        ctx.placeholder_to_content.insert(
            start_ph_name.clone(),
            MessagePlaceholder {
                text: self.slice(start_span),
                span: start_span,
                source: self.slice(start_span),
                source_span: el.start_source_span.clone(),
            },
        );

        let mut close_ph_name = String::new();
        if !is_void {
            close_ph_name = ctx.registry.get_close_tag_placeholder_name(&node_name);
            ctx.placeholder_to_content.insert(
                close_ph_name.clone(),
                MessagePlaceholder {
                    text: format!("</{}>", node_name),
                    span: end_span.unwrap_or(span),
                    source: self.slice(end_span.unwrap_or(span)),
                    source_span: el
                        .end_source_span
                        .clone()
                        .unwrap_or_else(|| el.source_span.clone()),
                },
            );
        }

        let node = Node::TagPlaceholder(TagPlaceholder {
            tag: node_name,
            attrs,
            start_name: start_ph_name,
            close_name: close_ph_name,
            children,
            is_void,
            span,
            start_span: Some(start_span),
            end_span,
            source_span: Some(el.source_span.clone()),
            start_source_span: Some(el.start_source_span.clone()),
            end_source_span: el.end_source_span.clone(),
        });
        if ctx.set_refs {
            el.i18n = Some(I18nMeta::Node(Arc::new(node.clone())));
        }
        node
    }

    fn visit_attribute(&self, attr: &html::Attribute, ctx: &mut Context) -> Node {
        let source_span = attr.value_span.as_ref().unwrap_or(&attr.source_span);
        let span = source_span.to_oxc_span();
        match &attr.value_tokens {
            Some(value_tokens) if value_tokens.len() != 1 => self.visit_text_with_interpolation(
                &attr.value,
                value_tokens,
                source_span,
                ctx,
                attr.i18n.as_ref(),
            ),
            _ => Node::Text(Text {
                value: attr.value.clone(),
                span,
                source_span: Some(source_span.clone()),
            }),
        }
    }

    fn visit_text(&self, text: &mut html::Text, ctx: &mut Context) -> Node {
        let span = text.source_span.to_oxc_span();
        let node = if text.tokens.len() == 1 {
            Node::Text(Text {
                value: text.value.clone(),
                span,
                source_span: Some(text.source_span.clone()),
            })
        } else {
            self.visit_text_with_interpolation(
                &text.value,
                &text.tokens,
                &text.source_span,
                ctx,
                text.i18n.as_ref(),
            )
        };
        if ctx.set_refs {
            text.i18n = Some(I18nMeta::Node(Arc::new(node.clone())));
        }
        node
    }

    fn visit_expansion(
        &self,
        icu: &mut html::Expansion,
        ctx: &mut Context,
        parent_name: Option<&str>,
    ) -> Node {
        ctx.icu_depth += 1;
        let mut cases = JsMap::new();
        for case in icu.cases.iter_mut() {
            let children = self.visit_all(&mut case.expression, ctx, parent_name);
            cases.insert(
                case.value.clone(),
                Node::Container(Container {
                    children,
                    span: case.exp_source_span.to_oxc_span(),
                    source_span: Some(case.exp_source_span.clone()),
                }),
            );
        }
        ctx.icu_depth -= 1;

        let mut i18n_icu = Icu {
            expression: icu.switch_value.clone(),
            icu_type: icu.type_.clone(),
            cases,
            span: icu.source_span.to_oxc_span(),
            source_span: Some(icu.source_span.clone()),
            expression_placeholder: None,
            name: None,
        };

        if ctx.is_icu || ctx.icu_depth > 0 {
            // Returns an ICU node when the message (vs a part of the message) is an ICU message,
            // or when the ICU is nested.
            let exp_ph = ctx
                .registry
                .get_unique_placeholder(&format!("VAR_{}", icu.type_));
            i18n_icu.expression_placeholder = Some(exp_ph.clone());
            ctx.placeholder_to_content.insert(
                exp_ph,
                MessagePlaceholder {
                    text: icu.switch_value.clone(),
                    span: icu.switch_value_source_span.to_oxc_span(),
                    source: self.slice(icu.switch_value_source_span.to_oxc_span()),
                    source_span: icu.switch_value_source_span.clone(),
                },
            );
            let node = Node::Icu(i18n_icu);
            if ctx.set_refs {
                icu.i18n = Some(I18nMeta::Node(Arc::new(node.clone())));
            }
            return node;
        }

        // Otherwise return a placeholder. ICU placeholders should not be replaced with their
        // original content but with their translations.
        let ph_name = ctx
            .registry
            .get_placeholder_name("ICU", &icu.source_span.to_string());
        let sub_message = self.expansion_to_i18n_message(icu, "", "", "", parent_name);
        ctx.placeholder_to_message
            .insert(ph_name.clone(), Arc::new(sub_message));
        let node = Node::IcuPlaceholder(IcuPlaceholder {
            value: Box::new(i18n_icu),
            name: ph_name,
            span: icu.source_span.to_oxc_span(),
            source_span: Some(icu.source_span.clone()),
            previous_message: None,
        });
        if ctx.set_refs {
            if let (Node::IcuPlaceholder(ph), Some(I18nMeta::Message(prev))) = (&node, &icu.i18n) {
                // A second processing pass: keep the message computed by the previous pass so its
                // legacy ids can be reused (see `setI18nRefs()`).
                let mut ph = ph.clone();
                ph.previous_message = Some(prev.clone());
                let with_prev = Node::IcuPlaceholder(ph);
                icu.i18n = Some(I18nMeta::Node(Arc::new(with_prev.clone())));
                return with_prev;
            }
            icu.i18n = Some(I18nMeta::Node(Arc::new(node.clone())));
        }
        node
    }

    fn visit_block(
        &self,
        block: &mut html::Block,
        ctx: &mut Context,
        parent_name: Option<&str>,
    ) -> Node {
        let children = self.visit_all(&mut block.children, ctx, parent_name);

        if block.name == "switch" {
            return Node::Container(Container {
                children,
                span: block.source_span.to_oxc_span(),
                source_span: Some(block.source_span.clone()),
            });
        }

        let parameters: Vec<String> = block
            .parameters
            .iter()
            .map(|parameter| parameter.expression.clone())
            .collect();
        let start_span = block.start_source_span.to_oxc_span();
        let end_span = block
            .end_source_span
            .as_ref()
            .map(ParseSourceSpan::to_oxc_span);
        let span = block.source_span.to_oxc_span();
        let start_ph_name = ctx
            .registry
            .get_start_block_placeholder_name(&block.name, &parameters);
        let close_ph_name = ctx.registry.get_close_block_placeholder_name(&block.name);

        ctx.placeholder_to_content.insert(
            start_ph_name.clone(),
            MessagePlaceholder {
                text: self.slice(start_span),
                span: start_span,
                source: self.slice(start_span),
                source_span: block.start_source_span.clone(),
            },
        );
        ctx.placeholder_to_content.insert(
            close_ph_name.clone(),
            MessagePlaceholder {
                text: end_span
                    .map(|s| self.slice(s))
                    .unwrap_or_else(|| "}".to_string()),
                span: end_span.unwrap_or(span),
                source: self.slice(end_span.unwrap_or(span)),
                source_span: block
                    .end_source_span
                    .clone()
                    .unwrap_or_else(|| block.source_span.clone()),
            },
        );

        let node = Node::BlockPlaceholder(BlockPlaceholder {
            name: block.name.clone(),
            parameters,
            start_name: start_ph_name,
            close_name: close_ph_name,
            children,
            span,
            start_span: Some(start_span),
            end_span,
            source_span: Some(block.source_span.clone()),
            start_source_span: Some(block.start_source_span.clone()),
            end_source_span: block.end_source_span.clone(),
        });
        if ctx.set_refs {
            block.i18n = Some(I18nMeta::Node(Arc::new(node.clone())));
        }
        node
    }

    /// Converts text and interpolation tokens into `Text` and `Placeholder` pieces
    /// (`_visitTextWithInterpolation`).
    fn visit_text_with_interpolation(
        &self,
        value: &str,
        tokens: &[Token],
        source_span: &ParseSourceSpan,
        ctx: &mut Context,
        previous_i18n: Option<&I18nMeta>,
    ) -> Node {
        let span = source_span.to_oxc_span();
        let mut nodes: Vec<Node> = Vec::new();
        let mut has_interpolation = false;
        for token in tokens {
            let token_span = token.source_span.to_oxc_span();
            match token.type_ {
                TokenType::Interpolation | TokenType::AttrValueInterpolation => {
                    has_interpolation = true;
                    let part = |i: usize| token.parts.get(i).map_or("", String::as_str);
                    let expression = part(1);
                    let base_name = extract_placeholder_name(expression)
                        .unwrap_or_else(|| "INTERPOLATION".to_string());
                    let ph_name = ctx.registry.get_placeholder_name(&base_name, expression);
                    let (text, value) = if self.preserve_expression_whitespace {
                        (token.parts.concat(), expression.to_string())
                    } else {
                        let normalized = normalize_expression(token);
                        (format!("{}{}{}", part(0), normalized, part(2)), normalized)
                    };
                    ctx.placeholder_to_content.insert(
                        ph_name.clone(),
                        MessagePlaceholder {
                            text,
                            span: token_span,
                            source: self.slice(token_span),
                            source_span: token.source_span.clone(),
                        },
                    );
                    nodes.push(Node::Placeholder(Placeholder {
                        value,
                        name: ph_name,
                        span: token_span,
                        source_span: Some(token.source_span.clone()),
                    }));
                }
                _ => {
                    let text = &token.parts[0];
                    if !text.is_empty() || self.retain_empty_tokens {
                        if let Some(Node::Text(prev)) = nodes.last_mut() {
                            prev.value.push_str(text);
                            prev.span = Span::new(prev.span.start, token_span.end);
                            if let Some(prev_span) = &prev.source_span {
                                prev.source_span = Some(ParseSourceSpan::with_full_start(
                                    prev_span.start.clone(),
                                    token.source_span.end.clone(),
                                    prev_span.full_start.clone(),
                                    prev_span.details.clone(),
                                ));
                            }
                        } else {
                            nodes.push(Node::Text(Text {
                                value: text.clone(),
                                span: token_span,
                                source_span: Some(token.source_span.clone()),
                            }));
                        }
                    }
                }
            }
        }

        if has_interpolation {
            // Whitespace removal may have invalidated the interpolation source-spans.
            reuse_previous_source_spans(&mut nodes, previous_i18n);
            return Node::Container(Container {
                children: nodes,
                span,
                source_span: Some(source_span.clone()),
            });
        }
        nodes.into_iter().next().unwrap_or_else(|| {
            Node::Text(Text {
                value: value.to_string(),
                span,
                source_span: Some(source_span.clone()),
            })
        })
    }
}

/// Re-use the source-spans from `previous_i18n` metadata for `nodes` (upstream
/// `reusePreviousSourceSpans` in `i18n_parser.ts`).
///
/// Whitespace removal can invalidate the source-spans of interpolation nodes, so we reuse the
/// source-span stored from a previous pass before whitespace was removed.
fn reuse_previous_source_spans(nodes: &mut [Node], previous_i18n: Option<&I18nMeta>) {
    let container = match previous_i18n {
        Some(I18nMeta::Message(msg)) => {
            if msg.nodes.len() == 1 {
                match &msg.nodes[0] {
                    Node::Container(c) => Some(c),
                    _ => None,
                }
            } else {
                None
            }
        }
        Some(I18nMeta::Node(node)) => match node.as_ref() {
            Node::Container(c) => Some(c),
            _ => None,
        },
        None => None,
    };

    let Some(prev_container) = container else {
        return;
    };
    if prev_container.children.len() != nodes.len()
        || prev_container
            .children
            .iter()
            .zip(nodes.iter())
            .any(|(a, b)| std::mem::discriminant(a) != std::mem::discriminant(b))
    {
        return;
    }
    for (prev, node) in prev_container.children.iter().zip(nodes.iter_mut()) {
        node.set_source_span(prev.source_span().cloned());
    }
}

/// Normalizes an interpolation's expression by parsing and re-serializing it
/// (`normalizeExpression`).
fn normalize_expression(token: &Token) -> String {
    let expression = token.parts.get(1).map_or("", String::as_str);
    let parser = crate::expression_parser::parser::Parser::new(
        crate::expression_parser::lexer::Lexer::new(),
    );
    let ast = parser.parse_binding(
        expression,
        &token.source_span,
        token.source_span.start.offset,
    );
    crate::expression_parser::serializer::serialize(&ast)
}

/// Extracts a custom placeholder name from an `// i18n(ph="name")` comment in an interpolation
/// expression. Mirrors `input.split(_CUSTOM_PH_EXP)[2]` where `_CUSTOM_PH_EXP` is
/// `/\/\/[\s\S]*i18n[\s\S]*\([\s\S]*ph[\s\S]*=[\s\S]*("|')([\s\S]*?)\1[\s\S]*\)/`, including its
/// greedy matching behavior.
fn extract_placeholder_name(input: &str) -> Option<String> {
    let comment_start = input.find("//")?;
    let rest = &input[comment_start + 2..];
    // Each `[\s\S]*` is greedy, so the regex engine prefers the right-most viable occurrence of
    // every literal. Emulate that by searching candidates from the right.
    let rfind_all = |hay: &str, needle: &str| -> Vec<usize> {
        let mut v: Vec<usize> = hay.match_indices(needle).map(|(i, _)| i).collect();
        v.reverse();
        v
    };
    for i18n_pos in rfind_all(rest, "i18n") {
        let after_i18n = &rest[i18n_pos + 4..];
        for paren_pos in rfind_all(after_i18n, "(") {
            let after_paren = &after_i18n[paren_pos + 1..];
            for ph_pos in rfind_all(after_paren, "ph") {
                let after_ph = &after_paren[ph_pos + 2..];
                for eq_pos in rfind_all(after_ph, "=") {
                    let after_eq = &after_ph[eq_pos + 1..];
                    if let Some(name) = match_quoted_name(after_eq) {
                        return Some(name);
                    }
                }
            }
        }
    }
    None
}

/// Matches `[\s\S]*("|')([\s\S]*?)\1[\s\S]*\)` (greedy prefix, lazy name) against `s`.
fn match_quoted_name(s: &str) -> Option<String> {
    let quote_positions: Vec<(usize, char)> = s
        .char_indices()
        .filter(|(_, c)| *c == '"' || *c == '\'')
        .collect();
    for &(q_pos, q) in quote_positions.iter().rev() {
        let after_q = &s[q_pos + 1..];
        // Lazy name: try the shortest name first.
        for (close_rel, c) in after_q.char_indices() {
            if c != q {
                continue;
            }
            if after_q[close_rel + 1..].contains(')') {
                return Some(after_q[..close_rel].to_string());
            }
        }
    }
    None
}

/// Computes the full (namespace-prefixed) name of an element, as Angular's HTML parser does in
/// `_getElementFullName` (e.g. `svg` -> `:svg:svg`, `xhtml:div` -> `:xhtml:div`, and children of
/// namespaced elements inherit the namespace).
pub fn element_full_name(name: &str, parent_full_name: Option<&str>) -> String {
    if name.starts_with(':') {
        return name.to_string();
    }
    let (mut prefix, local) = match name.split_once(':') {
        Some((p, l)) => (p.to_string(), l),
        None => (String::new(), name),
    };
    if prefix.is_empty() {
        prefix = implicit_namespace_prefix(local)
            .unwrap_or_default()
            .to_string();
        if prefix.is_empty() {
            if let Some(parent) = parent_full_name {
                let (parent_ns, parent_local) = split_ns_name(parent);
                if !prevents_namespace_inheritance(parent_local) {
                    prefix = parent_ns.unwrap_or_default().to_string();
                }
            }
        }
    }
    if prefix.is_empty() {
        local.to_string()
    } else {
        format!(":{}:{}", prefix, local)
    }
}

/// Splits a full element name (`:ns:name`) into its namespace and local name (`splitNsName`).
pub fn split_ns_name(name: &str) -> (Option<&str>, &str) {
    let Some(rest) = name.strip_prefix(':') else {
        return (None, name);
    };
    match rest.split_once(':') {
        Some((ns, local)) => (Some(ns), local),
        None => (None, name),
    }
}

fn implicit_namespace_prefix(local: &str) -> Option<&'static str> {
    match local {
        "svg" | "foreignObject" => Some("svg"),
        "math" => Some("math"),
        _ => match local.to_ascii_lowercase().as_str() {
            "svg" => Some("svg"),
            "math" => Some("math"),
            _ => None,
        },
    }
}

fn prevents_namespace_inheritance(local: &str) -> bool {
    local == "foreignObject"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_custom_placeholder_names() {
        assert_eq!(
            extract_placeholder_name("valueA // i18n(ph=\"PH_A\")"),
            Some("PH_A".to_string())
        );
        assert_eq!(extract_placeholder_name("valueA"), None);
        assert_eq!(
            extract_placeholder_name("a // i18n(ph='name')"),
            Some("name".to_string())
        );
    }

    #[test]
    fn computes_element_full_names() {
        assert_eq!(element_full_name("svg", None), ":svg:svg");
        assert_eq!(element_full_name("rect", Some(":svg:svg")), ":svg:rect");
        assert_eq!(
            element_full_name("foreignObject", Some(":svg:svg")),
            ":svg:foreignObject"
        );
        assert_eq!(element_full_name("div", Some(":svg:foreignObject")), "div");
        assert_eq!(element_full_name("xhtml:div", None), ":xhtml:div");
        assert_eq!(element_full_name("span", Some(":xhtml:div")), ":xhtml:span");
        assert_eq!(element_full_name("div", None), "div");
    }
}
