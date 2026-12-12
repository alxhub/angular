//! Built-in Angular template QuickInfo documentation (`@defer`, `@empty`, `track`, `$any`,
//! `<ng-template>`), ported from `packages/compiler-cli/preprocessor/language-service/src/quick_info_built_ins.ts`.

use ng_template_parser::expression_parser::ast::AST;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralQuickInfo {
    pub text: String,
    pub kind: String,
}

const TRIGGER_PREAMBLE: &str = "A trigger to start loading the defer content after ";

pub fn get_quick_info_for_built_in(name: &str) -> Option<StructuralQuickInfo> {
    let (kind, doc, link) = match name {
        "@defer" => (
            "block",
            "A type of block that can be used to defer load the JavaScript for components, directives and pipes used inside a component template.".to_string(),
            "[Reference](https://angular.dev/guide/templates/defer#defer)",
        ),
        "@placeholder" => (
            "block",
            "A block for content shown prior to defer loading (Optional)".to_string(),
            "[Reference](https://angular.dev/guide/templates/defer#placeholder)",
        ),
        "@error" => (
            "block",
            "A block for content shown when defer loading errors occur (Optional)".to_string(),
            "[Reference](https://angular.dev/guide/templates/defer#error)",
        ),
        "@loading" => (
            "block",
            "A block for content shown during defer loading (Optional)".to_string(),
            "[Reference](https://angular.dev/guide/templates/defer#loading)",
        ),
        "@empty" => (
            "block",
            "A block to display when the for loop variable is empty.".to_string(),
            "[Reference](https://angular.dev/guide/templates/control-flow#providing-a-fallback-for-for-blocks-with-the-empty-block)",
        ),
        "track" => (
            "keyword",
            "Keyword to control how the for loop compares items in the list to compute updates.".to_string(),
            "[Reference](https://angular.dev/guide/templates/control-flow#why-is-track-in-for-blocks-important)",
        ),
        "idle" => (
            "trigger",
            format!("{TRIGGER_PREAMBLE}the browser reports idle state. Accepts an optional timeout."),
            "[Reference](https://angular.dev/guide/templates/defer#on-idle)",
        ),
        "immediate" => (
            "trigger",
            format!("{TRIGGER_PREAMBLE}the page finishes rendering."),
            "[Reference](https://angular.dev/guide/templates/defer#on-immediate)",
        ),
        "hover" => (
            "trigger",
            format!("{TRIGGER_PREAMBLE}the element has been hovered."),
            "[Reference](https://angular.dev/guide/templates/defer#on-hover)",
        ),
        "timer" => (
            "trigger",
            format!("{TRIGGER_PREAMBLE}a specific timeout."),
            "[Reference](https://angular.dev/guide/templates/defer#on-timer)",
        ),
        "interaction" => (
            "trigger",
            format!("{TRIGGER_PREAMBLE}the element is clicked, touched, or focused."),
            "[Reference](https://angular.dev/guide/templates/defer#on-interaction)",
        ),
        "viewport" => (
            "trigger",
            format!("{TRIGGER_PREAMBLE}the element enters the viewport."),
            "[Reference](https://angular.dev/guide/templates/defer#on-viewport)",
        ),
        "prefetch" => (
            "keyword",
            "Keyword that indicates that the trigger configures when prefetching the defer block contents should start. You can use `on` and `when` conditions as prefetch triggers.".to_string(),
            "[Reference](https://angular.dev/guide/templates/defer#prefetching)",
        ),
        "hydrate" => (
            "keyword",
            "Keyword that indicates when the block's content will be hydrated. You can use `on` and `when` conditions as hydration triggers, or `hydrate never` to disable hydration for this block.".to_string(),
            "[Reference](https://angular.dev/guide/incremental-hydration)",
        ),
        "when" => (
            "keyword",
            "Keyword that starts the expression-based trigger section. Should be followed by an expression that returns a boolean.".to_string(),
            "[Reference](https://angular.dev/guide/templates/defer#triggers)",
        ),
        "on" => (
            "keyword",
            "Keyword that starts the event-based trigger section. Should be followed by one of the built-in triggers.".to_string(),
            "[Reference](https://angular.dev/guide/templates/defer#triggers)",
        ),
        _ => return None,
    };

    Some(StructuralQuickInfo {
        text: format!("```keyword\n({kind}) {name}\n```\n\n{doc}\n\n{link}"),
        kind: kind.to_string(),
    })
}

pub fn is_dollar_any(ast: &AST) -> bool {
    let AST::Call(call) = ast else {
        return false;
    };
    if call.args.len() != 1 {
        return false;
    }
    matches!(
        call.receiver.as_ref(),
        AST::PropertyRead(pr)
            if pr.name == "$any" && matches!(pr.receiver.as_ref(), AST::ImplicitReceiver(_))
    )
}

pub fn create_dollar_any_quick_info() -> StructuralQuickInfo {
    StructuralQuickInfo {
        text: "```keyword\n(method) $any\n```\n\nfunction to cast an expression to the `any` type"
            .to_string(),
        kind: "method".to_string(),
    }
}

pub fn create_ng_template_quick_info() -> StructuralQuickInfo {
    StructuralQuickInfo {
        text: "```keyword\n(template) ng-template\n```\n\nThe `<ng-template>` is an Angular element for rendering HTML. It is never displayed directly."
            .to_string(),
        kind: "template".to_string(),
    }
}
