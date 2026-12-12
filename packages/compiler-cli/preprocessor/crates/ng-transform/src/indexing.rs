//! Component and template indexer for `ng-transform`.
//!
//! Port of `@angular/compiler/src/indexer/` (`IndexerVisitor`, `api.ts`, `template.ts`) and
//! `packages/compiler-cli/preprocessor/src/indexing/indexer.ts` (`getIndexedComponents`).
//!
//! Walks each component's span-faithful template AST (`diagNodes`) with its `R3TargetBinder`
//! `BoundTarget` and pipe registry to extract template identifiers, directive/pipe targets,
//! template/style URL metadata, and input/output mappings with UTF-16 source spans.

use std::collections::HashMap;
use std::path::Path;

use ng_analyze::analyzer::class_data::DecoratorData;
use ng_analyze::utils::Utf8ToUtf16;
use ng_template_parser::combined_visitor::{
    walk_combined_node, CombinedNode, CombinedRecursiveAstVisitor,
};
use ng_template_parser::expression_parser::ast::{BindingPipe, PropertyRead, AST};
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{
    BoundAttribute, BoundEvent, Comment, Element, LetDeclaration, Node, Reference, Template,
    TextAttribute, Variable,
};
use ng_template_parser::render3::view::t2_api::{
    AstKey, BindingConsumer, BindingNode, BoundTarget, DirectiveOwner, ReferenceTarget,
    TemplateEntity,
};
use ng_template_parser::render3::view::t2_binder::R3BoundTarget;
use ng_typecheck::api::TcbDirectiveMetadata;
use serde::Serialize;

use crate::transform::{
    build_tcb_targets, is_direct_inline_template, parse_component_template_for_indexing,
    FileCompiler, TcbTemplate,
};
use crate::typecheck::tcb::{build_type_checking_config, NgpTypeCheckingConfig, PipeMeta};
use crate::typecheck::tcb_adapter::{
    adapt_tcb_input, create_input_property_mapping, create_output_property_mapping,
};

/// A UTF-16 source span (`AbsoluteSourceSpan` / `TextSpan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceSpan {
    pub start: usize,
    pub end: usize,
}

impl SourceSpan {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// Identifies a directive, component, or pipe class by name and source file path.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassEntity {
    pub name: String,
    pub file_path: String,
}

/// An attribute on an element or template node (`AttributeIdentifier`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributeIdentifier {
    pub name: String,
    pub span: SourceSpan,
}

/// A directive applied to an element or template node (`DirectiveReference`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectiveReference {
    pub node: ClassEntity,
    pub selector: Option<String>,
}

/// Discriminant for [`DirectiveHostIdentifier`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DirectiveHostKind {
    Element,
    Template,
}

/// An indexed HTML element or `<ng-template>` / structural template node
/// (`ElementIdentifier | TemplateNodeIdentifier`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectiveHostIdentifier {
    pub kind: DirectiveHostKind,
    pub name: String,
    pub span: SourceSpan,
    pub attributes: Vec<AttributeIdentifier>,
    pub used_directives: Vec<DirectiveReference>,
}

/// Target of a template `#ref` (`ReferenceIdentifier['target']`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceTargetInfo {
    pub node: DirectiveHostIdentifier,
    pub directive: Option<ClassEntity>,
}

/// Local template entity targeted by a `PropertyRead` expression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ExpressionTarget {
    Reference {
        name: String,
        span: SourceSpan,
        target: Option<ReferenceTargetInfo>,
    },
    Variable {
        name: String,
        span: SourceSpan,
    },
    LetDeclaration {
        name: String,
        span: SourceSpan,
    },
}

/// Wrapper for `{ node: ClassEntity }` used by input, output, and pipe identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeTarget {
    pub node: ClassEntity,
}

/// Top-level identifier recorded in a component template (`TopLevelIdentifier`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TopLevelIdentifier {
    Property {
        name: String,
        span: SourceSpan,
        target: Option<ExpressionTarget>,
    },
    Element {
        name: String,
        span: SourceSpan,
        attributes: Vec<AttributeIdentifier>,
        #[serde(rename = "usedDirectives")]
        used_directives: Vec<DirectiveReference>,
    },
    Template {
        name: String,
        span: SourceSpan,
        attributes: Vec<AttributeIdentifier>,
        #[serde(rename = "usedDirectives")]
        used_directives: Vec<DirectiveReference>,
    },
    Reference {
        name: String,
        span: SourceSpan,
        target: Option<ReferenceTargetInfo>,
    },
    Variable {
        name: String,
        span: SourceSpan,
    },
    LetDeclaration {
        name: String,
        span: SourceSpan,
    },
    Input {
        name: String,
        span: SourceSpan,
        target: Option<NodeTarget>,
    },
    Output {
        name: String,
        span: SourceSpan,
        target: Option<NodeTarget>,
    },
    Pipe {
        name: String,
        span: SourceSpan,
        target: Option<NodeTarget>,
    },
}

impl TopLevelIdentifier {
    fn from_host(host: DirectiveHostIdentifier) -> Self {
        match host.kind {
            DirectiveHostKind::Element => TopLevelIdentifier::Element {
                name: host.name,
                span: host.span,
                attributes: host.attributes,
                used_directives: host.used_directives,
            },
            DirectiveHostKind::Template => TopLevelIdentifier::Template {
                name: host.name,
                span: host.span,
                attributes: host.attributes,
                used_directives: host.used_directives,
            },
        }
    }

    fn from_target(target: ExpressionTarget) -> Self {
        match target {
            ExpressionTarget::Reference { name, span, target } => {
                TopLevelIdentifier::Reference { name, span, target }
            }
            ExpressionTarget::Variable { name, span } => {
                TopLevelIdentifier::Variable { name, span }
            }
            ExpressionTarget::LetDeclaration { name, span } => {
                TopLevelIdentifier::LetDeclaration { name, span }
            }
        }
    }
}

/// Indexed template summary (`IndexedComponent['template']`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedTemplate {
    pub identifiers: Vec<TopLevelIdentifier>,
    pub file_url: String,
}

/// Template or stylesheet URL metadata with quote-stripped UTF-16 span (`UrlMetadata`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UrlMetadata {
    pub url: String,
    pub span: SourceSpan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_path: Option<String>,
}

/// Input or output property mapping (`IoMetadata`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IoMetadata {
    pub directive_property: String,
    pub binding_name: String,
}

/// An indexed Angular component (`IndexedComponent` in `indexer_api.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedComponent {
    pub name: String,
    pub selector: Option<String>,
    pub file_url: String,
    pub template: IndexedTemplate,
    pub errors: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_url: Option<UrlMetadata>,
    pub style_urls: Vec<UrlMetadata>,
    pub inputs: Vec<IoMetadata>,
    pub outputs: Vec<IoMetadata>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindingKind {
    Input,
    Output,
}

#[derive(Debug, Clone, Copy)]
enum DirectiveHostNode<'a> {
    Element(&'a Element),
    Template(&'a Template),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum DirectiveHostKey {
    Element(usize),
    Template(usize),
}

impl<'a> DirectiveHostNode<'a> {
    fn key(self) -> DirectiveHostKey {
        match self {
            DirectiveHostNode::Element(el) => {
                DirectiveHostKey::Element(el as *const Element as usize)
            }
            DirectiveHostNode::Template(tpl) => {
                DirectiveHostKey::Template(tpl as *const Template as usize)
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum TmplTarget<'a> {
    Reference(&'a Reference),
    Variable(&'a Variable),
    LetDeclaration(&'a LetDeclaration),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum TmplTargetKey {
    Reference(usize),
    Variable(usize),
    LetDeclaration(usize),
}

impl<'a> TmplTarget<'a> {
    fn key(self) -> TmplTargetKey {
        match self {
            TmplTarget::Reference(r) => TmplTargetKey::Reference(r as *const Reference as usize),
            TmplTarget::Variable(v) => TmplTargetKey::Variable(v as *const Variable as usize),
            TmplTarget::LetDeclaration(l) => {
                TmplTargetKey::LetDeclaration(l as *const LetDeclaration as usize)
            }
        }
    }
}

struct AstSourceContext {
    source: Option<String>,
    absolute_offset: usize,
}

fn convert_utf16_offset(offsets: &Utf8ToUtf16, byte_offset: usize) -> usize {
    let Some(mut converter) = offsets.converter() else {
        return byte_offset;
    };
    let mut offset = u32::try_from(byte_offset).unwrap_or(u32::MAX);
    converter.convert_offset(&mut offset);
    offset as usize
}

/// Resolves a [`ClassEntity`] from [`TcbDirectiveMetadata`], matching
/// `IndexerBoundTemplate.getClassEntity` (`nodeFilePath`, falling back to the path prefix of
/// `ref.key` before `#`).
pub(crate) fn class_entity_from_directive(dir: &TcbDirectiveMetadata) -> ClassEntity {
    let name = if !dir.r#ref.name.is_empty() {
        dir.r#ref.name.clone()
    } else {
        dir.name.clone()
    };
    let file_path = dir
        .r#ref
        .node_file_path
        .as_deref()
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            dir.r#ref
                .key
                .split_once('#')
                .map(|(path, _)| path.to_string())
                .unwrap_or_default()
        });
    ClassEntity { name, file_path }
}

/// Visits a parsed Angular template AST and records all semantic identifiers and any indexing
/// errors (port of `@angular/compiler`'s `IndexerVisitor`).
pub struct IndexerVisitor<'a, 'b, B: BoundTarget<'a, TcbDirectiveMetadata>> {
    bound_target: Option<&'b B>,
    pipes: &'b HashMap<String, ClassEntity>,
    template_offsets: &'b Utf8ToUtf16,
    pub identifiers: Vec<TopLevelIdentifier>,
    pub errors: Vec<String>,
    current_ast_with_source: Option<AstSourceContext>,
    target_identifier_cache: HashMap<TmplTargetKey, ExpressionTarget>,
    directive_host_identifier_cache: HashMap<DirectiveHostKey, DirectiveHostIdentifier>,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a, 'b, B: BoundTarget<'a, TcbDirectiveMetadata>> IndexerVisitor<'a, 'b, B> {
    pub fn new(
        bound_target: Option<&'b B>,
        pipes: &'b HashMap<String, ClassEntity>,
        template_offsets: &'b Utf8ToUtf16,
    ) -> Self {
        Self {
            bound_target,
            pipes,
            template_offsets,
            identifiers: Vec::new(),
            errors: Vec::new(),
            current_ast_with_source: None,
            target_identifier_cache: HashMap::new(),
            directive_host_identifier_cache: HashMap::new(),
            _marker: std::marker::PhantomData,
        }
    }

    fn to_utf16_span(&self, byte_start: usize, byte_end: usize) -> SourceSpan {
        SourceSpan::new(
            convert_utf16_offset(self.template_offsets, byte_start),
            convert_utf16_offset(self.template_offsets, byte_end),
        )
    }

    fn get_start_location(&mut self, name: &str, context: &ParseSourceSpan) -> Option<usize> {
        let local_str = context.to_string();
        match local_str.find(name) {
            Some(pos) => Some(context.start.offset + pos),
            None => {
                self.errors.push(format!(
                    "Impossible state: \"{name}\" not found in \"{local_str}\""
                ));
                None
            }
        }
    }

    fn directive_host_to_identifier(
        &mut self,
        node: DirectiveHostNode<'a>,
    ) -> Option<DirectiveHostIdentifier> {
        let key = node.key();
        if let Some(cached) = self.directive_host_identifier_cache.get(&key) {
            return Some(cached.clone());
        }

        let (raw_name, kind, source_span, attrs, owner) = match node {
            DirectiveHostNode::Template(tpl) => (
                tpl.tag_name.as_deref().unwrap_or("ng-template"),
                DirectiveHostKind::Template,
                &tpl.start_source_span,
                &tpl.attributes,
                DirectiveOwner::Template(tpl),
            ),
            DirectiveHostNode::Element(el) => (
                el.name.as_str(),
                DirectiveHostKind::Element,
                &el.start_source_span,
                &el.attributes,
                DirectiveOwner::Element(el),
            ),
        };

        // Namespaced elements such as `:svg:svg` report only the local tag name.
        let name = if raw_name.starts_with(':') {
            raw_name.rsplit(':').next().unwrap_or(raw_name)
        } else {
            raw_name
        };

        let start = self.get_start_location(name, source_span)?;
        let span = self.to_utf16_span(start, start + name.len());

        let attributes = attrs
            .iter()
            .map(|attr| AttributeIdentifier {
                name: attr.name.clone(),
                span: self
                    .to_utf16_span(attr.source_span.start.offset, attr.source_span.end.offset),
            })
            .collect();

        let used_directives = self
            .bound_target
            .and_then(|bt| bt.get_directives_of_node(owner))
            .map(|dirs| {
                dirs.iter()
                    .map(|dir| DirectiveReference {
                        node: class_entity_from_directive(dir),
                        selector: dir.selector.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();

        let identifier = DirectiveHostIdentifier {
            kind,
            name: name.to_string(),
            span,
            attributes,
            used_directives,
        };
        self.directive_host_identifier_cache
            .insert(key, identifier.clone());
        Some(identifier)
    }

    fn target_to_identifier(&mut self, node: TmplTarget<'a>) -> Option<ExpressionTarget> {
        let key = node.key();
        if let Some(cached) = self.target_identifier_cache.get(&key) {
            return Some(cached.clone());
        }

        let (name, source_span) = match node {
            TmplTarget::Reference(r) => (r.name.as_str(), &r.source_span),
            TmplTarget::Variable(v) => (v.name.as_str(), &v.source_span),
            TmplTarget::LetDeclaration(l) => (l.name.as_str(), &l.source_span),
        };

        let start = self.get_start_location(name, source_span)?;
        let span = self.to_utf16_span(start, start + name.len());

        let identifier = match node {
            TmplTarget::Reference(r) => {
                let ref_target = self.bound_target.and_then(|bt| bt.get_reference_target(r));
                let target = match ref_target {
                    Some(ReferenceTarget::Element(el)) => {
                        let host =
                            self.directive_host_to_identifier(DirectiveHostNode::Element(el))?;
                        Some(ReferenceTargetInfo {
                            node: host,
                            directive: None,
                        })
                    }
                    Some(ReferenceTarget::Template(tpl)) => {
                        let host =
                            self.directive_host_to_identifier(DirectiveHostNode::Template(tpl))?;
                        Some(ReferenceTargetInfo {
                            node: host,
                            directive: None,
                        })
                    }
                    Some(ReferenceTarget::Directive { directive, node }) => {
                        let host = match node {
                            DirectiveOwner::Element(el) => {
                                self.directive_host_to_identifier(DirectiveHostNode::Element(el))?
                            }
                            DirectiveOwner::Template(tpl) => {
                                self.directive_host_to_identifier(DirectiveHostNode::Template(tpl))?
                            }
                            _ => return None,
                        };
                        Some(ReferenceTargetInfo {
                            node: host,
                            directive: Some(class_entity_from_directive(directive)),
                        })
                    }
                    None => None,
                };
                ExpressionTarget::Reference {
                    name: name.to_string(),
                    span,
                    target,
                }
            }
            TmplTarget::Variable(_) => ExpressionTarget::Variable {
                name: name.to_string(),
                span,
            },
            TmplTarget::LetDeclaration(_) => ExpressionTarget::LetDeclaration {
                name: name.to_string(),
                span,
            },
        };

        self.target_identifier_cache.insert(key, identifier.clone());
        Some(identifier)
    }

    fn binding_to_identifier(
        &self,
        binding: BindingNode<'a>,
        name: &str,
        key_span: &ParseSourceSpan,
        kind: BindingKind,
    ) -> Option<TopLevelIdentifier> {
        let consumer = self.bound_target?.get_consumer_of_binding(binding)?;
        let BindingConsumer::Directive(dir) = consumer else {
            return None;
        };
        let span = self.to_utf16_span(key_span.start.offset, key_span.start.offset + name.len());
        let target = Some(NodeTarget {
            node: class_entity_from_directive(dir),
        });
        Some(match kind {
            BindingKind::Input => TopLevelIdentifier::Input {
                name: name.to_string(),
                span,
                target,
            },
            BindingKind::Output => TopLevelIdentifier::Output {
                name: name.to_string(),
                span,
                target,
            },
        })
    }

    fn visit_property_identifier(&mut self, ast: &'a PropertyRead) {
        let Some(AstSourceContext {
            source: Some(expression_str),
            absolute_offset,
        }) = self.current_ast_with_source.as_ref()
        else {
            return;
        };

        if !matches!(
            &*ast.receiver,
            AST::ImplicitReceiver(_) | AST::ThisReceiver(_)
        ) {
            return;
        }

        let target_ast = self
            .bound_target
            .and_then(|bt| bt.get_expression_target(AstKey::of_node(ast)));

        // Arrow function parameters are local to the expression that declares them.
        if matches!(
            target_ast,
            Some(TemplateEntity::ArrowFunctionIdentifierParameter(_))
        ) {
            return;
        }

        let identifier_start_isize = ast.name_span.start as isize - *absolute_offset as isize;
        let matches_at_start = usize::try_from(identifier_start_isize)
            .ok()
            .and_then(|idx| expression_str.get(idx..))
            .is_some_and(|tail| tail.starts_with(&ast.name));

        if !matches_at_start {
            self.errors.push(format!(
                "Impossible state: \"{}\" not found in \"{}\" at location {}",
                ast.name, expression_str, identifier_start_isize
            ));
            return;
        }

        let absolute_start = ast.name_span.start;
        let span = self.to_utf16_span(absolute_start, absolute_start + ast.name.len());
        let target = match target_ast {
            Some(TemplateEntity::Reference(r)) => {
                self.target_to_identifier(TmplTarget::Reference(r))
            }
            Some(TemplateEntity::Variable(v)) => self.target_to_identifier(TmplTarget::Variable(v)),
            Some(TemplateEntity::LetDeclaration(l)) => {
                self.target_to_identifier(TmplTarget::LetDeclaration(l))
            }
            _ => None,
        };

        self.identifiers.push(TopLevelIdentifier::Property {
            name: ast.name.clone(),
            span,
            target,
        });
    }

    fn visit_pipe_identifier(&mut self, ast: &'a BindingPipe) {
        let Some(AstSourceContext {
            source: Some(expression_str),
            absolute_offset,
        }) = self.current_ast_with_source.as_ref()
        else {
            return;
        };

        let identifier_start_isize = ast.name_span.start as isize - *absolute_offset as isize;
        let matches_at_start = usize::try_from(identifier_start_isize)
            .ok()
            .and_then(|idx| expression_str.get(idx..))
            .is_some_and(|tail| tail.starts_with(&ast.name));

        if !matches_at_start {
            self.errors.push(format!(
                "Impossible state: \"{}\" not found in \"{}\" at location {}",
                ast.name, expression_str, identifier_start_isize
            ));
            return;
        }

        let absolute_start = ast.name_span.start;
        let span = self.to_utf16_span(absolute_start, absolute_start + ast.name.len());
        let target = self
            .pipes
            .get(&ast.name)
            .cloned()
            .map(|node| NodeTarget { node });

        self.identifiers.push(TopLevelIdentifier::Pipe {
            name: ast.name.clone(),
            span,
            target,
        });
    }
}

impl<'a, B: BoundTarget<'a, TcbDirectiveMetadata>> CombinedRecursiveAstVisitor<'a>
    for IndexerVisitor<'a, '_, B>
{
    fn visit(&mut self, node: CombinedNode<'a>) {
        if let CombinedNode::AstWithSource(ast_with_source) = node {
            let previous = self.current_ast_with_source.replace(AstSourceContext {
                source: ast_with_source.source.clone(),
                absolute_offset: ast_with_source.source_span.start,
            });
            self.visit(CombinedNode::Ast(&ast_with_source.ast));
            self.current_ast_with_source = previous;
        } else {
            walk_combined_node(self, node);
        }
    }

    fn visit_element(&mut self, element: &'a Element) {
        if let Some(id) = self.directive_host_to_identifier(DirectiveHostNode::Element(element)) {
            self.identifiers.push(TopLevelIdentifier::from_host(id));
        }
        for n in &element.attributes {
            self.visit(n.into());
        }
        for n in &element.inputs {
            self.visit(n.into());
        }
        for n in &element.outputs {
            self.visit(n.into());
        }
        for n in &element.directives {
            self.visit(n.into());
        }
        for n in &element.references {
            self.visit(n.into());
        }
        for n in &element.children {
            self.visit(n.into());
        }
    }

    fn visit_template(&mut self, template: &'a Template) {
        if let Some(id) = self.directive_host_to_identifier(DirectiveHostNode::Template(template)) {
            self.identifiers.push(TopLevelIdentifier::from_host(id));
        }
        for n in &template.attributes {
            self.visit(n.into());
        }
        for n in &template.inputs {
            self.visit(n.into());
        }
        for n in &template.outputs {
            self.visit(n.into());
        }
        for n in &template.directives {
            self.visit(n.into());
        }
        for n in &template.template_attrs {
            self.visit(n.into());
        }
        for n in &template.variables {
            self.visit(n.into());
        }
        for n in &template.references {
            self.visit(n.into());
        }
        for n in &template.children {
            self.visit(n.into());
        }
    }

    fn visit_reference(&mut self, reference: &'a Reference) {
        if let Some(id) = self.target_to_identifier(TmplTarget::Reference(reference)) {
            self.identifiers.push(TopLevelIdentifier::from_target(id));
        }
    }

    fn visit_variable(&mut self, variable: &'a Variable) {
        if let Some(id) = self.target_to_identifier(TmplTarget::Variable(variable)) {
            self.identifiers.push(TopLevelIdentifier::from_target(id));
        }
    }

    fn visit_let_declaration(&mut self, decl: &'a LetDeclaration) {
        if let Some(id) = self.target_to_identifier(TmplTarget::LetDeclaration(decl)) {
            self.identifiers.push(TopLevelIdentifier::from_target(id));
        }
        self.visit(CombinedNode::AstWithSource(&decl.value));
    }

    fn visit_bound_attribute(&mut self, attribute: &'a BoundAttribute) {
        if let Some(id) = self.binding_to_identifier(
            BindingNode::BoundAttribute(attribute),
            &attribute.name,
            &attribute.key_span,
            BindingKind::Input,
        ) {
            self.identifiers.push(id);
        }
        let source = attribute
            .value_span
            .as_ref()
            .map(ToString::to_string)
            .filter(|s| !s.is_empty());
        let absolute_offset = attribute.value_span.as_ref().map_or(0, |s| s.start.offset);
        let previous = self.current_ast_with_source.replace(AstSourceContext {
            source,
            absolute_offset,
        });
        self.visit(CombinedNode::Ast(&attribute.value.ast));
        self.current_ast_with_source = previous;
    }

    fn visit_bound_event(&mut self, event: &'a BoundEvent) {
        if let Some(id) = self.binding_to_identifier(
            BindingNode::BoundEvent(event),
            &event.name,
            &event.key_span,
            BindingKind::Output,
        ) {
            self.identifiers.push(id);
        }
        self.visit(CombinedNode::AstWithSource(&event.handler));
    }

    fn visit_text_attribute(&mut self, attribute: &'a TextAttribute) {
        let key_span = attribute
            .key_span
            .as_ref()
            .unwrap_or(&attribute.source_span);
        if let Some(id) = self.binding_to_identifier(
            BindingNode::TextAttribute(attribute),
            &attribute.name,
            key_span,
            BindingKind::Input,
        ) {
            self.identifiers.push(id);
        }
    }

    fn visit_property_read(&mut self, ast: &'a PropertyRead) {
        self.visit_property_identifier(ast);
        self.visit(CombinedNode::Ast(&ast.receiver));
    }

    fn visit_pipe(&mut self, ast: &'a BindingPipe) {
        self.visit_pipe_identifier(ast);
        self.visit(CombinedNode::Ast(&ast.exp));
        self.visit_all(&ast.args);
    }

    fn visit_comment(&mut self, _comment: &'a Comment) {}
}

/// Traverses `nodes` with an [`IndexerVisitor`] and returns `(identifiers, errors)`.
pub fn index_template<'a, B: BoundTarget<'a, TcbDirectiveMetadata>>(
    nodes: &'a [Node],
    bound_target: Option<&B>,
    pipes: &HashMap<String, ClassEntity>,
    template_offsets: &Utf8ToUtf16,
) -> (Vec<TopLevelIdentifier>, Vec<String>) {
    let mut visitor = IndexerVisitor::new(bound_target, pipes, template_offsets);
    visitor.visit_all_template_nodes(nodes);
    (visitor.identifiers, visitor.errors)
}

/// Indexes every component in the project (`HybridCompiler.getIndexedComponents`).
pub(crate) fn index_project(compiler: &FileCompiler<'_>) -> Result<Vec<IndexedComponent>, String> {
    let chunks = compiler.analyze_chunks()?;
    let tcb_config = compiler
        .options
        .tcb_config_override
        .clone()
        .unwrap_or_else(|| {
            build_type_checking_config(
                &compiler.options.type_checking,
                compiler.options.enable_template_type_checker,
            )
        });

    let mut indexed_components = Vec::new();
    let empty_pipes: HashMap<String, ClassEntity> = HashMap::new();

    for chunk in &chunks {
        for chunk_file in &chunk.files {
            if chunk_file.file_path.ends_with(".d.ts") {
                continue;
            }
            let path = Path::new(&chunk_file.file_path);
            let Ok(source_text) =
                oxc_resolver::FileSystem::read_to_string(compiler.analyzer.fs(), path)
            else {
                continue;
            };
            let Ok((file_analysis, wire)) = compiler.analyze_and_project(path, &source_text) else {
                continue;
            };
            if !wire.classes.iter().any(|cls| cls.component.is_some()) {
                continue;
            }

            let mut tcb_templates: HashMap<u32, TcbTemplate> = HashMap::new();
            for (class_data, wire_class) in
                compiler.emitted_classes(&file_analysis).zip(&wire.classes)
            {
                let DecoratorData::Component(comp_data) = &class_data.decorator else {
                    continue;
                };
                if wire_class.component.is_none() {
                    continue;
                }
                let parsed = parse_component_template_for_indexing(
                    comp_data,
                    wire_class,
                    &source_text,
                    &chunk_file.file_path,
                    compiler.options,
                );
                let preserve_whitespaces = comp_data
                    .preserve_whitespaces
                    .as_ref()
                    .and_then(ng_analyze::evaluator::Resolved::get_optional)
                    .or(compiler.options.preserve_whitespaces)
                    .unwrap_or(false);
                let is_direct = is_direct_inline_template(comp_data);
                tcb_templates.insert(
                    wire_class.span.start,
                    TcbTemplate {
                        nodes: parsed.parsed.nodes,
                        ng_content_selectors: parsed.parsed.ng_content_selectors,
                        preserve_whitespaces,
                        source: (!is_direct).then_some(parsed.template_parse_source),
                    },
                );
            }

            let resolved_declarations = crate::dependency_templates::resolve_ng_content_selectors(
                compiler.analyzer,
                &chunk_file.file_path,
                chunk_file.file_id,
                &source_text,
                &wire.classes,
                &tcb_templates,
                compiler.options,
                tcb_config.use_poisoned_data,
                compiler.dep_selectors_cache,
            );
            let tcb_targets = build_tcb_targets(
                &wire.classes,
                &tcb_templates,
                &resolved_declarations,
                compiler.options,
                &tcb_config,
            );

            let class_offsets = Utf8ToUtf16::new(&source_text);

            for cls in &wire.classes {
                let Some(class_name) = &cls.class_name else {
                    continue;
                };
                let Some(component) = &cls.component else {
                    continue;
                };
                let Some(parsed_template) = tcb_templates.get(&cls.span.start) else {
                    continue;
                };

                let external_offsets = parsed_template.source.as_deref().map(Utf8ToUtf16::new);
                let template_offsets = external_offsets.as_ref().unwrap_or(&class_offsets);

                let matching_target = tcb_targets.iter().find(|t| {
                    t.class_name == *class_name && t.class_meta.span.start == cls.span.start
                });

                let (identifiers, errors) = if let Some(target) = matching_target {
                    let adapted = adapt_tcb_input(
                        target,
                        "idx",
                        &chunk_file.file_path,
                        &tcb_config,
                        false,
                        Some(&source_text),
                    );
                    let binder = adapted.binder();
                    let bound_target = binder.bind(adapted.target(&parsed_template.nodes));
                    let mut pipe_map: HashMap<String, ClassEntity> = HashMap::new();
                    if let Some(registry) = &target.pipe_registry {
                        for (pipe_name, pipe_meta) in registry {
                            pipe_map.insert(
                                pipe_name.clone(),
                                ClassEntity {
                                    name: pipe_meta.class_name.clone(),
                                    file_path: pipe_meta.file_path.clone().unwrap_or_default(),
                                },
                            );
                        }
                    }
                    index_template(
                        &parsed_template.nodes,
                        Some(&bound_target),
                        &pipe_map,
                        template_offsets,
                    )
                } else {
                    index_template::<R3BoundTarget<'_, TcbDirectiveMetadata>>(
                        &parsed_template.nodes,
                        None,
                        &empty_pipes,
                        template_offsets,
                    )
                };

                let url_span = |s: &ng_analyze::SpanMetadata| {
                    let inner_start = (s.start as usize).saturating_add(1);
                    let inner_end = (s.end as usize).saturating_sub(1).max(inner_start);
                    SourceSpan::new(
                        convert_utf16_offset(&class_offsets, inner_start),
                        convert_utf16_offset(&class_offsets, inner_end),
                    )
                };

                let template_url = component.template_url.as_ref().and_then(|u| {
                    let span = u.string_literal_span.as_ref()?;
                    Some(UrlMetadata {
                        url: u.url.clone(),
                        span: url_span(span),
                        resolved_path: (!u.resolved_path.is_empty())
                            .then(|| u.resolved_path.clone()),
                    })
                });

                let style_urls = component
                    .style_urls
                    .as_ref()
                    .map(|urls| {
                        urls.iter()
                            .filter_map(|s| {
                                let span = s.string_literal_span.as_ref()?;
                                Some(UrlMetadata {
                                    url: s.url.clone(),
                                    span: url_span(span),
                                    resolved_path: (!s.resolved_path.is_empty())
                                        .then(|| s.resolved_path.clone()),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                let input_refs: Vec<_> = cls.inputs.iter().collect();
                let output_refs: Vec<_> = cls.outputs.iter().collect();
                let input_mapping = create_input_property_mapping(&input_refs, Some(&source_text));
                let output_mapping = create_output_property_mapping(&output_refs);

                let inputs = input_mapping
                    .iter()
                    .map(|m| IoMetadata {
                        directive_property: m.class_property_name.clone(),
                        binding_name: m.binding_property_name.clone(),
                    })
                    .collect();
                let outputs = output_mapping
                    .iter()
                    .map(|m| IoMetadata {
                        directive_property: m.class_property_name.clone(),
                        binding_name: m.binding_property_name.clone(),
                    })
                    .collect();

                let template_file_url = template_url
                    .as_ref()
                    .and_then(|u| u.resolved_path.as_deref())
                    .or_else(|| {
                        component
                            .template_url
                            .as_ref()
                            .map(|u| u.resolved_path.as_str())
                            .filter(|p| !p.is_empty())
                    })
                    .unwrap_or(&chunk_file.file_path)
                    .to_string();

                indexed_components.push(IndexedComponent {
                    name: class_name.clone(),
                    selector: component.selector.clone().filter(|s| !s.is_empty()),
                    file_url: chunk_file.file_path.clone(),
                    template: IndexedTemplate {
                        identifiers,
                        file_url: template_file_url,
                    },
                    errors,
                    template_url,
                    style_urls,
                    inputs,
                    outputs,
                });
            }
        }
    }

    Ok(indexed_components)
}

/// Per-component parsed template, host element, and bound directive/pipe inputs for `ng-ls`.
pub struct ComponentTemplateInspection {
    pub class_name: String,
    pub class_key: String,
    pub class_span_start: u32,
    pub type_check_id: String,
    pub template_nodes: Vec<Node>,
    /// External template text or evaluated inline string when not a direct template literal.
    pub template_source: Option<String>,
    /// Resolved path of external `templateUrl`, if any.
    pub template_url_path: Option<String>,
    pub adapted: Option<crate::typecheck::tcb_adapter::AdaptedTcbInput>,
    pub pipes: indexmap::IndexMap<String, PipeMeta>,
}

/// Parsed templates and metadata for all components/directives in one TypeScript file.
pub struct FileTemplateInspection {
    pub file_path: String,
    pub source_text: String,
    pub classes: Vec<ng_analyze::ClassMetadata>,
    pub components: Vec<ComponentTemplateInspection>,
    pub tcb_config: NgpTypeCheckingConfig,
}

/// Inspects a single TypeScript file for the language service, parsing templates and preparing
/// `AdaptedTcbInput` (directive matchers, pipes, host elements) without emitting JS.
pub(crate) fn inspect_file_for_ls(
    compiler: &FileCompiler<'_>,
    file_path: &Path,
) -> Result<Option<FileTemplateInspection>, String> {
    let tcb_config = build_type_checking_config(
        &compiler.options.type_checking,
        compiler.options.enable_template_type_checker,
    );
    let source_text = match oxc_resolver::FileSystem::read_to_string(
        compiler.analyzer.fs(),
        file_path,
    ) {
        Ok(text) => text,
        Err(_) => return Ok(None),
    };

    let Ok((file_analysis, wire)) = compiler.analyze_and_project(file_path, &source_text) else {
        return Ok(None);
    };
    let canonical_path = wire.file_path.clone();

    let mut tcb_templates: HashMap<u32, TcbTemplate> = HashMap::new();
    for (class_data, wire_class) in compiler.emitted_classes(&file_analysis).zip(&wire.classes) {
        let DecoratorData::Component(comp_data) = &class_data.decorator else {
            continue;
        };
        if wire_class.component.is_none() {
            continue;
        }
        let parsed = parse_component_template_for_indexing(
            comp_data,
            wire_class,
            &source_text,
            &canonical_path,
            compiler.options,
        );
        let preserve_whitespaces = comp_data
            .preserve_whitespaces
            .as_ref()
            .and_then(ng_analyze::evaluator::Resolved::get_optional)
            .or(compiler.options.preserve_whitespaces)
            .unwrap_or(false);
        let is_direct = is_direct_inline_template(comp_data);
        tcb_templates.insert(
            wire_class.span.start,
            TcbTemplate {
                nodes: parsed.parsed.nodes,
                ng_content_selectors: parsed.parsed.ng_content_selectors,
                preserve_whitespaces,
                source: (!is_direct).then_some(parsed.template_parse_source),
            },
        );
    }

    let resolved_declarations = crate::dependency_templates::resolve_ng_content_selectors(
        compiler.analyzer,
        &canonical_path,
        wire.file_id,
        &source_text,
        &wire.classes,
        &tcb_templates,
        compiler.options,
        tcb_config.use_poisoned_data,
        compiler.dep_selectors_cache,
    );
    let tcb_targets = build_tcb_targets(
        &wire.classes,
        &tcb_templates,
        &resolved_declarations,
        compiler.options,
        &tcb_config,
    );

    let mut components = Vec::new();
    for (idx, cls) in wire.classes.iter().enumerate() {
        let Some(class_name) = &cls.class_name else {
            continue;
        };
        if cls.component.is_none() && cls.directive.is_none() {
            continue;
        }
        let class_key = format!("{class_name}:{}", cls.span.start);
        let type_check_id = format!("tcb{}", idx + 1);
        let parsed_template = tcb_templates.get(&cls.span.start);
        let template_nodes = parsed_template
            .map(|t| t.nodes.clone())
            .unwrap_or_default();
        let template_source = parsed_template.and_then(|t| t.source.clone());
        let template_url_path = cls
            .component
            .as_ref()
            .and_then(|c| c.template_url.as_ref())
            .map(|u| u.resolved_path.clone())
            .filter(|p| !p.is_empty());

        let matching_target = tcb_targets
            .iter()
            .find(|t| t.class_name == *class_name && t.class_meta.span.start == cls.span.start);
        let (adapted, pipes) = if let Some(target) = matching_target {
            let adapted = adapt_tcb_input(
                target,
                &type_check_id,
                &canonical_path,
                &tcb_config,
                false,
                Some(&source_text),
            );
            let pipes = target.pipe_registry.clone().unwrap_or_default();
            (Some(adapted), pipes)
        } else {
            (None, indexmap::IndexMap::new())
        };

        components.push(ComponentTemplateInspection {
            class_name: class_name.clone(),
            class_key,
            class_span_start: cls.span.start,
            type_check_id,
            template_nodes,
            template_source,
            template_url_path,
            adapted,
            pipes,
        });
    }

    Ok(Some(FileTemplateInspection {
        file_path: canonical_path,
        source_text,
        classes: wire.classes,
        components,
        tcb_config,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{Project, ProjectConfig};
    use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile};
    use ng_template_parser::{parse_template, ParseTemplateOptions};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn index_project_files(
        files: &[(&str, &str)],
        angular_options: &str,
    ) -> (std::path::PathBuf, Vec<IndexedComponent>) {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "ng-transform-indexing-test-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let mut ts_files = Vec::new();
        for (rel, content) in files {
            let full = dir.join(rel);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&full, content).unwrap();
            if rel.ends_with(".ts") {
                ts_files.push(full.to_string_lossy().into_owned());
            }
        }

        let tsconfig_path = dir.join("tsconfig.json");
        let tsconfig = format!(
            r#"{{"compilerOptions": {{"experimentalDecorators": true}}, "angularCompilerOptions": {angular_options}, "files": {}}}"#,
            serde_json::to_string(&ts_files).unwrap()
        );
        std::fs::write(&tsconfig_path, tsconfig).unwrap();

        let config = ProjectConfig::read(&tsconfig_path, false).unwrap();
        let project = Project::open(&tsconfig_path, config, true, &dir).unwrap();
        let indexed = project.get_indexed_components().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        (dir, indexed)
    }

    #[test]
    fn indexes_inline_template_property_with_exact_file_offsets() {
        let component_content = "\n        import {Component} from '@angular/core';\n\n        @Component({\n          selector: 'test-cmp',\n          template: '{{foo}}',\n        })\n        export class TestCmp { foo = 0; }\n      ";
        let (dir, indexed) = index_project_files(&[("test.ts", component_content)], "{}");
        assert_eq!(indexed.len(), 1);
        let comp = &indexed[0];
        assert_eq!(comp.name, "TestCmp");
        assert_eq!(comp.selector.as_deref(), Some("test-cmp"));
        assert_eq!(comp.file_url, dir.join("test.ts").to_string_lossy());
        assert_eq!(comp.template.file_url, comp.file_url);
        assert!(comp.errors.is_empty());
        assert_eq!(
            comp.template.identifiers,
            vec![TopLevelIdentifier::Property {
                name: "foo".to_string(),
                span: SourceSpan::new(127, 130),
                target: None,
            }]
        );
    }

    #[test]
    fn indexes_external_template_without_preserving_whitespace() {
        let ts_content = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'test-cmp',
  templateUrl: './test.html',
  styleUrls: ['./test.css'],
})
export class TestCmp { foo = 0; }
"#;
        let (dir, indexed) = index_project_files(
            &[
                ("test.ts", ts_content),
                ("test.html", "  \n  {{foo}}"),
                ("test.css", "div { color: red; }"),
            ],
            r#"{"preserveWhitespaces": false}"#,
        );
        assert_eq!(indexed.len(), 1);
        let comp = &indexed[0];
        assert_eq!(
            comp.template.file_url,
            dir.join("test.html").to_string_lossy()
        );
        assert_eq!(
            comp.template.identifiers,
            vec![TopLevelIdentifier::Property {
                name: "foo".to_string(),
                span: SourceSpan::new(7, 10),
                target: None,
            }]
        );

        let tpl_url = comp.template_url.as_ref().expect("templateUrl present");
        assert_eq!(tpl_url.url, "./test.html");
        assert_eq!(
            &ts_content[tpl_url.span.start..tpl_url.span.end],
            "./test.html"
        );
        assert_eq!(comp.style_urls.len(), 1);
        assert_eq!(comp.style_urls[0].url, "./test.css");
        assert_eq!(
            &ts_content[comp.style_urls[0].span.start..comp.style_urls[0].span.end],
            "./test.css"
        );
    }

    #[test]
    fn indexes_elements_templates_directives_references_variables_and_let() {
        let ts_content = r#"
import {Component, Directive, Input, Output, EventEmitter} from '@angular/core';

@Directive({
  selector: '[myDir]',
  exportAs: 'myDir',
})
export class MyDir {
  @Input() dirInput = '';
  @Output() dirOutput = new EventEmitter<void>();
}

@Component({
  selector: 'test-cmp',
  templateUrl: './test.html',
  imports: [MyDir],
})
export class TestCmp {
  items = [1, 2];
  foo = 'bar';
  handle() {}
}
"#;
        let html = concat!(
            "<svg></svg>",
            "<div myDir #myRef=\"myDir\" [dirInput]=\"foo\" (dirOutput)=\"handle()\" attrA=\"1\"></div>",
            "<div #elRef>{{elRef}}</div>",
            "<ng-template let-x=\"val\">{{x}}</ng-template>",
            "@let local = foo; {{local}}",
            "<span *ngFor=\"let item of items\">{{item}}</span>",
        );
        let (dir, indexed) =
            index_project_files(&[("test.ts", ts_content), ("test.html", html)], "{}");
        assert_eq!(indexed.len(), 1);
        let comp = &indexed[0];
        assert!(comp.errors.is_empty());
        let expected_path = dir.join("test.ts").to_string_lossy().into_owned();

        // Namespaced <svg> stripped to "svg".
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Element { name, span, .. }
                if name == "svg" && *span == SourceSpan::new(1, 4)
        )));

        // Directive matched on <div>.
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Element { name, used_directives, attributes, .. }
                if name == "div"
                    && used_directives.iter().any(|d| d.node.name == "MyDir" && d.node.file_path == expected_path && d.selector.as_deref() == Some("[myDir]"))
                    && attributes.iter().any(|a| a.name == "attrA")
        )));

        // Directive input and output bindings.
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Input { name, target: Some(NodeTarget { node }), .. }
                if name == "dirInput" && node.name == "MyDir" && node.file_path == expected_path
        )));
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Output { name, target: Some(NodeTarget { node }), .. }
                if name == "dirOutput" && node.name == "MyDir" && node.file_path == expected_path
        )));

        // Reference targeting directive vs element.
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Reference { name, target: Some(ReferenceTargetInfo { directive: Some(d), .. }), .. }
                if name == "myRef" && d.name == "MyDir"
        )));
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Reference { name, target: Some(ReferenceTargetInfo { node, directive: None }), .. }
                if name == "elRef" && node.name == "div" && node.kind == DirectiveHostKind::Element
        )));

        // Property targeting Reference, Variable, and LetDeclaration.
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: Some(ExpressionTarget::Reference { name: ref_name, .. }), .. }
                if name == "elRef" && ref_name == "elRef"
        )));
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: Some(ExpressionTarget::Variable { name: var_name, .. }), .. }
                if name == "x" && var_name == "x"
        )));
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: Some(ExpressionTarget::LetDeclaration { name: let_name, .. }), .. }
                if name == "local" && let_name == "local"
        )));
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: Some(ExpressionTarget::Variable { name: var_name, .. }), .. }
                if name == "item" && var_name == "item"
        )));

        // Method call on component.
        assert!(comp.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: None, .. } if name == "handle"
        )));
    }

    #[test]
    fn indexes_pipes_and_cross_file_ngmodule_components() {
        let pipe_ts = r#"
import {Pipe, PipeTransform} from '@angular/core';

@Pipe({ name: 'myPipe' })
export class MyPipe implements PipeTransform {
  transform(v: string) { return v; }
}
"#;
        let child_ts = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'child-cmp',
  template: '<div></div>',
  standalone: false,
})
export class ChildCmp {}
"#;
        let app_ts = r#"
import {Component, NgModule} from '@angular/core';
import {ChildCmp} from './child';
import {MyPipe} from './my_pipe';

@Component({
  template: '<child-cmp></child-cmp>{{ val | myPipe: arg | unknownPipe }}',
  standalone: false,
})
export class AppCmp {
  val = 'a';
  arg = 'b';
}

@NgModule({
  declarations: [ChildCmp, AppCmp],
  imports: [MyPipe],
})
export class AppModule {}
"#;
        let (dir, indexed) = index_project_files(
            &[
                ("my_pipe.ts", pipe_ts),
                ("child.ts", child_ts),
                ("app.ts", app_ts),
            ],
            "{}",
        );
        assert_eq!(indexed.len(), 2);

        let app = indexed.iter().find(|c| c.name == "AppCmp").unwrap();
        assert_eq!(app.selector.as_deref(), Some("ng-component"));
        let expected_child = dir.join("child.ts").to_string_lossy().into_owned();
        let expected_pipe = dir.join("my_pipe.ts").to_string_lossy().into_owned();

        assert!(app.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Element { name, used_directives, .. }
                if name == "child-cmp"
                    && used_directives.iter().any(|d| d.node.name == "ChildCmp" && d.node.file_path == expected_child)
        )));
        assert!(app.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Pipe { name, target: Some(NodeTarget { node }), .. }
                if name == "myPipe" && node.name == "MyPipe" && node.file_path == expected_pipe
        )));
        assert!(app.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Pipe { name, target: None, .. } if name == "unknownPipe"
        )));
        assert!(app.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: None, .. } if name == "arg"
        )));
    }

    #[test]
    fn indexes_component_inputs_outputs_and_signal_models() {
        let ts_content = r#"
import {Component, Input, Output, EventEmitter, input, output, model} from '@angular/core';

@Component({
  selector: 'io-cmp',
  template: '<div></div>',
  inputs: ['decIn', 'decAliasField: decAlias'],
  outputs: ['decOut'],
})
export class IoCmp {
  decIn = 0;
  decAliasField = 0;
  @Input('propAlias') propField = 0;
  sigIn = input<string>();
  sigInAlias = input<string>('', {alias: 'customIn'});
  decOut = new EventEmitter();
  @Output('outAlias') outField = new EventEmitter();
  sigOut = output<string>();
  sigModel = model<number>(0);
}
"#;
        let (_, indexed) = index_project_files(&[("io.ts", ts_content)], "{}");
        assert_eq!(indexed.len(), 1);
        let comp = &indexed[0];
        assert!(comp.inputs.contains(&IoMetadata {
            directive_property: "decAliasField".to_string(),
            binding_name: "decAlias".to_string(),
        }));
        assert!(comp.inputs.contains(&IoMetadata {
            directive_property: "propField".to_string(),
            binding_name: "propAlias".to_string(),
        }));
        assert!(comp.inputs.contains(&IoMetadata {
            directive_property: "sigInAlias".to_string(),
            binding_name: "customIn".to_string(),
        }));
        assert!(comp.inputs.contains(&IoMetadata {
            directive_property: "sigModel".to_string(),
            binding_name: "sigModel".to_string(),
        }));
        assert!(comp.outputs.contains(&IoMetadata {
            directive_property: "sigModel".to_string(),
            binding_name: "sigModelChange".to_string(),
        }));
        assert!(comp.outputs.contains(&IoMetadata {
            directive_property: "outField".to_string(),
            binding_name: "outAlias".to_string(),
        }));
    }

    #[test]
    fn converts_utf8_offsets_to_utf16_and_handles_html_entities_and_empty_bound_attrs() {
        // `é` is 2 UTF-8 bytes / 1 UTF-16 unit, `😊` is 4 UTF-8 bytes / 2 UTF-16 units.
        let template = "<p>é😊</p><img src=\"&nbsp;{{foo}}\" /><div [bar]></div>";
        let parsed = parse_template(
            template,
            "test.html",
            &ParseTemplateOptions {
                preserve_whitespaces: true,
                preserve_line_endings: true,
                leading_trivia_chars: Some(Vec::new()),
                ..Default::default()
            },
        );
        let offsets = Utf8ToUtf16::new(template);
        let pipes = HashMap::new();
        let (ids, errors) = index_template::<R3BoundTarget<'_, TcbDirectiveMetadata>>(
            &parsed.nodes,
            None,
            &pipes,
            &offsets,
        );
        assert!(errors.is_empty());

        let expected_utf16_start = template[..template.find("foo").unwrap()]
            .encode_utf16()
            .count();
        assert!(ids.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, span, target: None }
                if name == "foo" && *span == SourceSpan::new(expected_utf16_start, expected_utf16_start + 3)
        )));
        // `[bar]` without value should not produce a property identifier.
        assert!(!ids.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, .. } if name == "bar"
        )));
    }

    #[test]
    fn records_errors_for_malformed_spans() {
        let file = ParseSourceFile::new("something else", "test.html");
        let start = ParseLocation::new(file.clone(), 0, 0, 0);
        let end = ParseLocation::new(file, 14, 0, 14);
        let span = ParseSourceSpan::new(start, end);
        let var = Variable {
            name: "nonexistent".to_string(),
            value: String::new(),
            source_span: span.clone(),
            key_span: span,
            value_span: None,
        };
        let offsets = Utf8ToUtf16::new("something else");
        let pipes = HashMap::new();
        let mut visitor =
            IndexerVisitor::<R3BoundTarget<'_, TcbDirectiveMetadata>>::new(None, &pipes, &offsets);
        visitor.visit_variable(&var);
        assert_eq!(visitor.errors.len(), 1);
        assert!(visitor.errors[0].contains("Impossible state"));
    }

    #[test]
    fn indexes_static_text_inputs_ignores_native_bindings_and_arrow_params() {
        let ts_content = r#"
import {Component, Input} from '@angular/core';

@Component({
  selector: 'child-cmp',
  template: '',
})
export class ChildCmp {
  @Input() myInput = '';
}

@Component({
  selector: 'host-cmp',
  templateUrl: './host.html',
  imports: [ChildCmp],
})
export class HostCmp {
  isDisabled = false;
  items = [1, 2];
  offset = 1;
  saved = false;
  obj = { prop: 1 };
  handleClick() {}
}
"#;
        let html = concat!(
            "<child-cmp myInput=\"staticVal\"></child-cmp>",
            "<button [disabled]=\"isDisabled\" (click)=\"saved = true\" title=\"native\"></button>",
            "{{ this.obj?.prop }}",
            "{{ items.map(x => x + offset) }}",
            "{{   offset // comment   }}",
            "{{ fwdRef }}<div #fwdRef></div>",
            "<svg *ngIf=\"true\"></svg>",
        );
        let (_, indexed) =
            index_project_files(&[("host.ts", ts_content), ("host.html", html)], "{}");
        let host = indexed.iter().find(|c| c.name == "HostCmp").unwrap();
        assert!(host.errors.is_empty());

        // Static text attribute claimed by ChildCmp input.
        assert!(host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Input { name, target: Some(NodeTarget { node }), .. }
                if name == "myInput" && node.name == "ChildCmp"
        )));
        // Native DOM bindings/events/attributes must NOT be emitted as Input/Output.
        assert!(!host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Input { name, .. } if name == "disabled" || name == "title"
        )));
        assert!(!host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Output { name, .. } if name == "click"
        )));
        // Property write in event handler.
        assert!(host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: None, .. } if name == "saved"
        )));
        // `this.obj?.prop` indexes `obj` only, not `prop`.
        assert!(host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, target: None, .. } if name == "obj"
        )));
        assert!(!host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, .. } if name == "prop"
        )));
        // Arrow function parameter `x` is ignored, while `items` and `offset` are indexed.
        assert!(!host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property { name, .. } if name == "x"
        )));
        assert_eq!(
            host.template
                .identifiers
                .iter()
                .filter(
                    |id| matches!(id, TopLevelIdentifier::Property { name, .. } if name == "offset")
                )
                .count(),
            2
        );
        // Forward reference resolves to `#fwdRef`.
        assert!(host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Property {
                name,
                target: Some(ExpressionTarget::Reference { name: r, .. }),
                ..
            } if name == "fwdRef" && r == "fwdRef"
        )));
        // Namespaced `<svg *ngIf="true">` produces Template with name "svg".
        assert!(host.template.identifiers.iter().any(|id| matches!(
            id,
            TopLevelIdentifier::Template { name, .. } if name == "svg"
        )));

        // JSON serialization produces camelCase tags expected by ngp_test_driver.ts.
        let json: serde_json::Value = serde_json::to_value(host).unwrap();
        assert_eq!(json["name"], "HostCmp");
        assert!(json["template"]["identifiers"].is_array());
    }
}
