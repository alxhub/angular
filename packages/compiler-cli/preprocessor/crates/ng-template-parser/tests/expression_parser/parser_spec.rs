//! Port of `packages/compiler/test/expression_parser/parser_spec.ts`.
//!
//! Each upstream `describe` is a `mod` and each `it` a `#[test]` named after it. String
//! literals are upstream's JavaScript literals with the same escapes (backtick escapes of
//! template literals written out).

use ng_template_parser::expression_parser::parser::NoInterpolatedTokens;
use ng_template_parser::expression_parser::*;
use ng_template_parser::parse_util::ParseError;

use super::utils::span::{get_fake_span, get_fake_span_in};
use super::utils::unparser::{unparse, unparse_with_span, UnparsedWithSpan};
use super::utils::validator::validate;

// ---------------------------------------------------------------------------------------------
// Helpers (upstream: the functions at the bottom of `parser_spec.ts`).
// ---------------------------------------------------------------------------------------------

fn create_parser(supports_direct_pipe_references: bool) -> Parser {
    Parser::with_direct_pipe_references(Lexer::new(), supports_direct_pipe_references)
}

fn parse_action(text: &str) -> ASTWithSource {
    create_parser(false).parse_action(text, &get_fake_span(), 0)
}

fn parse_binding(text: &str) -> ASTWithSource {
    parse_binding_with(text, false)
}

/// Upstream `parseBinding(text, supportsDirectPipeReferences)`.
fn parse_binding_with(text: &str, supports_direct_pipe_references: bool) -> ASTWithSource {
    create_parser(supports_direct_pipe_references).parse_binding(text, &get_fake_span(), 0)
}

fn parse_template_bindings(attribute: &str) -> Vec<TemplateBinding> {
    parse_template_bindings_in(attribute, "foo.html")
}

/// Upstream `parseTemplateBindings(attribute, templateUrl)`.
fn parse_template_bindings_in(attribute: &str, template_url: &str) -> Vec<TemplateBinding> {
    let result = _parse_template_bindings(attribute, template_url);
    assert_eq!(result.errors, vec![]);
    assert_eq!(result.warnings, Vec::<String>::new());
    result.template_bindings
}

fn expect_parse_template_bindings_error(attribute: &str, error: &str) {
    let result = _parse_template_bindings(attribute, "foo.html");
    assert_eq!(result.errors[0].msg, error);
}

fn _parse_template_bindings(attribute: &str, template_url: &str) -> TemplateBindingParseResult {
    // Upstream: `attribute.match(/^\*(.+)="(.*)"$/)`; the greedy `(.+)` ends at the last `="`.
    let matched = attribute
        .strip_prefix('*')
        .and_then(|rest| rest.strip_suffix('"'))
        .and_then(|rest| {
            let eq = rest.rfind("=\"")?;
            (eq > 0).then(|| (&rest[..eq], &rest[eq + 2..]))
        });
    let Some((key, value)) = matched else {
        panic!("failed to extract key and value from {attribute}");
    };
    let abs_key_offset = 1; // skip the * prefix
    let abs_value_offset = attribute.find('=').unwrap() + "=\"".len();
    let parser = create_parser(false);
    parser.parse_template_bindings(
        key,
        value,
        &get_fake_span_in(template_url),
        abs_key_offset,
        abs_value_offset,
    )
}

fn parse_interpolation(text: &str) -> Option<ASTWithSource> {
    create_parser(false).parse_interpolation::<NoInterpolatedTokens>(
        text,
        &get_fake_span(),
        0,
        None,
    )
}

fn split_interpolation(text: &str) -> SplitInterpolation {
    create_parser(false).split_interpolation::<NoInterpolatedTokens>(
        text,
        &get_fake_span(),
        &mut Vec::new(),
        None,
    )
}

fn parse_simple_binding(text: &str) -> ASTWithSource {
    create_parser(false).parse_simple_binding(text, &get_fake_span(), 0)
}

fn check_interpolation<'a>(exp: &'a str, expected: impl Into<Option<&'a str>>) {
    let ast = parse_interpolation(exp);
    let expected = expected.into().unwrap_or(exp);
    let Some(ast) = ast else {
        panic!("Failed to parse expression \"{exp}\"");
    };
    assert_eq!(unparse(&ast), expected);
    validate(&ast);
}

fn check_binding<'a>(exp: &'a str, expected: impl Into<Option<&'a str>>) {
    let ast = parse_binding(exp);
    let expected = expected.into().unwrap_or(exp);
    assert_eq!(unparse(&ast), expected);
    validate(&ast);
}

fn check_action<'a>(exp: &'a str, expected: impl Into<Option<&'a str>>) {
    let ast = parse_action(exp);
    let expected = expected.into().unwrap_or(exp);
    assert_eq!(unparse(&ast), expected);
    validate(&ast);
}

fn expect_error(ast: &ASTWithSource, message: &str, error_count: impl Into<Option<usize>>) {
    expect_errors(&ast.errors, message, error_count);
}

/// Upstream `expectError(ast: {errors: ParseError[]}, ...)`, given the errors.
fn expect_errors(errors: &[ParseError], message: &str, error_count: impl Into<Option<usize>>) {
    if let Some(error_count) = error_count.into() {
        assert_eq!(errors.len(), error_count, "errors: {errors:#?}");
    } else {
        assert!(!errors.is_empty(), "expected errors");
    }

    for error in errors {
        if error.msg.contains(message) {
            return;
        }
    }
    let err_msgs = errors
        .iter()
        .map(|err| err.msg.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    panic!("Expected an error containing \"{message}\" to be reported, but got the errors:\n{err_msgs}");
}

fn expect_action_error(text: &str, message: &str, error_count: impl Into<Option<usize>>) {
    expect_error(&validate(parse_action(text)), message, error_count);
}

fn expect_binding_error(text: &str, message: &str, error_count: impl Into<Option<usize>>) {
    expect_error(&validate(parse_binding(text)), message, error_count);
}

/// Check that a malformed action parses to a recovered AST while emitting an error.
fn check_action_with_error(text: &str, expected: &str, error: &str) {
    check_action(text, expected);
    expect_action_error(text, error, None);
}

fn raw_span(span: AbsoluteSourceSpan) -> [usize; 2] {
    [span.start, span.end]
}

/// Builds the expected `unparseWithSpan` pairs.
fn pairs(list: &[(&str, &str)]) -> Vec<UnparsedWithSpan> {
    list.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

/// `expect(list).toContain([a, b])`.
fn assert_contains(list: &[UnparsedWithSpan], a: &str, b: &str) {
    assert!(
        list.iter().any(|(x, y)| x == a && y == b),
        "expected {list:?} to contain [{a:?}, {b:?}]"
    );
}

fn unwrap_call(ast: &AST) -> &Call {
    match ast {
        AST::Call(call) => call,
        other => panic!("expected Call, got {other:?}"),
    }
}

fn unwrap_pipe(ast: &AST) -> &BindingPipe {
    match ast {
        AST::BindingPipe(pipe) => pipe,
        other => panic!("expected BindingPipe, got {other:?}"),
    }
}

fn unwrap_interpolation(ast: &AST) -> &Interpolation {
    match ast {
        AST::Interpolation(interpolation) => interpolation,
        other => panic!("expected Interpolation, got {other:?}"),
    }
}

fn unwrap_literal_map(ast: &AST) -> &LiteralMap {
    match ast {
        AST::LiteralMap(map) => map,
        other => panic!("expected LiteralMap, got {other:?}"),
    }
}

fn unwrap_template_literal(ast: &AST) -> &TemplateLiteral {
    match ast {
        AST::TemplateLiteral(literal) => literal,
        other => panic!("expected TemplateLiteral, got {other:?}"),
    }
}

fn property_read_name(ast: &AST) -> &str {
    match ast {
        AST::PropertyRead(read) => &read.name,
        other => panic!("expected PropertyRead, got {other:?}"),
    }
}

fn js_substring(s: &str, start: usize, end: usize) -> String {
    super::utils::js_substring(s, start, end)
}

mod parser {
    use super::*;

    mod parse_action {
        use super::*;

        #[test]
        fn should_parse_numbers() {
            check_action("1", None);
        }

        #[test]
        fn should_parse_strings() {
            check_action("'1'", "\"1\"");
            check_action("\"1\"", None);
        }

        #[test]
        fn should_parse_null() {
            check_action("null", None);
        }

        #[test]
        fn should_parse_undefined() {
            check_action("undefined", None);
        }

        #[test]
        fn should_parse_unary_minus_and_plus_expressions() {
            check_action("-1", "-1");
            check_action("+1", "+1");
            check_action("-'1'", "-\"1\"");
            check_action("+'1'", "+\"1\"");
        }

        #[test]
        fn should_parse_unary_not_expressions() {
            check_action("!true", None);
            check_action("!!true", None);
            check_action("!!!true", None);
        }

        #[test]
        fn should_parse_postfix_not_expression() {
            check_action("true!", None);
            check_action("a!.b", None);
            check_action("a!!!!.b", None);
            check_action("a!()", None);
            check_action("a.b!()", None);
        }

        #[test]
        fn should_parse_exponentiation_expressions() {
            check_action("1*2**3", "1 * 2 ** 3");
        }

        #[test]
        fn should_allow_increment_and_decrement_on_the_left_hand_side_of_exponentiation() {
            check_action("a++ ** 2", None);
            check_action("++a ** 2", None);
            check_action("a-- ** 2", None);
            check_action("--a ** 2", None);
            check_action("a.b++ ** 2", None);
            check_action("a[0]++ ** 2", None);
            check_action("2 ** a++", None);
            check_action("a ** b++ ** c", None);
        }

        #[test]
        fn should_not_allow_other_unary_operators_on_the_left_hand_side_of_exponentiation() {
            let error = "Unary operator used immediately before exponentiation expression";
            expect_action_error("-a ** 2", error, None);
            expect_action_error("+a ** 2", error, None);
            expect_action_error("!a ** 2", error, None);
            expect_action_error("typeof a ** 2", error, None);
            expect_action_error("void a ** 2", error, None);
        }

        #[test]
        fn should_parse_multiplicative_expressions() {
            check_action("3*4/2%5", "3 * 4 / 2 % 5");
        }

        #[test]
        fn should_parse_additive_expressions() {
            check_action("3 + 6 - 2", None);
        }

        #[test]
        fn should_parse_relational_expressions() {
            check_action("2 < 3", None);
            check_action("2 > 3", None);
            check_action("2 <= 2", None);
            check_action("2 >= 2", None);
            check_action("\"key\" in obj", None);
            check_action("foo instanceof Foo", None);
        }

        #[test]
        fn should_parse_equality_expressions() {
            check_action("2 == 3", None);
            check_action("2 != 3", None);
        }

        #[test]
        fn should_parse_strict_equality_expressions() {
            check_action("2 === 3", None);
            check_action("2 !== 3", None);
        }

        #[test]
        fn should_parse_expressions() {
            check_action("true && true", None);
            check_action("true || false", None);
            check_action("null ?? 0", None);
            check_action("null ?? undefined ?? 0", None);
        }

        #[test]
        fn should_parse_typeof_expression() {
            check_action("typeof {} === \"object\"", None);
            check_action("(!(typeof {} === \"number\"))", None);
        }

        #[test]
        fn should_parse_void_expression() {
            check_action("void 0", None);
            check_action("(!(void 0))", None);
        }

        #[test]
        fn should_parse_grouped_expressions() {
            check_action("(1 + 2) * 3", None);
        }

        #[test]
        fn should_parse_in_expressions() {
            check_action("'key' in obj", "\"key\" in obj");
            check_action("('key' in obj) && true", "(\"key\" in obj) && true");
            check_action("'in' in {in: foo}", "\"in\" in {in: foo}");
        }

        #[test]
        fn should_throw_on_invalid_in_expressions() {
            expect_action_error("in", "Unexpected token in", None);
            expect_action_error("in foo", "Unexpected token in", None);
            expect_action_error(
                "'foo' in",
                "Unexpected end of expression: 'foo' in at the end of the expression ['foo' in]",
                None,
            );
        }

        #[test]
        fn should_ignore_comments_in_expressions() {
            check_action("a //comment", "a");
        }

        #[test]
        fn should_parse_instanceof_expressions() {
            check_action("obj instanceof MyClass", "obj instanceof MyClass");
            check_action(
                "(obj instanceof MyClass) || false",
                "(obj instanceof MyClass) || false",
            );
        }

        #[test]
        fn should_retain_comment_slashes_in_string_literals() {
            check_action("\"http://www.google.com\"", "\"http://www.google.com\"");
        }

        #[test]
        fn should_parse_an_empty_string() {
            check_action("", None);
        }

        #[test]
        fn should_parse_assignment_operators_with_property_reads() {
            check_action("a = b", None);
            check_action("a += b", None);
            check_action("a -= b", None);
            check_action("a *= b", None);
            check_action("a /= b", None);
            check_action("a %= b", None);
            check_action("a **= b", None);
            check_action("a &&= b", None);
            check_action("a ||= b", None);
            check_action("a ??= b", None);
        }

        #[test]
        fn should_parse_assignment_operators_with_keyed_reads() {
            check_action("a[0] = b", None);
            check_action("a[0] += b", None);
            check_action("a[0] -= b", None);
            check_action("a[0] *= b", None);
            check_action("a[0] /= b", None);
            check_action("a[0] %= b", None);
            check_action("a[0] **= b", None);
            check_action("a[0] &&= b", None);
            check_action("a[0] ||= b", None);
            check_action("a[0] ??= b", None);
        }

        #[test]
        fn should_parse_prefix_increment_and_decrement() {
            check_action("++a", None);
            check_action("--a", None);
            check_action("++a.b", None);
            check_action("--a.b", None);
            check_action("++a[0]", None);
            check_action("--a[0]", None);
            check_action("++this.a", "++a");
            check_action("--this.a", "--a");
            check_action("++a!", None);
            check_action("--a!", None);
            check_action("++(a)", None);
            check_action("--(a)", None);
        }

        #[test]
        fn should_parse_postfix_increment_and_decrement() {
            check_action("a++", None);
            check_action("a--", None);
            check_action("a.b++", None);
            check_action("a.b--", None);
            check_action("a[0]++", None);
            check_action("a[0]--", None);
            check_action("this.a++", "a++");
            check_action("this.a--", "a--");
            check_action("a!++", None);
            check_action("a!--", None);
            check_action("(a)++", None);
            check_action("(a)--", None);
        }

        #[test]
        fn should_parse_consecutive_unary_expressions() {
            check_action("- - foo++", "- -foo++");
            check_action("+ + foo++", "+ +foo++");
            check_action("- ++foo", "-++foo");
            check_action("+ --foo", "+--foo");
            check_action("a+++b", "a++ + b");
            check_action("a---b", "a-- - b");
            check_action("a+++b+++c", "a++ + b++ + c");
            check_action("a+++ +b", "a++ + +b");
            check_action("a+ ++b", "a + ++b");
            check_action("a- --b", "a - --b");
            check_action("a - -b", None);
            check_action("a + + b", "a + +b");
        }

        #[test]
        fn should_bind_increment_and_decrement_tighter_than_the_other_unary_operators() {
            check_action("-a++", None);
            check_action("+a++", None);
            check_action("!a++", None);
            check_action("-a--", None);
            check_action("typeof a++", None);
            check_action("void a++", None);
        }

        #[test]
        fn should_allow_increment_and_decrement_expressions_as_operands_of_other_operators() {
            check_action("a++ instanceof b", None);
            check_action("a++ in o", None);
            check_action("a++ < 3", None);
            check_action("a++ * 2", None);
            check_action("a++ ?? b", None);
            check_action("a ? b++ : c--", None);
            check_action("o[a++]", None);
            check_action("f(a++)", None);
            check_action("[a++]", None);
            check_action("{x: a++}", None);
            check_action("c = a++", None);
            check_action("c += a++", None);
            check_action("a.b[c++].d++", None);
            check_action("a++ + ++a", None);
        }

        mod literals {
            use super::*;

            #[test]
            fn should_parse_array() {
                check_action("[1][0]", None);
                check_action("[[1]][0][0]", None);
                check_action("[]", None);
                check_action("[].length", None);
                check_action("[1, 2].length", None);
                check_action("[1, 2,]", "[1, 2]");
            }

            #[test]
            fn should_parse_map() {
                check_action("{}", None);
                check_action("{a: 1, \"b\": 2}[2]", None);
                check_action("{}[\"a\"]", None);
                check_action("{a: 1, b: 2,}", "{a: 1, b: 2}");
            }

            #[test]
            fn should_only_allow_identifier_string_or_keyword_as_map_key() {
                expect_action_error("{(:0}", "expected identifier, keyword, or string", None);
                expect_action_error("{1234:0}", "expected identifier, keyword, or string", None);
                expect_action_error(
                    "{#myField:0}",
                    "expected identifier, keyword or string",
                    None,
                );
            }

            #[test]
            fn should_parse_property_shorthand_declarations() {
                check_action("{a, b, c}", "{a: a, b: b, c: c}");
                check_action("{a: 1, b}", "{a: 1, b: b}");
                check_action("{a, b: 1}", "{a: a, b: 1}");
                check_action("{a: 1, b, c: 2}", "{a: 1, b: b, c: 2}");
            }

            #[test]
            fn should_not_allow_property_shorthand_declaration_on_quoted_properties() {
                expect_action_error("{\"a-b\"}", "expected : at column 7", None);
            }

            #[test]
            fn should_not_infer_invalid_identifiers_as_shorthand_property_declarations() {
                expect_action_error("{a.b}", "expected } at column 3", None);
                expect_action_error("{a[\"b\"]}", "expected } at column 3", None);
                expect_action_error(
                    "{1234}",
                    " expected identifier, keyword, or string at column 2",
                    None,
                );
            }

            #[test]
            fn should_parse_spread_assignments_in_object_literals() {
                check_action("{...foo}", None);
                check_action("{one: 1, ...foo, two: 2}", None);
                check_action("{...foo, middle: true, ...bar}", None);
                check_action("{...{...{...{foo: 1}}}}", None);
            }

            #[test]
            fn should_spread_elements_in_array_literals() {
                check_action("[...foo]", None);
                check_action("[1, ...foo, 2]", None);
                check_action("[...foo, middle, ...bar]", None);
                check_action("[...[...[...[1]]]]", None);
                check_action("[a, ...b, ...[1, 2, 3]]", None);
            }
        }

        mod member_access {
            use super::*;

            #[test]
            fn should_parse_field_access() {
                check_action("a", None);
                check_action("this.a", "a");
                check_action("a.a", None);
            }

            #[test]
            fn should_error_for_private_identifiers_with_implicit_receiver() {
                check_action_with_error(
                    "#privateField",
                    "",
                    "Private identifiers are not supported. Unexpected private identifier: #privateField at column 1",
                );
            }

            #[test]
            fn should_only_allow_identifier_or_keyword_as_member_names() {
                check_action_with_error("x.", "x.", "identifier or keyword");
                check_action_with_error("x.(", "x.", "identifier or keyword");
                check_action_with_error("x. 1234", "x.", "identifier or keyword");
                check_action_with_error("x.\"foo\"", "x.", "identifier or keyword");
                check_action_with_error(
                    "x.#privateField",
                    "x.",
                    "Private identifiers are not supported. Unexpected private identifier: #privateField, expected identifier or keyword",
                );
            }

            #[test]
            fn should_parse_safe_field_access() {
                check_action("a?.a", None);
                check_action("a.a?.a", None);
            }

            #[test]
            fn should_parse_incomplete_safe_field_accesses() {
                check_action_with_error("a?.a.", "a?.a.", "identifier or keyword");
                check_action_with_error("a.a?.a.", "a.a?.a.", "identifier or keyword");
                check_action_with_error("a.a?.a?. 1234", "a.a?.a?.", "identifier or keyword");
            }
        }

        mod property_write {
            use super::*;

            #[test]
            fn should_parse_property_writes() {
                check_action("a.a = 1 + 2", None);
                check_action("this.a.a = 1 + 2", "a.a = 1 + 2");
                check_action("a.a.a = 1 + 2", None);
            }

            mod malformed_property_writes {
                use super::*;

                #[test]
                fn should_recover_on_empty_rvalues() {
                    check_action_with_error("a.a = ", "a.a = ", "Unexpected end of expression");
                }

                #[test]
                fn should_recover_on_incomplete_rvalues() {
                    check_action_with_error(
                        "a.a = 1 + ",
                        "a.a = 1 + ",
                        "Unexpected end of expression",
                    );
                }

                #[test]
                fn should_recover_on_missing_properties() {
                    check_action_with_error(
                        "a. = 1",
                        "a. = 1",
                        "Expected identifier for property access at column 2",
                    );
                }

                #[test]
                fn should_error_on_writes_after_a_property_write() {
                    let ast = parse_action("a.a = 1 = 2");
                    assert_eq!(unparse(&ast), "a.a = 1");
                    validate(&ast);

                    assert_eq!(ast.errors.len(), 1);
                    assert!(ast.errors[0].msg.contains("Unexpected token '='"));
                }
            }
        }

        mod calls {
            use super::*;

            #[test]
            fn should_parse_calls() {
                check_action("fn()", None);
                check_action("add(1, 2)", None);
                check_action("a.add(1, 2)", None);
                check_action("fn().add(1, 2)", None);
                check_action("fn()(1, 2)", None);
            }

            #[test]
            fn should_parse_an_empty_expr_with_a_correct_span_for_a_trailing_empty_argument() {
                let ast = parse_action("fn(1, )");
                let call = unwrap_call(&ast.ast);
                let AST::EmptyExpr(empty) = &call.args[1] else {
                    panic!("expected EmptyExpr, got {:?}", call.args[1]);
                };
                let source_span = empty.source_span;
                assert_eq!([source_span.start, source_span.end], [5, 6]);
            }

            #[test]
            fn should_parse_safe_calls() {
                check_action("fn?.()", None);
                check_action("add?.(1, 2)", None);
                check_action("a.add?.(1, 2)", None);
                check_action("a?.add?.(1, 2)", None);
                check_action("fn?.().add?.(1, 2)", None);
                check_action("fn?.()?.(1, 2)", None);
            }

            #[test]
            fn should_parse_rest_arguments_in_calls() {
                check_action("fn(...foo)", None);
                check_action("fn(1, ...foo, 2)", None);
                check_action("fn(...foo, middle, ...bar)", None);
                check_action("fn(a, ...b, ...[1, 2, 3])", None);
            }

            #[test]
            fn should_parse_rest_arguments_in_safe_calls() {
                check_action("fn?.(...foo)", None);
                check_action("fn?.(1, ...foo, 2)", None);
                check_action("fn?.(...foo, middle, ...bar)", None);
                check_action("fn?.(a, ...b, ...[1, 2, 3])", None);
            }
        }

        mod keyed_read {
            use super::*;

            #[test]
            fn should_parse_keyed_reads() {
                check_binding("a[\"a\"]", None);
                check_binding("this.a[\"a\"]", "a[\"a\"]");
                check_binding("a.a[\"a\"]", None);
            }

            #[test]
            fn should_parse_safe_keyed_reads() {
                check_binding("a?.[\"a\"]", None);
                check_binding("this.a?.[\"a\"]", "a?.[\"a\"]");
                check_binding("a.a?.[\"a\"]", None);
                check_binding("a.a?.[\"a\" | foo]", "a.a?.[(\"a\" | foo)]");
            }

            mod malformed_keyed_reads {
                use super::*;

                #[test]
                fn should_recover_on_missing_keys() {
                    check_action_with_error("a[]", "a[]", "Key access cannot be empty");
                }

                #[test]
                fn should_recover_on_incomplete_expression_keys() {
                    check_action_with_error("a[1 + ]", "a[1 + ]", "Unexpected token ]");
                }

                #[test]
                fn should_recover_on_unterminated_keys() {
                    check_action_with_error(
                        "a[1 + 2",
                        "a[1 + 2]",
                        "Missing expected ] at the end of the expression",
                    );
                }

                #[test]
                fn should_recover_on_incomplete_and_unterminated_keys() {
                    check_action_with_error(
                        "a[1 + ",
                        "a[1 + ]",
                        "Missing expected ] at the end of the expression",
                    );
                }
            }
        }

        mod keyed_write {
            use super::*;

            #[test]
            fn should_parse_keyed_writes() {
                check_action("a[\"a\"] = 1 + 2", None);
                check_action("this.a[\"a\"] = 1 + 2", "a[\"a\"] = 1 + 2");
                check_action("a.a[\"a\"] = 1 + 2", None);
            }

            #[test]
            fn should_report_on_safe_keyed_writes() {
                expect_action_error("a?.[\"a\"] = 123", "cannot be used in the assignment", None);
            }

            mod malformed_keyed_writes {
                use super::*;

                #[test]
                fn should_recover_on_empty_rvalues() {
                    check_action_with_error(
                        "a[\"a\"] = ",
                        "a[\"a\"] = ",
                        "Unexpected end of expression",
                    );
                }

                #[test]
                fn should_recover_on_incomplete_rvalues() {
                    check_action_with_error(
                        "a[\"a\"] = 1 + ",
                        "a[\"a\"] = 1 + ",
                        "Unexpected end of expression",
                    );
                }

                #[test]
                fn should_recover_on_missing_keys() {
                    check_action_with_error("a[] = 1", "a[] = 1", "Key access cannot be empty");
                }

                #[test]
                fn should_recover_on_incomplete_expression_keys() {
                    check_action_with_error("a[1 + ] = 1", "a[1 + ] = 1", "Unexpected token ]");
                }

                #[test]
                fn should_recover_on_unterminated_keys() {
                    check_action_with_error("a[1 + 2 = 1", "a[1 + 2] = 1", "Missing expected ]");
                }

                #[test]
                fn should_recover_on_incomplete_and_unterminated_keys() {
                    let ast = parse_action("a[1 + = 1");
                    assert_eq!(unparse(&ast), "a[1 + ] = 1");
                    validate(&ast);

                    let errors: Vec<&str> = ast.errors.iter().map(|e| e.msg.as_str()).collect();
                    assert_eq!(errors.len(), 2);
                    assert!(errors[0].contains("Unexpected token ="), "{errors:?}");
                    assert!(errors[1].contains("Missing expected ]"), "{errors:?}");
                }

                #[test]
                fn should_error_on_writes_after_a_keyed_write() {
                    let ast = parse_action("a[1] = 1 = 2");
                    assert_eq!(unparse(&ast), "a[1] = 1");
                    validate(&ast);

                    assert_eq!(ast.errors.len(), 1);
                    assert!(ast.errors[0].msg.contains("Unexpected token '='"));
                }

                #[test]
                fn should_recover_on_parenthesized_empty_rvalues() {
                    let ast = parse_action("(a[1] = b) = c = d");
                    assert_eq!(unparse(&ast), "(a[1] = b)");
                    validate(&ast);

                    assert_eq!(ast.errors.len(), 1);
                    assert!(ast.errors[0].msg.contains("Unexpected token '='"));
                }
            }
        }

        mod conditional {
            use super::*;

            #[test]
            fn should_parse_ternary_conditional_expressions() {
                check_action("7 == 3 + 4 ? 10 : 20", None);
                check_action("false ? 10 : 20", None);
            }

            #[test]
            fn should_report_incorrect_ternary_operator_syntax() {
                expect_action_error(
                    "true?1",
                    "Conditional expression true?1 requires all 3 expressions",
                    None,
                );
            }
        }

        mod assignment {
            use super::*;

            #[test]
            fn should_support_field_assignments() {
                check_action("a = 12", None);
                check_action("a.a.a = 123", None);
                check_action("a = 123; b = 234;", None);
            }

            #[test]
            fn should_report_on_safe_field_assignments() {
                expect_action_error("a?.a = 123", "cannot be used in the assignment", None);
            }

            #[test]
            fn should_support_array_updates() {
                check_action("a[0] = 200", None);
            }

            #[test]
            fn should_report_invalid_increment_decrement_expressions() {
                for text in [
                    "-- foo++",
                    "++ foo--",
                    "a?.a++",
                    "++a?.a",
                    "a?.[0]++",
                    "++a?.[0]",
                    "5++",
                    "++5",
                    "foo()++",
                    "++foo()",
                    "---foo",
                    "+++foo",
                    "(foo++)++",
                    "++(foo++)",
                    "++foo++",
                    "--foo--",
                    "++foo--",
                    "--foo++",
                    "++ ++foo",
                    "-- --foo",
                    "++foo+++bar",
                    "(-foo)++",
                    "(foo + bar)++",
                    "++(foo + bar)",
                    "\"foo\"++",
                ] {
                    expect_action_error(text, "cannot be used in the assignment", None);
                }
            }

            #[test]
            fn should_report_unexpected_token_for_chained_postfix_operators() {
                expect_action_error("foo++ ++", "Unexpected token '++'", None);
                expect_action_error("foo-- --", "Unexpected token '--'", None);
                expect_action_error("foo+++++bar", "Unexpected token '++'", None);
                expect_action_error("foo-----bar", "Unexpected token '--'", None);
            }

            #[test]
            fn should_report_a_dangling_plus_or_minus_left_over_after_an_update_operator() {
                expect_action_error("a+++", "Unexpected end of expression", None);
                expect_action_error("a---", "Unexpected end of expression", None);
                expect_action_error("a++ +", "Unexpected end of expression", None);
                expect_action_error("a++-", "Unexpected end of expression", None);
                expect_action_error("++a+", "Unexpected end of expression", None);
                expect_action_error("a+++b+", "Unexpected end of expression", None);
                expect_action_error("foo.bar+++", "Unexpected end of expression", None);
                expect_action_error("foo[0]+++", "Unexpected end of expression", None);
            }

            #[test]
            fn should_report_a_increment_decrement_expression_with_no_target() {
                expect_action_error("++", "Unexpected end of expression", None);
                expect_action_error("--", "Unexpected end of expression", None);
                expect_action_error("+++", "Unexpected end of expression", None);
            }

            #[test]
            fn should_not_allow_member_access_or_calls_after_a_postfix_update() {
                expect_action_error("foo++.bar", "Unexpected token '.'", None);
                expect_action_error("foo++[0]", "Unexpected token '['", None);
                expect_action_error("foo++()", "Unexpected token '('", None);
                expect_action_error("foo--.bar", "Unexpected token '.'", None);
                expect_action_error("foo-- bar", "Unexpected token 'bar'", None);
            }

            #[test]
            fn should_not_allow_assigning_to_an_update_expression() {
                expect_action_error("foo++ = 1", "Unexpected token '='", None);
                expect_action_error("++foo = 1", "cannot be used in the assignment", None);
                expect_action_error("foo+++=bar", "Unexpected token '+='", None);
            }
        }

        #[test]
        fn should_error_when_using_pipes() {
            expect_action_error("x|blah", "Cannot have a pipe", None);
        }

        #[test]
        fn should_report_when_encountering_interpolation() {
            expect_action_error(
                "{{a()}}",
                "Got interpolation ({{}}) where expression was expected",
                None,
            );
        }

        #[test]
        fn should_not_report_interpolation_inside_a_string() {
            assert_eq!(parse_action("\"{{a()}}\"").errors, vec![]);
            assert_eq!(parse_action("'{{a()}}'").errors, vec![]);
            assert_eq!(parse_action("\"{{a('\\\"')}}\"").errors, vec![]);
            assert_eq!(parse_action("'{{a(\"\\'\")}}'").errors, vec![]);
        }

        mod template_literals {
            use super::*;

            #[test]
            fn should_parse_template_literals_without_interpolations() {
                check_binding("`hello world`", None);
                check_binding("`foo $`", None);
                check_binding("`foo }`", None);
                check_binding("`foo $ {}`", None);
            }

            #[test]
            fn should_parse_template_literals_with_interpolations() {
                check_binding("`hello ${name}`", None);
                check_binding("`${name} Johnson`", None);
                check_binding("`foo${bar}baz`", None);
                check_binding("`${a} - ${b} - ${c}`", None);
                check_binding("`foo ${{$: true}} baz`", None);
                check_binding("`foo ${`hello ${`${a} - b`}`} baz`", None);
                check_binding("[`hello ${name}`, `see ${name} later`]", None);
                check_binding("`hello ${name}` + 123", None);
            }

            #[test]
            fn should_parse_template_literals_with_pipes_inside_interpolations() {
                check_binding(
                    "`hello ${name | capitalize}!!!`",
                    "`hello ${(name | capitalize)}!!!`",
                );
                check_binding(
                    "`hello ${(name | capitalize)}!!!`",
                    "`hello ${((name | capitalize))}!!!`",
                );
            }

            #[test]
            fn should_parse_template_literals_in_objects_literals() {
                check_binding("{\"a\": `${name}`}", None);
                check_binding("{\"a\": `hello ${name}!`}", None);
                check_binding("{\"a\": `hello ${`hello ${`hello`}`}!`}", None);
                check_binding("{\"a\": `hello ${{\"b\": `hello`}}`}", None);
            }

            #[test]
            fn should_report_error_if_interpolation_is_empty() {
                // Even though an empty interpolation should result in an error,
                // we should retain the expression.
                check_binding("`hello ${}`", None);
                expect_binding_error(
                    "`hello ${}`",
                    "Template literal interpolation cannot be empty",
                    None,
                );
            }

            #[test]
            fn should_not_report_errors_for_valid_interpolations() {
                for text in [
                    "`${a}`",
                    "`${a + b}`",
                    "`${foo.bar}`",
                    "`${condition ? a : b}`",
                    "`${a?.b}`",
                    "`${fn(a, [b, c])}`",
                    "`${{a: 1}.a}`",
                    "`${() => a}`",
                    "`${a | pipe: b}`",
                    "`before ${a} and ${b} after`",
                    "`outer ${`inner ${a}`}`",
                    "{\"key\": `${a}`}",
                    "tag`${a}`",
                ] {
                    assert_eq!(parse_binding(text).errors, vec![], "{text}");
                }
            }

            #[test]
            fn should_report_an_error_if_an_interpolation_has_unexpected_tokens_after_the_expression(
            ) {
                expect_binding_error("`hello ${a b} world`", "Missing expected }", None);
                // Operators that are not supported in Angular expressions.
                expect_binding_error("`hello ${a & b} world`", "Missing expected }", None);
                expect_binding_error("`hello ${a, b} world`", "Missing expected }", None);
                // Interpolations that are nested inside of other constructs that expect a closing brace.
                expect_binding_error(
                    "`hello ${`nested ${a b}`} world`",
                    "Missing expected }",
                    None,
                );
                expect_binding_error("{\"a\": `hello ${b c}`}", "Missing expected }", None);
                expect_binding_error("tag`hello ${a b} world`", "Missing expected }", None);
                expect_binding_error("`hello ${a | pipe b} world`", "Missing expected }", None);
                expect_action_error("`hello ${a; b} world`", "Missing expected }", None);
            }

            #[test]
            fn should_report_an_error_if_an_interpolation_is_not_closed() {
                expect_binding_error(
                    "`hello ${a",
                    "Missing expected } at the end of the expression",
                    None,
                );
                expect_binding_error(
                    "`hello ${a ",
                    "Missing expected } at the end of the expression",
                    None,
                );
            }

            #[test]
            fn should_report_an_error_if_a_template_literal_with_an_interpolation_is_not_closed() {
                expect_binding_error("`hello ${a}", "Unterminated template literal", 1);
                expect_binding_error("`hello ${a} world", "Unterminated template literal", 1);
                expect_binding_error(
                    "`hello ${a} and ${b} world",
                    "Unterminated template literal",
                    1,
                );
            }

            #[test]
            fn should_retain_all_the_elements_and_expressions_of_a_malformed_template_literal() {
                for text in [
                    "`before ${a b} after`",
                    "`before ${a b} ${c d} after`",
                    "`before ${a & b} after`",
                    "`before ${a; b} after`",
                ] {
                    let result = validate(parse_action(text));
                    let literal = unwrap_template_literal(&result.ast);
                    assert!(!result.errors.is_empty(), "{text}");
                    assert_eq!(
                        literal.elements.len(),
                        literal.expressions.len() + 1,
                        "{text}"
                    );
                }
            }

            #[test]
            fn should_parse_tagged_template_literals_with_no_interpolations() {
                check_binding("tag`hello!`", None);
                check_binding("tags.first`hello!`", None);
                check_binding("tags[0]`hello!`", None);
                check_binding("tag()`hello!`", None);
                check_binding("(tag ?? otherTag)`hello!`", None);
                check_binding("tag!`hello!`", None);
            }

            #[test]
            fn should_parse_tagged_template_literals_with_interpolations() {
                check_binding("tag`hello ${name}!`", None);
                check_binding("tags.first`hello ${name}!`", None);
                check_binding("tags[0]`hello ${name}!`", None);
                check_binding("tag()`hello ${name}!`", None);
                check_binding("(tag ?? otherTag)`hello ${name}!`", None);
                check_binding("tag!`hello ${name}!`", None);
            }

            #[test]
            fn should_not_mistake_operator_for_tagged_literal_tag() {
                check_binding("typeof `hello!`", None);
                check_binding("typeof `hello ${name}!`", None);
            }
        }

        mod regular_expression_literals {
            use super::*;

            #[test]
            fn should_parse_a_regular_expression_literal_without_flags() {
                check_binding("/abc/", None);
                check_binding("/[a/]$/", None);
                check_binding("/a\\w+/", None);
                check_binding("/^http:\\/\\/foo\\.bar/", None);
            }

            #[test]
            fn should_parse_a_regular_expression_literal_with_flags() {
                check_binding("/abc/g", None);
                check_binding("/[a/]$/gi", None);
                check_binding("/a\\w+/gim", None);
                check_binding("/^http:\\/\\/foo\\.bar/i", None);
            }

            #[test]
            fn should_parse_a_regular_expression_that_is_a_part_of_other_expressions() {
                check_binding("/abc/.test(\"foo\")", None);
                check_binding("\"foo\".match(/(abc)/)[1].toUpperCase()", None);
                check_binding("/abc/.test(\"foo\") && something || somethingElse", None);
            }

            #[test]
            fn should_parse_a_regular_expression_literal_that_ends_with_an_escaped_slash() {
                check_binding("/^https?:\\/\\//", None);
                check_binding(
                    "url.replace(/^\\//, \"\") //comment",
                    "url.replace(/^\\//, \"\")",
                );
            }

            #[test]
            fn should_report_invalid_regular_expression_flag() {
                expect_binding_error(
                    "\"foo\".match(/abc/O)",
                    "Unsupported regular expression flag \"O\"",
                    None,
                );
            }

            #[test]
            fn should_report_duplicated_regular_expression_flags() {
                expect_binding_error(
                    "\"foo\".match(/abc/gig)",
                    "Duplicate regular expression flag \"g\"",
                    None,
                );
            }
        }
    }

    mod parse_spans {
        use super::*;

        #[test]
        fn should_record_property_read_span() {
            let ast = parse_action("foo");
            assert_contains(&unparse_with_span(&ast), "foo", "foo");
            assert_contains(&unparse_with_span(&ast), "foo", "[nameSpan] foo");
        }

        #[test]
        fn should_record_accessed_property_read_span() {
            let ast = parse_action("foo.bar");
            assert_contains(&unparse_with_span(&ast), "foo.bar", "foo.bar");
            assert_contains(&unparse_with_span(&ast), "foo.bar", "[nameSpan] bar");
        }

        #[test]
        fn should_record_safe_property_read_span() {
            let ast = parse_action("foo?.bar");
            assert_contains(&unparse_with_span(&ast), "foo?.bar", "foo?.bar");
            assert_contains(&unparse_with_span(&ast), "foo?.bar", "[nameSpan] bar");
        }

        #[test]
        fn should_record_call_span() {
            let ast = parse_action("foo()");
            assert_contains(&unparse_with_span(&ast), "foo()", "foo()");
            assert_contains(&unparse_with_span(&ast), "foo()", "[argumentSpan] ");
            assert_contains(&unparse_with_span(&ast), "foo", "[nameSpan] foo");
        }

        #[test]
        fn should_record_call_argument_span() {
            let ast = parse_action("foo(1 + 2)");
            assert_contains(
                &unparse_with_span(&ast),
                "foo(1 + 2)",
                "[argumentSpan] 1 + 2",
            );
        }

        #[test]
        fn should_record_accessed_call_span() {
            let ast = parse_action("foo.bar()");
            assert_contains(&unparse_with_span(&ast), "foo.bar()", "foo.bar()");
            assert_contains(&unparse_with_span(&ast), "foo.bar", "[nameSpan] bar");
        }

        #[test]
        fn should_record_property_write_span() {
            let ast = parse_action("a = b");
            assert_contains(&unparse_with_span(&ast), "a = b", "a = b");
            assert_contains(&unparse_with_span(&ast), "a", "[nameSpan] a");
        }

        #[test]
        fn should_record_accessed_property_write_span() {
            let ast = parse_action("a.b = c");
            assert_contains(&unparse_with_span(&ast), "a.b = c", "a.b = c");
            assert_contains(&unparse_with_span(&ast), "a.b", "[nameSpan] b");
        }

        #[test]
        fn should_record_spans_for_untagged_template_literals_with_no_interpolations() {
            let ast = parse_action("`hello world`");
            let unparsed = unparse_with_span(&ast);
            assert_eq!(
                unparsed,
                pairs(&[
                    ("`hello world`", "`hello world`"),
                    ("hello world", "`hello world`"),
                ])
            );
        }

        #[test]
        fn should_record_spans_for_untagged_template_literals_with_interpolations() {
            let ast = parse_action("`before ${one} - ${two} - ${three} after`");
            let unparsed = unparse_with_span(&ast);
            assert_eq!(
                unparsed,
                pairs(&[
                    (
                        "`before ${one} - ${two} - ${three} after`",
                        "`before ${one} - ${two} - ${three} after`",
                    ),
                    ("before ", "`before "),
                    ("one", "one"),
                    ("one", "[nameSpan] one"),
                    ("", ""), // Implicit receiver
                    (" - ", " - "),
                    ("two", "two"),
                    ("two", "[nameSpan] two"),
                    ("", ""), // Implicit receiver
                    (" - ", " - "),
                    ("three", "three"),
                    ("three", "[nameSpan] three"),
                    ("", ""), // Implicit receiver
                    (" after", " after`"),
                ])
            );
        }

        #[test]
        fn should_record_spans_for_tagged_template_literal_with_no_interpolations() {
            let ast = parse_action("tag`text`");
            let unparsed = unparse_with_span(&ast);
            assert_eq!(
                unparsed,
                pairs(&[
                    ("tag`text`", "tag`text`"),
                    ("tag", "tag"),
                    ("tag", "[nameSpan] tag"),
                    ("", ""), // Implicit receiver
                    ("`text`", "`text`"),
                    ("text", "`text`"),
                ])
            );
        }

        #[test]
        fn should_record_spans_for_tagged_template_literal_with_interpolations() {
            let ast = parse_action("tag`before ${one} - ${two} - ${three} after`");
            let unparsed = unparse_with_span(&ast);
            assert_eq!(
                unparsed,
                pairs(&[
                    (
                        "tag`before ${one} - ${two} - ${three} after`",
                        "tag`before ${one} - ${two} - ${three} after`",
                    ),
                    ("tag", "tag"),
                    ("tag", "[nameSpan] tag"),
                    ("", ""), // Implicit receiver
                    (
                        "`before ${one} - ${two} - ${three} after`",
                        "`before ${one} - ${two} - ${three} after`",
                    ),
                    ("before ", "`before "),
                    ("one", "one"),
                    ("one", "[nameSpan] one"),
                    ("", ""), // Implicit receiver
                    (" - ", " - "),
                    ("two", "two"),
                    ("two", "[nameSpan] two"),
                    ("", ""), // Implicit receiver
                    (" - ", " - "),
                    ("three", "three"),
                    ("three", "[nameSpan] three"),
                    ("", ""), // Implicit receiver
                    (" after", " after`"),
                ])
            );
        }

        #[test]
        fn should_record_spans_for_binary_assignment_operations() {
            assert_eq!(
                unparse_with_span(&parse_action("a.b ??= c")),
                pairs(&[
                    ("a.b ??= c", "a.b ??= c"),
                    ("a.b", "a.b"),
                    ("a.b", "[nameSpan] b"),
                    ("a", "a"),
                    ("a", "[nameSpan] a"),
                    ("", ""),
                    ("c", "c"),
                    ("c", "[nameSpan] c"),
                    ("", " "),
                ])
            );
            assert_eq!(
                unparse_with_span(&parse_action("a[b] ||= c")),
                pairs(&[
                    ("a[b] ||= c", "a[b] ||= c"),
                    ("a[b]", "a[b]"),
                    ("a", "a"),
                    ("a", "[nameSpan] a"),
                    ("", ""),
                    ("b", "b"),
                    ("b", "[nameSpan] b"),
                    ("", ""),
                    ("c", "c"),
                    ("c", "[nameSpan] c"),
                    ("", " "),
                ])
            );
        }

        #[test]
        fn should_include_parenthesis_in_spans() {
            // When a LHS expression is parenthesized, the parenthesis on the left used to be
            // excluded from the span. This test verifies that the parenthesis are properly included
            // in the span for both LHS and RHS expressions.
            // https://github.com/angular/angular/issues/40721
            fn expect_span(input: &str) {
                let unparsed = unparse_with_span(&parse_binding(input));
                assert!(
                    unparsed.iter().any(|(_, source)| source == input),
                    "expected {unparsed:?} to contain [any String, {input:?}]"
                );
            }

            expect_span("(foo) && (bar)");
            expect_span("(foo) || (bar)");
            expect_span("(foo) == (bar)");
            expect_span("(foo) === (bar)");
            expect_span("(foo) != (bar)");
            expect_span("(foo) !== (bar)");
            expect_span("(foo) > (bar)");
            expect_span("(foo) >= (bar)");
            expect_span("(foo) < (bar)");
            expect_span("(foo) <= (bar)");
            expect_span("(foo) + (bar)");
            expect_span("(foo) - (bar)");
            expect_span("(foo) * (bar)");
            expect_span("(foo) / (bar)");
            expect_span("(foo) % (bar)");
            expect_span("(foo) | pipe");
            expect_span("(foo)()");
            expect_span("(foo).bar");
            expect_span("(foo)?.bar");
            expect_span("(foo).bar = (baz)");
            expect_span("(foo | pipe) == false");
            expect_span("(((foo) && bar) || baz) === true");
        }

        #[test]
        fn should_produce_correct_span_for_typeof_expression() {
            let ast = parse_action("foo = typeof bar");

            assert_eq!(
                unparse_with_span(&ast),
                pairs(&[
                    ("foo = typeof bar", "foo = typeof bar"),
                    ("foo", "foo"),
                    ("foo", "[nameSpan] foo"),
                    ("", ""),
                    ("typeof bar", "typeof bar"),
                    ("bar", "bar"),
                    ("bar", "[nameSpan] bar"),
                    ("", " "),
                ])
            );
        }

        #[test]
        fn should_produce_correct_span_for_void_expression() {
            let ast = parse_action("foo = void bar");

            assert_eq!(
                unparse_with_span(&ast),
                pairs(&[
                    ("foo = void bar", "foo = void bar"),
                    ("foo", "foo"),
                    ("foo", "[nameSpan] foo"),
                    ("", ""),
                    ("void bar", "void bar"),
                    ("bar", "bar"),
                    ("bar", "[nameSpan] bar"),
                    ("", " "),
                ])
            );
        }

        #[test]
        fn should_record_span_for_a_regex_without_flags() {
            let ast = parse_binding("/^http:\\/\\/foo\\.bar/");
            assert_contains(
                &unparse_with_span(&ast),
                "/^http:\\/\\/foo\\.bar/",
                "/^http:\\/\\/foo\\.bar/",
            );
        }

        #[test]
        fn should_record_span_for_a_regex_with_flags() {
            let ast = parse_binding("/^http:\\/\\/foo\\.bar/gim");
            assert_contains(
                &unparse_with_span(&ast),
                "/^http:\\/\\/foo\\.bar/gim",
                "/^http:\\/\\/foo\\.bar/gim",
            );
        }

        #[test]
        fn should_record_span_for_literal_map_keys() {
            let ast =
                parse_binding("{one: 1, two: \"the number two\", three, \"four\": 4, ...five}");
            let literal = unwrap_literal_map(&ast.ast);
            let source = ast.source.as_deref().unwrap();
            let get_source = |span: ParseSpan| js_substring(source, span.start, span.end);
            let key_span = |key: &LiteralMapKey| match key {
                LiteralMapKey::Property(key) => key.span,
                LiteralMapKey::Spread(key) => key.span,
            };

            assert_eq!(get_source(key_span(&literal.keys[0])), "one");
            assert_eq!(get_source(key_span(&literal.keys[1])), "two");
            assert_eq!(get_source(key_span(&literal.keys[2])), "three");
            assert_eq!(get_source(key_span(&literal.keys[3])), "\"four\"");
            assert_eq!(get_source(key_span(&literal.keys[4])), "...");
        }

        #[test]
        fn should_record_span_for_spread_elements() {
            assert_eq!(
                unparse_with_span(&parse_binding("[...foo]")),
                pairs(&[
                    ("[...foo]", "[...foo]"),
                    ("...foo", "...foo"),
                    ("foo", "foo"),
                    ("foo", "[nameSpan] foo"),
                    ("", ""),
                ])
            );
        }

        #[test]
        fn should_record_span_for_rest_arguments_in_functions() {
            assert_eq!(
                unparse_with_span(&parse_binding("fn(1, ...foo)")),
                pairs(&[
                    ("fn(1, ...foo)", "fn(1, ...foo)"),
                    ("fn(1, ...foo)", "[argumentSpan] 1, ...foo"),
                    ("fn", "fn"),
                    ("fn", "[nameSpan] fn"),
                    ("", ""),
                    ("1", "1"),
                    ("...foo", "...foo"),
                    ("foo", "foo"),
                    ("foo", "[nameSpan] foo"),
                    ("", ""),
                ])
            );
        }
    }

    mod general_error_handling {
        use super::*;

        #[test]
        fn should_report_an_unexpected_token() {
            expect_action_error("[1,2] trac", "Unexpected token 'trac'", None);
        }

        #[test]
        fn should_report_reasonable_error_for_unconsumed_tokens() {
            expect_action_error(")", "Unexpected token ) at column 1 in [)]", None);
        }

        #[test]
        fn should_report_a_missing_expected_token() {
            expect_action_error(
                "a(b",
                "Missing expected ) at the end of the expression [a(b]",
                None,
            );
        }

        #[test]
        fn should_report_a_single_error_for_an_as_expression_inside_a_parenthesized_expression() {
            expect_action_error(
                "foo(($event.target as HTMLElement).value)",
                "Missing closing parentheses at column 20",
                1,
            );
            expect_action_error(
                "foo(((($event.target as HTMLElement))).value)",
                "Missing closing parentheses at column 22",
                1,
            );
        }
    }

    mod parse_binding {
        use super::*;

        mod pipes {
            use super::*;

            #[test]
            fn should_parse_pipes() {
                check_binding("a(b | c)", "a((b | c))");
                check_binding("a.b(c.d(e) | f)", "a.b((c.d(e) | f))");
                check_binding("[1, 2, 3] | a", "([1, 2, 3] | a)");
                check_binding("{a: 1, \"b\": 2} | c", "({a: 1, \"b\": 2} | c)");
                check_binding("a[b] | c", "(a[b] | c)");
                check_binding("a?.b | c", "(a?.b | c)");
                check_binding("true | a", "(true | a)");
                check_binding("a | b:c | d", "((a | b:c) | d)");
                check_binding("a | b:(c | d)", "(a | b:((c | d)))");
            }

            mod should_parse_incomplete_pipes {
                use super::*;

                /// Upstream runs `checkBinding(input, output)` and
                /// `expectBindingError(input, err)` for each `[name, input, output, err]`.
                fn check_case(input: &str, output: &str, err: &str) {
                    check_binding(input, output);
                    expect_binding_error(input, err, None);
                }

                #[test]
                fn should_parse_missing_pipe_names_end() {
                    check_case(
                        "a | b | ",
                        "((a | b) | )",
                        "Unexpected end of input, expected identifier or keyword",
                    );
                }

                #[test]
                fn should_parse_missing_pipe_names_middle() {
                    check_case(
                        "a | | b",
                        "((a | ) | b)",
                        "Unexpected token |, expected identifier or keyword",
                    );
                }

                #[test]
                fn should_parse_missing_pipe_names_start() {
                    check_case(" | a | b", "(( | a) | b)", "Unexpected token |");
                }

                #[test]
                fn should_parse_missing_pipe_args_end() {
                    check_case(
                        "a | b | c: ",
                        "((a | b) | c:)",
                        "Unexpected end of expression",
                    );
                }

                #[test]
                fn should_parse_missing_pipe_args_middle() {
                    check_case("a | b: | c", "((a | b:) | c)", "Unexpected token |");
                }

                #[test]
                fn should_parse_incomplete_pipe_args() {
                    check_case(
                        "a | b: (a | ) + | c",
                        "((a | b:((a | )) + ) | c)",
                        "Unexpected token |",
                    );
                }

                #[test]
                fn should_parse_an_incomplete_pipe_with_a_source_span_that_includes_trailing_whitespace(
                ) {
                    let binding_text = "foo | ";
                    let ast = parse_binding(binding_text);
                    let binding = unwrap_pipe(&ast.ast);

                    // The sourceSpan should include all characters of the input.
                    assert_eq!(raw_span(binding.source_span), [0, binding_text.len()]);
                    // The nameSpan should be positioned at the end of the input.
                    assert_eq!(
                        raw_span(binding.name_span),
                        [binding_text.len(), binding_text.len()]
                    );
                }

                #[test]
                fn should_parse_pipes_with_the_correct_type_when_supports_direct_pipe_references_is_enabled(
                ) {
                    assert_eq!(
                        unwrap_pipe(&parse_binding_with("0 | Foo", true).ast).pipe_type,
                        BindingPipeType::ReferencedDirectly
                    );
                    assert_eq!(
                        unwrap_pipe(&parse_binding_with("0 | foo", true).ast).pipe_type,
                        BindingPipeType::ReferencedByName
                    );
                }

                #[test]
                fn should_parse_pipes_with_the_correct_type_when_supports_direct_pipe_references_is_disabled(
                ) {
                    assert_eq!(
                        unwrap_pipe(&parse_binding_with("0 | Foo", false).ast).pipe_type,
                        BindingPipeType::ReferencedByName
                    );
                    assert_eq!(
                        unwrap_pipe(&parse_binding_with("0 | foo", false).ast).pipe_type,
                        BindingPipeType::ReferencedByName
                    );
                }
            }

            #[test]
            fn should_only_allow_identifier_or_keyword_as_formatter_names() {
                expect_binding_error("\"Foo\"|(", "identifier or keyword", None);
                expect_binding_error("\"Foo\"|1234", "identifier or keyword", None);
                expect_binding_error("\"Foo\"|\"uppercase\"", "identifier or keyword", None);
                expect_binding_error(
                    "\"Foo\"|#privateIdentifier\"",
                    "identifier or keyword",
                    None,
                );
            }

            #[test]
            fn should_not_crash_when_prefix_part_is_not_tokenizable() {
                check_binding("\"a:b\"", "\"a:b\"");
            }
        }

        #[test]
        fn should_store_the_source_in_the_result() {
            assert_eq!(
                parse_binding("someExpr").source.as_deref(),
                Some("someExpr")
            );
        }

        #[test]
        fn should_report_chain_expressions() {
            expect_error(&parse_binding("1;2"), "contain chained expression", None);
        }

        #[test]
        fn should_report_assignment() {
            expect_error(&parse_binding("a=2"), "contain assignments", None);
        }

        #[test]
        fn should_report_update_operators_in_bindings() {
            expect_error(&parse_binding("a++"), "contain assignments", None);
            expect_error(&parse_binding("a--"), "contain assignments", None);
            expect_error(&parse_binding("++a"), "contain assignments", None);
            expect_error(&parse_binding("--a"), "contain assignments", None);
        }

        #[test]
        fn should_report_when_encountering_interpolation() {
            expect_binding_error(
                "{{a.b}}",
                "Got interpolation ({{}}) where expression was expected",
                None,
            );
        }

        #[test]
        fn should_not_report_interpolation_inside_a_string() {
            assert_eq!(parse_binding("\"{{exp}}\"").errors, vec![]);
            assert_eq!(parse_binding("'{{exp}}'").errors, vec![]);
            assert_eq!(parse_binding("'{{\\\"}}'").errors, vec![]);
            assert_eq!(parse_binding("'{{\\'}}'").errors, vec![]);
        }

        #[test]
        fn should_parse_conditional_expression() {
            check_binding("a < b ? a : b", None);
        }

        #[test]
        fn should_ignore_comments_in_bindings() {
            check_binding("a //comment", "a");
        }

        #[test]
        fn should_retain_comment_slashes_in_string_literals() {
            check_binding("\"http://www.google.com\"", "\"http://www.google.com\"");
        }

        #[test]
        fn should_expose_object_shorthand_information_in_ast() {
            let parser = Parser::new(Lexer::new());
            let ast = parser.parse_binding("{bla}", &get_fake_span(), 0);
            let map = unwrap_literal_map(&ast.ast);
            assert_eq!(map.keys.len(), 1);
            let LiteralMapKey::Property(key) = &map.keys[0] else {
                panic!("expected LiteralMapPropertyKey, got {:?}", map.keys[0]);
            };
            assert!(key.is_shorthand_initialized);
        }

        mod arrow_functions {
            use super::*;

            #[test]
            fn should_parse_a_single_parameter_arrow_function() {
                check_binding("a => a", None);
            }

            #[test]
            fn should_parse_a_single_parameter_arrow_function_with_parentheses() {
                check_binding("(a) => a", "a => a");
            }

            #[test]
            fn should_parse_an_arrow_function_with_not_parameters() {
                check_binding("() => 1", None);
            }

            #[test]
            fn should_parse_an_arrow_function_with_multiple_parameters() {
                check_binding("(a, b, c, d, e) => a / b + c * d", None);
            }

            #[test]
            fn should_parse_an_immediately_invoked_arrow_function() {
                check_binding("((a, b) => a + b)(1, 2)", None);
            }

            #[test]
            fn should_parse_an_arrow_function_that_returns_other_arrow_functions() {
                check_binding("(a, b) => c => (d, e) => () => a + b + c + d + e", None);
            }

            #[test]
            fn should_parse_an_arrow_function_that_returns_an_object_literal() {
                check_binding("() => ({a: 1, b: 2})", None);
            }

            #[test]
            fn should_parse_an_arrow_function_containing_an_assignment() {
                check_binding("(a, b) => c = a + b", None);
            }

            #[test]
            fn should_parse_an_arrow_function_containing_update_operators() {
                check_binding("a => a++", None);
                check_binding("a => a--", None);
                check_binding("a => ++a", None);
                check_binding("a => --a", None);
                check_binding("(a) => a++", "a => a++");
            }

            #[test]
            fn should_be_able_to_pass_an_arrow_function_through_a_pipe() {
                check_binding("(a, b) => a + b | pipe", "((a, b) => a + b | pipe)");
            }

            #[test]
            fn should_parse_an_arrow_function_that_returns_an_array() {
                check_binding("(a, b) => [a, b, foo]", None);
            }

            mod arrow_function_spans {
                use super::*;

                #[test]
                fn should_produce_spans_for_the_entire_arrow_function() {
                    assert_eq!(
                        unparse_with_span(&parse_binding("a => a")),
                        pairs(&[
                            ("a => a", "a => a"),
                            ("a", "a"),
                            ("a", "[nameSpan] a"),
                            ("", " "),
                        ])
                    );
                    assert_eq!(
                        unparse_with_span(&parse_binding("(a, b, c) => a + b + c")),
                        pairs(&[
                            ("(a, b, c) => a + b + c", "(a, b, c) => a + b + c"),
                            ("a + b + c", "a + b + c"),
                            ("a + b", "a + b"),
                            ("a", "a"),
                            ("a", "[nameSpan] a"),
                            ("", " "),
                            ("b", "b"),
                            ("b", "[nameSpan] b"),
                            ("", " "),
                            ("c", "c"),
                            ("c", "[nameSpan] c"),
                            ("", " "),
                        ])
                    );
                }

                #[test]
                fn should_produce_spans_for_the_arrow_function_parameters() {
                    let ast = parse_binding("(foo, bar, baz) => foo + bar + baz");
                    let AST::ArrowFunction(arrow_fn) = &ast.ast else {
                        panic!("expected ArrowFunction, got {:?}", ast.ast);
                    };
                    let source = ast.source.as_deref().unwrap();
                    let get_source = |span: ParseSpan| js_substring(source, span.start, span.end);

                    assert_eq!(get_source(arrow_fn.parameters[0].span), "foo");
                    assert_eq!(get_source(arrow_fn.parameters[1].span), "bar");
                    assert_eq!(get_source(arrow_fn.parameters[2].span), "baz");
                }

                #[test]
                fn should_produce_spans_for_the_arrow_function_parameters_inside_an_interpolation()
                {
                    let ast = parse_interpolation("{{(foo, bar) => foo + bar}}").unwrap();
                    let AST::Interpolation(interpolation) = &ast.ast else {
                        panic!("expected Interpolation, got {:?}", ast.ast);
                    };
                    let AST::ArrowFunction(arrow_fn) = &interpolation.expressions[0] else {
                        panic!(
                            "expected ArrowFunction, got {:?}",
                            interpolation.expressions[0]
                        );
                    };
                    let source = ast.source.as_deref().unwrap();
                    let get_source = |start: usize, end: usize| js_substring(source, start, end);

                    let [foo, bar] = &arrow_fn.parameters[..] else {
                        panic!("expected two parameters");
                    };
                    assert_eq!(get_source(foo.span.start, foo.span.end), "foo");
                    assert_eq!(
                        get_source(foo.source_span.start, foo.source_span.end),
                        "foo"
                    );
                    assert_eq!(get_source(bar.span.start, bar.span.end), "bar");
                    assert_eq!(
                        get_source(bar.source_span.start, bar.source_span.end),
                        "bar"
                    );
                }

                #[test]
                fn should_produce_spans_for_an_unparenthesized_parameter_inside_an_interpolation() {
                    let template = "{{foo => foo}}";
                    let ast = create_parser(false)
                        .parse_interpolation::<NoInterpolatedTokens>(
                            template,
                            &get_fake_span(),
                            100,
                            None,
                        )
                        .unwrap();
                    let AST::Interpolation(interpolation) = &ast.ast else {
                        panic!("expected Interpolation, got {:?}", ast.ast);
                    };
                    let AST::ArrowFunction(arrow_fn) = &interpolation.expressions[0] else {
                        panic!(
                            "expected ArrowFunction, got {:?}",
                            interpolation.expressions[0]
                        );
                    };

                    assert_eq!(ast.errors, vec![]);
                    assert_eq!(arrow_fn.parameters[0].span, ParseSpan { start: 2, end: 5 });
                    assert_eq!(
                        arrow_fn.parameters[0].source_span,
                        AbsoluteSourceSpan {
                            start: 102,
                            end: 105
                        }
                    );
                }
            }

            mod arrow_function_validations {
                use super::*;

                #[test]
                fn should_not_allow_pipe_to_be_used_inside_an_arrow_function() {
                    expect_binding_error(
                        "(a, b) => (a + b | pipe)",
                        "Cannot have a pipe in an action expression",
                        None,
                    );
                }

                #[test]
                fn should_report_an_error_for_an_arrow_function_with_a_body() {
                    expect_binding_error(
                        "() => {}",
                        "Multi-line arrow functions are not supported",
                        None,
                    );
                }

                #[test]
                fn should_report_missing_comma_between_arrow_function_parameters() {
                    expect_binding_error("(a b) => a + b", "Missing expected ,", None);
                }

                #[test]
                fn should_report_arrow_function_parameter_starting_with_a_comma() {
                    expect_binding_error("(, a) => a", "Unexpected token ,", None);
                }

                #[test]
                fn should_report_arrow_function_parameter_with_a_trailing_comma() {
                    expect_binding_error("(a, ) => a", "Unexpected token )", None);
                }

                #[test]
                fn should_report_an_arrow_function_without_a_closing_paren() {
                    expect_binding_error(
                        "(a => a + 1",
                        "Missing closing parentheses at the end of the expression",
                        None,
                    );
                }

                #[test]
                fn should_report_an_arrow_function_without_an_opening_paren() {
                    expect_binding_error("a) => a + 1", "Unexpected token ')'", None);
                }

                #[test]
                fn should_report_an_error_inside_the_arrow_function_expression() {
                    expect_binding_error(
                        "(a) => a. + 1",
                        "Unexpected token +, expected identifier or keyword",
                        None,
                    );
                }

                #[test]
                fn should_report_an_error_for_chained_expression_in_arrow_function() {
                    expect_binding_error(
                        "() => foo(); bar()",
                        "Binding expression cannot contain chained expression",
                        None,
                    );
                    expect_binding_error(
                        "() => (foo; bar)",
                        "Binding expression cannot contain chained expression",
                        None,
                    );
                }
            }
        }
    }

    mod parse_template_bindings {
        use super::*;

        type Humanized = (String, Option<String>, bool);

        fn humanize(bindings: &[TemplateBinding]) -> Vec<Humanized> {
            bindings
                .iter()
                .map(|binding| {
                    let key = binding.key().source.clone();
                    let (value, key_is_var) = match binding {
                        TemplateBinding::Variable(b) => {
                            (b.value.as_ref().map(|v| v.source.clone()), true)
                        }
                        TemplateBinding::Expression(b) => {
                            (b.value.as_ref().and_then(|v| v.source.clone()), false)
                        }
                    };
                    (key, value, key_is_var)
                })
                .collect()
        }

        fn h(list: &[(&str, Option<&str>, bool)]) -> Vec<Humanized> {
            list.iter()
                .map(|(k, v, b)| (k.to_string(), v.map(str::to_string), *b))
                .collect()
        }

        type HumanizedSpans = (String, String, Option<String>);

        fn humanize_spans(bindings: &[TemplateBinding], attr: &str) -> Vec<HumanizedSpans> {
            bindings
                .iter()
                .map(|binding| {
                    let source_span = binding.source_span();
                    let key = binding.key();
                    let source_str = js_substring(attr, source_span.start, source_span.end);
                    let key_str = js_substring(attr, key.span.start, key.span.end);
                    let value_span = match binding {
                        TemplateBinding::Variable(b) => b.value.as_ref().map(|v| v.span),
                        TemplateBinding::Expression(b) => {
                            b.value.as_ref().map(|v| v.ast.source_span())
                        }
                    };
                    let value_str = value_span.map(|span| js_substring(attr, span.start, span.end));
                    (source_str, key_str, value_str)
                })
                .collect()
        }

        fn hs(list: &[(&str, &str, Option<&str>)]) -> Vec<HumanizedSpans> {
            list.iter()
                .map(|(s, k, v)| (s.to_string(), k.to_string(), v.map(str::to_string)))
                .collect()
        }

        #[test]
        fn should_parse_key_and_value() {
            #[allow(clippy::type_complexity)]
            let cases: [(&str, &str, Option<&str>, bool, &str, &str, Option<&str>); 4] = [
                // expression, key, value, VariableBinding, source span, key span, value span
                ("*a=\"\"", "a", None, false, "a=\"", "a", None),
                ("*a=\"b\"", "a", Some("b"), false, "a=\"b", "a", Some("b")),
                (
                    "*a-b=\"c\"",
                    "a-b",
                    Some("c"),
                    false,
                    "a-b=\"c",
                    "a-b",
                    Some("c"),
                ),
                (
                    "*a=\"1+1\"",
                    "a",
                    Some("1+1"),
                    false,
                    "a=\"1+1",
                    "a",
                    Some("1+1"),
                ),
            ];
            for (attr, key, value, key_is_var, source_span, key_span, value_span) in cases {
                let bindings = parse_template_bindings(attr);
                assert_eq!(humanize(&bindings), h(&[(key, value, key_is_var)]));
                assert_eq!(
                    humanize_spans(&bindings, attr),
                    hs(&[(source_span, key_span, value_span)])
                );
            }
        }

        #[test]
        fn should_variable_declared_via_let() {
            let bindings = parse_template_bindings("*a=\"let b\"");
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // key, value, VariableBinding
                    ("a", None, false),
                    ("b", None, true),
                ])
            );
        }

        #[test]
        fn should_allow_multiple_pairs() {
            let bindings = parse_template_bindings("*a=\"1 b 2\"");
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // key, value, VariableBinding
                    ("a", Some("1"), false),
                    ("aB", Some("2"), false),
                ])
            );
        }

        #[test]
        fn should_allow_space_and_colon_as_separators() {
            let bindings = parse_template_bindings("*a=\"1,b 2\"");
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // key, value, VariableBinding
                    ("a", Some("1"), false),
                    ("aB", Some("2"), false),
                ])
            );
        }

        #[test]
        fn should_store_the_template_url() {
            let bindings = parse_template_bindings_in("*a=\"1,b 2\"", "/foo/bar.html");
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // key, value, VariableBinding
                    ("a", Some("1"), false),
                    ("aB", Some("2"), false),
                ])
            );
            let TemplateBinding::Expression(ExpressionBinding {
                value: Some(value), ..
            }) = &bindings[0]
            else {
                panic!(
                    "expected an ExpressionBinding with a value, got {:?}",
                    bindings[0]
                );
            };
            assert_eq!(value.location, "/foo/bar.html@0:0");
        }

        #[test]
        fn should_support_common_usage_of_ng_if() {
            let bindings =
                parse_template_bindings("*ngIf=\"cond | pipe as foo, let x; ngIf as y\"");
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // [ key, value, VariableBinding ]
                    ("ngIf", Some("cond | pipe"), false),
                    ("foo", Some("ngIf"), true),
                    ("x", None, true),
                    ("y", Some("ngIf"), true),
                ])
            );
        }

        #[test]
        fn should_support_common_usage_of_ng_for() {
            let mut bindings = parse_template_bindings("*ngFor=\"let person of people\"");
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // [ key, value, VariableBinding ]
                    ("ngFor", None, false),
                    ("person", None, true),
                    ("ngForOf", Some("people"), false),
                ])
            );

            bindings = parse_template_bindings(
                "*ngFor=\"let item; of items | slice:0:1 as collection, trackBy: func; index as i\"",
            );
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // [ key, value, VariableBinding ]
                    ("ngFor", None, false),
                    ("item", None, true),
                    ("ngForOf", Some("items | slice:0:1"), false),
                    ("collection", Some("ngForOf"), true),
                    ("ngForTrackBy", Some("func"), false),
                    ("i", Some("index"), true),
                ])
            );

            bindings = parse_template_bindings(
                "*ngFor=\"let item, of: [1,2,3] | pipe as items; let i=index, count as len\"",
            );
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // [ key, value, VariableBinding ]
                    ("ngFor", None, false),
                    ("item", None, true),
                    ("ngForOf", Some("[1,2,3] | pipe"), false),
                    ("items", Some("ngForOf"), true),
                    ("i", Some("index"), true),
                    ("len", Some("count"), true),
                ])
            );
        }

        #[test]
        fn should_parse_pipes() {
            let bindings = parse_template_bindings("*key=\"value|pipe \"");
            assert_eq!(
                humanize(&bindings),
                h(&[
                    // [ key, value, VariableBinding ]
                    ("key", Some("value|pipe"), false),
                ])
            );
            let TemplateBinding::Expression(ExpressionBinding {
                value: Some(value), ..
            }) = &bindings[0]
            else {
                panic!("expected an ASTWithSource value, got {:?}", bindings[0]);
            };
            assert!(
                matches!(value.ast, AST::BindingPipe(_)),
                "expected BindingPipe, got {:?}",
                value.ast
            );
        }

        mod let_binding {
            use super::*;

            #[test]
            fn should_support_single_declaration() {
                let bindings = parse_template_bindings("*key=\"let i\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("key", None, false),
                        ("i", None, true),
                    ])
                );
            }

            #[test]
            fn should_support_multiple_declarations() {
                let bindings = parse_template_bindings("*key=\"let a; let b\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("key", None, false),
                        ("a", None, true),
                        ("b", None, true),
                    ])
                );
            }

            #[test]
            fn should_support_empty_string_assignment() {
                let bindings = parse_template_bindings("*key=\"let a=''; let b='';\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("key", None, false),
                        ("a", Some(""), true),
                        ("b", Some(""), true),
                    ])
                );
            }

            #[test]
            fn should_support_key_and_value_names_with_dash() {
                let bindings = parse_template_bindings("*key=\"let i-a = j-a,\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("key", None, false),
                        ("i-a", Some("j-a"), true),
                    ])
                );
            }

            #[test]
            fn should_support_declarations_with_or_without_value_assignment() {
                let bindings = parse_template_bindings("*key=\"let item; let i = k\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("key", None, false),
                        ("item", None, true),
                        ("i", Some("k"), true),
                    ])
                );
            }

            #[test]
            fn should_support_declaration_before_an_expression() {
                let bindings =
                    parse_template_bindings("*directive=\"let item in expr; let a = b\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("directive", None, false),
                        ("item", None, true),
                        ("directiveIn", Some("expr"), false),
                        ("a", Some("b"), true),
                    ])
                );
            }
        }

        mod as_binding {
            use super::*;

            #[test]
            fn should_support_single_declaration() {
                let bindings = parse_template_bindings("*ngIf=\"exp as local\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("ngIf", Some("exp"), false),
                        ("local", Some("ngIf"), true),
                    ])
                );
            }

            #[test]
            fn should_support_declaration_after_an_expression() {
                let bindings =
                    parse_template_bindings("*ngFor=\"let item of items as iter; index as i\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("ngFor", None, false),
                        ("item", None, true),
                        ("ngForOf", Some("items"), false),
                        ("iter", Some("ngForOf"), true),
                        ("i", Some("index"), true),
                    ])
                );
            }

            #[test]
            fn should_support_key_and_value_names_with_dash() {
                let bindings = parse_template_bindings("*key=\"foo, k-b as l-b;\"");
                assert_eq!(
                    humanize(&bindings),
                    h(&[
                        // [ key, value, VariableBinding ]
                        ("key", Some("foo"), false),
                        ("l-b", Some("k-b"), true),
                    ])
                );
            }
        }

        mod source_key_value_spans {
            use super::*;

            #[test]
            fn should_map_empty_expression() {
                let attr = "*ngIf=\"\"";
                let bindings = parse_template_bindings(attr);
                assert_eq!(
                    humanize_spans(&bindings, attr),
                    hs(&[
                        // source span, key span, value span
                        ("ngIf=\"", "ngIf", None),
                    ])
                );
            }

            #[test]
            fn should_map_variable_declaration_via_let() {
                let attr = "*key=\"let i\"";
                let bindings = parse_template_bindings(attr);
                assert_eq!(
                    humanize_spans(&bindings, attr),
                    hs(&[
                        // source span, key span, value span
                        ("key=\"", "key", None), // source span stretches till next binding
                        ("let i", "i", None),
                    ])
                );
            }

            #[test]
            fn shoud_map_multiple_variable_declarations_via_let() {
                let attr = "*key=\"let item; let i=index; let e=even;\"";
                let bindings = parse_template_bindings(attr);
                assert_eq!(
                    humanize_spans(&bindings, attr),
                    hs(&[
                        // source span, key span, value span
                        ("key=\"", "key", None),
                        ("let item; ", "item", None),
                        ("let i=index; ", "i", Some("index")),
                        ("let e=even;", "e", Some("even")),
                    ])
                );
            }

            #[test]
            fn shoud_map_expression_with_pipe() {
                let attr = "*ngIf=\"cond | pipe as foo, let x; ngIf as y\"";
                let bindings = parse_template_bindings(attr);
                assert_eq!(
                    humanize_spans(&bindings, attr),
                    hs(&[
                        // source span, key span, value span
                        ("ngIf=\"cond | pipe ", "ngIf", Some("cond | pipe")),
                        ("ngIf=\"cond | pipe as foo, ", "foo", Some("ngIf")),
                        ("let x; ", "x", None),
                        ("ngIf as y", "y", Some("ngIf")),
                    ])
                );
            }

            #[test]
            fn should_report_unexpected_token_when_encountering_interpolation() {
                let attr = "*ngIf=\"name && {{name}}\"";

                expect_parse_template_bindings_error(
                    attr,
                    "Parser Error: Unexpected token {, expected identifier, keyword, or string at column 10 in [name && {{name}}] in foo.html@0:0",
                );
            }

            #[test]
            fn should_map_variable_declaration_via_as() {
                let attr =
                    "*ngFor=\"let item; of items | slice:0:1 as collection, trackBy: func; index as i\"";
                let bindings = parse_template_bindings(attr);
                assert_eq!(
                    humanize_spans(&bindings, attr),
                    hs(&[
                        // source span, key span, value span
                        ("ngFor=\"", "ngFor", None),
                        ("let item; ", "item", None),
                        ("of items | slice:0:1 ", "of", Some("items | slice:0:1")),
                        (
                            "of items | slice:0:1 as collection, ",
                            "collection",
                            Some("of")
                        ),
                        ("trackBy: func; ", "trackBy", Some("func")),
                        ("index as i", "i", Some("index")),
                    ])
                );
            }

            #[test]
            fn should_map_literal_array() {
                let attr =
                    "*ngFor=\"let item, of: [1,2,3] | pipe as items; let i=index, count as len, \"";
                let bindings = parse_template_bindings(attr);
                assert_eq!(
                    humanize_spans(&bindings, attr),
                    hs(&[
                        // source span, key span, value span
                        ("ngFor=\"", "ngFor", None),
                        ("let item, ", "item", None),
                        ("of: [1,2,3] | pipe ", "of", Some("[1,2,3] | pipe")),
                        ("of: [1,2,3] | pipe as items; ", "items", Some("of")),
                        ("let i=index, ", "i", Some("index")),
                        ("count as len,", "len", Some("count")),
                    ])
                );
            }
        }
    }

    mod parse_interpolation {
        use super::*;

        #[test]
        fn should_return_null_if_no_interpolation() {
            assert_eq!(parse_interpolation("nothing"), None);
        }

        #[test]
        fn should_not_parse_malformed_interpolations_as_strings() {
            let parsed = parse_interpolation("{{a}} {{example}<!--->}").unwrap();
            let ast = unwrap_interpolation(&parsed.ast);
            assert_eq!(ast.strings, ["", " {{example}<!--->}"]);
            assert_eq!(ast.expressions.len(), 1);
            assert_eq!(property_read_name(&ast.expressions[0]), "a");
        }

        #[test]
        fn should_parse_no_prefix_suffix_interpolation() {
            let parsed = parse_interpolation("{{a}}").unwrap();
            let ast = unwrap_interpolation(&parsed.ast);
            assert_eq!(ast.strings, ["", ""]);
            assert_eq!(ast.expressions.len(), 1);
            assert_eq!(property_read_name(&ast.expressions[0]), "a");
        }

        #[test]
        fn should_parse_interpolation_inside_quotes() {
            let parsed = parse_interpolation("\"{{a}}\"").unwrap();
            let ast = unwrap_interpolation(&parsed.ast);
            assert_eq!(ast.strings, ["\"", "\""]);
            assert_eq!(ast.expressions.len(), 1);
            assert_eq!(property_read_name(&ast.expressions[0]), "a");
        }

        #[test]
        fn should_parse_interpolation_with_interpolation_characters_inside_quotes() {
            check_interpolation("{{\"{{a}}\"}}", "{{ \"{{a}}\" }}");
            check_interpolation("{{\"{{\"}}", "{{ \"{{\" }}");
            check_interpolation("{{\"}}\"}}", "{{ \"}}\" }}");
            check_interpolation("{{\"{\"}}", "{{ \"{\" }}");
            check_interpolation("{{\"}\"}}", "{{ \"}\" }}");
        }

        #[test]
        fn should_parse_interpolation_with_escaped_quotes() {
            check_interpolation("{{'It\\'s just Angular'}}", "{{ \"It's just Angular\" }}");
            check_interpolation(
                "{{'It\\'s {{ just Angular'}}",
                "{{ \"It's {{ just Angular\" }}",
            );
            check_interpolation(
                "{{'It\\'s }} just Angular'}}",
                "{{ \"It's }} just Angular\" }}",
            );
        }

        #[test]
        fn should_parse_interpolation_with_escaped_backslashes() {
            check_interpolation("{{foo.split('\\\\')}}", "{{ foo.split(\"\\\") }}");
            check_interpolation("{{foo.split('\\\\\\\\')}}", "{{ foo.split(\"\\\\\") }}");
            check_interpolation(
                "{{foo.split('\\\\\\\\\\\\')}}",
                "{{ foo.split(\"\\\\\\\") }}",
            );
        }

        #[test]
        fn should_not_parse_interpolation_with_mismatching_quotes() {
            assert_eq!(parse_interpolation("{{ \"{{a}}' }}"), None);
        }

        #[test]
        fn should_parse_prefix_suffix_with_multiple_interpolation() {
            let original_exp = "before {{ a }} middle {{ b }} after";
            let ast = parse_interpolation(original_exp).unwrap().ast;
            assert_eq!(unparse(&ast), original_exp);
            validate(&ast);
        }

        #[test]
        fn should_report_empty_interpolation_expressions() {
            expect_error(
                &parse_interpolation("{{}}").unwrap(),
                "Blank expressions are not allowed in interpolated strings",
                None,
            );

            expect_error(
                &parse_interpolation("foo {{  }}").unwrap(),
                "Parser Error: Blank expressions are not allowed in interpolated strings",
                None,
            );

            expect_error(
                &parse_interpolation("{{  }}").unwrap(),
                "Parser Error: Blank expressions are not allowed in interpolated strings",
                None,
            );
        }

        #[test]
        fn should_produce_an_empty_expression_ast_for_empty_interpolations() {
            let parsed = parse_interpolation("{{}}").unwrap();
            let parsed = unwrap_interpolation(&parsed.ast);
            assert_eq!(parsed.expressions.len(), 1);
            assert!(
                matches!(parsed.expressions[0], AST::EmptyExpr(_)),
                "expected EmptyExpr, got {:?}",
                parsed.expressions[0]
            );
        }

        #[test]
        fn should_parse_conditional_expression() {
            check_interpolation("{{ a < b ? a : b }}", None);
        }

        #[test]
        fn should_parse_expression_with_newline_characters() {
            check_interpolation(
                "{{ 'foo' +\n 'bar' +\r 'baz' }}",
                "{{ \"foo\" + \"bar\" + \"baz\" }}",
            );
        }

        mod comments {
            use super::*;

            #[test]
            fn should_ignore_comments_in_interpolation_expressions() {
                check_interpolation("{{a //comment}}", "{{ a }}");
            }

            #[test]
            fn should_error_when_interpolation_only_contains_a_comment() {
                expect_error(
                    &parse_interpolation("{{ // foobar  }}").unwrap(),
                    "Parser Error: Interpolation expression cannot only contain a comment at column 0 in [{{ // foobar  }}]",
                    None,
                );
            }

            #[test]
            fn should_retain_comment_slashes_in_single_quote_strings() {
                check_interpolation(
                    "{{ 'http://www.google.com' }}",
                    "{{ \"http://www.google.com\" }}",
                );
            }

            #[test]
            fn should_retain_comment_slashes_in_double_quote_strings() {
                check_interpolation(
                    "{{ \"http://www.google.com\" }}",
                    "{{ \"http://www.google.com\" }}",
                );
            }

            #[test]
            fn should_ignore_comments_after_string_literals() {
                check_interpolation("{{ \"a//b\" //comment }}", "{{ \"a//b\" }}");
            }

            #[test]
            fn should_retain_comment_slashes_in_complex_strings() {
                check_interpolation(
                    "{{\"//a'//b`//c`//d'//e\" //comment}}",
                    "{{ \"//a'//b`//c`//d'//e\" }}",
                );
            }

            #[test]
            fn should_retain_comment_slashes_in_nested_unterminated_strings() {
                check_interpolation("{{ \"a'b`\" //comment}}", "{{ \"a'b`\" }}");
            }

            #[test]
            fn should_ignore_escaped_quotes_when_looking_for_comments() {
                check_interpolation("{{ 'it\\'s // here' //comment }}", "{{ \"it's // here\" }}");
            }

            #[test]
            fn should_ignore_quotes_inside_a_comment() {
                check_interpolation("\"{{name // \" }}\"", "\"{{ name }}\"");
            }
        }
    }

    mod parse_simple_binding {
        use super::*;

        #[test]
        fn should_parse_a_field_access() {
            let p = parse_simple_binding("name");
            assert_eq!(unparse(&p), "name");
            validate(&p);
        }

        #[test]
        fn should_report_when_encountering_pipes() {
            expect_error(
                &validate(parse_simple_binding("a | somePipe")),
                "Host binding expression cannot contain pipes",
                None,
            );
        }

        #[test]
        fn should_report_when_encountering_interpolation() {
            expect_error(
                &validate(parse_simple_binding("{{exp}}")),
                "Got interpolation ({{}}) where expression was expected",
                None,
            );
        }

        #[test]
        fn should_not_report_interpolation_inside_a_string() {
            assert_eq!(parse_simple_binding("\"{{exp}}\"").errors, vec![]);
            assert_eq!(parse_simple_binding("'{{exp}}'").errors, vec![]);
            assert_eq!(parse_simple_binding("'{{\\\"}}'").errors, vec![]);
            assert_eq!(parse_simple_binding("'{{\\'}}'").errors, vec![]);
        }

        #[test]
        fn should_report_when_encountering_field_write_or_update_operators() {
            for text in ["a = b", "a++", "a--", "++a", "--a"] {
                expect_error(
                    &validate(parse_simple_binding(text)),
                    "Bindings cannot contain assignments",
                    None,
                );
            }
        }

        fn expect_host_pipe_error(text: &str) {
            expect_error(
                &validate(parse_simple_binding(text)),
                "Host binding expression cannot contain pipes",
                None,
            );
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_conditional() {
            expect_host_pipe_error("(hasId | myPipe) ? \"my-id\" : \"\"");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_call() {
            expect_host_pipe_error("getId(true, id | myPipe)");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_call_to_a_property_access() {
            expect_host_pipe_error("idService.getId(true, id | myPipe)");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_call_to_a_safe_property_access() {
            expect_host_pipe_error("idService?.getId(true, id | myPipe)");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_property_access() {
            expect_host_pipe_error("a[id | myPipe]");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_keyed_read_expression() {
            expect_host_pipe_error("a[id | myPipe].b");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_safe_property_read() {
            expect_host_pipe_error("(id | myPipe)?.id");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_non_null_assertion() {
            expect_host_pipe_error("[id | myPipe]!");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_prefix_not_expression() {
            expect_host_pipe_error("!(id | myPipe)");
        }

        #[test]
        fn should_throw_if_a_pipe_is_used_inside_a_binary_expression() {
            expect_host_pipe_error("(id | myPipe) === true");
        }
    }

    mod wrap_literal_primitive {
        use super::*;

        #[test]
        fn should_wrap_a_literal_primitive() {
            assert_eq!(
                unparse(validate(create_parser(false).wrap_literal_primitive(
                    Some("foo"),
                    "",
                    0
                ))),
                "\"foo\""
            );
        }
    }

    mod error_recovery {
        use super::*;

        fn recover<'a>(text: &'a str, expected: impl Into<Option<&'a str>>) {
            let expr = validate(parse_action(text));
            assert_eq!(unparse(&expr), expected.into().unwrap_or(text));
        }

        #[test]
        fn should_be_able_to_recover_from_an_extra_paren() {
            recover("((a)))", "((a))");
        }

        #[test]
        fn should_be_able_to_recover_from_an_extra_bracket() {
            recover("[[a]]]", "[[a]]");
        }

        #[test]
        fn should_be_able_to_recover_from_a_missing_close_paren() {
            recover("(a;b", "(a); b;");
        }

        #[test]
        fn should_be_able_to_recover_from_a_missing_close_bracket() {
            recover("[a,b", "[a, b]");
        }

        #[test]
        fn should_be_able_to_recover_from_a_missing_selector() {
            recover("a.", None);
        }

        #[test]
        fn should_be_able_to_recover_from_a_missing_selector_in_a_array_literal() {
            recover("[[a.], b, c]", None);
        }

        #[test]
        fn should_recover_from_parenthesized_as_expressions() {
            recover(
                "foo(($event.target as HTMLElement).value)",
                "foo(($event.target).value)",
            );
            recover(
                "foo(((($event.target as HTMLElement))).value)",
                "foo(((($event.target))).value)",
            );
            recover(
                "foo(((bar as HTMLElement) as Something).value)",
                "foo(((bar)).value)",
            );
        }

        #[test]
        fn should_be_able_to_recover_from_a_broken_expression_in_a_template_literal() {
            recover("`before ${expr.}`", "`before ${expr.}`");
            recover("`${expr.} after`", "`${expr.} after`");
            recover("`before ${expr.} after`", "`before ${expr.} after`");
        }
    }

    mod offsets {
        use super::*;

        #[test]
        fn should_retain_the_offsets_of_an_interpolation() {
            let interpolations = split_interpolation("{{a}}  {{b}}  {{c}}");
            assert_eq!(interpolations.offsets, [2, 9, 16]);
        }

        #[test]
        fn should_retain_the_offsets_into_the_expression_ast_of_interpolations() {
            let source = parse_interpolation("{{a}}  {{b}}  {{c}}").unwrap();
            let interpolation = unwrap_interpolation(&source.ast);
            let starts: Vec<usize> = interpolation
                .expressions
                .iter()
                .map(|e| e.span().start)
                .collect();
            assert_eq!(starts, [2, 9, 16]);
        }
    }
}
