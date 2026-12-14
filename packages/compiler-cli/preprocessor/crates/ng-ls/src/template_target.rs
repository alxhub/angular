//! Template cursor target resolution — faithful Rust port of
//! `packages/language-service/src/shared/template_target.ts`.
//!
//! Operates in UTF-8 byte offsets matching `ng-template-parser`'s `ParseSourceSpan` and
//! `AbsoluteSourceSpan`.

use crate::text::is_within;
use ng_template_parser::expression_parser::ast::{AbsoluteSourceSpan, AST};
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{
    BoundAttribute, BoundEvent, DeferredBlock, DeferredBlockError, DeferredBlockLoading,
    DeferredBlockPlaceholder, DeferredTrigger, Element, ForLoopBlock, ForLoopBlockEmpty,
    HostElement, IfBlockBranch, LetDeclaration, Node, Reference, SwitchBlockCase,
    SwitchBlockCaseGroup, SwitchExhaustiveCheck, Template, TextAttribute, UnknownBlock, Variable,
};

/// A node in the template or expression AST path recorded while walking to the cursor.
#[derive(Debug, Clone)]
pub enum PathItem<'a> {
    Node(&'a Node),
    HostElement(&'a HostElement),
    TextAttribute(&'a TextAttribute),
    BoundAttribute(&'a BoundAttribute),
    BoundEvent(&'a BoundEvent),
    Reference(&'a Reference),
    Variable(&'a Variable),
    DeferredTrigger(&'a DeferredTrigger),
    DeferredPlaceholder(&'a DeferredBlockPlaceholder),
    DeferredLoading(&'a DeferredBlockLoading),
    DeferredError(&'a DeferredBlockError),
    ForLoopEmpty(&'a ForLoopBlockEmpty),
    IfBranch(&'a IfBlockBranch),
    SwitchCase(&'a SwitchBlockCase),
    SwitchCaseGroup(&'a SwitchBlockCaseGroup),
    SwitchExhaustiveCheck(&'a SwitchExhaustiveCheck),
    Expr(&'a AST),
    OutsideKeyValueMarker,
}

impl<'a> PathItem<'a> {
    pub fn as_element(&self) -> Option<&'a Element> {
        match self {
            PathItem::Node(Node::Element(el)) => Some(el),
            _ => None,
        }
    }

    pub fn as_template(&self) -> Option<&'a Template> {
        match self {
            PathItem::Node(Node::Template(tpl)) => Some(tpl),
            _ => None,
        }
    }

    pub fn is_element_or_template(&self) -> bool {
        matches!(self, PathItem::Node(Node::Element(_) | Node::Template(_)))
    }

    pub fn key_span(&self) -> Option<&'a ParseSourceSpan> {
        match self {
            PathItem::TextAttribute(a) => a.key_span.as_ref(),
            PathItem::BoundAttribute(a) => Some(&a.key_span),
            PathItem::BoundEvent(e) => Some(&e.key_span),
            PathItem::Reference(r) => Some(&r.key_span),
            PathItem::Variable(v) => Some(&v.key_span),
            _ => None,
        }
    }

    pub fn value_span(&self) -> Option<&'a ParseSourceSpan> {
        match self {
            PathItem::TextAttribute(a) => a.value_span.as_ref(),
            PathItem::BoundAttribute(a) => a.value_span.as_ref(),
            PathItem::BoundEvent(e) => Some(&e.handler_span),
            PathItem::Reference(r) => r.value_span.as_ref(),
            PathItem::Variable(v) => v.value_span.as_ref(),
            _ => None,
        }
    }

    /// Returns the primary display/text UTF-8 byte span `(start, end)` for this item
    /// (port of `getTextSpanOfNode`).
    pub fn text_span(&self) -> Option<(usize, usize)> {
        if let Some(ks) = self.key_span() {
            return Some((ks.start.offset, ks.end.offset));
        }
        match self {
            PathItem::Expr(AST::PropertyRead(p)) => Some((p.name_span.start, p.name_span.end)),
            PathItem::Expr(AST::SafePropertyRead(p)) => Some((p.name_span.start, p.name_span.end)),
            PathItem::Expr(AST::BindingPipe(p)) => Some((p.name_span.start, p.name_span.end)),
            PathItem::Expr(e) => {
                let s = expr_source_span(e);
                Some((s.start, s.end))
            }
            PathItem::Node(n) => {
                let s = n.source_span();
                Some((s.start.offset, s.end.offset))
            }
            PathItem::HostElement(h) => Some((h.source_span.start.offset, h.source_span.end.offset)),
            PathItem::TextAttribute(a) => Some((a.source_span.start.offset, a.source_span.end.offset)),
            PathItem::BoundAttribute(a) => Some((a.source_span.start.offset, a.source_span.end.offset)),
            PathItem::BoundEvent(e) => Some((e.source_span.start.offset, e.source_span.end.offset)),
            PathItem::Reference(r) => Some((r.source_span.start.offset, r.source_span.end.offset)),
            PathItem::Variable(v) => Some((v.source_span.start.offset, v.source_span.end.offset)),
            PathItem::DeferredTrigger(t) => {
                let s = t.source_span();
                Some((s.start.offset, s.end.offset))
            }
            PathItem::DeferredPlaceholder(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
            PathItem::DeferredLoading(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
            PathItem::DeferredError(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
            PathItem::ForLoopEmpty(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
            PathItem::IfBranch(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
            PathItem::SwitchCase(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
            PathItem::SwitchCaseGroup(b) => Some((b.source_span.start.offset, b.source_span.end.offset)),
            PathItem::SwitchExhaustiveCheck(b) => Some((b.name_span.start.offset, b.name_span.end.offset)),
            PathItem::OutsideKeyValueMarker => None,
        }
    }

    /// Returns the full source span `(start, end)` in UTF-8 bytes.
    pub fn source_span_bytes(&self) -> Option<(usize, usize)> {
        match self {
            PathItem::Expr(e) => {
                let s = expr_source_span(e);
                Some((s.start, s.end))
            }
            PathItem::Node(n) => {
                let s = n.source_span();
                Some((s.start.offset, s.end.offset))
            }
            PathItem::HostElement(h) => Some((h.source_span.start.offset, h.source_span.end.offset)),
            PathItem::TextAttribute(a) => Some((a.source_span.start.offset, a.source_span.end.offset)),
            PathItem::BoundAttribute(a) => Some((a.source_span.start.offset, a.source_span.end.offset)),
            PathItem::BoundEvent(e) => Some((e.source_span.start.offset, e.source_span.end.offset)),
            PathItem::Reference(r) => Some((r.source_span.start.offset, r.source_span.end.offset)),
            PathItem::Variable(v) => Some((v.source_span.start.offset, v.source_span.end.offset)),
            PathItem::DeferredTrigger(t) => {
                let s = t.source_span();
                Some((s.start.offset, s.end.offset))
            }
            PathItem::DeferredPlaceholder(b) => {
                Some((b.source_span.start.offset, b.source_span.end.offset))
            }
            PathItem::DeferredLoading(b) => {
                Some((b.source_span.start.offset, b.source_span.end.offset))
            }
            PathItem::DeferredError(b) => {
                Some((b.source_span.start.offset, b.source_span.end.offset))
            }
            PathItem::ForLoopEmpty(b) => {
                Some((b.source_span.start.offset, b.source_span.end.offset))
            }
            PathItem::IfBranch(b) => Some((b.source_span.start.offset, b.source_span.end.offset)),
            PathItem::SwitchCase(b) => Some((b.source_span.start.offset, b.source_span.end.offset)),
            PathItem::SwitchCaseGroup(b) => {
                Some((b.source_span.start.offset, b.source_span.end.offset))
            }
            PathItem::SwitchExhaustiveCheck(b) => {
                Some((b.source_span.start.offset, b.source_span.end.offset))
            }
            PathItem::OutsideKeyValueMarker => None,
        }
    }

    pub fn template_name(&self) -> Option<&'a str> {
        match self {
            PathItem::Expr(AST::PropertyRead(p)) => Some(&p.name),
            PathItem::Expr(AST::SafePropertyRead(p)) => Some(&p.name),
            PathItem::Expr(AST::BindingPipe(p)) => Some(&p.name),
            PathItem::Variable(v) => Some(&v.name),
            PathItem::Reference(r) => Some(&r.name),
            PathItem::TextAttribute(a) => Some(&a.name),
            PathItem::BoundAttribute(a) => Some(&a.name),
            PathItem::BoundEvent(e) => Some(&e.name),
            PathItem::Node(Node::LetDeclaration(l)) => Some(&l.name),
            PathItem::Node(Node::Element(el)) => Some(&el.name),
            PathItem::Node(Node::Template(tpl)) => tpl.tag_name.as_deref().or(Some("ng-template")),
            _ => None,
        }
    }
}

/// Contextual disambiguation of the targeted node at a cursor position.
#[derive(Debug, Clone)]
pub enum TargetContext<'a> {
    RawExpression {
        node: &'a AST,
        parents: Vec<&'a AST>,
    },
    CallExpressionInArgContext {
        node: &'a AST,
    },
    RawTemplateNode {
        node: PathItem<'a>,
    },
    ElementInTagContext {
        element: &'a Element,
    },
    ElementInBodyContext {
        element: &'a Element,
    },
    AttributeInKeyContext {
        node: PathItem<'a>,
    },
    AttributeInValueContext {
        node: PathItem<'a>,
    },
    TwoWayBindingContext {
        input: &'a BoundAttribute,
        output: &'a BoundEvent,
    },
}

impl<'a> TargetContext<'a> {
    pub fn primary_item(&self) -> PathItem<'a> {
        match self {
            TargetContext::RawExpression { node, .. }
            | TargetContext::CallExpressionInArgContext { node } => PathItem::Expr(node),
            TargetContext::RawTemplateNode { node }
            | TargetContext::AttributeInKeyContext { node }
            | TargetContext::AttributeInValueContext { node } => node.clone(),
            TargetContext::ElementInTagContext { element }
            | TargetContext::ElementInBodyContext { element } => {
                // Handled via Element pointer match in callers; expose via text_span helper too.
                // Note: callers can match ElementInTagContext / ElementInBodyContext directly.
                let _ = element;
                PathItem::OutsideKeyValueMarker
            }
            TargetContext::TwoWayBindingContext { input, .. } => PathItem::BoundAttribute(input),
        }
    }

    pub fn text_span(&self) -> Option<(usize, usize)> {
        match self {
            TargetContext::ElementInTagContext { element }
            | TargetContext::ElementInBodyContext { element } => Some((
                element.source_span.start.offset,
                element.source_span.end.offset,
            )),
            other => other.primary_item().text_span(),
        }
    }

    pub fn template_name(&self) -> Option<&'a str> {
        match self {
            TargetContext::ElementInTagContext { element }
            | TargetContext::ElementInBodyContext { element } => Some(&element.name),
            other => other.primary_item().template_name(),
        }
    }
}

/// Result of [`get_target_at_position`] / [`get_target_at_host_position`].
#[derive(Debug, Clone)]
pub struct TemplateTarget<'a> {
    pub position: usize,
    pub context: TargetContext<'a>,
    pub template: Option<&'a Template>,
    pub parent: Option<PathItem<'a>>,
}

/// Resolves the most specific template or expression AST node at UTF-8 byte `position`.
pub fn get_target_at_position<'a>(
    template: &'a [Node],
    position: usize,
) -> Option<TemplateTarget<'a>> {
    let mut visitor = TemplateTargetVisitor {
        position,
        path: Vec::new(),
    };
    visitor.visit_nodes(template);
    finalize_path(visitor.path, position)
}

/// Resolves the most specific host binding/listener node at UTF-8 byte `position`.
pub fn get_target_at_host_position<'a>(
    host_element: &'a HostElement,
    position: usize,
) -> Option<TemplateTarget<'a>> {
    let mut visitor = TemplateTargetVisitor {
        position,
        path: Vec::new(),
    };
    visitor.visit_host_element(host_element);
    finalize_path(visitor.path, position)
}

fn finalize_path<'a>(path: Vec<PathItem<'a>>, position: usize) -> Option<TemplateTarget<'a>> {
    let matched_outside_kv = path
        .iter()
        .any(|p| matches!(p, PathItem::OutsideKeyValueMarker));
    let strict_path: Vec<PathItem<'a>> = path
        .into_iter()
        .filter(|p| !matches!(p, PathItem::OutsideKeyValueMarker))
        .collect();
    if strict_path.is_empty() {
        return None;
    }

    let candidate = strict_path.last()?;
    if matched_outside_kv && candidate.is_element_or_template() {
        return None;
    }

    let mut enclosing_template: Option<&'a Template> = None;
    for item in strict_path.iter().rev().skip(1) {
        if let Some(tpl) = item.as_template() {
            enclosing_template = Some(tpl);
            break;
        }
    }

    let context = match candidate {
        PathItem::Expr(ast) => {
            let arg_span = match ast {
                AST::Call(c) => Some(c.argument_span),
                AST::SafeCall(c) => Some(c.argument_span),
                _ => None,
            };
            if let Some(arg_span) = arg_span {
                if is_within(position, arg_span.start, arg_span.end) {
                    TargetContext::CallExpressionInArgContext { node: ast }
                } else {
                    let parents = collect_expr_parents(&strict_path);
                    TargetContext::RawExpression { node: ast, parents }
                }
            } else {
                let parents = collect_expr_parents(&strict_path);
                TargetContext::RawExpression { node: ast, parents }
            }
        }
        PathItem::Node(Node::Element(el)) => {
            if is_within_tag_body(position, el) {
                TargetContext::ElementInBodyContext { element: el }
            } else {
                TargetContext::ElementInTagContext { element: el }
            }
        }
        PathItem::BoundEvent(ev) => {
            let prev = strict_path
                .len()
                .checked_sub(2)
                .and_then(|i| strict_path.get(i));
            if let Some(PathItem::BoundAttribute(attr)) = prev {
                if ev.name == format!("{}Change", attr.name) {
                    TargetContext::TwoWayBindingContext {
                        input: attr,
                        output: ev,
                    }
                } else if is_within(position, ev.key_span.start.offset, ev.key_span.end.offset) {
                    TargetContext::AttributeInKeyContext {
                        node: PathItem::BoundEvent(ev),
                    }
                } else {
                    TargetContext::AttributeInValueContext {
                        node: PathItem::BoundEvent(ev),
                    }
                }
            } else if is_within(position, ev.key_span.start.offset, ev.key_span.end.offset) {
                TargetContext::AttributeInKeyContext {
                    node: PathItem::BoundEvent(ev),
                }
            } else {
                TargetContext::AttributeInValueContext {
                    node: PathItem::BoundEvent(ev),
                }
            }
        }
        PathItem::BoundAttribute(attr) => {
            if is_within(
                position,
                attr.key_span.start.offset,
                attr.key_span.end.offset,
            ) {
                TargetContext::AttributeInKeyContext {
                    node: PathItem::BoundAttribute(attr),
                }
            } else {
                TargetContext::AttributeInValueContext {
                    node: PathItem::BoundAttribute(attr),
                }
            }
        }
        PathItem::TextAttribute(attr) if attr.key_span.is_some() => {
            let ks = attr.key_span.as_ref().unwrap();
            if is_within(position, ks.start.offset, ks.end.offset) {
                TargetContext::AttributeInKeyContext {
                    node: PathItem::TextAttribute(attr),
                }
            } else {
                TargetContext::AttributeInValueContext {
                    node: PathItem::TextAttribute(attr),
                }
            }
        }
        other => TargetContext::RawTemplateNode {
            node: other.clone(),
        },
    };

    let parent = if matches!(context, TargetContext::TwoWayBindingContext { .. }) {
        strict_path
            .len()
            .checked_sub(3)
            .and_then(|i| strict_path.get(i))
            .cloned()
    } else {
        strict_path
            .len()
            .checked_sub(2)
            .and_then(|i| strict_path.get(i))
            .cloned()
    };

    Some(TemplateTarget {
        position,
        context,
        template: enclosing_template,
        parent,
    })
}

fn collect_expr_parents<'a>(strict_path: &[PathItem<'a>]) -> Vec<&'a AST> {
    let mut parents: Vec<&'a AST> = strict_path
        .iter()
        .filter_map(|p| match p {
            PathItem::Expr(ast) => Some(*ast),
            _ => None,
        })
        .collect();
    parents.pop();
    parents
}

struct TemplateTargetVisitor<'a> {
    position: usize,
    path: Vec<PathItem<'a>>,
}

impl<'a> TemplateTargetVisitor<'a> {
    fn should_stop_for_key_span(&self, current_key_span: Option<&ParseSourceSpan>) -> bool {
        let Some(last) = self.path.last() else {
            return false;
        };
        if let Some(last_ks) = last.key_span() {
            let within_last = is_within(self.position, last_ks.start.offset, last_ks.end.offset);
            let within_curr = current_key_span
                .is_some_and(|ks| is_within(self.position, ks.start.offset, ks.end.offset));
            if within_last && !within_curr {
                return true;
            }
        }
        if let PathItem::Node(Node::UnknownBlock(UnknownBlock { name_span, .. })) = last {
            if is_within(self.position, name_span.start.offset, name_span.end.offset) {
                return true;
            }
        }
        false
    }

    fn is_within_kv(
        &self,
        key_span: Option<&ParseSourceSpan>,
        value_span: Option<&ParseSourceSpan>,
    ) -> bool {
        let in_key = key_span
            .is_some_and(|ks| is_within(self.position, ks.start.offset, ks.end.offset));
        let in_val = value_span
            .is_some_and(|vs| is_within(self.position, vs.start.offset, vs.end.offset));
        in_key || in_val
    }

    fn visit_host_element(&mut self, host: &'a HostElement) {
        let matches = host.bindings.iter().any(|b| {
            is_within(self.position, b.source_span.start.offset, b.source_span.end.offset)
        }) || host.listeners.iter().any(|l| {
            is_within(self.position, l.source_span.start.offset, l.source_span.end.offset)
        });
        if !matches {
            return;
        }
        self.path.push(PathItem::HostElement(host));
        for b in &host.bindings {
            self.visit_bound_attribute(b);
        }
        for l in &host.listeners {
            self.visit_bound_event(l);
        }
    }

    fn visit_nodes(&mut self, nodes: &'a [Node]) {
        for node in nodes {
            self.visit_node(node);
        }
    }

    fn visit_node(&mut self, node: &'a Node) {
        let (start, end) = get_span_including_end_tag(node);
        if !is_within(self.position, start, end) {
            return;
        }
        if self.should_stop_for_key_span(None) {
            return;
        }
        self.path.push(PathItem::Node(node));
        match node {
            Node::Element(el) => self.visit_element(el),
            Node::Template(tpl) => self.visit_template(tpl),
            Node::Content(c) => {
                for attr in &c.attributes {
                    self.visit_text_attribute(attr);
                }
                self.visit_nodes(&c.children);
            }
            Node::ContentBlock(b) => self.visit_nodes(&b.children),
            Node::BoundText(bt) => self.visit_expr(&bt.value.ast),
            Node::Icu(icu) => {
                for (_, v) in &icu.vars {
                    if is_within(
                        self.position,
                        v.source_span.start.offset,
                        v.source_span.end.offset,
                    ) {
                        self.visit_expr(&v.value.ast);
                    }
                }
            }
            Node::DeferredBlock(def) => self.visit_deferred_block(def),
            Node::SwitchBlock(sw) => {
                self.visit_expr(&sw.expression.ast);
                for g in &sw.groups {
                    self.visit_switch_case_group(g);
                }
                for u in &sw.unknown_blocks {
                    if is_within(
                        self.position,
                        u.source_span.start.offset,
                        u.source_span.end.offset,
                    ) {
                        // Already inside unknown block; no children.
                    }
                }
                if let Some(ex) = &sw.exhaustive_check {
                    if is_within(
                        self.position,
                        ex.source_span.start.offset,
                        ex.source_span.end.offset,
                    ) {
                        self.path.push(PathItem::SwitchExhaustiveCheck(ex));
                    }
                }
            }
            Node::ForLoopBlock(fl) => self.visit_for_loop(fl),
            Node::IfBlock(ifb) => {
                for br in &ifb.branches {
                    if is_within(
                        self.position,
                        br.source_span.start.offset,
                        br.source_span.end.offset,
                    ) {
                        self.path.push(PathItem::IfBranch(br));
                        if let Some(expr) = &br.expression {
                            self.visit_expr(&expr.ast);
                        }
                        if let Some(alias) = &br.expression_alias {
                            self.visit_variable(alias);
                        }
                        self.visit_nodes(&br.children);
                    }
                }
            }
            Node::BoundaryBlock(b) => {
                self.visit_nodes(&b.children);
                for err in &b.error_blocks {
                    if is_within(
                        self.position,
                        err.source_span.start.offset,
                        err.source_span.end.offset,
                    ) {
                        for v in &err.context_variables {
                            self.visit_variable(v);
                        }
                        if let Some(expr) = &err.expression {
                            self.visit_expr(expr);
                        }
                        self.visit_nodes(&err.children);
                    }
                }
            }
            Node::LetDeclaration(LetDeclaration { value, .. }) => {
                self.visit_expr(&value.ast);
            }
            Node::Component(comp) => {
                for a in &comp.attributes {
                    self.visit_text_attribute(a);
                }
                for i in &comp.inputs {
                    self.visit_bound_attribute(i);
                }
                for o in &comp.outputs {
                    self.visit_bound_event(o);
                }
                for r in &comp.references {
                    self.visit_reference(r);
                }
                self.visit_nodes(&comp.children);
            }
            Node::Comment(_) | Node::Text(_) | Node::UnknownBlock(_) => {}
        }
    }

    fn visit_element(&mut self, el: &'a Element) {
        let start_len = self.path.len();
        for a in &el.attributes {
            self.visit_text_attribute(a);
        }
        for i in &el.inputs {
            self.visit_bound_attribute(i);
        }
        if self.path.len() != start_len
            && !matches!(self.path.last(), Some(PathItem::BoundAttribute(_)))
        {
            return;
        }
        for o in &el.outputs {
            self.visit_bound_event(o);
        }
        for r in &el.references {
            self.visit_reference(r);
        }
        if self.path.len() != start_len {
            return;
        }
        self.visit_nodes(&el.children);
    }

    fn visit_template(&mut self, tpl: &'a Template) {
        let start_len = self.path.len();
        for a in &tpl.attributes {
            self.visit_text_attribute(a);
        }
        for i in &tpl.inputs {
            self.visit_bound_attribute(i);
        }
        if self.path.len() != start_len
            && !matches!(self.path.last(), Some(PathItem::BoundAttribute(_)))
        {
            return;
        }
        for o in &tpl.outputs {
            self.visit_bound_event(o);
        }
        for ta in &tpl.template_attrs {
            match ta {
                ng_template_parser::r3_ast::TemplateAttr::Text(a) => self.visit_text_attribute(a),
                ng_template_parser::r3_ast::TemplateAttr::Bound(b) => self.visit_bound_attribute(b),
            }
        }
        for r in &tpl.references {
            self.visit_reference(r);
        }
        for v in &tpl.variables {
            self.visit_variable(v);
        }
        if self.path.len() != start_len {
            return;
        }
        self.visit_nodes(&tpl.children);
    }

    fn visit_text_attribute(&mut self, attr: &'a TextAttribute) {
        if !is_within(
            self.position,
            attr.source_span.start.offset,
            attr.source_span.end.offset,
        ) {
            return;
        }
        if self.should_stop_for_key_span(attr.key_span.as_ref()) {
            return;
        }
        if attr.key_span.is_some()
            && !self.is_within_kv(attr.key_span.as_ref(), attr.value_span.as_ref())
        {
            self.path.push(PathItem::OutsideKeyValueMarker);
        } else {
            self.path.push(PathItem::TextAttribute(attr));
        }
    }

    fn visit_bound_attribute(&mut self, attr: &'a BoundAttribute) {
        if !is_within(
            self.position,
            attr.source_span.start.offset,
            attr.source_span.end.offset,
        ) {
            return;
        }
        if self.should_stop_for_key_span(Some(&attr.key_span)) {
            return;
        }
        if !self.is_within_kv(Some(&attr.key_span), attr.value_span.as_ref()) {
            self.path.push(PathItem::OutsideKeyValueMarker);
            return;
        }
        self.path.push(PathItem::BoundAttribute(attr));
        if attr.value_span.is_some() {
            self.visit_expr(&attr.value.ast);
        }
    }

    fn visit_bound_event(&mut self, ev: &'a BoundEvent) {
        if !is_within(
            self.position,
            ev.source_span.start.offset,
            ev.source_span.end.offset,
        ) {
            return;
        }
        if self.should_stop_for_key_span(Some(&ev.key_span)) {
            return;
        }
        if !self.is_within_kv(Some(&ev.key_span), Some(&ev.handler_span)) {
            self.path.push(PathItem::OutsideKeyValueMarker);
            return;
        }
        self.path.push(PathItem::BoundEvent(ev));
        if !is_bound_event_with_synthetic_handler(ev) {
            self.visit_expr(&ev.handler.ast);
        }
    }

    fn visit_reference(&mut self, r: &'a Reference) {
        if !is_within(
            self.position,
            r.source_span.start.offset,
            r.source_span.end.offset,
        ) {
            return;
        }
        if self.should_stop_for_key_span(Some(&r.key_span)) {
            return;
        }
        if !self.is_within_kv(Some(&r.key_span), r.value_span.as_ref()) {
            self.path.push(PathItem::OutsideKeyValueMarker);
        } else {
            self.path.push(PathItem::Reference(r));
        }
    }

    fn visit_variable(&mut self, v: &'a Variable) {
        if !is_within(
            self.position,
            v.source_span.start.offset,
            v.source_span.end.offset,
        ) {
            return;
        }
        if self.should_stop_for_key_span(Some(&v.key_span)) {
            return;
        }
        if !self.is_within_kv(Some(&v.key_span), v.value_span.as_ref()) {
            self.path.push(PathItem::OutsideKeyValueMarker);
        } else {
            self.path.push(PathItem::Variable(v));
        }
    }

    fn visit_deferred_block(&mut self, def: &'a DeferredBlock) {
        for (_, trigger) in def.triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in def.prefetch_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        for (_, trigger) in def.hydrate_triggers.iter() {
            self.visit_deferred_trigger(trigger);
        }
        self.visit_nodes(&def.children);
        if let Some(p) = &def.placeholder {
            if is_within(
                self.position,
                p.source_span.start.offset,
                p.source_span.end.offset,
            ) {
                self.path.push(PathItem::DeferredPlaceholder(p));
                self.visit_nodes(&p.children);
            }
        }
        if let Some(l) = &def.loading {
            if is_within(
                self.position,
                l.source_span.start.offset,
                l.source_span.end.offset,
            ) {
                self.path.push(PathItem::DeferredLoading(l));
                self.visit_nodes(&l.children);
            }
        }
        if let Some(e) = &def.error {
            if is_within(
                self.position,
                e.source_span.start.offset,
                e.source_span.end.offset,
            ) {
                self.path.push(PathItem::DeferredError(e));
                self.visit_nodes(&e.children);
            }
        }
    }

    fn visit_deferred_trigger(&mut self, trigger: &'a DeferredTrigger) {
        let s = trigger.source_span();
        if !is_within(self.position, s.start.offset, s.end.offset) {
            return;
        }
        self.path.push(PathItem::DeferredTrigger(trigger));
        match trigger {
            DeferredTrigger::Bound(b) => self.visit_expr(&b.value.ast),
            DeferredTrigger::Viewport(v) => {
                if let Some(opts) = &v.options {
                    for val in &opts.values {
                        self.visit_expr(val);
                    }
                }
            }
            _ => {}
        }
    }

    fn visit_switch_case_group(&mut self, g: &'a SwitchBlockCaseGroup) {
        if !is_within(
            self.position,
            g.source_span.start.offset,
            g.source_span.end.offset,
        ) {
            return;
        }
        self.path.push(PathItem::SwitchCaseGroup(g));
        for c in &g.cases {
            if is_within(
                self.position,
                c.source_span.start.offset,
                c.source_span.end.offset,
            ) {
                self.path.push(PathItem::SwitchCase(c));
                if let Some(expr) = &c.expression {
                    self.visit_expr(&expr.ast);
                }
            }
        }
        self.visit_nodes(&g.children);
    }

    fn visit_for_loop(&mut self, fl: &'a ForLoopBlock) {
        self.visit_variable(&fl.item);
        for v in &fl.context_variables {
            self.visit_variable(v);
        }
        self.visit_expr(&fl.expression.ast);
        if let Some(tb) = &fl.track_by {
            self.visit_expr(&tb.ast);
        }
        self.visit_nodes(&fl.children);
        if let Some(empty) = &fl.empty {
            if is_within(
                self.position,
                empty.source_span.start.offset,
                empty.source_span.end.offset,
            ) {
                self.path.push(PathItem::ForLoopEmpty(empty));
                self.visit_nodes(&empty.children);
            }
        }
    }

    fn visit_expr(&mut self, ast: &'a AST) {
        if matches!(ast, AST::ImplicitReceiver(_) | AST::ThisReceiver(_)) {
            return;
        }
        let s = expr_source_span(ast);
        if !is_within(self.position, s.start, s.end) {
            return;
        }
        self.path.push(PathItem::Expr(ast));
        match ast {
            AST::EmptyExpr(_)
            | AST::ImplicitReceiver(_)
            | AST::ThisReceiver(_)
            | AST::LiteralPrimitive(_)
            | AST::RegularExpressionLiteral(_) => {}
            AST::Chain(n) => {
                for e in &n.expressions {
                    self.visit_expr(e);
                }
            }
            AST::Conditional(n) => {
                self.visit_expr(&n.condition);
                self.visit_expr(&n.true_exp);
                self.visit_expr(&n.false_exp);
            }
            AST::PropertyRead(n) => self.visit_expr(&n.receiver),
            AST::SafePropertyRead(n) => self.visit_expr(&n.receiver),
            AST::KeyedRead(n) => {
                self.visit_expr(&n.receiver);
                self.visit_expr(&n.key);
            }
            AST::SafeKeyedRead(n) => {
                self.visit_expr(&n.receiver);
                self.visit_expr(&n.key);
            }
            AST::BindingPipe(n) => {
                self.visit_expr(&n.exp);
                for a in &n.args {
                    self.visit_expr(a);
                }
            }
            AST::LiteralArray(n) => {
                for e in &n.expressions {
                    self.visit_expr(e);
                }
            }
            AST::SpreadElement(n) => self.visit_expr(&n.expression),
            AST::LiteralMap(n) => {
                for v in &n.values {
                    self.visit_expr(v);
                }
            }
            AST::Interpolation(n) => {
                for e in &n.expressions {
                    self.visit_expr(e);
                }
            }
            AST::Binary(n) => {
                self.visit_expr(&n.left);
                self.visit_expr(&n.right);
            }
            AST::Unary(n) => self.visit_expr(&n.expr),
            AST::PrefixNot(n) => self.visit_expr(&n.expression),
            AST::TypeofExpression(n) => self.visit_expr(&n.expression),
            AST::VoidExpression(n) => self.visit_expr(&n.expression),
            AST::NonNullAssert(n) => self.visit_expr(&n.expression),
            AST::Call(n) => {
                self.visit_expr(&n.receiver);
                for a in &n.args {
                    self.visit_expr(a);
                }
            }
            AST::SafeCall(n) => {
                self.visit_expr(&n.receiver);
                for a in &n.args {
                    self.visit_expr(a);
                }
            }
            AST::TaggedTemplateLiteral(n) => {
                self.visit_expr(&n.tag);
                for e in &n.template.expressions {
                    self.visit_expr(e);
                }
            }
            AST::TemplateLiteral(n) => {
                for e in &n.expressions {
                    self.visit_expr(e);
                }
            }
            AST::ParenthesizedExpression(n) => self.visit_expr(&n.expression),
            AST::ArrowFunction(n) => self.visit_expr(&n.body),
        }
    }
}

pub fn expr_source_span(ast: &AST) -> AbsoluteSourceSpan {
    match ast {
        AST::EmptyExpr(n) => n.source_span,
        AST::ImplicitReceiver(n) => n.source_span,
        AST::ThisReceiver(n) => n.source_span,
        AST::Chain(n) => n.source_span,
        AST::Conditional(n) => n.source_span,
        AST::PropertyRead(n) => n.source_span,
        AST::SafePropertyRead(n) => n.source_span,
        AST::KeyedRead(n) => n.source_span,
        AST::SafeKeyedRead(n) => n.source_span,
        AST::BindingPipe(n) => n.source_span,
        AST::LiteralPrimitive(n) => n.source_span,
        AST::LiteralArray(n) => n.source_span,
        AST::SpreadElement(n) => n.source_span,
        AST::LiteralMap(n) => n.source_span,
        AST::Interpolation(n) => n.source_span,
        AST::Binary(n) => n.source_span,
        AST::Unary(n) => n.source_span,
        AST::PrefixNot(n) => n.source_span,
        AST::TypeofExpression(n) => n.source_span,
        AST::VoidExpression(n) => n.source_span,
        AST::NonNullAssert(n) => n.source_span,
        AST::Call(n) => n.source_span,
        AST::SafeCall(n) => n.source_span,
        AST::TaggedTemplateLiteral(n) => n.source_span,
        AST::TemplateLiteral(n) => n.source_span,
        AST::ParenthesizedExpression(n) => n.source_span,
        AST::ArrowFunction(n) => n.source_span,
        AST::RegularExpressionLiteral(n) => n.source_span,
    }
}

pub fn is_bound_event_with_synthetic_handler(ev: &BoundEvent) -> bool {
    match &ev.handler.ast {
        AST::EmptyExpr(_) => true,
        AST::LiteralPrimitive(p) => matches!(
            &p.value,
            ng_template_parser::expression_parser::ast::LiteralValue::String(s) if s == "ERROR"
        ),
        _ => false,
    }
}

pub fn get_span_including_end_tag(node: &Node) -> (usize, usize) {
    let base = node.source_span();
    let start = base.start.offset;
    let mut end = base.end.offset;
    match node {
        Node::Element(el) => {
            if let Some(end_span) = &el.end_source_span {
                end = end_span.end.offset;
            } else if let Some(last) = el.children.last() {
                end = get_span_including_end_tag(last).1;
            }
        }
        Node::Template(tpl) => {
            if let Some(end_span) = &tpl.end_source_span {
                end = end_span.end.offset;
            } else if let Some(last) = tpl.children.last() {
                end = get_span_including_end_tag(last).1;
            }
        }
        _ => {}
    }
    (start, end)
}

fn is_within_tag_body(position: usize, el: &Element) -> bool {
    let tag_end_pos = el.source_span.start.offset + 1 + el.name.len();
    position > tag_end_pos
}

#[cfg(test)]
mod tests {
    use super::*;
    use ng_template_parser::{parse_template, ParseTemplateOptions};

    #[test]
    fn resolves_property_read_and_element_contexts() {
        let tpl = r#"<div [title]="user.name">{{ greeting }}</div>"#;
        let parsed = parse_template(tpl, "test.html", &ParseTemplateOptions::default());

        // Inside `div` tag name
        let t = get_target_at_position(&parsed.nodes, 2).unwrap();
        assert!(matches!(t.context, TargetContext::ElementInTagContext { .. }));

        // Inside `[title]` key
        let t = get_target_at_position(&parsed.nodes, tpl.find("title").unwrap() + 1).unwrap();
        assert!(matches!(
            t.context,
            TargetContext::AttributeInKeyContext {
                node: PathItem::BoundAttribute(_)
            }
        ));

        // Inside `user.name` -> `name` PropertyRead
        let t = get_target_at_position(&parsed.nodes, tpl.find("name").unwrap() + 1).unwrap();
        assert!(matches!(
            t.context,
            TargetContext::RawExpression {
                node: AST::PropertyRead(p),
                ..
            } if p.name == "name"
        ));

        // Inside `{{ greeting }}`
        let t = get_target_at_position(&parsed.nodes, tpl.find("greeting").unwrap() + 2).unwrap();
        assert!(matches!(
            t.context,
            TargetContext::RawExpression {
                node: AST::PropertyRead(p),
                ..
            } if p.name == "greeting"
        ));
    }

    #[test]
    fn resolves_two_way_binding_and_call_arg_context() {
        let tpl = r#"<input [(ngModel)]="val" (click)="save()" />"#;
        let parsed = parse_template(tpl, "test.html", &ParseTemplateOptions::default());

        let t = get_target_at_position(&parsed.nodes, tpl.find("ngModel").unwrap() + 2).unwrap();
        assert!(matches!(
            t.context,
            TargetContext::TwoWayBindingContext { .. }
        ));

        let t = get_target_at_position(&parsed.nodes, tpl.find("()").unwrap() + 1).unwrap();
        assert!(matches!(
            t.context,
            TargetContext::CallExpressionInArgContext { .. }
        ));
    }
}
