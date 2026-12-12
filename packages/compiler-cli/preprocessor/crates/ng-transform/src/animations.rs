//! Detection of the `animate.enter`/`animate.leave` template syntax: a port of the TS pipeline's
//! `hasAnimations` (`src/animations.ts`), itself a port of ngtsc's `AnimationsAnalyzer`
//! (annotations/component/src/animations.ts). The transform uses it to reject a component that
//! combines it with the legacy `@Component.animations` property (NG2027).

use ng_template_parser::r3_ast::{Element, Node, Visitor};

const ANIMATE_ENTER: &str = "animate.enter";
const ANIMATE_LEAVE: &str = "animate.leave";

/// Whether `template` uses the `animate.enter` or `animate.leave` syntax anywhere.
pub fn has_animations(template: &[Node]) -> bool {
    let mut analyzer = AnimationsAnalyzer::default();
    analyzer.visit_all(template);
    analyzer.has_animations
}

#[derive(Default)]
struct AnimationsAnalyzer {
    has_animations: bool,
}

impl Visitor for AnimationsAnalyzer {
    fn visit_element(&mut self, element: &Element) {
        let is_animation = |name: &str| name == ANIMATE_LEAVE || name == ANIMATE_ENTER;
        if element
            .attributes
            .iter()
            .any(|attr| is_animation(&attr.name))
            || element.inputs.iter().any(|input| is_animation(&input.name))
        {
            self.has_animations = true;
        }
        for child in &element.children {
            self.visit_node(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(template: &str) -> Vec<Node> {
        let parsed = ng_template_parser::parse_template(
            template,
            "test.html",
            &ng_template_parser::ParseTemplateOptions::default(),
        );
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        parsed.nodes
    }

    #[test]
    fn finds_animate_attributes_and_bindings_at_any_depth() {
        assert!(has_animations(&parse(
            r#"<div animate.enter="fade"></div>"#
        )));
        assert!(has_animations(&parse(
            r#"@if (x) { <section><p [animate.leave]="cls"></p></section> }"#
        )));
        assert!(has_animations(&parse(
            r#"<ng-template><span (animate.leave)="done($event)" animate.leave="x"></span></ng-template>"#
        )));
    }

    #[test]
    fn ignores_templates_without_the_syntax() {
        assert!(!has_animations(&parse(
            r#"<div [@fade]="state" class="animate"></div>"#
        )));
        assert!(!has_animations(&parse(
            r#"<div (animate.enter)="go()"></div>"#
        )));
    }
}
