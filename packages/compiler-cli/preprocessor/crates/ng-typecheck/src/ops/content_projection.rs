//! The op flagging control flow that prevents content projection (upstream
//! `typecheck/ops/content_projection.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/ops/content_projection.ts

use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher};
use ng_template_parser::r3_ast::Node;
use ng_template_parser::render3::view::t2_api::DirectiveOwner;

use crate::api::DiagnosticCategoryLabel;
use crate::oob::{ControlFlowNode, OutOfBandDiagnosticCategory};
use crate::ops::base::{TcbOp, TcbResult};
use crate::ops::codegen::TcbExpr;
use crate::ops::context::Context;
use crate::ops::scope::{ContentProjectionRoot, Scope};
use ng_template_parser::render3::view::util::{create_css_selector_from_node, ElementOrTemplate};

/// A `TcbOp` that finds and flags control flow nodes that interfere with content projection
/// (upstream `TcbControlFlowContentProjectionOp`).
///
/// Context:
/// Control flow blocks try to emulate the content projection behavior of `*ngIf` and `*ngFor`
/// in order to reduce breakages when moving from one syntax to the other (see #52414), however
/// the approach only works if there's only one element at the root of the control flow
/// expression. This means that a stray sibling node (e.g. text) can prevent an element from
/// being projected into the right slot. The purpose of the `TcbOp` is to find any places where a
/// node at the root of a control flow expression *would have been projected* into a specific
/// slot, if the control flow node didn't exist.
pub struct TcbControlFlowContentProjectionOp<'a> {
    category: OutOfBandDiagnosticCategory,
    element: ContentProjectionRoot<'a>,
    ng_content_selectors: Vec<String>,
    component_name: String,
}

impl<'a> TcbControlFlowContentProjectionOp<'a> {
    pub fn new(
        tcb: &Context<'a>,
        element: ContentProjectionRoot<'a>,
        ng_content_selectors: Vec<String>,
        component_name: String,
    ) -> Self {
        // We only need to account for `error` and `warning` since
        // this check won't be enabled for `suppress`.
        let category = if tcb.env.config().control_flow_preventing_content_projection
            == DiagnosticCategoryLabel::Error
        {
            OutOfBandDiagnosticCategory::Error
        } else {
            OutOfBandDiagnosticCategory::Warning
        };
        Self {
            category,
            element,
            ng_content_selectors,
            component_name,
        }
    }

    fn find_potential_control_flow_nodes(
        &self,
        tcb: &Context<'a>,
    ) -> Vec<(ControlFlowNode<'a>, &'a [Node])> {
        let mut result = Vec::new();

        for child in self.element.children() {
            match child {
                Node::ForLoopBlock(child) => {
                    if self.should_check(tcb, &child.children) {
                        result.push((ControlFlowNode::ForLoopBlock(child), &child.children[..]));
                    }
                    if let Some(empty) = &child.empty {
                        if self.should_check(tcb, &empty.children) {
                            result.push((
                                ControlFlowNode::ForLoopBlockEmpty(empty),
                                &empty.children[..],
                            ));
                        }
                    }
                }
                Node::IfBlock(child) => {
                    for branch in &child.branches {
                        if self.should_check(tcb, &branch.children) {
                            result.push((
                                ControlFlowNode::IfBlockBranch(branch),
                                &branch.children[..],
                            ));
                        }
                    }
                }
                Node::SwitchBlock(child) => {
                    for current in &child.groups {
                        if self.should_check(tcb, &current.children) {
                            result.push((
                                ControlFlowNode::SwitchBlockCaseGroup(current),
                                &current.children[..],
                            ));
                        }
                    }
                }
                // `@error` blocks aren't checked, because they don't copy the
                // tag name and attributes of their root node for content projection.
                Node::BoundaryBlock(child) if self.should_check(tcb, &child.children) => {
                    result.push((ControlFlowNode::BoundaryBlock(child), &child.children[..]));
                }
                _ => {}
            }
        }

        result
    }

    fn should_check(&self, tcb: &Context<'a>, children: &[Node]) -> bool {
        // Skip nodes with less than two children since it's impossible
        // for them to run into the issue that we're checking for.
        if children.len() < 2 {
            return false;
        }

        let mut has_seen_root_node = false;

        // Check the number of root nodes while skipping empty text where relevant.
        for child in children {
            // `@let` declarations don't render anything so they don't affect content projection.
            if let Node::LetDeclaration(_) = child {
                continue;
            }

            // Normally `preserveWhitspaces` would have been accounted for during parsing, however
            // in `ngtsc/annotations/component/src/resources.ts#parseExtractedTemplate` we enable
            // `preserveWhitespaces` to preserve the accuracy of source maps diagnostics. This
            // means that we have to account for it here since the presence of text nodes affects
            // the content projection behavior.
            let is_ignored_text = matches!(child, Node::Text(text)
                if !tcb.host_preserve_whitespaces && text.value.trim().is_empty());
            if !is_ignored_text {
                // Content projection will be affected if there's more than one root node.
                if has_seen_root_node {
                    return true;
                }
                has_seen_root_node = true;
            }
        }

        false
    }
}

impl<'a> TcbOp<'a> for TcbControlFlowContentProjectionOp<'a> {
    fn optional(&self) -> bool {
        false
    }

    fn execute(&self, tcb: &Context<'a>, _scope: &Scope<'_, 'a>) -> TcbResult<Option<TcbExpr>> {
        let control_flow_to_check = self.find_potential_control_flow_nodes(tcb);

        if !control_flow_to_check.is_empty() {
            let mut matcher = SelectorMatcher::<String>::new();

            for selector in &self.ng_content_selectors {
                // `*` is a special selector for the catch-all slot.
                if selector != "*" {
                    if let Ok(selectors) = CssSelector::parse(selector) {
                        matcher.add_selectables(&selectors, selector.clone());
                    }
                }
            }

            for (root, children) in control_flow_to_check {
                for child in children {
                    let (projection_node, selector) = match child {
                        Node::Element(e) => (
                            DirectiveOwner::Element(e),
                            create_css_selector_from_node(ElementOrTemplate::Element(e)),
                        ),
                        Node::Template(t) => (
                            DirectiveOwner::Template(t),
                            create_css_selector_from_node(ElementOrTemplate::Template(t)),
                        ),
                        _ => continue,
                    };
                    matcher.match_selector(
                        &selector,
                        Some(&mut |_: &CssSelector, original_selector: &String| {
                            tcb.oob_recorder.control_flow_preventing_content_projection(
                                &tcb.id,
                                self.category,
                                projection_node,
                                &self.component_name,
                                original_selector,
                                root,
                                tcb.host_preserve_whitespaces,
                            );
                        }),
                    );
                }
            }
        }

        Ok(None)
    }
}
