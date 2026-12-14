//! Port of `packages/compiler/test/expression_parser/utils/unparser.ts`.

use ng_template_parser::expression_parser::lexer::js_number_to_string;
use ng_template_parser::expression_parser::*;

use super::{js_substring, AsAst};

/// Upstream `Unparser`.
#[derive(Default)]
struct Unparser {
    expression: String,
}

impl Unparser {
    fn unparse(&mut self, ast: &AST) -> String {
        self.expression = String::new();
        self.visit(ast);
        std::mem::take(&mut self.expression)
    }

    fn visit_args(&mut self, args: &[AST]) {
        let mut is_first = true;
        for arg in args {
            if !is_first {
                self.expression.push_str(", ");
            }
            is_first = false;
            self.visit(arg);
        }
    }
}

impl AstVisitor for Unparser {
    fn visit_property_read(&mut self, ast: &PropertyRead) {
        self.visit(&ast.receiver);
        if matches!(
            *ast.receiver,
            AST::ImplicitReceiver(_) | AST::ThisReceiver(_)
        ) {
            self.expression.push_str(&ast.name);
        } else {
            self.expression.push('.');
            self.expression.push_str(&ast.name);
        }
    }

    fn visit_unary(&mut self, ast: &Unary) {
        let previous = std::mem::take(&mut self.expression);
        self.visit(&ast.expr);
        let inner = std::mem::replace(&mut self.expression, previous);

        if ast.is_prefix {
            let first = ast.operator.chars().next();
            let space = if first.is_some_and(|c| inner.starts_with(c)) {
                " "
            } else {
                ""
            };
            self.expression
                .push_str(&format!("{}{}{}", ast.operator, space, inner));
        } else {
            self.expression
                .push_str(&format!("{}{}", inner, ast.operator));
        }
    }

    fn visit_binary(&mut self, ast: &Binary) {
        self.visit(&ast.left);
        self.expression.push_str(&format!(" {} ", ast.operation));
        self.visit(&ast.right);
    }

    fn visit_chain(&mut self, ast: &Chain) {
        let len = ast.expressions.len();
        for (i, expression) in ast.expressions.iter().enumerate() {
            self.visit(expression);
            self.expression
                .push_str(if i == len - 1 { ";" } else { "; " });
        }
    }

    fn visit_conditional(&mut self, ast: &Conditional) {
        self.visit(&ast.condition);
        self.expression.push_str(" ? ");
        self.visit(&ast.true_exp);
        self.expression.push_str(" : ");
        self.visit(&ast.false_exp);
    }

    fn visit_pipe(&mut self, ast: &BindingPipe) {
        self.expression.push('(');
        self.visit(&ast.exp);
        self.expression.push_str(&format!(" | {}", ast.name));
        for arg in &ast.args {
            self.expression.push(':');
            self.visit(arg);
        }
        self.expression.push(')');
    }

    fn visit_call(&mut self, ast: &Call) {
        self.visit(&ast.receiver);
        self.expression.push('(');
        self.visit_args(&ast.args);
        self.expression.push(')');
    }

    fn visit_safe_call(&mut self, ast: &SafeCall) {
        self.visit(&ast.receiver);
        self.expression.push_str("?.(");
        self.visit_args(&ast.args);
        self.expression.push(')');
    }

    fn visit_implicit_receiver(&mut self, _ast: &ImplicitReceiver) {}

    fn visit_this_receiver(&mut self, _ast: &ThisReceiver) {}

    fn visit_interpolation(&mut self, ast: &Interpolation) {
        for (i, string) in ast.strings.iter().enumerate() {
            self.expression.push_str(string);
            if let Some(expression) = ast.expressions.get(i) {
                self.expression.push_str("{{ ");
                self.visit(expression);
                self.expression.push_str(" }}");
            }
        }
    }

    fn visit_keyed_read(&mut self, ast: &KeyedRead) {
        self.visit(&ast.receiver);
        self.expression.push('[');
        self.visit(&ast.key);
        self.expression.push(']');
    }

    fn visit_literal_array(&mut self, ast: &LiteralArray) {
        self.expression.push('[');
        self.visit_args(&ast.expressions);
        self.expression.push(']');
    }

    fn visit_literal_map(&mut self, ast: &LiteralMap) {
        self.expression.push('{');
        let mut is_first = true;
        for (i, key) in ast.keys.iter().enumerate() {
            if !is_first {
                self.expression.push_str(", ");
            }
            is_first = false;

            match key {
                LiteralMapKey::Spread(_) => self.expression.push_str("..."),
                LiteralMapKey::Property(key) => {
                    if key.quoted {
                        self.expression.push_str(&json_stringify(&key.key));
                    } else {
                        self.expression.push_str(&key.key);
                    }
                    self.expression.push_str(": ");
                }
            }

            self.visit(&ast.values[i]);
        }

        self.expression.push('}');
    }

    fn visit_literal_primitive(&mut self, ast: &LiteralPrimitive) {
        match &ast.value {
            // Upstream: `ast.value.replace(Unparser._quoteRegExp, '"')`, which replaces `"` with
            // itself; kept as is.
            #[allow(clippy::no_effect_replace)]
            LiteralValue::String(value) => self
                .expression
                .push_str(&format!("\"{}\"", value.replace('"', "\""))),
            LiteralValue::Number(value) => self.expression.push_str(&js_number_to_string(*value)),
            LiteralValue::Boolean(value) => self.expression.push_str(&value.to_string()),
            LiteralValue::Null => self.expression.push_str("null"),
            LiteralValue::Undefined => self.expression.push_str("undefined"),
        }
    }

    fn visit_prefix_not(&mut self, ast: &PrefixNot) {
        self.expression.push('!');
        self.visit(&ast.expression);
    }

    fn visit_typeof_expression(&mut self, ast: &TypeofExpression) {
        self.expression.push_str("typeof ");
        self.visit(&ast.expression);
    }

    fn visit_void_expression(&mut self, ast: &VoidExpression) {
        self.expression.push_str("void ");
        self.visit(&ast.expression);
    }

    fn visit_non_null_assert(&mut self, ast: &NonNullAssert) {
        self.visit(&ast.expression);
        self.expression.push('!');
    }

    fn visit_safe_property_read(&mut self, ast: &SafePropertyRead) {
        self.visit(&ast.receiver);
        self.expression.push_str(&format!("?.{}", ast.name));
    }

    fn visit_safe_keyed_read(&mut self, ast: &SafeKeyedRead) {
        self.visit(&ast.receiver);
        self.expression.push_str("?.[");
        self.visit(&ast.key);
        self.expression.push(']');
    }

    fn visit_template_literal(&mut self, ast: &TemplateLiteral) {
        self.expression.push('`');
        for (i, element) in ast.elements.iter().enumerate() {
            self.visit_template_literal_element(element);
            if let Some(expression) = ast.expressions.get(i) {
                self.expression.push_str("${");
                self.visit(expression);
                self.expression.push('}');
            }
        }
        self.expression.push('`');
    }

    fn visit_template_literal_element(&mut self, ast: &TemplateLiteralElement) {
        self.expression.push_str(&ast.text);
    }

    fn visit_tagged_template_literal(&mut self, ast: &TaggedTemplateLiteral) {
        self.visit(&ast.tag);
        self.visit_template_literal(&ast.template);
    }

    fn visit_parenthesized_expression(&mut self, ast: &ParenthesizedExpression) {
        self.expression.push('(');
        self.visit(&ast.expression);
        self.expression.push(')');
    }

    fn visit_regular_expression_literal(&mut self, ast: &RegularExpressionLiteral) {
        self.expression.push_str(&format!(
            "/{}/{}",
            ast.body,
            ast.flags.as_deref().unwrap_or("")
        ));
    }

    fn visit_spread_element(&mut self, ast: &SpreadElement) {
        self.expression.push_str("...");
        self.visit(&ast.expression);
    }

    fn visit_arrow_function(&mut self, ast: &ArrowFunction) {
        if ast.parameters.len() == 1 {
            self.expression.push_str(&ast.parameters[0].name);
        } else {
            let names: Vec<&str> = ast.parameters.iter().map(|e| e.name.as_str()).collect();
            self.expression.push_str(&format!("({})", names.join(", ")));
        }
        self.expression.push_str(" => ");
        self.visit(&ast.body);
    }
}

/// JavaScript's `JSON.stringify` of a string.
fn json_stringify(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Upstream `unparse`.
pub fn unparse(ast: impl AsAst) -> String {
    Unparser::default().unparse(ast.as_ast())
}

/// `unparse` of a `TemplateLiteral`, which upstream is an `AST` of its own (here it is not an
/// [`AST`] variant when it is the template of a `TaggedTemplateLiteral`).
fn unparse_template_literal(ast: &TemplateLiteral) -> String {
    let mut unparser = Unparser::default();
    unparser.visit_template_literal(ast);
    unparser.expression
}

/// `[unparsed AST, original source code of AST]` (upstream `UnparsedWithSpan`).
pub type UnparsedWithSpan = (String, String);

/// Upstream `unparseWithSpan`'s `recursiveSpanUnparser`.
struct RecursiveSpanUnparser<'a> {
    source: &'a str,
    unparsed: Vec<UnparsedWithSpan>,
}

impl RecursiveSpanUnparser<'_> {
    /// Upstream `recordUnparsed(ast, spanKey, unparsedList)`, given the span under `span_key`.
    fn record_unparsed(&mut self, unparsed: String, span_key: &str, start: usize, end: usize) {
        let prefix = if span_key == "span" {
            String::new()
        } else {
            format!("[{span_key}] ")
        };
        let src = js_substring(self.source, start, end);
        self.unparsed.push((unparsed, prefix + &src));
    }
}

impl AstVisitor for RecursiveSpanUnparser<'_> {
    fn visit(&mut self, ast: &AST) {
        let span = ast.span();
        self.record_unparsed(unparse(ast), "span", span.start, span.end);
        // `Object.hasOwn(ast, 'nameSpan')`: the `ASTWithName` subclasses and `BindingPipe`.
        let name_span = match ast {
            AST::PropertyRead(n) => Some(n.name_span),
            AST::SafePropertyRead(n) => Some(n.name_span),
            AST::BindingPipe(n) => Some(n.name_span),
            _ => None,
        };
        if let Some(name_span) = name_span {
            self.record_unparsed(unparse(ast), "nameSpan", name_span.start, name_span.end);
        }
        // `Object.hasOwn(ast, 'argumentSpan')`: `Call` and `SafeCall`.
        let argument_span = match ast {
            AST::Call(n) => Some(n.argument_span),
            AST::SafeCall(n) => Some(n.argument_span),
            _ => None,
        };
        if let Some(argument_span) = argument_span {
            self.record_unparsed(
                unparse(ast),
                "argumentSpan",
                argument_span.start,
                argument_span.end,
            );
        }
        walk_ast(self, ast);
    }

    // Upstream's `RecursiveAstVisitor` hands the elements of a template literal and the template
    // of a tagged template literal to `visit`, as they are `AST`s there; they are not `AST`
    // variants here, so record them as the overridden `visit` above does.
    fn visit_template_literal(&mut self, ast: &TemplateLiteral) {
        for (i, element) in ast.elements.iter().enumerate() {
            self.record_unparsed(
                element.text.clone(),
                "span",
                element.span.start,
                element.span.end,
            );
            if let Some(expression) = ast.expressions.get(i) {
                self.visit(expression);
            }
        }
    }

    fn visit_tagged_template_literal(&mut self, ast: &TaggedTemplateLiteral) {
        self.visit(&ast.tag);
        let template = &ast.template;
        self.record_unparsed(
            unparse_template_literal(template),
            "span",
            template.span.start,
            template.span.end,
        );
        self.visit_template_literal(template);
    }
}

/// Upstream `unparseWithSpan`.
pub fn unparse_with_span(ast: &ASTWithSource) -> Vec<UnparsedWithSpan> {
    let source = ast.source.as_deref().expect("ASTWithSource without source");
    let mut recursive_span_unparser = RecursiveSpanUnparser {
        source,
        unparsed: Vec::new(),
    };
    recursive_span_unparser.visit_all(std::slice::from_ref(&ast.ast));
    recursive_span_unparser.unparsed
}
