//! Parsing of a template into the Render3 AST and its metadata.
//!
//! Port of `@angular/compiler/src/render3/view/template.ts`
//! (https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/view/template.ts).

use std::sync::OnceLock;

use crate::binding_parser::BindingParser;
use crate::expression_parser::{Lexer, Parser};
use crate::i18n::meta::I18nMetaVisitor;
use crate::ml_parser::html_whitespaces::{visit_all as whitespace_visit_all, WhitespaceVisitor};
use crate::ml_parser::lexer::LexerRange;
use crate::ml_parser::{HtmlParser, TokenizeOptions};
use crate::parse_util::ParseError;
use crate::render3::r3_ast as t;
use crate::render3::r3_template_transform::{html_ast_to_render3_ast, Render3ParseOptions};
use crate::schema::dom_element_schema_registry::DomElementSchemaRegistry;

pub const LEADING_TRIVIA_CHARS: [char; 4] = [' ', '\n', '\r', '\t'];

/// Options that can be used to modify how a template is parsed by [`parse_template`].
///
/// Upstream's optional (`undefined`-able) options whose default is not `false` are `Option`s
/// here, so that `None` behaves as upstream's `undefined`.
#[derive(Debug, Clone, Default)]
pub struct ParseTemplateOptions {
    /// Include whitespace nodes in the parsed output.
    pub preserve_whitespaces: bool,
    /// Preserve original line endings instead of normalizing '\r\n' endings to '\n'.
    pub preserve_line_endings: bool,
    /// Preserve whitespace significant to rendering (defaults to `true`).
    pub preserve_significant_whitespace: Option<bool>,
    /// The start and end point of the text to parse within the `source` string.
    /// The entire `source` string is parsed if this is not provided.
    pub range: Option<LexerRange>,
    /// If this text is stored in a JavaScript string, then we have to deal with escape sequences.
    ///
    /// **Example 1:**
    ///
    /// ```text
    /// "abc\"def\nghi"
    /// ```
    ///
    /// - The `\"` must be converted to `"`.
    /// - The `\n` must be converted to a new line character in a token,
    ///   but it should not increment the current line for source mapping.
    ///
    /// **Example 2:**
    ///
    /// ```text
    /// "abc\
    ///  def"
    /// ```
    ///
    /// The line continuation (`\` followed by a newline) should be removed from a token
    /// but the new line should increment the current line for source mapping.
    pub escaped_string: bool,
    /// An array of characters that should be considered as leading trivia.
    /// Leading trivia are characters that are not important to the developer, and so should not be
    /// included in source-map segments.  A common example is whitespace.
    /// Defaults to [`LEADING_TRIVIA_CHARS`].
    pub leading_trivia_chars: Option<Vec<char>>,
    /// Render `$localize` message ids with additional legacy message ids.
    ///
    /// This option defaults to `true` but in the future the default will be flipped.
    ///
    /// For now set this option to false if you have migrated the translation files to use the new
    /// `$localize` message id format and you are not using compile time translation merging.
    pub enable_i18n_legacy_message_id_format: bool,
    /// If this text is stored in an external template (e.g. via `templateUrl`) then we need to
    /// decide whether or not to normalize the line-endings (from `\r\n` to `\n`) when processing
    /// ICU expressions.
    ///
    /// If `true` then we will normalize ICU expression line endings.
    /// The default is `false`, but this will be switched in a future major release.
    pub i18n_normalize_line_endings_in_icus: bool,
    /// Whether to always attempt to convert the parsed HTML AST to an R3 AST, despite HTML or i18n
    /// Meta parse errors.
    ///
    /// This option is useful in the context of the language service, where we want to get as much
    /// information as possible, despite any errors in the HTML. As an example, a user may be
    /// adding a new tag and expecting autocomplete on that tag. In this scenario, the HTML is in
    /// an errored state, as there is an incomplete open tag. However, we're still able to convert
    /// the HTML AST nodes to R3 AST nodes in order to provide information for the language
    /// service.
    ///
    /// Note that even when `true` the HTML parse and i18n errors are still appended to the errors
    /// output, but this is done after converting the HTML AST to R3 AST.
    pub always_attempt_html_to_r3_ast_conversion: bool,
    /// Include HTML Comment nodes in a top-level comments array on the returned R3 AST.
    ///
    /// This option is required by tooling that needs to know the location of comment nodes within
    /// the AST. A concrete example is @angular-eslint which requires this in order to enable
    /// "eslint-disable" comments within HTML templates, which then allows users to turn off
    /// specific rules on a case by case basis, instead of for their whole project within a
    /// configuration file.
    pub collect_comment_nodes: bool,
    /// Whether the @ block syntax is enabled (defaults to `true`).
    pub enable_block_syntax: Option<bool>,
    /// Whether the `@let` syntax is enabled (defaults to `true`).
    pub enable_let_syntax: Option<bool>,
    /// Whether the selectorless syntax is enabled.
    pub enable_selectorless: bool,
}

/// Information about the template which was extracted during parsing.
///
/// This contains the actual parsed template as well as any metadata collected during its parsing,
/// some of which might be useful for re-parsing the template with different options.
#[derive(Debug, Clone)]
pub struct ParsedTemplate {
    /// Include whitespace nodes in the parsed output.
    pub preserve_whitespaces: bool,
    /// Any errors from parsing the template the first time.
    ///
    /// Upstream's `null` when there are none is an empty list here.
    pub errors: Vec<ParseError>,
    /// The template AST, parsed from the template.
    pub nodes: Vec<t::Node>,
    /// Any styleUrls extracted from the metadata.
    pub style_urls: Vec<String>,
    /// Any inline styles extracted from the metadata.
    pub styles: Vec<String>,
    /// Any ng-content selectors extracted from the template.
    pub ng_content_selectors: Vec<String>,
    /// Any R3 Comment Nodes extracted from the template when the `collect_comment_nodes` parse
    /// template option is enabled.
    pub comment_nodes: Option<Vec<t::Comment>>,
}

impl ParsedTemplate {
    /// The result when HTML or i18n meta parsing failed (and no conversion was attempted).
    fn with_errors(options: &ParseTemplateOptions, errors: Vec<ParseError>) -> Self {
        Self {
            preserve_whitespaces: options.preserve_whitespaces,
            errors,
            nodes: Vec::new(),
            style_urls: Vec::new(),
            styles: Vec::new(),
            ng_content_selectors: Vec::new(),
            comment_nodes: options.collect_comment_nodes.then(Vec::new),
        }
    }
}

/// Parse a template into render3 `Node`s and additional metadata, with no other dependencies.
///
/// * `template` - text of the template to parse
/// * `template_url` - URL to use for source mapping of the parsed template
/// * `options` - options to modify how the template is parsed
pub fn parse_template(
    template: &str,
    template_url: &str,
    options: &ParseTemplateOptions,
) -> ParsedTemplate {
    let preserve_whitespaces = options.preserve_whitespaces;
    let enable_i18n_legacy_message_id_format = options.enable_i18n_legacy_message_id_format;
    let selectorless_enabled = options.enable_selectorless;
    let mut binding_parser = make_binding_parser(selectorless_enabled);
    let html_parser = HtmlParser::new();
    let parse_result = html_parser.parse(
        template,
        template_url,
        Some(&TokenizeOptions {
            leading_trivia_chars: Some(
                options
                    .leading_trivia_chars
                    .clone()
                    .unwrap_or_else(|| LEADING_TRIVIA_CHARS.to_vec()),
            ),
            range: options.range,
            escaped_string: options.escaped_string,
            i18n_normalize_line_endings_in_icus: options.i18n_normalize_line_endings_in_icus,
            preserve_line_endings: options.preserve_line_endings,
            tokenize_expansion_forms: true,
            tokenize_blocks: Some(options.enable_block_syntax.unwrap_or(true)),
            tokenize_let: Some(options.enable_let_syntax.unwrap_or(true)),
            selectorless_enabled,
        }),
    );
    let parse_errors: Vec<ParseError> = parse_result
        .errors
        .into_iter()
        .map(|e| e.into_parse_error())
        .collect();

    if !options.always_attempt_html_to_r3_ast_conversion && !parse_errors.is_empty() {
        return ParsedTemplate::with_errors(options, parse_errors);
    }

    let mut root_nodes = parse_result.root_nodes;

    // We need to use the same `retainEmptyTokens` value for both parses to avoid
    // causing a mismatch when reusing source spans, even if the
    // `preserveSignificantWhitespace` behavior is different between the two
    // parses.
    let retain_empty_tokens = !options.preserve_significant_whitespace.unwrap_or(true);

    // process i18n meta information (scan attributes, generate ids)
    // before we run whitespace removal process, because existing i18n
    // extraction process (ng extract-i18n) relies on a raw content to generate
    // message ids
    let mut i18n_meta_visitor = I18nMetaVisitor::new(
        template,
        /* keep_i18n_attrs */ !preserve_whitespaces,
        enable_i18n_legacy_message_id_format,
        options.preserve_significant_whitespace.unwrap_or(true),
        retain_empty_tokens,
    );
    i18n_meta_visitor.visit_all(&mut root_nodes);
    let i18n_meta_errors = std::mem::take(&mut i18n_meta_visitor.errors);

    if !options.always_attempt_html_to_r3_ast_conversion && !i18n_meta_errors.is_empty() {
        return ParsedTemplate::with_errors(options, i18n_meta_errors);
    }

    if !preserve_whitespaces {
        // Always preserve significant whitespace here because this is used to generate the
        // `goog.getMsg` and `$localize` calls which should retain significant whitespace in order
        // to render the correct output. We let this diverge from the message IDs generated
        // earlier which might not have preserved significant whitespace.
        //
        // This should use `visitAllWithSiblings` to set `WhitespaceVisitor` context correctly,
        // however there is an existing bug where significant whitespace is not properly retained
        // in the JS output of leading/trailing whitespace for ICU messages due to the existing
        // lack of context in `WhitespaceVisitor`. Using `visitAllWithSiblings` here would fix
        // that bug and retain the whitespace, however it would also change the runtime
        // representation which we don't want to do right now.
        root_nodes = whitespace_visit_all(
            &mut WhitespaceVisitor::new(
                /* preserve_significant_whitespace */ true, /* require_context */ false,
            ),
            &root_nodes,
        );

        // run i18n meta visitor again in case whitespaces are removed (because that might affect
        // generated i18n message content) and first pass indicated that i18n content is present
        // in a template. During this pass i18n IDs generated at the first pass will be preserved,
        // so we can mimic existing extraction process (ng extract-i18n)
        if i18n_meta_visitor.has_i18n_meta {
            I18nMetaVisitor::new(
                template,
                /* keep_i18n_attrs */ false,
                /* enable_i18n_legacy_message_id_format */ false,
                /* preserve_significant_whitespace */ true,
                retain_empty_tokens,
            )
            .visit_all(&mut root_nodes);
        }
    }

    let result = html_ast_to_render3_ast(
        &root_nodes,
        &mut binding_parser,
        Render3ParseOptions {
            collect_comment_nodes: options.collect_comment_nodes,
        },
    );
    let mut errors = result.errors;
    errors.extend(parse_errors);
    errors.extend(i18n_meta_errors);

    ParsedTemplate {
        preserve_whitespaces,
        errors,
        nodes: result.nodes,
        style_urls: result.style_urls,
        styles: result.styles,
        ng_content_selectors: result.ng_content_selectors,
        comment_nodes: if options.collect_comment_nodes {
            result.comment_nodes
        } else {
            None
        },
    }
}

/// Upstream's module-level `elementRegistry`.
fn element_registry() -> &'static DomElementSchemaRegistry {
    static ELEMENT_REGISTRY: OnceLock<DomElementSchemaRegistry> = OnceLock::new();
    ELEMENT_REGISTRY.get_or_init(DomElementSchemaRegistry::new)
}

/// Construct a `BindingParser` with a default configuration.
pub fn make_binding_parser(selectorless_enabled: bool) -> BindingParser<'static> {
    BindingParser::new(
        Parser::with_direct_pipe_references(Lexer::new(), selectorless_enabled),
        element_registry(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(template: &str) -> ParsedTemplate {
        parse_template(template, "", &ParseTemplateOptions::default())
    }

    #[test]
    fn parses_elements_bindings_and_blocks() {
        let parsed = parse(
            "<div [a]=\"b\" (c)=\"d()\" *ngIf=\"e\">{{f}}</div>@if (g) {x} @else {y}@for (i of items; track i) {z}",
        );
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        assert_eq!(parsed.nodes.len(), 3);
        let t::Node::Template(template) = &parsed.nodes[0] else {
            panic!("{:?}", parsed.nodes[0]);
        };
        let t::Node::Element(div) = &template.children[0] else {
            panic!();
        };
        assert_eq!(div.inputs[0].name, "a");
        assert_eq!(div.outputs[0].name, "c");
        assert!(matches!(div.children[0], t::Node::BoundText(_)));
        let t::Node::IfBlock(if_block) = &parsed.nodes[1] else {
            panic!();
        };
        assert_eq!(if_block.branches.len(), 2);
        assert!(matches!(parsed.nodes[2], t::Node::ForLoopBlock(_)));
    }

    #[test]
    fn reports_block_errors() {
        let parsed = parse("@for (i of items) {z}");
        assert_eq!(
            parsed
                .errors
                .iter()
                .map(|e| e.msg.as_str())
                .collect::<Vec<_>>(),
            ["@for loop must have a \"track\" expression"]
        );
    }

    #[test]
    fn returns_html_errors_without_nodes() {
        let parsed = parse("<div></span>");
        assert!(!parsed.errors.is_empty());
        assert!(parsed.nodes.is_empty());
    }

    fn utf16_offset(s: &str, byte_offset: usize) -> usize {
        s[..byte_offset].encode_utf16().count()
    }

    #[test]
    fn escapable_raw_text_title_non_ascii_interpolation_spans() {
        let template = "<title>{{ a }} → {{ b }}</title>";
        let parsed = parse(template);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let t::Node::Element(title) = &parsed.nodes[0] else {
            panic!("{:?}", parsed.nodes[0]);
        };
        let t::Node::BoundText(bound) = &title.children[0] else {
            panic!("{:?}", title.children[0]);
        };
        let crate::expression_parser::AST::Interpolation(interp) = &bound.value.ast else {
            panic!("{:?}", bound.value.ast);
        };
        assert_eq!(interp.expressions.len(), 2);

        let a_span = interp.expressions[0].source_span();
        assert_eq!(&template[a_span.start..a_span.end], "a");

        let b_span = interp.expressions[1].source_span();
        assert_eq!(&template[b_span.start..b_span.end], "b");
        // Upstream UTF-16 offset: "<title>{{ a }} → {{ " = 7 + 13 = 20.
        assert_eq!(utf16_offset(template, b_span.start), 20);
        assert_eq!(utf16_offset(template, b_span.end), 21);
    }

    #[test]
    fn entity_decoded_interpolation_spans_match_utf16_offsets() {
        // Non-ASCII + HTML entity before interpolation.
        let template = "<div>→&nbsp;{{ a }} {{ b }}</div>";
        let parsed = parse(template);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let t::Node::Element(div) = &parsed.nodes[0] else {
            panic!("{:?}", parsed.nodes[0]);
        };
        let t::Node::BoundText(bound) = &div.children[0] else {
            panic!("{:?}", div.children[0]);
        };
        let crate::expression_parser::AST::Interpolation(interp) = &bound.value.ast else {
            panic!("{:?}", bound.value.ast);
        };
        let a_span = interp.expressions[0].source_span();
        let b_span = interp.expressions[1].source_span();
        assert_eq!(&template[a_span.start..a_span.end], "a");
        assert_eq!(&template[b_span.start..b_span.end], "b");

        // HTML entity inside an earlier interpolation: decoded "\u{00A0}" is 2 UTF-8 bytes vs
        // 1 UTF-16 code unit, so upstream's offset for `c` advances by UTF-16 code units.
        let template_inner_entity = "<div>{{ 'a&nbsp;b' }} {{ c }}</div>";
        let parsed2 = parse(template_inner_entity);
        assert!(parsed2.errors.is_empty(), "{:?}", parsed2.errors);
        let t::Node::Element(div2) = &parsed2.nodes[0] else {
            panic!("{:?}", parsed2.nodes[0]);
        };
        let t::Node::BoundText(bound2) = &div2.children[0] else {
            panic!("{:?}", div2.children[0]);
        };
        let crate::expression_parser::AST::Interpolation(interp2) = &bound2.value.ast else {
            panic!("{:?}", bound2.value.ast);
        };
        let c_span = interp2.expressions[1].source_span();
        // Upstream JS: absoluteOffset(5) + "{{ 'a\u00A0b' }} {{"(14) + " "(1) = 20..21.
        assert_eq!(utf16_offset(template_inner_entity, c_span.start), 20);
        assert_eq!(utf16_offset(template_inner_entity, c_span.end), 21);

        // Inline escaped template with `\u2192` between interpolations.
        let template_escaped = r"<div>{{ a }} \u2192 {{ b }}</div>";
        let opts = ParseTemplateOptions {
            escaped_string: true,
            ..Default::default()
        };
        let parsed3 = parse_template(template_escaped, "", &opts);
        assert!(parsed3.errors.is_empty(), "{:?}", parsed3.errors);
        let t::Node::Element(div3) = &parsed3.nodes[0] else {
            panic!("{:?}", parsed3.nodes[0]);
        };
        let t::Node::BoundText(bound3) = &div3.children[0] else {
            panic!("{:?}", div3.children[0]);
        };
        let crate::expression_parser::AST::Interpolation(interp3) = &bound3.value.ast else {
            panic!("{:?}", bound3.value.ast);
        };
        let b_span3 = interp3.expressions[1].source_span();
        // Upstream JS: absoluteOffset(5) + "{{ a }} \u2192 {{ "(decoded len 12) + " "(1) = 18..19.
        assert_eq!(utf16_offset(template_escaped, b_span3.start), 18);
        assert_eq!(utf16_offset(template_escaped, b_span3.end), 19);
    }

    #[test]
    fn decodes_surrogate_pair_entities_and_unicode_escapes() {
        // Hex numeric surrogate pair in text (`&#xD83E;&#xDD16;` -> 🤖).
        let hex_template = "<div>&#xD83E;&#xDD16;</div>";
        let parsed = parse(hex_template);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let t::Node::Element(div) = &parsed.nodes[0] else {
            panic!("{:?}", parsed.nodes[0]);
        };
        let t::Node::Text(text) = &div.children[0] else {
            panic!("{:?}", div.children[0]);
        };
        assert_eq!(text.value, "🤖");

        // Verify lexer emits a single EncodedEntity covering both surrogates.
        let lex = crate::ml_parser::lexer::tokenize(
            "&#xD83E;&#xDD16;",
            "",
            |tag| crate::ml_parser::html_tags::get_html_tag_definition(tag),
            &crate::ml_parser::lexer::TokenizeOptions::default(),
        );
        assert!(lex.errors.is_empty(), "{:?}", lex.errors);
        let entity_tokens: Vec<_> = lex
            .tokens
            .iter()
            .filter(|t| t.type_ == crate::ml_parser::tokens::TokenType::EncodedEntity)
            .collect();
        assert_eq!(entity_tokens.len(), 1);
        assert_eq!(entity_tokens[0].parts, vec!["🤖", "&#xD83E;&#xDD16;"]);
        assert_eq!(entity_tokens[0].source_span.start.offset, 0);
        assert_eq!(entity_tokens[0].source_span.end.offset, 16);

        // Decimal numeric surrogate pair in text (`&#55358;&#56598;` -> 🤖).
        let dec_parsed = parse("<div>&#55358;&#56598;</div>");
        assert!(dec_parsed.errors.is_empty(), "{:?}", dec_parsed.errors);
        let t::Node::Element(div_dec) = &dec_parsed.nodes[0] else {
            panic!();
        };
        let t::Node::Text(text_dec) = &div_dec.children[0] else {
            panic!();
        };
        assert_eq!(text_dec.value, "🤖");

        // Surrogate pair inside interpolation (goes through `ml_parser::parser::decode_entities`).
        let interp_parsed = parse("<div>{{ '&#xD83E;&#xDD16;' }}</div>");
        assert!(interp_parsed.errors.is_empty(), "{:?}", interp_parsed.errors);
        let t::Node::Element(div_interp) = &interp_parsed.nodes[0] else {
            panic!();
        };
        let t::Node::BoundText(bound) = &div_interp.children[0] else {
            panic!();
        };
        assert_eq!(bound.value.source.as_deref(), Some("{{ '🤖' }}"));

        // Lone high surrogate followed by valid surrogate pair (`decode_entities`).
        let lone_then_pair = parse("<div>{{ '&#xD83E;&#xD83E;&#xDD16;' }}</div>");
        assert!(lone_then_pair.errors.is_empty(), "{:?}", lone_then_pair.errors);
        let t::Node::Element(div_ltp) = &lone_then_pair.nodes[0] else {
            panic!();
        };
        let t::Node::BoundText(bound_ltp) = &div_ltp.children[0] else {
            panic!();
        };
        assert_eq!(bound_ltp.value.source.as_deref(), Some("{{ '\u{FFFD}🤖' }}"));

        // Inline escaped template with `\uD83D\uDCCB` -> 📋.
        let opts = ParseTemplateOptions {
            escaped_string: true,
            ..Default::default()
        };
        let escaped_parsed = parse_template(r"<div>\uD83D\uDCCB</div>", "", &opts);
        assert!(
            escaped_parsed.errors.is_empty(),
            "{:?}",
            escaped_parsed.errors
        );
        let t::Node::Element(div_esc) = &escaped_parsed.nodes[0] else {
            panic!();
        };
        let t::Node::Text(text_esc) = &div_esc.children[0] else {
            panic!();
        };
        assert_eq!(text_esc.value, "📋");

        // Lone high surrogate escape -> U+FFFD, leaving subsequent characters intact.
        let lone_esc = parse_template(r"<div>\uD83Dx</div>", "", &opts);
        assert!(lone_esc.errors.is_empty(), "{:?}", lone_esc.errors);
        let t::Node::Element(div_lone) = &lone_esc.nodes[0] else {
            panic!();
        };
        let t::Node::Text(text_lone) = &div_lone.children[0] else {
            panic!();
        };
        assert_eq!(text_lone.value, "\u{FFFD}x");
    }

    #[test]
    fn canonical_bindings_respect_g3_feature_gate() {
        let parsed = parse(
            "<div bind-title=\"a\" on-click=\"b()\" bindon-value=\"c\" ref-el></div><ng-template let-item></ng-template>",
        );
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let t::Node::Element(div) = &parsed.nodes[0] else {
            panic!("{:?}", parsed.nodes[0]);
        };
        let t::Node::Template(tmpl) = &parsed.nodes[1] else {
            panic!("{:?}", parsed.nodes[1]);
        };

        // `ref-` and `let-` remain active in both OSS and g3 builds.
        assert_eq!(div.references.len(), 1);
        assert_eq!(div.references[0].name, "el");
        assert_eq!(tmpl.variables.len(), 1);
        assert_eq!(tmpl.variables[0].name, "item");
        // Matched canonical bindings never fall through to static text attributes.
        assert!(div.attributes.is_empty(), "{:?}", div.attributes);

        #[cfg(not(feature = "g3"))]
        {
            assert_eq!(div.inputs.len(), 2);
            assert_eq!(div.inputs[0].name, "title");
            assert_eq!(div.inputs[1].name, "value");
            assert_eq!(div.outputs.len(), 2);
            assert_eq!(div.outputs[0].name, "click");
            assert_eq!(div.outputs[1].name, "valueChange");
        }

        #[cfg(feature = "g3")]
        {
            assert!(div.inputs.is_empty(), "{:?}", div.inputs);
            assert!(div.outputs.is_empty(), "{:?}", div.outputs);
        }
    }
}
