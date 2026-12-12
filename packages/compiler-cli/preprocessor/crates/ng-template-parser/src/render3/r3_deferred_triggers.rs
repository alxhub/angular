//! Parsing of the `@defer` block triggers.
//!
//! Port of `@angular/compiler/src/render3/r3_deferred_triggers.ts`
//! (https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_deferred_triggers.ts).
//!
//! Upstream signals trigger validation failures by throwing an `Error` that the trigger parser
//! catches and reports at the trigger's name; here those functions return `Err(message)`.

use crate::binding_parser::BindingParser;
use crate::expression_parser::ast::{AstVisitor, LiteralMap, LiteralMapKey, AST};
use crate::expression_parser::lexer::{Lexer, Token, TokenType};
use crate::ml_parser::ast as html;
use crate::parse_util::{ParseError, ParseSourceSpan};
use crate::render3::r3_ast as t;
use crate::render3::r3_ast::DeferredTriggerKind;
use crate::util::is_js_whitespace;

/// Pairs of characters that form syntax that is comma-delimited (upstream
/// `COMMA_DELIMITED_SYNTAX`).
fn comma_delimited_syntax_end(start: char) -> Option<char> {
    match start {
        // Object literals
        '{' => Some('}'),
        // Array literals
        '[' => Some(']'),
        // Function calls
        '(' => Some(')'),
        _ => None,
    }
}

/// Possible types of `on` triggers (upstream `OnTriggerType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnTriggerType {
    Idle,
    Timer,
    Interaction,
    Immediate,
    Hover,
    Viewport,
    /// Mirrors upstream's enum; `never` is parsed by `parse_never_trigger`, not as an `on`
    /// trigger.
    #[allow(dead_code)]
    Never,
}

impl OnTriggerType {
    fn as_str(self) -> &'static str {
        match self {
            OnTriggerType::Idle => "idle",
            OnTriggerType::Timer => "timer",
            OnTriggerType::Interaction => "interaction",
            OnTriggerType::Immediate => "immediate",
            OnTriggerType::Hover => "hover",
            OnTriggerType::Viewport => "viewport",
            OnTriggerType::Never => "never",
        }
    }
}

/// Function that validates the structure of a reference-based trigger.
type ReferenceTriggerValidator = fn(OnTriggerType, &[ParsedParameter]) -> Result<(), String>;

/// Parsed information about a defer trigger parameter.
#[derive(Debug, Clone)]
struct ParsedParameter {
    /// Expression of the parameter.
    expression: String,
    /// Index within the trigger at which the parameter starts.
    start: usize,
}

/// Parses a `never` deferred trigger.
pub fn parse_never_trigger(
    param: &html::BlockParameter,
    triggers: &mut t::DeferredBlockTriggers,
    errors: &mut Vec<ParseError>,
) {
    let html::BlockParameter {
        expression,
        source_span,
    } = param;
    let never_index = expression.find("never");
    let prefetch_span = get_prefetch_span(expression, source_span);
    let hydrate_span = get_hydrate_span(expression, source_span);

    // This is here just to be safe, we shouldn't enter this function
    // in the first place if a block doesn't have the "on" keyword.
    let Some(never_index) = never_index else {
        errors.push(ParseError::new(
            source_span.clone(),
            "Could not find \"never\" keyword in expression",
        ));
        return;
    };
    let never_source_span = ParseSourceSpan::new(
        source_span.start.move_by(never_index as isize),
        source_span
            .start
            .move_by((never_index + "never".len()) as isize),
    );
    track_trigger(
        DeferredTriggerKind::Never,
        triggers,
        errors,
        t::DeferredTrigger::Never(t::DeferredTriggerBase {
            name_span: Some(never_source_span),
            source_span: source_span.clone(),
            prefetch_span,
            when_or_on_source_span: None,
            hydrate_span,
        }),
    );
}

/// Parses a `when` deferred trigger.
pub fn parse_when_trigger(
    param: &html::BlockParameter,
    binding_parser: &mut BindingParser<'_>,
    triggers: &mut t::DeferredBlockTriggers,
    errors: &mut Vec<ParseError>,
) {
    let html::BlockParameter {
        expression,
        source_span,
    } = param;
    let when_index = expression.find("when");
    let prefetch_span = get_prefetch_span(expression, source_span);
    let hydrate_span = get_hydrate_span(expression, source_span);

    // This is here just to be safe, we shouldn't enter this function
    // in the first place if a block doesn't have the "when" keyword.
    let Some(when_index) = when_index else {
        errors.push(ParseError::new(
            source_span.clone(),
            "Could not find \"when\" keyword in expression",
        ));
        return;
    };
    let when_source_span = ParseSourceSpan::new(
        source_span.start.move_by(when_index as isize),
        source_span
            .start
            .move_by((when_index + "when".len()) as isize),
    );
    let start = get_trigger_parameters_start(expression, when_index + 1);
    let parsed = binding_parser.parse_binding(
        js_slice_from(expression, start),
        false,
        source_span,
        source_span.start.offset.wrapping_add_signed(start),
    );
    track_trigger(
        DeferredTriggerKind::When,
        triggers,
        errors,
        t::DeferredTrigger::Bound(t::BoundDeferredTrigger {
            value: parsed,
            base: t::DeferredTriggerBase {
                // BoundDeferredTrigger is for 'when' triggers. These aren't really "triggers" and
                // don't have a nameSpan.
                name_span: None,
                source_span: source_span.clone(),
                prefetch_span,
                when_or_on_source_span: Some(when_source_span),
                hydrate_span,
            },
        }),
    );
}

/// Parses an `on` trigger.
pub fn parse_on_trigger(
    param: &html::BlockParameter,
    binding_parser: &mut BindingParser<'_>,
    triggers: &mut t::DeferredBlockTriggers,
    errors: &mut Vec<ParseError>,
    _placeholder: Option<&t::DeferredBlockPlaceholder>,
) {
    let html::BlockParameter {
        expression,
        source_span,
    } = param;
    let on_index = expression.find("on");
    let prefetch_span = get_prefetch_span(expression, source_span);
    let hydrate_span = get_hydrate_span(expression, source_span);

    // This is here just to be safe, we shouldn't enter this function
    // in the first place if a block doesn't have the "on" keyword.
    let Some(on_index) = on_index else {
        errors.push(ParseError::new(
            source_span.clone(),
            "Could not find \"on\" keyword in expression",
        ));
        return;
    };
    let on_source_span = ParseSourceSpan::new(
        source_span.start.move_by(on_index as isize),
        source_span.start.move_by((on_index + "on".len()) as isize),
    );
    let start = get_trigger_parameters_start(expression, on_index + 1);
    let is_hydration_trigger = expression.starts_with("hydrate");
    let mut parser = OnTriggerParser::new(
        expression,
        binding_parser,
        start,
        source_span,
        triggers,
        errors,
        if is_hydration_trigger {
            validate_hydrate_reference_based_trigger
        } else {
            validate_plain_reference_based_trigger
        },
        is_hydration_trigger,
        prefetch_span,
        on_source_span,
        hydrate_span,
    );
    parser.parse();
}

fn get_prefetch_span(expression: &str, source_span: &ParseSourceSpan) -> Option<ParseSourceSpan> {
    if !expression.starts_with("prefetch") {
        return None;
    }
    Some(ParseSourceSpan::new(
        source_span.start.clone(),
        source_span.start.move_by("prefetch".len() as isize),
    ))
}

fn get_hydrate_span(expression: &str, source_span: &ParseSourceSpan) -> Option<ParseSourceSpan> {
    if !expression.starts_with("hydrate") {
        return None;
    }
    Some(ParseSourceSpan::new(
        source_span.start.clone(),
        source_span.start.move_by("hydrate".len() as isize),
    ))
}

/// JavaScript's `value.slice(start)`, where a negative `start` counts from the end (as
/// `getTriggerParametersStart`'s `-1` does).
fn js_slice_from(value: &str, start: isize) -> &str {
    let start = if start < 0 {
        let mut from = value.len().saturating_sub(start.unsigned_abs());
        while !value.is_char_boundary(from) {
            from -= 1;
        }
        from
    } else {
        (start as usize).min(value.len())
    };
    &value[start..]
}

/// Upstream `OnTriggerParser`.
struct OnTriggerParser<'a, 'b, 'r> {
    index: usize,
    tokens: Vec<Token>,
    expression: &'a str,
    binding_parser: &'a mut BindingParser<'r>,
    start: isize,
    span: &'a ParseSourceSpan,
    triggers: &'b mut t::DeferredBlockTriggers,
    errors: &'b mut Vec<ParseError>,
    validator: ReferenceTriggerValidator,
    is_hydration_trigger: bool,
    prefetch_span: Option<ParseSourceSpan>,
    on_source_span: ParseSourceSpan,
    hydrate_span: Option<ParseSourceSpan>,
}

impl<'a, 'b, 'r> OnTriggerParser<'a, 'b, 'r> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        expression: &'a str,
        binding_parser: &'a mut BindingParser<'r>,
        start: isize,
        span: &'a ParseSourceSpan,
        triggers: &'b mut t::DeferredBlockTriggers,
        errors: &'b mut Vec<ParseError>,
        validator: ReferenceTriggerValidator,
        is_hydration_trigger: bool,
        prefetch_span: Option<ParseSourceSpan>,
        on_source_span: ParseSourceSpan,
        hydrate_span: Option<ParseSourceSpan>,
    ) -> Self {
        let tokens = Lexer::new().tokenize(js_slice_from(expression, start));
        Self {
            index: 0,
            tokens,
            expression,
            binding_parser,
            start,
            span,
            triggers,
            errors,
            validator,
            is_hydration_trigger,
            prefetch_span,
            on_source_span,
            hydrate_span,
        }
    }

    fn parse(&mut self) {
        while !self.tokens.is_empty() && self.index < self.tokens.len() {
            let token = self.token().clone();

            if !token.is_identifier() {
                self.unexpected_token(&token);
                break;
            }

            // An identifier immediately followed by a comma or the end of
            // the expression cannot have parameters so we can exit early.
            if self.is_followed_by_or_last(',') {
                self.consume_trigger(&token, Vec::new());
                self.advance();
            } else if self.is_followed_by_or_last('(') {
                self.advance(); // Advance to the opening paren.
                let prev_errors = self.errors.len();
                let parameters = self.consume_parameters();
                if self.errors.len() != prev_errors {
                    break;
                }
                self.consume_trigger(&token, parameters);
                self.advance(); // Advance past the closing paren.
            } else if self.index < self.tokens.len() - 1 {
                let next = self.tokens[self.index + 1].clone();
                self.unexpected_token(&next);
            }

            self.advance();
        }
    }

    fn advance(&mut self) {
        self.index += 1;
    }

    fn is_followed_by_or_last(&self, char: char) -> bool {
        if self.index == self.tokens.len() - 1 {
            return true;
        }

        self.tokens[self.index + 1].is_character(char)
    }

    fn token(&self) -> &Token {
        &self.tokens[self.index.min(self.tokens.len() - 1)]
    }

    /// `this.start + offset` as a signed distance from the span's start.
    fn offset_from_start(&self, offset: usize) -> isize {
        self.start + offset as isize
    }

    fn consume_trigger(&mut self, identifier: &Token, parameters: Vec<ParsedParameter>) {
        let trigger_name_start_span = self
            .span
            .start
            .move_by(self.offset_from_start(identifier.index) - self.tokens[0].index as isize);
        let name_span = ParseSourceSpan::new(
            trigger_name_start_span.clone(),
            trigger_name_start_span.move_by(identifier.str_value.len() as isize),
        );
        let end_span =
            trigger_name_start_span.move_by(self.token().end as isize - identifier.index as isize);

        // Put the prefetch and on spans with the first trigger
        // This should maybe be refactored to have something like an outer OnGroup AST
        // Since triggers can be grouped with commas "on hover(x), interaction(y)"
        let is_first_trigger = identifier.index == 0;
        let on_source_span = is_first_trigger.then(|| self.on_source_span.clone());
        let prefetch_source_span = if is_first_trigger {
            self.prefetch_span.clone()
        } else {
            None
        };
        let hydrate_source_span = if is_first_trigger {
            self.hydrate_span.clone()
        } else {
            None
        };
        let source_span = ParseSourceSpan::new(
            if is_first_trigger {
                self.span.start.clone()
            } else {
                trigger_name_start_span.clone()
            },
            end_span,
        );

        let result = match identifier.to_string().as_str() {
            "idle" => create_idle_trigger(
                &parameters,
                name_span,
                source_span,
                prefetch_source_span,
                on_source_span,
                hydrate_source_span,
            )
            .map(|trigger| (DeferredTriggerKind::Idle, trigger)),

            "timer" => create_timer_trigger(
                &parameters,
                name_span,
                source_span,
                self.prefetch_span.clone(),
                Some(self.on_source_span.clone()),
                self.hydrate_span.clone(),
            )
            .map(|trigger| (DeferredTriggerKind::Timer, trigger)),

            "interaction" => create_interaction_trigger(
                &parameters,
                name_span,
                source_span,
                self.prefetch_span.clone(),
                Some(self.on_source_span.clone()),
                self.hydrate_span.clone(),
                self.validator,
            )
            .map(|trigger| (DeferredTriggerKind::Interaction, trigger)),

            "immediate" => create_immediate_trigger(
                &parameters,
                name_span,
                source_span,
                self.prefetch_span.clone(),
                Some(self.on_source_span.clone()),
                self.hydrate_span.clone(),
            )
            .map(|trigger| (DeferredTriggerKind::Immediate, trigger)),

            "hover" => create_hover_trigger(
                &parameters,
                name_span,
                source_span,
                self.prefetch_span.clone(),
                Some(self.on_source_span.clone()),
                self.hydrate_span.clone(),
                self.validator,
            )
            .map(|trigger| (DeferredTriggerKind::Hover, trigger)),

            "viewport" => create_viewport_trigger(
                self.start,
                self.is_hydration_trigger,
                self.binding_parser,
                &parameters,
                name_span,
                source_span,
                self.prefetch_span.clone(),
                Some(self.on_source_span.clone()),
                self.hydrate_span.clone(),
                self.validator,
            )
            .map(|trigger| (DeferredTriggerKind::Viewport, trigger)),

            _ => Err(format!("Unrecognized trigger type \"{identifier}\"")),
        };

        match result {
            Ok((kind, trigger)) => track_trigger(kind, self.triggers, self.errors, trigger),
            Err(message) => self.error(identifier, &message),
        }
    }

    fn consume_parameters(&mut self) -> Vec<ParsedParameter> {
        let mut parameters: Vec<ParsedParameter> = Vec::new();

        if !self.token().is_character('(') {
            let token = self.token().clone();
            self.unexpected_token(&token);
            return parameters;
        }

        self.advance();

        let mut comma_delim_stack: Vec<char> = Vec::new();
        let mut tokens: Vec<Token> = Vec::new();

        while self.index < self.tokens.len() {
            let token = self.token().clone();

            // Stop parsing if we've hit the end character and we're outside of a comma-delimited
            // syntax. Note that we don't need to account for strings here since the lexer
            // already parsed them into string tokens.
            if token.is_character(')') && comma_delim_stack.is_empty() {
                if let Some(first) = tokens.first() {
                    parameters.push(ParsedParameter {
                        expression: self.token_range_text(&tokens),
                        start: first.index,
                    });
                }
                break;
            }

            // In the `on` microsyntax "top-level" commas (e.g. ones outside of an parameters)
            // separate the different triggers (e.g. `on idle,timer(500)`). This is problematic,
            // because the function-like syntax also implies that multiple parameters can be
            // passed into the individual trigger (e.g. `on foo(a, b)`). To avoid tripping up the
            // parser with commas that are part of other sorts of syntax (object literals,
            // arrays), we treat anything inside a comma-delimited syntax block as plain text.
            if token.token_type == TokenType::Character {
                if let Some(end) =
                    char::from_u32(token.num_value as u32).and_then(comma_delimited_syntax_end)
                {
                    comma_delim_stack.push(end);
                }
            }

            if comma_delim_stack
                .last()
                .is_some_and(|end| token.is_character(*end))
            {
                comma_delim_stack.pop();
            }

            // If we hit a comma outside of a comma-delimited syntax, it means
            // that we're at the top level and we're starting a new parameter.
            if comma_delim_stack.is_empty() && token.is_character(',') && !tokens.is_empty() {
                parameters.push(ParsedParameter {
                    expression: self.token_range_text(&tokens),
                    start: tokens[0].index,
                });
                self.advance();
                tokens = Vec::new();
                continue;
            }

            // Otherwise treat the token as a plain text character in the current parameter.
            tokens.push(token);
            self.advance();
        }

        if !self.token().is_character(')') || !comma_delim_stack.is_empty() {
            let token = self.token().clone();
            self.error(&token, "Unexpected end of expression");
        }

        if self.index < self.tokens.len() - 1 && !self.tokens[self.index + 1].is_character(',') {
            let next = self.tokens[self.index + 1].clone();
            self.unexpected_token(&next);
        }

        parameters
    }

    fn token_range_text(&self, tokens: &[Token]) -> String {
        let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
            return String::new();
        };

        let start = self.offset_from_start(first.index).max(0) as usize;
        let end = self.offset_from_start(last.end).max(0) as usize;
        self.expression
            .get(start.min(self.expression.len())..end.min(self.expression.len()))
            .unwrap_or("")
            .to_string()
    }

    fn error(&mut self, token: &Token, message: &str) {
        let new_start = self.span.start.move_by(self.offset_from_start(token.index));
        let new_end = new_start.move_by(token.end as isize - token.index as isize);
        self.errors.push(ParseError::new(
            ParseSourceSpan::new(new_start, new_end),
            message,
        ));
    }

    fn unexpected_token(&mut self, token: &Token) {
        self.error(token, &format!("Unexpected token \"{token}\""));
    }
}

/// Adds a trigger to a map of triggers.
fn track_trigger(
    name: DeferredTriggerKind,
    all_triggers: &mut t::DeferredBlockTriggers,
    errors: &mut Vec<ParseError>,
    trigger: t::DeferredTrigger,
) {
    if all_triggers.has(name) {
        errors.push(ParseError::new(
            trigger.source_span().clone(),
            format!(
                "Duplicate \"{}\" trigger is not allowed",
                trigger_kind_name(name)
            ),
        ));
    } else {
        all_triggers.set(name, trigger);
    }
}

/// The `DeferredBlockTriggers` key of a trigger kind.
fn trigger_kind_name(kind: DeferredTriggerKind) -> &'static str {
    match kind {
        DeferredTriggerKind::When => "when",
        DeferredTriggerKind::Idle => "idle",
        DeferredTriggerKind::Immediate => "immediate",
        DeferredTriggerKind::Hover => "hover",
        DeferredTriggerKind::Timer => "timer",
        DeferredTriggerKind::Interaction => "interaction",
        DeferredTriggerKind::Viewport => "viewport",
        DeferredTriggerKind::Never => "never",
    }
}

fn create_idle_trigger(
    parameters: &[ParsedParameter],
    name_span: ParseSourceSpan,
    source_span: ParseSourceSpan,
    prefetch_span: Option<ParseSourceSpan>,
    on_source_span: Option<ParseSourceSpan>,
    hydrate_span: Option<ParseSourceSpan>,
) -> Result<t::DeferredTrigger, String> {
    if parameters.len() > 1 {
        return Err(format!(
            "\"{}\" trigger can only have zero or one parameters",
            OnTriggerType::Idle.as_str()
        ));
    }

    let mut timeout: Option<f64> = None;
    if let Some(first) = parameters.first() {
        timeout = parse_deferred_time(&first.expression);
        if timeout.is_none() {
            return Err(format!(
                "Could not parse time value of trigger \"{}\"",
                OnTriggerType::Idle.as_str()
            ));
        }
    }

    Ok(t::DeferredTrigger::Idle(t::IdleDeferredTrigger {
        timeout,
        base: t::DeferredTriggerBase {
            name_span: Some(name_span),
            source_span,
            prefetch_span,
            when_or_on_source_span: on_source_span,
            hydrate_span,
        },
    }))
}

fn create_timer_trigger(
    parameters: &[ParsedParameter],
    name_span: ParseSourceSpan,
    source_span: ParseSourceSpan,
    prefetch_span: Option<ParseSourceSpan>,
    on_source_span: Option<ParseSourceSpan>,
    hydrate_span: Option<ParseSourceSpan>,
) -> Result<t::DeferredTrigger, String> {
    if parameters.len() != 1 {
        return Err(format!(
            "\"{}\" trigger must have exactly one parameter",
            OnTriggerType::Timer.as_str()
        ));
    }

    let Some(delay) = parse_deferred_time(&parameters[0].expression) else {
        return Err(format!(
            "Could not parse time value of trigger \"{}\"",
            OnTriggerType::Timer.as_str()
        ));
    };

    Ok(t::DeferredTrigger::Timer(t::TimerDeferredTrigger {
        delay,
        base: t::DeferredTriggerBase {
            name_span: Some(name_span),
            source_span,
            prefetch_span,
            when_or_on_source_span: on_source_span,
            hydrate_span,
        },
    }))
}

fn create_immediate_trigger(
    parameters: &[ParsedParameter],
    name_span: ParseSourceSpan,
    source_span: ParseSourceSpan,
    prefetch_span: Option<ParseSourceSpan>,
    on_source_span: Option<ParseSourceSpan>,
    hydrate_span: Option<ParseSourceSpan>,
) -> Result<t::DeferredTrigger, String> {
    if !parameters.is_empty() {
        return Err(format!(
            "\"{}\" trigger cannot have parameters",
            OnTriggerType::Immediate.as_str()
        ));
    }

    Ok(t::DeferredTrigger::Immediate(t::DeferredTriggerBase {
        name_span: Some(name_span),
        source_span,
        prefetch_span,
        when_or_on_source_span: on_source_span,
        hydrate_span,
    }))
}

fn create_hover_trigger(
    parameters: &[ParsedParameter],
    name_span: ParseSourceSpan,
    source_span: ParseSourceSpan,
    prefetch_span: Option<ParseSourceSpan>,
    on_source_span: Option<ParseSourceSpan>,
    hydrate_span: Option<ParseSourceSpan>,
    validator: ReferenceTriggerValidator,
) -> Result<t::DeferredTrigger, String> {
    validator(OnTriggerType::Hover, parameters)?;
    Ok(t::DeferredTrigger::Hover(t::HoverDeferredTrigger {
        reference: parameters.first().map(|p| p.expression.clone()),
        base: t::DeferredTriggerBase {
            name_span: Some(name_span),
            source_span,
            prefetch_span,
            when_or_on_source_span: on_source_span,
            hydrate_span,
        },
    }))
}

fn create_interaction_trigger(
    parameters: &[ParsedParameter],
    name_span: ParseSourceSpan,
    source_span: ParseSourceSpan,
    prefetch_span: Option<ParseSourceSpan>,
    on_source_span: Option<ParseSourceSpan>,
    hydrate_span: Option<ParseSourceSpan>,
    validator: ReferenceTriggerValidator,
) -> Result<t::DeferredTrigger, String> {
    validator(OnTriggerType::Interaction, parameters)?;
    Ok(t::DeferredTrigger::Interaction(
        t::InteractionDeferredTrigger {
            reference: parameters.first().map(|p| p.expression.clone()),
            base: t::DeferredTriggerBase {
                name_span: Some(name_span),
                source_span,
                prefetch_span,
                when_or_on_source_span: on_source_span,
                hydrate_span,
            },
        },
    ))
}

#[allow(clippy::too_many_arguments)]
fn create_viewport_trigger(
    start: isize,
    is_hydration_trigger: bool,
    binding_parser: &mut BindingParser<'_>,
    parameters: &[ParsedParameter],
    name_span: ParseSourceSpan,
    source_span: ParseSourceSpan,
    prefetch_span: Option<ParseSourceSpan>,
    on_source_span: Option<ParseSourceSpan>,
    hydrate_span: Option<ParseSourceSpan>,
    validator: ReferenceTriggerValidator,
) -> Result<t::DeferredTrigger, String> {
    validator(OnTriggerType::Viewport, parameters)?;

    let reference: Option<String>;
    let options: Option<LiteralMap>;

    match parameters.first() {
        None => {
            reference = None;
            options = None;
        }
        Some(first) if !first.expression.starts_with('{') => {
            reference = Some(first.expression.clone());
            options = None;
        }
        Some(first) => {
            let parsed = binding_parser.parse_binding(
                &first.expression,
                false,
                &source_span,
                (source_span.start.offset as isize + start + first.start as isize).max(0) as usize,
            );

            let AST::LiteralMap(map) = parsed.ast else {
                return Err(
                    "Options parameter of the \"viewport\" trigger must be an object literal"
                        .to_string(),
                );
            };
            if map
                .keys
                .iter()
                .any(|key| matches!(key, LiteralMapKey::Spread(_)))
            {
                return Err("Spread operator are not allowed in this context".to_string());
            } else if map
                .keys
                .iter()
                .any(|key| matches!(key, LiteralMapKey::Property(p) if p.key == "root"))
            {
                return Err(
                    "The \"root\" option is not supported in the options parameter of the \"viewport\" trigger"
                        .to_string(),
                );
            }

            let trigger_index = map
                .keys
                .iter()
                .position(|key| matches!(key, LiteralMapKey::Property(p) if p.key == "trigger"));

            match trigger_index {
                None => {
                    reference = None;
                    options = Some(map);
                }
                Some(trigger_index) => {
                    let value = &map.values[trigger_index];
                    let AST::PropertyRead(read) = value else {
                        return Err(
                            "\"trigger\" option of the \"viewport\" trigger must be an identifier"
                                .to_string(),
                        );
                    };
                    if !read.receiver.is_implicit_receiver() {
                        return Err(
                            "\"trigger\" option of the \"viewport\" trigger must be an identifier"
                                .to_string(),
                        );
                    }

                    reference = Some(read.name.clone());
                    options = Some(LiteralMap {
                        span: map.span,
                        source_span: map.source_span,
                        keys: map
                            .keys
                            .iter()
                            .enumerate()
                            .filter(|(index, _)| *index != trigger_index)
                            .map(|(_, key)| key.clone())
                            .collect(),
                        values: map
                            .values
                            .iter()
                            .enumerate()
                            .filter(|(index, _)| *index != trigger_index)
                            .map(|(_, value)| value.clone())
                            .collect(),
                    });
                }
            }
        }
    }

    if is_hydration_trigger && reference.is_some() {
        return Err("\"viewport\" hydration trigger cannot have a \"trigger\"".to_string());
    } else if let Some(options) = &options {
        if let Some(dynamic_node) = DynamicAstValidator::find_dynamic_node(options) {
            return Err(format!(
                "Options of the \"viewport\" trigger must be an object literal containing only literal values, but \"{dynamic_node}\" was found"
            ));
        }
    }

    Ok(t::DeferredTrigger::Viewport(t::ViewportDeferredTrigger {
        reference,
        options,
        base: t::DeferredTriggerBase {
            name_span: Some(name_span),
            source_span,
            prefetch_span,
            when_or_on_source_span: on_source_span,
            hydrate_span,
        },
    }))
}

/// Checks whether the structure of a non-hydrate reference-based trigger is valid.
fn validate_plain_reference_based_trigger(
    type_: OnTriggerType,
    parameters: &[ParsedParameter],
) -> Result<(), String> {
    if parameters.len() > 1 {
        return Err(format!(
            "\"{}\" trigger can only have zero or one parameters",
            type_.as_str()
        ));
    }
    Ok(())
}

/// Checks whether the structure of a hydrate trigger is valid.
fn validate_hydrate_reference_based_trigger(
    type_: OnTriggerType,
    parameters: &[ParsedParameter],
) -> Result<(), String> {
    if type_ == OnTriggerType::Viewport {
        if parameters.len() > 1 {
            return Err(format!(
                "Hydration trigger \"{}\" cannot have more than one parameter",
                type_.as_str()
            ));
        }
        return Ok(());
    }

    if !parameters.is_empty() {
        return Err(format!(
            "Hydration trigger \"{}\" cannot have parameters",
            type_.as_str()
        ));
    }
    Ok(())
}

/// Gets the index within an expression at which the trigger parameters start (`-1` when there
/// are none).
pub fn get_trigger_parameters_start(value: &str, start_position: usize) -> isize {
    let mut has_found_separator = false;

    for (i, c) in value.char_indices() {
        if i < start_position {
            continue;
        }
        // Upstream `SEPARATOR_PATTERN` (`/^\s$/`).
        if is_js_whitespace(c) {
            has_found_separator = true;
        } else if has_found_separator {
            return i as isize;
        }
    }

    -1
}

/// Parses a time expression from a deferred trigger to milliseconds. Returns `None` if it cannot
/// be parsed.
pub fn parse_deferred_time(value: &str) -> Option<f64> {
    // Upstream `TIME_PATTERN` (`/^\d+\.?\d*(ms|s)?$/`).
    let integer_end = value
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(value.len());
    if integer_end == 0 {
        return None;
    }
    let mut number_end = integer_end;
    if value[number_end..].starts_with('.') {
        number_end += 1;
    }
    number_end += value[number_end..]
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(value.len() - number_end);
    let units = &value[number_end..];
    if !matches!(units, "" | "ms" | "s") {
        return None;
    }

    // `parseFloat(time)` reads the leading number of the whole match.
    let number = &value[..number_end];
    let number = number.strip_suffix('.').unwrap_or(number);
    let time: f64 = number.parse().ok()?;
    Some(time * if units == "s" { 1000.0 } else { 1.0 })
}

/// Upstream `DynamicAstValidator`: finds a node that isn't a literal in a viewport trigger's
/// options. Like upstream, the last such node visited wins; its class name is reported.
#[derive(Default)]
struct DynamicAstValidator {
    dynamic_node: Option<&'static str>,
}

impl DynamicAstValidator {
    fn find_dynamic_node(ast: &LiteralMap) -> Option<&'static str> {
        let mut visitor = DynamicAstValidator::default();
        visitor.visit_literal_map(ast);
        visitor.dynamic_node
    }
}

impl AstVisitor for DynamicAstValidator {
    fn visit(&mut self, ast: &AST) {
        if !matches!(
            ast,
            AST::LiteralPrimitive(_) | AST::LiteralArray(_) | AST::LiteralMap(_)
        ) {
            self.dynamic_node = Some(ast_class_name(ast));
        } else {
            crate::expression_parser::ast::walk_ast(self, ast);
        }
    }
}

/// The upstream class name of an expression AST node (`ast.constructor.name`).
fn ast_class_name(ast: &AST) -> &'static str {
    match ast {
        AST::EmptyExpr(_) => "EmptyExpr",
        AST::ImplicitReceiver(_) => "ImplicitReceiver",
        AST::ThisReceiver(_) => "ThisReceiver",
        AST::Chain(_) => "Chain",
        AST::Conditional(_) => "Conditional",
        AST::PropertyRead(_) => "PropertyRead",
        AST::SafePropertyRead(_) => "SafePropertyRead",
        AST::KeyedRead(_) => "KeyedRead",
        AST::SafeKeyedRead(_) => "SafeKeyedRead",
        AST::BindingPipe(_) => "BindingPipe",
        AST::LiteralPrimitive(_) => "LiteralPrimitive",
        AST::LiteralArray(_) => "LiteralArray",
        AST::SpreadElement(_) => "SpreadElement",
        AST::LiteralMap(_) => "LiteralMap",
        AST::Interpolation(_) => "Interpolation",
        AST::Binary(_) => "Binary",
        AST::Unary(_) => "Unary",
        AST::PrefixNot(_) => "PrefixNot",
        AST::TypeofExpression(_) => "TypeofExpression",
        AST::VoidExpression(_) => "VoidExpression",
        AST::NonNullAssert(_) => "NonNullAssert",
        AST::Call(_) => "Call",
        AST::SafeCall(_) => "SafeCall",
        AST::TaggedTemplateLiteral(_) => "TaggedTemplateLiteral",
        AST::TemplateLiteral(_) => "TemplateLiteral",
        AST::ParenthesizedExpression(_) => "ParenthesizedExpression",
        AST::ArrowFunction(_) => "ArrowFunction",
        AST::RegularExpressionLiteral(_) => "RegularExpressionLiteral",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_deferred_times() {
        assert_eq!(parse_deferred_time("500"), Some(500.0));
        assert_eq!(parse_deferred_time("500ms"), Some(500.0));
        assert_eq!(parse_deferred_time("1.5s"), Some(1500.0));
        assert_eq!(parse_deferred_time("2."), Some(2.0));
        assert_eq!(parse_deferred_time("abc"), None);
        assert_eq!(parse_deferred_time("1m"), None);
        assert_eq!(parse_deferred_time(".5"), None);
    }

    #[test]
    fn trigger_parameters_start() {
        assert_eq!(get_trigger_parameters_start("on  idle", 1), 4);
        assert_eq!(get_trigger_parameters_start("minimum", 0), -1);
    }
}
