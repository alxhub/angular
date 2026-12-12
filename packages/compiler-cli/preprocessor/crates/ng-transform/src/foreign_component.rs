//! Analysis of template features relating to foreign components: a port of the TS pipeline's
//! `analyzeForeignComponentFeatures` (`src/foreign_component.ts`), itself a port of ngtsc's
//! (annotations/component/src/foreign_component.ts). A finding poisons the component in ngtsc, so
//! the processor does not compile it.
//!
//! The transform reports the findings as NG8025–NG8029 diagnostics and skips the component.

use std::collections::HashMap;

use ng_template_parser::expression_parser::ast::BindingType;
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{BoundAttribute, ContentBlock, Element, Node};
use oxc_span::Span;

/// `FOREIGN_COMPONENT_UNSUPPORTED_BINDING`.
const FOREIGN_COMPONENT_UNSUPPORTED_BINDING: u32 = 8025;
/// `INVALID_CONTENT_PLACEMENT`.
const INVALID_CONTENT_PLACEMENT: u32 = 8026;
/// `FOREIGN_COMPONENT_CONTENT_UNNECESSARY_FOR_CHILDREN`.
const FOREIGN_COMPONENT_CONTENT_UNNECESSARY_FOR_CHILDREN: u32 = 8027;
/// `CONFLICTING_CONTENT_DECLARATION`.
const CONFLICTING_CONTENT_DECLARATION: u32 = 8028;
/// `CONFLICTING_CONTENT_AND_PROPERTY`.
const CONFLICTING_CONTENT_AND_PROPERTY: u32 = 8029;

/// The intrinsic property name used to project children into a foreign component.
const CHILDREN: &str = "children";

/// A problem `analyzeForeignComponentFeatures` reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignComponentDiagnostic {
    pub code: u32,
    pub span: Span,
    pub message: String,
    /// The related locations ngtsc attaches (upstream c7fd4a2ed9), in the template.
    pub related_information: Vec<ForeignComponentRelatedInformation>,
}

/// A related location of a [`ForeignComponentDiagnostic`] (`NgRelatedInformation`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignComponentRelatedInformation {
    pub span: Span,
    pub message: String,
}

/// `analyzeForeignComponentFeatures`: the findings for `nodes`, whose foreign components are
/// those registered under `foreign_component_names` via `foreignImports`.
pub fn analyze_foreign_component_features(
    nodes: &[Node],
    foreign_component_names: &[String],
) -> Vec<ForeignComponentDiagnostic> {
    let mut analyzer = ForeignComponentFeatureAnalyzer {
        foreign_component_names,
        current_parent: Parent::None,
        diagnostics: Vec::new(),
        seen_content_blocks: HashMap::new(),
    };
    analyzer.visit_all(nodes);
    analyzer.diagnostics
}

/// The node the visitor is inside (`currentParent`): only whether it is an element matters, and
/// which one, to key the `@content` blocks seen per foreign component.
#[derive(Clone, Copy)]
enum Parent<'a> {
    None,
    Element(&'a Element),
    Other,
}

struct ForeignComponentFeatureAnalyzer<'a> {
    foreign_component_names: &'a [String],
    current_parent: Parent<'a>,
    diagnostics: Vec<ForeignComponentDiagnostic>,
    /// The named `@content` blocks seen for each foreign component element (keyed by its span).
    seen_content_blocks: HashMap<(u32, u32), HashMap<String, Span>>,
}

/// `input.type === BindingType.Property`.
fn is_property_binding(input: &BoundAttribute) -> bool {
    input.type_ == BindingType::Property
}

/// The span a template diagnostic is reported at: the offsets of `span` (upstream
/// `makeTemplateDiagnostic` reads `span.start.offset` and `span.end.offset`).
fn diagnostic_span(span: &ParseSourceSpan) -> Span {
    Span::new(span.start.offset as u32, span.end.offset as u32)
}

impl<'a> ForeignComponentFeatureAnalyzer<'a> {
    fn report(&mut self, code: u32, span: Span, message: impl Into<String>) {
        self.report_with_related_information(code, span, message, Vec::new());
    }

    fn report_with_related_information(
        &mut self,
        code: u32,
        span: Span,
        message: impl Into<String>,
        related_information: Vec<ForeignComponentRelatedInformation>,
    ) {
        self.diagnostics.push(ForeignComponentDiagnostic {
            code,
            span,
            message: message.into(),
            related_information,
        });
    }

    fn element_is_foreign_component(&self, tag_name: &str) -> bool {
        self.foreign_component_names.iter().any(|n| n == tag_name)
    }

    fn visit_all(&mut self, nodes: &'a [Node]) {
        for node in nodes {
            self.visit(node);
        }
    }

    /// Visits `children` with `parent` as the current parent, restoring the previous one after.
    fn visit_children_of(&mut self, parent: Parent<'a>, children: &'a [Node]) {
        let prev_parent = self.current_parent;
        self.current_parent = parent;
        self.visit_all(children);
        self.current_parent = prev_parent;
    }

    fn visit(&mut self, node: &'a Node) {
        match node {
            Node::Element(element) => {
                if self.element_is_foreign_component(&element.name) {
                    self.validate_foreign_component(element);
                }
                self.visit_children_of(Parent::Element(element), &element.children);
            }
            Node::Template(template) => {
                self.visit_children_of(Parent::Other, &template.children);
            }
            Node::IfBlock(block) => {
                let prev_parent = self.current_parent;
                self.current_parent = Parent::Other;
                for branch in &block.branches {
                    self.visit_children_of(Parent::Other, &branch.children);
                }
                self.current_parent = prev_parent;
            }
            Node::ForLoopBlock(block) => {
                let prev_parent = self.current_parent;
                self.current_parent = Parent::Other;
                self.visit_all(&block.children);
                if let Some(empty) = &block.empty {
                    self.visit_children_of(Parent::Other, &empty.children);
                }
                self.current_parent = prev_parent;
            }
            Node::SwitchBlock(block) => {
                let prev_parent = self.current_parent;
                self.current_parent = Parent::Other;
                for group in &block.groups {
                    self.visit_children_of(Parent::Other, &group.children);
                }
                self.current_parent = prev_parent;
            }
            Node::DeferredBlock(block) => {
                let prev_parent = self.current_parent;
                self.current_parent = Parent::Other;
                self.visit_all(&block.children);
                if let Some(placeholder) = &block.placeholder {
                    self.visit_children_of(Parent::Other, &placeholder.children);
                }
                if let Some(loading) = &block.loading {
                    self.visit_children_of(Parent::Other, &loading.children);
                }
                if let Some(error) = &block.error {
                    self.visit_children_of(Parent::Other, &error.children);
                }
                self.current_parent = prev_parent;
            }
            // The analyzer does not override `visitBoundaryBlock` or `visitComponent`, so their
            // children keep the enclosing parent.
            Node::BoundaryBlock(block) => {
                self.visit_all(&block.children);
                for error_block in &block.error_blocks {
                    self.visit_all(&error_block.children);
                }
            }
            Node::Component(component) => self.visit_all(&component.children),
            Node::Content(content) => {
                self.visit_children_of(Parent::Other, &content.children);
            }
            Node::ContentBlock(block) => {
                match self.current_parent {
                    Parent::Element(parent) if self.element_is_foreign_component(&parent.name) => {
                        self.validate_content_block(parent, block);
                    }
                    _ => self.report(
                        INVALID_CONTENT_PLACEMENT,
                        diagnostic_span(&block.source_span),
                        "@content blocks are only valid as direct children of foreign components.",
                    ),
                }
                self.visit_children_of(Parent::Other, &block.children);
            }
            Node::Comment(_)
            | Node::Text(_)
            | Node::BoundText(_)
            | Node::LetDeclaration(_)
            | Node::Icu(_)
            | Node::UnknownBlock(_) => {}
        }
    }

    fn validate_foreign_component(&mut self, element: &Element) {
        if !element.outputs.is_empty() {
            self.report(
                FOREIGN_COMPONENT_UNSUPPORTED_BINDING,
                diagnostic_span(&element.source_span),
                "Foreign components do not support event bindings.",
            );
        }
        if !element.references.is_empty() {
            self.report(
                FOREIGN_COMPONENT_UNSUPPORTED_BINDING,
                diagnostic_span(&element.source_span),
                "Foreign components do not support references.",
            );
        }
        if element
            .inputs
            .iter()
            .any(|input| !is_property_binding(input))
        {
            self.report(
                FOREIGN_COMPONENT_UNSUPPORTED_BINDING,
                diagnostic_span(&element.source_span),
                "Foreign components only support static attributes and property bindings.",
            );
        }

        // A foreign component maps implicit child nodes to a 'children' property; binding
        // `[children]` or setting a static `children` attribute as well is a conflict.
        let conflicting_source = element
            .inputs
            .iter()
            .find(|input| is_property_binding(input) && input.name == CHILDREN)
            .map(|input| diagnostic_span(&input.source_span))
            .or_else(|| {
                element
                    .attributes
                    .iter()
                    .find(|attr| attr.name == CHILDREN)
                    .map(|attr| diagnostic_span(&attr.source_span))
            });
        let Some(conflicting_source) = conflicting_source else {
            return;
        };

        // Explicit `@content` blocks are mapped to properties by their name, so only child nodes
        // that are not content blocks are passed to the 'children' property.
        let Some(first_child) = element
            .children
            .iter()
            .find(|child| !matches!(child, Node::ContentBlock(_)))
        else {
            return;
        };

        self.report_with_related_information(
            CONFLICTING_CONTENT_AND_PROPERTY,
            conflicting_source,
            format!(
                "A foreign component cannot have both a '{}' property and child nodes.",
                CHILDREN
            ),
            vec![ForeignComponentRelatedInformation {
                span: diagnostic_span(first_child.source_span()),
                message: "Child nodes are defined here.".to_string(),
            }],
        );
    }

    fn validate_content_block(&mut self, parent: &Element, block: &ContentBlock) {
        let seen = self
            .seen_content_blocks
            .entry((
                parent.source_span.start.offset as u32,
                parent.source_span.end.offset as u32,
            ))
            .or_default();
        let first_decl = seen.get(&block.name).copied();
        if first_decl.is_none() {
            seen.insert(block.name.clone(), diagnostic_span(&block.source_span));
        }
        if let Some(first_decl) = first_decl {
            self.report_with_related_information(
                CONFLICTING_CONTENT_DECLARATION,
                diagnostic_span(&block.source_span),
                format!(
                    "A @content block with the name '{}' has already been defined for this component.",
                    block.name
                ),
                vec![ForeignComponentRelatedInformation {
                    span: first_decl,
                    message: format!(
                        "The @content block '{}' was first defined here.",
                        block.name
                    ),
                }],
            );
        }

        // A `@content` block projects content into a property of the foreign component, so the
        // parent binding or setting the same property is a conflict.
        let conflict = parent
            .inputs
            .iter()
            .find(|input| is_property_binding(input) && input.name == block.name)
            .map(|input| diagnostic_span(&input.source_span))
            .or_else(|| {
                parent
                    .attributes
                    .iter()
                    .find(|attr| attr.name == block.name)
                    .map(|attr| diagnostic_span(&attr.source_span))
            });
        if let Some(conflict) = conflict {
            self.report_with_related_information(
                CONFLICTING_CONTENT_AND_PROPERTY,
                diagnostic_span(&block.source_span),
                format!(
                    "A @content block with the name '{}' conflicts with a property on the parent component.",
                    block.name
                ),
                vec![ForeignComponentRelatedInformation {
                    span: conflict,
                    message: format!("The property '{}' is defined here.", block.name),
                }],
            );
        }

        // A `@content (children)` block without parameters is unnecessary: child nodes are
        // passed to the `children` property implicitly.
        if block.name == CHILDREN && block.variables.is_empty() {
            self.report(
                FOREIGN_COMPONENT_CONTENT_UNNECESSARY_FOR_CHILDREN,
                diagnostic_span(&block.source_span),
                format!(
                    "Defining a @content ({}) block with no parameters is unnecessary. Pass children as direct nested content of the foreign component instead.",
                    CHILDREN
                ),
            );
        }
    }
}
