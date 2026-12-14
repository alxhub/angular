//! Serializes expression ASTs into a normalized string format.
//!
//! Port of `@angular/compiler/src/expression_parser/serializer.ts`.

use crate::expression_parser::ast::*;
use crate::expression_parser::lexer::js_number_to_string;

/// Serializes the given AST into a normalized string format (upstream `serialize`).
pub fn serialize(expression: &ASTWithSource) -> String {
    // `visitASTWithSource` visits the inner AST.
    template_part(SerializeExpressionVisitor.visit(&expression.ast))
}

/// Upstream `SerializeExpressionVisitor`. Each `visit*` returns a string, except for an
/// `EmptyExpr`, which upstream's visitor has no `visitEmptyExpr` for, so `EmptyExpr.visit`
/// returns `undefined`: [`None`] here. Where upstream interpolates a result into a template
/// string, `undefined` reads `"undefined"` ([`template_part`]); where it joins an array of
/// results, `undefined` reads as empty ([`join`]).
struct SerializeExpressionVisitor;

impl SerializeExpressionVisitor {
    /// Upstream `ast.visit(this)`.
    fn visit(&self, ast: &AST) -> Option<String> {
        Some(match ast {
            AST::EmptyExpr(_) => return None,
            AST::ImplicitReceiver(_) => self.visit_implicit_receiver(),
            AST::ThisReceiver(_) => self.visit_this_receiver(),
            AST::Chain(n) => self.visit_chain(n),
            AST::Conditional(n) => self.visit_conditional(n),
            AST::PropertyRead(n) => self.visit_property_read(n),
            AST::SafePropertyRead(n) => self.visit_safe_property_read(n),
            AST::KeyedRead(n) => self.visit_keyed_read(n),
            AST::SafeKeyedRead(n) => self.visit_safe_keyed_read(n),
            AST::BindingPipe(n) => self.visit_pipe(n),
            AST::LiteralPrimitive(n) => self.visit_literal_primitive(n),
            AST::LiteralArray(n) => self.visit_literal_array(n),
            AST::SpreadElement(n) => self.visit_spread_element(n),
            AST::LiteralMap(n) => self.visit_literal_map(n),
            AST::Interpolation(n) => self.visit_interpolation(n),
            AST::Binary(n) => self.visit_binary(n),
            AST::Unary(n) => self.visit_unary(n),
            AST::PrefixNot(n) => self.visit_prefix_not(n),
            AST::TypeofExpression(n) => self.visit_typeof_expression(n),
            AST::VoidExpression(n) => self.visit_void_expression(n),
            AST::NonNullAssert(n) => self.visit_non_null_assert(n),
            AST::Call(n) => self.visit_call(n),
            AST::SafeCall(n) => self.visit_safe_call(n),
            AST::TaggedTemplateLiteral(n) => self.visit_tagged_template_literal(n),
            AST::TemplateLiteral(n) => self.visit_template_literal(n),
            AST::ParenthesizedExpression(n) => self.visit_parenthesized_expression(n),
            AST::ArrowFunction(n) => self.visit_arrow_function(n),
            AST::RegularExpressionLiteral(n) => self.visit_regular_expression_literal(n),
        })
    }

    /// `${ast.visit(this)}` in a template string.
    fn tpl(&self, ast: &AST) -> String {
        template_part(self.visit(ast))
    }

    /// `asts.map((e) => e.visit(this))`.
    fn visit_all(&self, asts: &[AST]) -> Vec<Option<String>> {
        asts.iter().map(|e| self.visit(e)).collect()
    }

    fn visit_unary(&self, ast: &Unary) -> String {
        let inner = self.tpl(&ast.expr);

        if ast.is_prefix {
            let first = ast.operator.chars().next();
            let space = if first.is_some_and(|c| inner.starts_with(c)) {
                " "
            } else {
                ""
            };
            return format!("{}{}{}", ast.operator, space, inner);
        }

        format!("{}{}", inner, ast.operator)
    }

    fn visit_binary(&self, ast: &Binary) -> String {
        format!(
            "{} {} {}",
            self.tpl(&ast.left),
            ast.operation,
            self.tpl(&ast.right)
        )
    }

    fn visit_chain(&self, ast: &Chain) -> String {
        join(&self.visit_all(&ast.expressions), "; ")
    }

    fn visit_conditional(&self, ast: &Conditional) -> String {
        format!(
            "{} ? {} : {}",
            self.tpl(&ast.condition),
            self.tpl(&ast.true_exp),
            self.tpl(&ast.false_exp)
        )
    }

    fn visit_this_receiver(&self) -> String {
        "this".to_string()
    }

    fn visit_implicit_receiver(&self) -> String {
        String::new()
    }

    fn visit_interpolation(&self, ast: &Interpolation) -> String {
        let strings: Vec<Option<String>> = ast.strings.iter().cloned().map(Some).collect();
        join(&interleave(strings, self.visit_all(&ast.expressions)), "")
    }

    fn visit_keyed_read(&self, ast: &KeyedRead) -> String {
        format!("{}[{}]", self.tpl(&ast.receiver), self.tpl(&ast.key))
    }

    fn visit_literal_array(&self, ast: &LiteralArray) -> String {
        format!("[{}]", join(&self.visit_all(&ast.expressions), ", "))
    }

    fn visit_literal_map(&self, ast: &LiteralMap) -> String {
        let keys: Vec<String> = ast
            .keys
            .iter()
            .map(|literal| match literal {
                LiteralMapKey::Spread(_) => "...".to_string(),
                LiteralMapKey::Property(literal) => {
                    if literal.quoted {
                        format!("'{}'", literal.key)
                    } else {
                        literal.key.clone()
                    }
                }
            })
            .collect();
        let entries: Vec<String> = zip(keys, self.visit_all(&ast.values))
            .into_iter()
            .map(|(key, value)| format!("{}: {}", key, template_part(value)))
            .collect();
        format!("{{{}}}", entries.join(", "))
    }

    fn visit_literal_primitive(&self, ast: &LiteralPrimitive) -> String {
        match &ast.value {
            LiteralValue::Null => "null".to_string(),
            LiteralValue::Number(value) => js_number_to_string(*value),
            LiteralValue::Boolean(value) => value.to_string(),
            LiteralValue::Undefined => "undefined".to_string(),
            LiteralValue::String(value) => format!("'{}'", value.replace('\'', "\\'")),
        }
    }

    fn visit_pipe(&self, ast: &BindingPipe) -> String {
        format!("{} | {}", self.tpl(&ast.exp), ast.name)
    }

    fn visit_prefix_not(&self, ast: &PrefixNot) -> String {
        format!("!{}", self.tpl(&ast.expression))
    }

    fn visit_non_null_assert(&self, ast: &NonNullAssert) -> String {
        format!("{}!", self.tpl(&ast.expression))
    }

    fn visit_property_read(&self, ast: &PropertyRead) -> String {
        if matches!(
            *ast.receiver,
            AST::ImplicitReceiver(_) | AST::ThisReceiver(_)
        ) {
            ast.name.clone()
        } else {
            format!("{}.{}", self.tpl(&ast.receiver), ast.name)
        }
    }

    fn visit_safe_property_read(&self, ast: &SafePropertyRead) -> String {
        format!("{}?.{}", self.tpl(&ast.receiver), ast.name)
    }

    fn visit_safe_keyed_read(&self, ast: &SafeKeyedRead) -> String {
        format!("{}?.[{}]", self.tpl(&ast.receiver), self.tpl(&ast.key))
    }

    fn visit_call(&self, ast: &Call) -> String {
        format!(
            "{}({})",
            self.tpl(&ast.receiver),
            join(&self.visit_all(&ast.args), ", ")
        )
    }

    fn visit_safe_call(&self, ast: &SafeCall) -> String {
        format!(
            "{}?.({})",
            self.tpl(&ast.receiver),
            join(&self.visit_all(&ast.args), ", ")
        )
    }

    fn visit_typeof_expression(&self, ast: &TypeofExpression) -> String {
        format!("typeof {}", self.tpl(&ast.expression))
    }

    fn visit_void_expression(&self, ast: &VoidExpression) -> String {
        format!("void {}", self.tpl(&ast.expression))
    }

    fn visit_regular_expression_literal(&self, ast: &RegularExpressionLiteral) -> String {
        format!("/{}/{}", ast.body, ast.flags.as_deref().unwrap_or(""))
    }

    fn visit_arrow_function(&self, ast: &ArrowFunction) -> String {
        let params = if ast.parameters.len() == 1 {
            ast.parameters[0].name.clone()
        } else {
            let names: Vec<&str> = ast.parameters.iter().map(|e| e.name.as_str()).collect();
            format!("({})", names.join(", "))
        };

        format!("{} => {}", params, self.tpl(&ast.body))
    }

    fn visit_template_literal(&self, ast: &TemplateLiteral) -> String {
        let mut result = String::new();
        for (i, element) in ast.elements.iter().enumerate() {
            result.push_str(&self.visit_template_literal_element(element));
            if let Some(expression) = ast.expressions.get(i) {
                result.push_str("${");
                result.push_str(&self.tpl(expression));
                result.push('}');
            }
        }
        format!("`{result}`")
    }

    fn visit_template_literal_element(&self, ast: &TemplateLiteralElement) -> String {
        ast.text.clone()
    }

    fn visit_tagged_template_literal(&self, ast: &TaggedTemplateLiteral) -> String {
        self.tpl(&ast.tag) + &self.visit_template_literal(&ast.template)
    }

    fn visit_spread_element(&self, ast: &SpreadElement) -> String {
        format!("...{}", self.tpl(&ast.expression))
    }

    fn visit_parenthesized_expression(&self, ast: &ParenthesizedExpression) -> String {
        format!("({})", self.tpl(&ast.expression))
    }
}

/// A visit result interpolated into a JavaScript template string: `undefined` reads
/// `"undefined"`.
fn template_part(value: Option<String>) -> String {
    value.unwrap_or_else(|| "undefined".to_string())
}

/// JavaScript's `Array.prototype.join`, which writes `undefined` elements as empty strings.
fn join(values: &[Option<String>], separator: &str) -> String {
    values
        .iter()
        .map(|value| value.as_deref().unwrap_or(""))
        .collect::<Vec<_>>()
        .join(separator)
}

/// Zips the two input arrays into a single array of pairs of elements at the same index.
fn zip<L, R>(left: Vec<L>, right: Vec<R>) -> Vec<(L, R)> {
    assert!(left.len() == right.len(), "Array lengths must match");

    left.into_iter().zip(right).collect()
}

/// Interleaves the two arrays, starting with the first item on the left, then the first item
/// on the right, second item from the left, and so on. When the first array's items are
/// exhausted, the remaining items from the other array are included with no interleaving.
fn interleave<T>(left: Vec<T>, right: Vec<T>) -> Vec<T> {
    let mut result = Vec::new();
    let mut left = left.into_iter();
    let mut right = right.into_iter();

    loop {
        let l = left.next();
        let r = right.next();
        if l.is_none() && r.is_none() {
            break;
        }
        result.extend(l);
        result.extend(r);
    }

    result
}
