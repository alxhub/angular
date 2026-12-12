//! Detection of selectorless templates (the TS pipeline's `src/selectorless.ts`).

use std::collections::HashSet;

use ng_template_parser::expression_parser::ast::{AstVisitor, BindingPipe, BindingPipeType};
use ng_template_parser::r3_ast::{
    BoundAttribute, BoundEvent, BoundText, Component, Directive, Element, Node, Visitor,
};

/// `SelectorlessPipeAnalyzer`: tracks the pipes referenced by class name.
struct SelectorlessPipeAnalyzer<'s> {
    symbols: &'s mut Option<HashSet<String>>,
}

impl AstVisitor for SelectorlessPipeAnalyzer<'_> {
    fn visit_pipe(&mut self, ast: &BindingPipe) {
        if ast.pipe_type == BindingPipeType::ReferencedDirectly {
            track_symbol(self.symbols, &ast.name);
        }
        self.visit(&ast.exp);
        self.visit_all(&ast.args);
    }
}

fn track_symbol(symbols: &mut Option<HashSet<String>>, name: &str) {
    symbols
        .get_or_insert_with(HashSet::new)
        .insert(name.to_string());
}

/// `SelectorlessDirectivesAnalyzer`.
#[derive(Default)]
struct SelectorlessDirectivesAnalyzer {
    symbols: Option<HashSet<String>>,
}

impl SelectorlessDirectivesAnalyzer {
    fn pipe_analyzer(&mut self) -> SelectorlessPipeAnalyzer<'_> {
        SelectorlessPipeAnalyzer {
            symbols: &mut self.symbols,
        }
    }
}

impl Visitor for SelectorlessDirectivesAnalyzer {
    fn visit_element(&mut self, element: &Element) {
        for input in &element.inputs {
            self.pipe_analyzer().visit(&input.value.ast);
        }
        for output in &element.outputs {
            self.pipe_analyzer().visit(&output.handler.ast);
        }
        // `super.visitElement(element)`.
        element
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        element
            .outputs
            .iter()
            .for_each(|a| self.visit_bound_event(a));
        element
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        self.visit_all(&element.children);
    }

    fn visit_bound_text(&mut self, text: &BoundText) {
        self.pipe_analyzer().visit(&text.value.ast);
    }

    fn visit_bound_attribute(&mut self, attribute: &BoundAttribute) {
        self.pipe_analyzer().visit(&attribute.value.ast);
    }

    fn visit_bound_event(&mut self, event: &BoundEvent) {
        self.pipe_analyzer().visit(&event.handler.ast);
    }

    fn visit_component(&mut self, component: &Component) {
        track_symbol(&mut self.symbols, &component.component_name);
        // `super.visitComponent(component)`.
        component
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        component
            .outputs
            .iter()
            .for_each(|a| self.visit_bound_event(a));
        component
            .directives
            .iter()
            .for_each(|d| self.visit_directive(d));
        self.visit_all(&component.children);
    }

    fn visit_directive(&mut self, directive: &Directive) {
        track_symbol(&mut self.symbols, &directive.name);
        // `super.visitDirective(directive)`.
        directive
            .inputs
            .iter()
            .for_each(|a| self.visit_bound_attribute(a));
        directive
            .outputs
            .iter()
            .for_each(|a| self.visit_bound_event(a));
    }
}

/// The result of [`analyze_template_for_selectorless`].
pub struct SelectorlessAnalysis {
    pub is_selectorless: bool,
    pub local_referenced_symbols: Option<HashSet<String>>,
}

/// `analyzeTemplateForSelectorless`.
pub fn analyze_template_for_selectorless(template: &[Node]) -> SelectorlessAnalysis {
    let mut analyzer = SelectorlessDirectivesAnalyzer::default();
    for node in template {
        analyzer.visit_node(node);
    }
    let is_selectorless = analyzer
        .symbols
        .as_ref()
        .is_some_and(|symbols| !symbols.is_empty());
    SelectorlessAnalysis {
        is_selectorless,
        local_referenced_symbols: analyzer.symbols,
    }
}
