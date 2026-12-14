//! Conversion of template expression ASTs to type check block code (upstream
//! `typecheck/expression.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/expression.ts

use ng_template_parser::expression_parser::ast::{
    ArrowFunction, Binary, Call, Chain, Conditional, EmptyExpr, Interpolation, KeyedRead,
    LiteralArray, LiteralMap, LiteralMapKey, LiteralPrimitive, LiteralValue, NonNullAssert,
    ParenthesizedExpression, PrefixNot, PropertyRead, RegularExpressionLiteral, SafeCall,
    SafeKeyedRead, SafePropertyRead, SpreadElement, TaggedTemplateLiteral, TemplateLiteral,
    TypeofExpression, Unary, VoidExpression, AST,
};
use ng_template_parser::expression_parser::lexer::js_number_to_string;

use crate::api::TypeCheckingConfig;
use crate::ops::base::TcbResult;
use crate::ops::codegen::{TcbExpr, TcbSpans};

/// The custom resolution hook of [`ast_to_tcb_expr`] (upstream's `maybeResolve` callback).
pub type MaybeResolve<'r> = dyn Fn(&AST) -> TcbResult<Option<TcbExpr>> + 'r;

/// Convert an `AST` to a `TcbExpr` directly, without going through an intermediate `Expression`
/// AST.
///
/// `spans` converts the spans of `ast` for its span comments (not in upstream; see
/// [`TcbSpans`]).
pub fn ast_to_tcb_expr(
    ast: &AST,
    maybe_resolve: &MaybeResolve<'_>,
    config: &TypeCheckingConfig,
    spans: TcbSpans<'_>,
) -> TcbResult<TcbExpr> {
    let translator = TcbExprTranslator {
        maybe_resolve,
        config,
        spans,
    };
    translator.translate(ast)
}

/// [`ast_to_tcb_expr`] for a `LiteralMap` held outside an `AST` (a viewport trigger's options,
/// which upstream passes as the `AST` itself). A literal map never resolves, so this is the
/// translator's `visitLiteralMap`.
pub fn literal_map_to_tcb_expr(
    map: &LiteralMap,
    maybe_resolve: &MaybeResolve<'_>,
    config: &TypeCheckingConfig,
    spans: TcbSpans<'_>,
) -> TcbResult<TcbExpr> {
    let translator = TcbExprTranslator {
        maybe_resolve,
        config,
        spans,
    };
    translator.visit_literal_map(map)
}

struct TcbExprTranslator<'t, 'r> {
    maybe_resolve: &'t MaybeResolve<'r>,
    config: &'t TypeCheckingConfig,
    spans: TcbSpans<'t>,
}

impl TcbExprTranslator<'_, '_> {
    fn translate(&self, ast: &AST) -> TcbResult<TcbExpr> {
        // First attempt to let any custom resolution logic provide a translation for the given
        // node.
        if let Some(resolved) = (self.maybe_resolve)(ast)? {
            return Ok(resolved);
        }

        match ast {
            AST::Unary(n) => self.visit_unary(n),
            AST::Binary(n) => self.visit_binary(n),
            AST::Chain(n) => self.visit_chain(n),
            AST::Conditional(n) => self.visit_conditional(n),
            AST::ImplicitReceiver(_) | AST::ThisReceiver(_) | AST::BindingPipe(_) => {
                panic!("Method not implemented.")
            }
            AST::RegularExpressionLiteral(n) => Ok(self.visit_regular_expression_literal(n)),
            AST::Interpolation(n) => self.visit_interpolation(n),
            AST::KeyedRead(n) => self.visit_keyed_read(n),
            AST::LiteralArray(n) => self.visit_literal_array(n),
            AST::LiteralMap(n) => self.visit_literal_map(n),
            AST::LiteralPrimitive(n) => Ok(self.visit_literal_primitive(n)),
            AST::NonNullAssert(n) => self.visit_non_null_assert(n),
            AST::PrefixNot(n) => self.visit_prefix_not(n),
            AST::TypeofExpression(n) => self.visit_typeof_expression(n),
            AST::VoidExpression(n) => self.visit_void_expression(n),
            AST::PropertyRead(n) => self.visit_property_read(n),
            AST::SafePropertyRead(n) => self.visit_safe_property_read(n),
            AST::SafeKeyedRead(n) => self.visit_safe_keyed_read(n),
            AST::Call(n) => self.visit_call(n),
            AST::SafeCall(n) => self.visit_safe_call(n),
            AST::TemplateLiteral(n) => self.visit_template_literal(n),
            AST::TaggedTemplateLiteral(n) => self.visit_tagged_template_literal(n),
            AST::ParenthesizedExpression(n) => self.visit_parenthesized_expression(n),
            AST::SpreadElement(n) => self.visit_spread_element(n),
            AST::EmptyExpr(n) => Ok(self.visit_empty_expr(n)),
            AST::ArrowFunction(n) => self.visit_arrow_function(n),
        }
    }

    fn translate_all(&self, asts: &[AST]) -> TcbResult<Vec<TcbExpr>> {
        asts.iter().map(|ast| self.translate(ast)).collect()
    }

    fn visit_unary(&self, ast: &Unary) -> TcbResult<TcbExpr> {
        // Note that we don't need to guard against sequences like `+ +a` collapsing into `++a`,
        // because `wrapForTypeChecker` always parenthesizes nested unary expressions.
        let expr = self.translate(&ast.expr)?.print();
        let node = TcbExpr::new(if ast.is_prefix {
            format!("{}{}", ast.operator, expr)
        } else {
            format!("{}{}", expr, ast.operator)
        });
        Ok(node
            .wrapped_for_type_checker()
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_binary(&self, ast: &Binary) -> TcbResult<TcbExpr> {
        let mut lhs = self.translate(&ast.left)?;
        let mut rhs = self.translate(&ast.right)?;
        lhs.wrap_for_type_checker();
        rhs.wrap_for_type_checker();
        let expression = format!("{} {} {}", lhs.print(), ast.operation, rhs.print());
        let node = TcbExpr::new(if ast.operation == "??" || ast.operation == "**" {
            format!("({expression})")
        } else {
            expression
        });
        Ok(node.with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_chain(&self, ast: &Chain) -> TcbResult<TcbExpr> {
        let elements: Vec<String> = self
            .translate_all(&ast.expressions)?
            .iter()
            .map(TcbExpr::print)
            .collect();
        let node = TcbExpr::new(elements.join(", "));
        Ok(node
            .wrapped_for_type_checker()
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_conditional(&self, ast: &Conditional) -> TcbResult<TcbExpr> {
        let cond_expr = self.translate(&ast.condition)?;
        let true_expr = self.translate(&ast.true_exp)?;
        // Wrap `falseExpr` in parens so that the trailing parse span info is not attributed to
        // the whole conditional.
        // In the following example, the last source span comment (5,6) could be seen as the
        // trailing comment for _either_ the whole conditional expression _or_ just the
        // `falseExpr` that is immediately before it:
        // `conditional /*1,2*/ ? trueExpr /*3,4*/ : falseExpr /*5,6*/`
        // This should be instead be `conditional /*1,2*/ ? trueExpr /*3,4*/ : (falseExpr /*5,6*/)`
        let false_expr = self.translate(&ast.false_exp)?.wrapped_for_type_checker();
        Ok(TcbExpr::new(format!(
            "({} ? {} : {})",
            cond_expr.print(),
            true_expr.print(),
            false_expr.print()
        ))
        .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_regular_expression_literal(&self, ast: &RegularExpressionLiteral) -> TcbExpr {
        TcbExpr::new(format!(
            "/{}/{}",
            ast.body,
            ast.flags.as_deref().unwrap_or_default()
        ))
        .wrapped_for_type_checker()
    }

    fn visit_interpolation(&self, ast: &Interpolation) -> TcbResult<TcbExpr> {
        let exprs: Vec<String> = ast
            .expressions
            .iter()
            .map(|e| Ok(self.translate(e)?.wrapped_for_type_checker().print()))
            .collect::<TcbResult<_>>()?;
        Ok(TcbExpr::new(format!("\"\" + {}", exprs.join(" + "))))
    }

    fn visit_keyed_read(&self, ast: &KeyedRead) -> TcbResult<TcbExpr> {
        let mut receiver = self.translate(&ast.receiver)?;
        if !self.is_strict_safe_navigation_chain(&ast.receiver) {
            receiver.wrap_for_type_checker();
        }
        let key = self.translate(&ast.key)?;
        Ok(
            TcbExpr::new(format!("{}[{}]", receiver.print(), key.print()))
                .with_parse_span_info(self.spans.info(ast.source_span)),
        )
    }

    fn visit_literal_array(&self, ast: &LiteralArray) -> TcbResult<TcbExpr> {
        let elements: Vec<String> = self
            .translate_all(&ast.expressions)?
            .iter()
            .map(TcbExpr::print)
            .collect();
        let mut literal = format!("[{}]", elements.join(", "));

        if !self.config.strict_literal_types {
            literal = format!("({literal} as any)");
        }

        Ok(TcbExpr::new(literal).with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_literal_map(&self, ast: &LiteralMap) -> TcbResult<TcbExpr> {
        let properties: Vec<String> = ast
            .keys
            .iter()
            .zip(&ast.values)
            .map(|(key, value)| {
                let value = self.translate(value)?;
                Ok(match key {
                    LiteralMapKey::Property(key) => {
                        let key_node = TcbExpr::new(TcbExpr::quote_and_escape(&key.key))
                            .with_parse_span_info(self.spans.info(key.source_span));
                        format!("{}: {}", key_node.print(), value.print())
                    }
                    LiteralMapKey::Spread(_) => format!("...{}", value.print()),
                })
            })
            .collect::<TcbResult<_>>()?;

        let mut literal = format!("{{ {} }}", properties.join(", "));

        if !self.config.strict_literal_types {
            literal = format!("{literal} as any");
        }

        Ok(TcbExpr::new(literal)
            .with_parse_span_info(self.spans.info(ast.source_span))
            .wrapped_for_type_checker())
    }

    fn visit_literal_primitive(&self, ast: &LiteralPrimitive) -> TcbExpr {
        let node = match &ast.value {
            LiteralValue::Undefined => TcbExpr::new("undefined"),
            LiteralValue::Null => TcbExpr::new("null"),
            LiteralValue::String(value) => TcbExpr::new(TcbExpr::quote_and_escape(value)),
            LiteralValue::Number(value) => TcbExpr::new(js_number_to_string(*value)),
            LiteralValue::Boolean(value) => TcbExpr::new(value.to_string()),
        };
        node.with_parse_span_info(self.spans.info(ast.source_span))
    }

    fn visit_non_null_assert(&self, ast: &NonNullAssert) -> TcbResult<TcbExpr> {
        let expr = self.translate(&ast.expression)?.wrapped_for_type_checker();
        Ok(TcbExpr::new(format!("{}!", expr.print()))
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_prefix_not(&self, ast: &PrefixNot) -> TcbResult<TcbExpr> {
        let expression = self.translate(&ast.expression)?.wrapped_for_type_checker();
        Ok(TcbExpr::new(format!("!{}", expression.print()))
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_typeof_expression(&self, ast: &TypeofExpression) -> TcbResult<TcbExpr> {
        let expression = self.translate(&ast.expression)?.wrapped_for_type_checker();
        Ok(TcbExpr::new(format!("typeof {}", expression.print()))
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_void_expression(&self, ast: &VoidExpression) -> TcbResult<TcbExpr> {
        let expression = self.translate(&ast.expression)?.wrapped_for_type_checker();
        Ok(TcbExpr::new(format!("void {}", expression.print()))
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_property_read(&self, ast: &PropertyRead) -> TcbResult<TcbExpr> {
        let mut receiver = self.translate(&ast.receiver)?;
        let is_safe_chain = self.is_strict_safe_navigation_chain(&ast.receiver);
        if !is_safe_chain {
            receiver.wrap_for_type_checker();
        }

        let node = TcbExpr::new(format!("{}.{}", receiver.print(), ast.name))
            .with_parse_span_info(self.spans.info(ast.name_span));

        let result = if is_safe_chain {
            TcbExpr::new(node.print())
        } else {
            node.wrapped_for_type_checker()
        };
        Ok(result.with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_safe_property_read(&self, ast: &SafePropertyRead) -> TcbResult<TcbExpr> {
        let receiver = self.translate(&ast.receiver)?.wrapped_for_type_checker();
        let name =
            TcbExpr::new(ast.name.clone()).with_parse_span_info(self.spans.info(ast.name_span));

        let node = if self.config.strict_safe_navigation_types {
            TcbExpr::new(format!("{}?.{}", receiver.print(), name.print()))
        } else if ve_safe_lhs_inference_bug_detector::ve_will_infer_any_for(&ast.receiver, false) {
            TcbExpr::new(format!("({} as any).{}", receiver.print(), name.print()))
        } else {
            TcbExpr::new(format!("({}!.{} as any)", receiver.print(), name.print()))
        };
        Ok(node.with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_safe_keyed_read(&self, ast: &SafeKeyedRead) -> TcbResult<TcbExpr> {
        let receiver = self.translate(&ast.receiver)?.wrapped_for_type_checker();
        let key = self.translate(&ast.key)?;

        let node = if self.config.strict_safe_navigation_types {
            TcbExpr::new(format!("{}?.[{}]", receiver.print(), key.print()))
        } else if ve_safe_lhs_inference_bug_detector::ve_will_infer_any_for(&ast.receiver, false) {
            TcbExpr::new(format!("({} as any)[{}]", receiver.print(), key.print()))
        } else {
            let element_access = TcbExpr::new(format!("{}![{}]", receiver.print(), key.print()))
                .with_parse_span_info(self.spans.info(ast.source_span));
            TcbExpr::new(format!("({} as any)", element_access.print()))
        };
        Ok(node.with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_call(&self, ast: &Call) -> TcbResult<TcbExpr> {
        let args = self.translate_all(&ast.args)?;
        let receiver = &*ast.receiver;

        let expr = if let AST::PropertyRead(property_read) = receiver {
            match (self.maybe_resolve)(receiver)? {
                Some(resolved) => resolved,
                None => {
                    let mut property_receiver = self.translate(&property_read.receiver)?;
                    if !self.is_strict_safe_navigation_chain(&property_read.receiver) {
                        property_receiver.wrap_for_type_checker();
                    }
                    TcbExpr::new(format!(
                        "{}.{}",
                        property_receiver.print(),
                        property_read.name
                    ))
                    .with_parse_span_info(self.spans.info(property_read.name_span))
                }
            }
        } else {
            self.translate(receiver)?
        };

        let node = if matches!(receiver, AST::SafePropertyRead(_) | AST::SafeKeyedRead(_)) {
            // `VeSafeLhsInferenceBugDetector.veWillInferAnyFor(call)` visits the call itself.
            self.convert_to_safe_call(true, &expr, &args)
        } else {
            TcbExpr::new(format!("{}({})", expr.print(), join_printed(&args)))
        };

        Ok(node.with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_safe_call(&self, ast: &SafeCall) -> TcbResult<TcbExpr> {
        let args = self.translate_all(&ast.args)?;
        let expr = self.translate(&ast.receiver)?.wrapped_for_type_checker();
        let ve_will_infer_any =
            ve_safe_lhs_inference_bug_detector::ve_will_infer_any_for(&ast.receiver, false);
        Ok(self
            .convert_to_safe_call(ve_will_infer_any, &expr, &args)
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_template_literal(&self, ast: &TemplateLiteral) -> TcbResult<TcbExpr> {
        let length = ast.elements.len();
        let head = &ast.elements[0];

        let result = if length == 1 {
            format!("`{}`", escape_template_literal(&head.text))
        } else {
            let mut parts = vec![format!("`{}", escape_template_literal(&head.text))];
            let tail_index = length - 1;

            for i in 1..tail_index {
                let expr = self.translate(&ast.expressions[i - 1])?;
                parts.push(format!(
                    "${{{}}}{}",
                    expr.print(),
                    escape_template_literal(&ast.elements[i].text)
                ));
            }
            let resolved_expression = self.translate(&ast.expressions[tail_index - 1])?;
            parts.push(format!(
                "${{{}}}{}`",
                resolved_expression.print(),
                escape_template_literal(&ast.elements[tail_index].text)
            ));
            parts.join("")
        };
        Ok(TcbExpr::new(result))
    }

    fn visit_tagged_template_literal(&self, ast: &TaggedTemplateLiteral) -> TcbResult<TcbExpr> {
        let tag = self.translate(&ast.tag)?;
        let template = self.visit_template_literal(&ast.template)?;
        Ok(TcbExpr::new(format!("{}{}", tag.print(), template.print())))
    }

    fn visit_parenthesized_expression(&self, ast: &ParenthesizedExpression) -> TcbResult<TcbExpr> {
        let expr = self.translate(&ast.expression)?;
        Ok(TcbExpr::new(format!("({})", expr.print())))
    }

    fn visit_spread_element(&self, ast: &SpreadElement) -> TcbResult<TcbExpr> {
        let expression = self.translate(&ast.expression)?.wrapped_for_type_checker();
        Ok(TcbExpr::new(format!("...{}", expression.print()))
            .with_parse_span_info(self.spans.info(ast.source_span)))
    }

    fn visit_empty_expr(&self, ast: &EmptyExpr) -> TcbExpr {
        TcbExpr::new("undefined").with_parse_span_info(self.spans.info(ast.source_span))
    }

    fn visit_arrow_function(&self, ast: &ArrowFunction) -> TcbResult<TcbExpr> {
        let params = ast
            .parameters
            .iter()
            .map(|param| {
                TcbExpr::new(param.name.clone())
                    .with_parse_span_info(self.spans.info(param.source_span))
                    .print()
            })
            .collect::<Vec<_>>()
            .join(", ");
        let body = self.translate(&ast.body)?;

        Ok(TcbExpr::new(format!(
            "{} => {}",
            if ast.parameters.len() == 1 {
                params
            } else {
                format!("({params})")
            },
            body.print()
        )))
    }

    /// Upstream `convertToSafeCall`, given the result of
    /// `VeSafeLhsInferenceBugDetector.veWillInferAnyFor(ast)` for the call.
    fn convert_to_safe_call(
        &self,
        ve_will_infer_any: bool,
        expr_node: &TcbExpr,
        arg_nodes: &[TcbExpr],
    ) -> TcbExpr {
        let expr = expr_node.print();
        let args = join_printed(arg_nodes);

        if self.config.strict_safe_navigation_types {
            return TcbExpr::new(format!("{expr}?.({args})"));
        }

        if ve_will_infer_any {
            return TcbExpr::new(format!("({expr} as any)({args})"));
        }

        TcbExpr::new(format!("({expr}!({args}) as any)"))
    }

    fn is_strict_safe_navigation_chain(&self, ast: &AST) -> bool {
        if !self.config.strict_safe_navigation_types {
            return false;
        }
        let mut current = ast;
        loop {
            match current {
                AST::SafePropertyRead(_) | AST::SafeKeyedRead(_) | AST::SafeCall(_) => return true,
                AST::PropertyRead(n) => current = &n.receiver,
                AST::KeyedRead(n) => current = &n.receiver,
                AST::Call(n) => current = &n.receiver,
                AST::NonNullAssert(n) => current = &n.expression,
                _ => return false,
            }
        }
    }
}

fn join_printed(nodes: &[TcbExpr]) -> String {
    nodes
        .iter()
        .map(TcbExpr::print)
        .collect::<Vec<_>>()
        .join(", ")
}

fn escape_template_literal(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('`', "\\`")
        .replace("${", "$\\{")
}

/// Upstream `VeSafeLhsInferenceBugDetector`.
mod ve_safe_lhs_inference_bug_detector {
    use ng_template_parser::expression_parser::ast::AST;

    /// Upstream `veWillInferAnyFor`: for a `Call` it visits the call itself (`is_call` with the
    /// call's receiver passed as `ast`, which is the only part a `Call` visit inspects: a `Call`
    /// visit returns `true`), otherwise the receiver of the safe access.
    pub fn ve_will_infer_any_for(ast: &AST, is_call: bool) -> bool {
        if is_call {
            return true;
        }
        visit(ast)
    }

    fn visit(ast: &AST) -> bool {
        match ast {
            AST::Unary(n) => visit(&n.expr),
            AST::Binary(n) => visit(&n.left) || visit(&n.right),
            AST::Chain(_) => false,
            AST::Conditional(n) => visit(&n.condition) || visit(&n.true_exp) || visit(&n.false_exp),
            AST::Call(_) => true,
            AST::SafeCall(_) => false,
            AST::ImplicitReceiver(_) | AST::ThisReceiver(_) => false,
            AST::Interpolation(n) => n.expressions.iter().any(visit),
            AST::KeyedRead(_) => false,
            AST::LiteralArray(_) => true,
            AST::LiteralMap(_) => true,
            AST::LiteralPrimitive(_) => false,
            AST::BindingPipe(_) => true,
            AST::PrefixNot(n) => visit(&n.expression),
            AST::TypeofExpression(n) => visit(&n.expression),
            AST::VoidExpression(n) => visit(&n.expression),
            AST::NonNullAssert(n) => visit(&n.expression),
            AST::PropertyRead(_) | AST::SafePropertyRead(_) | AST::SafeKeyedRead(_) => false,
            AST::TemplateLiteral(_) | AST::TaggedTemplateLiteral(_) => false,
            AST::ParenthesizedExpression(n) => visit(&n.expression),
            AST::RegularExpressionLiteral(_) => false,
            AST::SpreadElement(n) => visit(&n.expression),
            AST::ArrowFunction(_) => false,
            // Upstream's detector has no `visitEmptyExpr`; an empty expression never reaches it.
            AST::EmptyExpr(_) => false,
        }
    }
}
