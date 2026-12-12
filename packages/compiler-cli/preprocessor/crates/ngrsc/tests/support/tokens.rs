//! Comparing emitted code with expected code token by token, the comparison the goldens use:
//! layout, semicolons, trailing commas and (after re-printing both sides) redundant parentheses
//! do not count. Comments do not count either, except the optimizer annotations
//! (see [`optimizer_annotations`]).

#![allow(dead_code)]

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Token {
    Ident(String),
    Number(String),
    Str(String),
    TemplateStr(String),
    Punct(String),
}

pub fn normalize_template_str(s: &str) -> String {
    s.lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn tokenize(input: &str) -> Vec<Token> {
    scan(input).0
}

/// The contents of the block comments of `input`, in order, each trimmed. The token comparison
/// skips comments, so the offsets a type check block records in its span comments
/// (`/*start,end*/`) and its trailing `/* Diagnostics: ... */` list are compared through these.
pub fn block_comments(input: &str) -> Vec<String> {
    scan(input).1
}

/// The tokens of `input` (see [`tokenize`]) and the contents of its block comments (see
/// [`block_comments`]).
pub fn scan(input: &str) -> (Vec<Token>, Vec<String>) {
    let mut raw_tokens = Vec::new();
    let mut comments = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let c = chars[i];

        // 1. Whitespace
        if c.is_whitespace() {
            i += 1;
            continue;
        }

        // 2. Line comment or Block comment
        if c == '/' && i + 1 < len {
            if chars[i + 1] == '/' {
                i += 2;
                while i < len && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            } else if chars[i + 1] == '*' {
                i += 2;
                let start = i;
                while i + 1 < len && !(chars[i] == '*' && chars[i + 1] == '/') {
                    i += 1;
                }
                comments.push(
                    chars[start..i]
                        .iter()
                        .collect::<String>()
                        .trim()
                        .to_string(),
                );
                if i + 1 < len {
                    i += 2;
                }
                continue;
            }
        }

        // 3. String literals: '...', "..."
        if c == '\'' || c == '"' {
            let quote = c;
            let mut s = String::new();
            i += 1;
            while i < len && chars[i] != quote {
                // Goldens are Prettier-reflowed, and Prettier re-picks each string's quotes to
                // need the fewest escapes (`'it\'s'` becomes `"it's"`). The delimiter is not
                // part of the token, so dropping the escape on a quote makes the comparison
                // agnostic to that choice, as it is for every other reflow.
                if chars[i] == '\\' && i + 1 < len && matches!(chars[i + 1], '\'' | '"') {
                    s.push(chars[i + 1]);
                    i += 2;
                } else if chars[i] == '\\' && i + 1 < len {
                    s.push(chars[i]);
                    s.push(chars[i + 1]);
                    i += 2;
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            if i < len {
                i += 1; // consume closing quote
            }
            raw_tokens.push(Token::Str(s));
            continue;
        }

        // 4. Template literals: `...`
        if c == '`' {
            let mut s = String::new();
            i += 1;
            while i < len && chars[i] != '`' {
                if chars[i] == '\\' && i + 1 < len {
                    s.push(chars[i]);
                    s.push(chars[i + 1]);
                    i += 2;
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            if i < len {
                i += 1;
            }
            raw_tokens.push(Token::TemplateStr(normalize_template_str(&s)));
            continue;
        }

        // 5. Numbers
        if c.is_ascii_digit() {
            let mut num = String::new();
            while i < len && (chars[i].is_ascii_digit() || chars[i] == '.') {
                num.push(chars[i]);
                i += 1;
            }
            raw_tokens.push(Token::Number(num));
            continue;
        }

        // 6. Identifiers / Keywords
        if c.is_alphabetic() || c == '_' || c == '$' || c == 'ɵ' {
            let mut id = String::new();
            while i < len
                && (chars[i].is_alphanumeric()
                    || chars[i] == '_'
                    || chars[i] == '$'
                    || chars[i] == 'ɵ')
            {
                id.push(chars[i]);
                i += 1;
            }
            raw_tokens.push(Token::Ident(id));
            continue;
        }

        // 7. Multi-character punctuation / operators
        if i + 2 < len {
            let three: String = chars[i..i + 3].iter().collect();
            if matches!(three.as_str(), "===" | "!==" | "...") {
                raw_tokens.push(Token::Punct(three));
                i += 3;
                continue;
            }
        }
        if i + 1 < len {
            let two: String = chars[i..i + 2].iter().collect();
            if matches!(
                two.as_str(),
                "==" | "!=" | "<=" | ">=" | "=>" | "&&" | "||" | "++" | "--"
            ) {
                raw_tokens.push(Token::Punct(two));
                i += 2;
                continue;
            }
        }

        // 8. Single-character punctuation
        raw_tokens.push(Token::Punct(c.to_string()));
        i += 1;
    }

    // Filter out semicolons (ASI differences) and trailing commas (comma followed by ), }, ] or
    // the `>` closing a type parameter list, where Prettier adds one when it breaks the list
    // across lines: `<\n  T extends A = B,\n>`)
    let mut filtered = Vec::with_capacity(raw_tokens.len());
    for (idx, tok) in raw_tokens.iter().enumerate() {
        if let Token::Punct(p) = tok {
            if p == ";" {
                continue;
            }
            if p == "," {
                if let Some(Token::Punct(next_p)) = raw_tokens.get(idx + 1) {
                    if next_p == ")" || next_p == "}" || next_p == "]" || next_p == ">" {
                        continue; // skip trailing comma
                    }
                }
            }
        }
        filtered.push(tok.clone());
    }

    (filtered, comments)
}

/// Asserts that `code`, a file the Rust pipeline emitted, parses as TypeScript with no syntax
/// errors. The goldens compare emitted text token by token, which pins what we write but not
/// whether it is valid code; this catches miscompiles (duplicate declarations, unbalanced
/// precedence, raw newlines in string literals) that a golden can't express.
///
/// Declaration (`.d.ts`) inputs are skipped: they describe compiled libraries rather than code
/// this compiler emits, and the goldens deliberately feed them through as-is.
pub fn assert_reparses(code: &str, test_name: &str) {
    if test_name.ends_with(".d.ts") {
        return;
    }
    let allocator = oxc_allocator::Allocator::default();
    let ret = oxc_parser::Parser::new(&allocator, code, oxc_span::SourceType::ts()).parse();
    let errors: Vec<String> = ret.diagnostics.iter().map(|e| e.to_string()).collect();
    assert!(
        !ret.diagnostics.has_errors() && !ret.panicked,
        "Rust output for {test_name} does not re-parse as TypeScript: {errors:?}\n\n{code}"
    );
}

/// Whether `actual` and `expected` print the same once both are re-printed from their ASTs.
///
/// Goldens are stored Prettier-reflowed, and Prettier also normalizes syntax the token stream
/// sees, in the user code an emitted file carries along: it separates type-literal members with
/// `;` where the source used `,`, and writes a generic arrow function's type parameters as
/// `<T,>(…)`. Re-printing both sides with oxc's codegen applies one normalization to both, so they
/// compare equal exactly when they are the same program. A side that does not parse (a golden
/// with a `…` wildcard) never matches here and is left to the token comparison.
/// Clears oxc's PIFE marks (a parenthesized function, kept as a V8 parsing hint), which only
/// record how the source was parenthesized.
pub struct ClearPife;

impl<'a> oxc_ast_visit::VisitMut<'a> for ClearPife {
    fn visit_function(
        &mut self,
        func: &mut oxc_ast::ast::Function<'a>,
        flags: oxc_syntax::scope::ScopeFlags,
    ) {
        func.pife = false;
        oxc_ast_visit::walk_mut::walk_function(self, func, flags);
    }

    fn visit_arrow_function_expression(
        &mut self,
        arrow: &mut oxc_ast::ast::ArrowFunctionExpression<'a>,
    ) {
        arrow.pife = false;
        oxc_ast_visit::walk_mut::walk_arrow_function_expression(self, arrow);
    }
}

/// Drops the parentheses around an optional chain that continues with another optional access
/// or a non-null assertion: `(a?.b)?.c` reprints as `a?.b?.c` and `(a?.b)!` as `a?.b!`, as
/// Prettier writes them. Both forms evaluate alike: when `a` is nullish the parenthesized chain is
/// `undefined` and the outer `?.` short-circuits too, and a non-null assertion has no runtime
/// effect. The type checking code wraps every access in parentheses (`wrapForTypeChecker`) for
/// its span comments, and Prettier drops these when it reflows the golden.
pub struct FlattenOptionalChains<'a> {
    allocator: &'a oxc_allocator::Allocator,
}

impl<'a> FlattenOptionalChains<'a> {
    fn unwrap_chain(&self, expr: &mut oxc_ast::ast::Expression<'a>) {
        use oxc_allocator::TakeIn;
        if !matches!(expr, oxc_ast::ast::Expression::ChainExpression(_)) {
            return;
        }
        let oxc_ast::ast::Expression::ChainExpression(chain) = expr.take_in(&self.allocator) else {
            unreachable!("matched as a chain");
        };
        *expr = oxc_ast::ast::Expression::from(chain.unbox().expression);
    }
}

impl<'a> oxc_ast_visit::VisitMut<'a> for FlattenOptionalChains<'a> {
    fn visit_expression(&mut self, expr: &mut oxc_ast::ast::Expression<'a>) {
        use oxc_allocator::TakeIn;
        use oxc_ast::ast::{ChainElement, Expression};
        oxc_ast_visit::walk_mut::walk_expression(self, expr);
        let Expression::TSNonNullExpression(non_null) = expr else {
            return;
        };
        if !matches!(non_null.expression, Expression::ChainExpression(_)) {
            return;
        }
        let builder = oxc_ast::builder::AstBuilder::new(self.allocator);
        let span = non_null.span;
        let Expression::ChainExpression(chain) = non_null.expression.take_in(&self.allocator)
        else {
            unreachable!("matched as a chain");
        };
        let chain = chain.unbox();
        let inner = Expression::from(chain.expression);
        let element = ChainElement::new_ts_non_null_expression(span, inner, &builder);
        *expr = Expression::new_chain_expression(chain.span, element, &builder);
    }

    fn visit_call_expression(&mut self, call: &mut oxc_ast::ast::CallExpression<'a>) {
        oxc_ast_visit::walk_mut::walk_call_expression(self, call);
        if call.optional {
            self.unwrap_chain(&mut call.callee);
        }
    }

    fn visit_static_member_expression(
        &mut self,
        member: &mut oxc_ast::ast::StaticMemberExpression<'a>,
    ) {
        oxc_ast_visit::walk_mut::walk_static_member_expression(self, member);
        if member.optional {
            self.unwrap_chain(&mut member.object);
        }
    }

    fn visit_computed_member_expression(
        &mut self,
        member: &mut oxc_ast::ast::ComputedMemberExpression<'a>,
    ) {
        oxc_ast_visit::walk_mut::walk_computed_member_expression(self, member);
        if member.optional {
            self.unwrap_chain(&mut member.object);
        }
    }
}

/// The tokens of `code` re-printed from its AST (see [`reprints_equal`]), or `None` when it
/// does not parse.
pub fn reprint_tokens(code: &str) -> Option<Vec<Token>> {
    let reprint = |code: &str| {
        let allocator = oxc_allocator::Allocator::default();
        // Parentheses are re-derived from precedence rather than kept as written, as Prettier
        // writes them: a source slice the emit carries verbatim, such as
        // `@ViewChild(forwardRef((() => X)))`, keeps its redundant parentheses until Prettier
        // drops them from the golden. That covers the PIFE hint oxc records on a parenthesized
        // function, which its codegen would otherwise reprint as parentheses.
        let mut ret = oxc_parser::Parser::new(&allocator, code, oxc_span::SourceType::ts())
            .with_options(oxc_parser::ParseOptions {
                preserve_parens: false,
                ..oxc_parser::ParseOptions::default()
            })
            .parse();
        if ret.diagnostics.has_errors() || ret.panicked {
            return None;
        }
        oxc_ast_visit::VisitMut::visit_program(&mut ClearPife, &mut ret.program);
        oxc_ast_visit::VisitMut::visit_program(
            &mut FlattenOptionalChains {
                allocator: &allocator,
            },
            &mut ret.program,
        );
        Some(tokenize(
            &oxc_codegen::Codegen::new().build(&ret.program).code,
        ))
    };
    reprint(code)
}

pub fn reprints_equal(actual: &str, expected: &str) -> bool {
    match (reprint_tokens(actual), reprint_tokens(expected)) {
        (Some(a), Some(e)) => a == e,
        _ => false,
    }
}

/// Asserts the output matches the golden the way [`assert_tokens_match`] compares (tokens, then
/// both sides re-printed), after checking it re-parses. The goldens are stored Prettier-reflowed,
/// a layout the TS pipeline's output does not have before Prettier, and neither does this one.
pub fn assert_output_eq(actual: &str, expected: &str, message: &str) {
    assert_tokens_match(actual, expected, message);
}

/// The optimizer annotations among the block comments of `input`, in order: Closure's
/// `@nocollapse` and `@pureOrBreakMyCode`, and the `@__PURE__` other optimizers read. The token
/// comparison skips comments, but these change what an optimizer may do with the code: without
/// `@nocollapse` Closure collapses `X.ɵcmp` and the runtime no longer finds the definition.
pub fn optimizer_annotations(input: &str) -> Vec<String> {
    block_comments(input)
        .into_iter()
        .filter_map(|comment| {
            let annotation = comment.trim_start_matches('*').trim();
            ["@nocollapse", "@pureOrBreakMyCode", "@__PURE__"]
                .contains(&annotation)
                .then(|| annotation.to_string())
        })
        .collect()
}

pub fn assert_tokens_match(actual: &str, expected: &str, test_name: &str) {
    assert_reparses(actual, test_name);
    if actual.trim_end() == expected.trim_end() {
        return;
    }
    assert_eq!(
        optimizer_annotations(actual),
        optimizer_annotations(expected),
        "Optimizer annotation mismatch in {test_name}"
    );

    let actual_tokens = tokenize(actual);
    let expected_tokens = tokenize(expected);

    if actual_tokens != expected_tokens && reprints_equal(actual, expected) {
        return;
    }

    if actual_tokens != expected_tokens {
        for (i, (a, e)) in actual_tokens.iter().zip(expected_tokens.iter()).enumerate() {
            if a != e {
                panic!(
                    "Token mismatch in {test_name} at token #{i}:\nActual:   {:?}\nExpected: {:?}\n\nActual context:\n{:?}\n\nExpected context:\n{:?}",
                    a,
                    e,
                    &actual_tokens[i.saturating_sub(5)..actual_tokens.len().min(i + 6)],
                    &expected_tokens[i.saturating_sub(5)..expected_tokens.len().min(i + 6)],
                );
            }
        }
        if actual_tokens.len() != expected_tokens.len() {
            panic!(
                "Token count mismatch in {test_name}: actual has {} tokens, expected has {} tokens",
                actual_tokens.len(),
                expected_tokens.len()
            );
        }
    }
}
