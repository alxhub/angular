//! Port of ngp's `src/extended_diagnostics/checks/defer_trigger_misconfiguration.ts`.

use std::collections::HashMap;

use ng_template_parser::combined_visitor::CombinedNode;
use ng_template_parser::expression_parser::ast::{LiteralMap, LiteralMapKey, LiteralValue, AST};
use ng_template_parser::expression_parser::lexer::js_number_to_string;
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{DeferredTrigger, Node};

use crate::compiler_options::extended_template_diagnostic_name;
use crate::diagnostics::ErrorCode;
use crate::typecheck::diagnostic::Diagnostic;
use crate::typecheck::extended_diagnostics::api::{
    format_extended_error, template_check_with_visitor_run, TemplateCheck, TemplateCheckFactory,
    TemplateCheckWithVisitor, TemplateContext,
};
use crate::typecheck::tcb::TcbTargetInput;

/// The value `areLiteralMapsEqual` compares: a `LiteralPrimitive`'s value, `null` for any other
/// expression.
fn primitive_value(ast: &AST) -> LiteralValue {
    match ast {
        AST::LiteralPrimitive(literal) => literal.value.clone(),
        _ => LiteralValue::Null,
    }
}

/// `a === b` for primitive values.
fn strict_equals(a: &LiteralValue, b: &LiteralValue) -> bool {
    match (a, b) {
        (LiteralValue::Number(a), LiteralValue::Number(b)) => a == b,
        (LiteralValue::String(a), LiteralValue::String(b)) => a == b,
        (LiteralValue::Boolean(a), LiteralValue::Boolean(b)) => a == b,
        (LiteralValue::Null, LiteralValue::Null) => true,
        (LiteralValue::Undefined, LiteralValue::Undefined) => true,
        _ => false,
    }
}

fn are_literal_maps_equal(a: Option<&LiteralMap>, b: Option<&LiteralMap>) -> bool {
    // Treat null and empty LiteralMaps as equivalent
    let a_is_empty = a.is_none_or(|a| a.keys.is_empty());
    let b_is_empty = b.is_none_or(|b| b.keys.is_empty());

    if a_is_empty && b_is_empty {
        return true;
    }
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    if a_is_empty || b_is_empty {
        return false;
    }
    if a.keys.len() != b.keys.len() {
        return false;
    }

    let mut b_map: HashMap<&str, LiteralValue> = HashMap::new();

    for (b_key, b_val) in b.keys.iter().zip(&b.values) {
        let LiteralMapKey::Property(b_key) = b_key else {
            continue;
        };
        b_map.insert(&b_key.key, primitive_value(b_val));
    }

    for (a_key, a_val) in a.keys.iter().zip(&a.values) {
        let LiteralMapKey::Property(a_key) = a_key else {
            continue;
        };
        let a_value = primitive_value(a_val);

        let Some(b_value) = b_map.get(a_key.key.as_str()) else {
            return false;
        };
        if !strict_equals(b_value, &a_value) {
            return false;
        }
    }

    true
}

/// `getTimedTriggerValue`, for a timer or idle trigger.
fn get_timed_trigger_value(trigger: &DeferredTrigger) -> Option<f64> {
    match trigger {
        DeferredTrigger::Timer(trigger) => Some(trigger.delay),
        DeferredTrigger::Idle(trigger) => trigger.timeout,
        _ => None,
    }
}

/// `formatTimedTrigger`, for a timer or idle trigger.
fn format_timed_trigger(trigger: &DeferredTrigger) -> String {
    match trigger {
        DeferredTrigger::Timer(trigger) => {
            format!("timer({}ms)", js_number_to_string(trigger.delay))
        }
        DeferredTrigger::Idle(trigger) => match trigger.timeout {
            None => "idle".to_string(),
            Some(timeout) => format!("idle({}ms)", js_number_to_string(timeout)),
        },
        _ => String::new(),
    }
}

/// This check implements warnings for unreachable or redundant @defer triggers.
///
/// Mirrors `DeferTriggerMisconfiguration` in
/// `ngtsc/typecheck/extended/checks/defer_trigger_misconfiguration/index.ts`.
struct DeferTriggerMisconfiguration;

impl<'a> TemplateCheck<'a> for DeferTriggerMisconfiguration {
    fn code(&self) -> ErrorCode {
        ErrorCode::DeferTriggerMisconfiguration
    }

    fn run(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        component: &TcbTargetInput<'a>,
        template: &'a [Node],
    ) -> Vec<Diagnostic> {
        template_check_with_visitor_run(self, ctx, component, template)
    }
}

impl<'a> TemplateCheckWithVisitor<'a> for DeferTriggerMisconfiguration {
    fn visit_node(
        &mut self,
        ctx: &TemplateContext<'_, 'a>,
        _component: &TcbTargetInput<'a>,
        node: CombinedNode<'a>,
    ) -> Vec<Diagnostic> {
        let CombinedNode::DeferredBlock(node) = node else {
            return Vec::new();
        };

        let mains: Vec<&DeferredTrigger> = node.triggers.iter().map(|(_, t)| t).collect();
        let prefetches: Vec<&DeferredTrigger> =
            node.prefetch_triggers.iter().map(|(_, t)| t).collect();

        let mut diags = Vec::new();
        let diagnostic = |span: &ParseSourceSpan, msg: &str| {
            ctx.make_template_diagnostic(
                span,
                format_extended_error(ErrorCode::DeferTriggerMisconfiguration, Some(msg)),
                None,
            )
        };

        // 'on immediate' dominance
        let has_immediate_main = mains
            .iter()
            .any(|t| matches!(t, DeferredTrigger::Immediate(_)));
        if has_immediate_main {
            if mains.len() > 1 {
                let msg = "The 'immediate' trigger makes additional triggers redundant.";
                diags.push(diagnostic(&node.source_span, msg));
            }
            if !prefetches.is_empty() {
                let msg = "Prefetch triggers have no effect because 'immediate' executes earlier.";
                diags.push(diagnostic(&node.source_span, msg));
            }
        }

        // `prefetch` without an explicit main trigger defaults the main trigger to `idle`
        if mains.is_empty() && !prefetches.is_empty() {
            let msg = "Define a main trigger when using 'prefetch' triggers. \
                       Without an explicit main trigger, @defer defaults to 'idle' and prefetch may have no effect.";
            diags.push(diagnostic(&node.source_span, msg));
        }

        // If there is exactly one main and at least one prefetch, compare them.
        if mains.len() == 1 && !prefetches.is_empty() {
            let main = mains[0];

            for pre in &prefetches {
                let is_timer_pair = matches!(main, DeferredTrigger::Timer(_))
                    && matches!(pre, DeferredTrigger::Timer(_));

                let is_idle_pair = matches!(main, DeferredTrigger::Idle(_))
                    && matches!(pre, DeferredTrigger::Idle(_));

                if is_timer_pair || is_idle_pair {
                    let main_val = get_timed_trigger_value(main);
                    let pre_val = get_timed_trigger_value(pre);
                    let same_untimed_idle = main_val.is_none() && pre_val.is_none();
                    let comparable_timed_pair = matches!(
                        (main_val, pre_val),
                        (Some(main_val), Some(pre_val)) if pre_val >= main_val
                    );

                    if !same_untimed_idle && !comparable_timed_pair {
                        continue;
                    }

                    let msg = format!(
                        "The Prefetch '{}' is not scheduled before the main '{}', so it won't run prior to rendering. Lower the prefetch timing or remove it.",
                        format_timed_trigger(pre),
                        format_timed_trigger(main)
                    );

                    diags.push(diagnostic(pre.source_span(), &msg));

                    continue;
                }

                if let (DeferredTrigger::Bound(main), DeferredTrigger::Bound(pre)) = (main, *pre) {
                    let main_source = main.value.source.as_deref().map(str::trim);
                    let pre_source = pre.value.source.as_deref().map(str::trim);
                    if main_source.is_some() && main_source == pre_source {
                        let msg = "Prefetch 'when' matches the main trigger and provides no benefit. Remove the prefetch modifier.";
                        diags.push(diagnostic(&pre.base.source_span, msg));
                    }
                    continue;
                }

                let kind_and_match = match (main, pre) {
                    (DeferredTrigger::Hover(main), DeferredTrigger::Hover(pre)) => {
                        Some(("hover", main.reference == pre.reference))
                    }
                    (DeferredTrigger::Interaction(main), DeferredTrigger::Interaction(pre)) => {
                        Some(("interaction", main.reference == pre.reference))
                    }
                    (DeferredTrigger::Viewport(main), DeferredTrigger::Viewport(pre)) => Some((
                        "viewport",
                        main.reference == pre.reference
                            && are_literal_maps_equal(main.options.as_ref(), pre.options.as_ref()),
                    )),
                    _ => None,
                };

                if let Some((kind_name, matches)) = kind_and_match {
                    if matches {
                        let msg = format!(
                            "Prefetch '{kind_name}' matches the main trigger and provides no benefit. Remove the prefetch modifier."
                        );
                        diags.push(diagnostic(pre.source_span(), &msg));
                    }
                    continue;
                }

                if std::mem::discriminant(main) == std::mem::discriminant(*pre)
                    && !matches!(main, DeferredTrigger::Timer(_))
                {
                    let kind = match main {
                        DeferredTrigger::Immediate(_) => "immediate",
                        DeferredTrigger::Idle(_) => "idle",
                        DeferredTrigger::Never(_) => "never",
                        _ => "trigger",
                    };
                    let msg = format!(
                        "Prefetch '{kind}' matches the main trigger and provides no benefit. Remove the prefetch modifier."
                    );
                    diags.push(diagnostic(pre.source_span(), &msg));
                }
            }
        }

        diags
    }
}

pub const FACTORY: TemplateCheckFactory = TemplateCheckFactory {
    code: ErrorCode::DeferTriggerMisconfiguration,
    name: extended_template_diagnostic_name::DEFER_TRIGGER_MISCONFIGURATION,
    create: |_| Some(Box::new(DeferTriggerMisconfiguration)),
};
