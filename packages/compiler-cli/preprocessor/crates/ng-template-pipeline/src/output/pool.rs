//! Constant pool implementation mirroring Angular's `constant_pool.ts`.

use std::collections::HashMap;

use super::ast::{LiteralValue, OutputExpr, OutputLiteralMapEntry, OutputStmt};

const CONSTANT_PREFIX: &str = "_c";
const POOL_INCLUSION_LENGTH_THRESHOLD_FOR_STRINGS: usize = 50;

/// Manages top-level shared constants and component-level const arrays.
#[derive(Debug, Clone, Default)]
pub struct ConstantPool {
    /// Statements to be emitted at the module/file level (e.g. `var _c0 = [...]`).
    pub statements: Vec<OutputStmt>,
    /// Component-level constant expressions (e.g. the component's `consts` definition).
    pub consts: Vec<OutputExpr>,
    /// Tracks prefix counts for unique name generation.
    claimed_names: HashMap<String, usize>,
    /// Tracks already allocated shared constants by key.
    shared_constants: HashMap<String, String>,
    /// Literals handed out by `get_const_literal`, by key, with the expression each use prints
    /// as once they are shared (upstream `literals: Map<string, FixupExpression>`).
    literals: HashMap<String, Option<OutputExpr>>,
    /// Upstream `isClosureCompilerEnabled`: shared constants are declared with `let`, and long
    /// strings are wrapped in a function.
    is_closure_compiler_enabled: bool,
}

/// A literal handed out by [`ConstantPool::get_const_literal`] (upstream `FixupExpression`).
/// It prints as the literal itself until the pool shares it, which happens when an equivalent
/// literal is requested again; from then on every use, including earlier ones, prints as the
/// shared constant. Resolve it with [`ConstantPool::resolve_const_literal`] once the pool is
/// complete (after the whole file is compiled).
#[derive(Debug, Clone, PartialEq)]
pub enum ConstLiteral {
    /// A short literal, which is never shared.
    Inline(OutputExpr),
    /// A literal tracked by the pool under `key`.
    Fixup { key: String, literal: OutputExpr },
}

impl ConstantPool {
    pub fn new() -> Self {
        Self::default()
    }

    /// Upstream `new ConstantPool(isClosureCompilerEnabled)`.
    pub fn with_closure_compiler(is_closure_compiler_enabled: bool) -> Self {
        Self {
            is_closure_compiler_enabled,
            ..Self::default()
        }
    }

    /// Upstream `getVariableDeclaration`: top-level constants without type annotations make
    /// Closure log warnings, so under Closure they are declared as variables instead.
    fn get_variable_declaration(&self, name: String, value: OutputExpr) -> OutputStmt {
        if self.is_closure_compiler_enabled {
            OutputStmt::DeclareVarStmt {
                name,
                value: Some(value),
                modifier: super::ast::VarModifier::Let,
                type_name: None,
            }
        } else {
            OutputStmt::declare_const(name, value, None)
        }
    }

    /// Add an `OutputExpr` to the component-level consts array, deduplicating equivalent expressions.
    /// Returns the index of the constant in the `consts` array.
    pub fn add_const(&mut self, expr: OutputExpr) -> usize {
        for (idx, existing) in self.consts.iter().enumerate() {
            if existing == &expr {
                return idx;
            }
        }
        let idx = self.consts.len();
        self.consts.push(expr);
        idx
    }

    /// Retrieve a constant expression from the `consts` array by its index.
    pub fn get_const(&self, index: usize) -> Option<&OutputExpr> {
        self.consts.get(index)
    }

    /// Produce a unique variable name with the given prefix in the context of this pool.
    /// Produce a unique name in the context of this pool (upstream `ConstantPool.uniqueName`).
    /// When `always_include_suffix` is `false`, the first allocation returns `prefix` unchanged
    /// and subsequent allocations append `1`, `2`, ...
    pub fn unique_name_with_suffix(&mut self, prefix: &str, always_include_suffix: bool) -> String {
        let count = self.claimed_names.entry(prefix.to_string()).or_insert(0);
        let result = if *count == 0 && !always_include_suffix {
            prefix.to_string()
        } else {
            format!("{}{}", prefix, count)
        };
        *count += 1;
        result
    }

    pub fn unique_name(&mut self, prefix: &str) -> String {
        self.unique_name_with_suffix(prefix, true)
    }

    /// Allocate a fresh name using the default `_c` prefix.
    pub fn fresh_name(&mut self) -> String {
        self.unique_name(CONSTANT_PREFIX)
    }

    /// Query or allocate a shared top-level constant.
    /// If an expression with the given key was already registered, returns a `ReadVar`
    /// to the existing variable. Otherwise, allocates a new variable statement and records it.
    pub fn get_shared_constant(&mut self, key: &str, expr: OutputExpr) -> OutputExpr {
        if let Some(existing_name) = self.shared_constants.get(key) {
            return OutputExpr::ReadVar(existing_name.clone());
        }

        let name = self.fresh_name();
        self.shared_constants.insert(key.to_string(), name.clone());
        self.statements
            .push(OutputStmt::declare_var(name.clone(), Some(expr)));
        OutputExpr::ReadVar(name)
    }

    /// Query or allocate a shared top-level constant declared with `const` (or `let` under
    /// Closure compiler mode via `get_variable_declaration`).
    pub fn get_shared_const(&mut self, key: &str, expr: OutputExpr) -> OutputExpr {
        if let Some(existing_name) = self.shared_constants.get(key) {
            return OutputExpr::ReadVar(existing_name.clone());
        }

        let name = self.fresh_name();
        self.shared_constants.insert(key.to_string(), name.clone());
        let declaration = self.get_variable_declaration(name.clone(), expr);
        self.statements.push(declaration);
        OutputExpr::ReadVar(name)
    }

    /// Query or allocate a shared top-level constant always declared with `const` (ignoring
    /// `is_closure_compiler_enabled`), matching upstream
    /// `RegularExpressionConstant.toSharedConstantDeclaration`.
    pub fn get_shared_final_const(&mut self, key: &str, expr: OutputExpr) -> OutputExpr {
        if let Some(existing_name) = self.shared_constants.get(key) {
            return OutputExpr::ReadVar(existing_name.clone());
        }

        let name = self.fresh_name();
        self.shared_constants.insert(key.to_string(), name.clone());
        self.statements
            .push(OutputStmt::declare_const(name.clone(), expr, None));
        OutputExpr::ReadVar(name)
    }

    /// Query or allocate a shared pure function constant declared with `const`.
    /// Deduplicates equivalent pure function bodies.
    pub fn get_or_insert_pure_fn(&mut self, body: OutputExpr) -> String {
        for stmt in &self.statements {
            if let OutputStmt::DeclareVarStmt {
                name,
                value: Some(v),
                ..
            } = stmt
            {
                if v == &body {
                    return name.clone();
                }
            }
        }

        let fresh = self.fresh_name();
        self.statements
            .push(OutputStmt::declare_const(fresh.clone(), body, None));
        fresh
    }

    /// Query or allocate a shared top-level function or arrow function statement.
    pub fn get_shared_function(
        &mut self,
        key: &str,
        prefix: &str,
        stmt_fn: impl FnOnce(&str) -> OutputStmt,
    ) -> OutputExpr {
        if let Some(existing_name) = self.shared_constants.get(key) {
            return OutputExpr::ReadVar(existing_name.clone());
        }

        let name = self.unique_name(prefix);
        self.shared_constants.insert(key.to_string(), name.clone());
        let stmt = stmt_fn(&name);
        self.statements.push(stmt);
        OutputExpr::ReadVar(name)
    }

    /// Upstream `getSharedFunctionReference`: returns a reference to a shared declaration of the
    /// given function, declaring it (as a `const` for an arrow function, as a function
    /// declaration otherwise) unless an equivalent one already exists.
    pub fn get_shared_function_reference(
        &mut self,
        function: OutputExpr,
        prefix: &str,
        use_unique_name: bool,
    ) -> OutputExpr {
        for current in &self.statements {
            match (&function, current) {
                // Arrow functions are saved as variables so we check if the value of the variable
                // is the same as the arrow function we're adding.
                (
                    OutputExpr::ArrowFunctionExpr { .. },
                    OutputStmt::DeclareVarStmt {
                        name,
                        value: Some(value),
                        ..
                    },
                ) if *value == function => return OutputExpr::ReadVar(name.clone()),
                // Function declarations are saved as function statements so we compare them
                // directly to the passed-in function.
                (
                    OutputExpr::FunctionExpr {
                        params,
                        body,
                        return_type,
                        ..
                    },
                    OutputStmt::DeclareFnStmt {
                        name,
                        params: declared_params,
                        body: declared_body,
                        return_type: declared_return_type,
                    },
                ) if params == declared_params
                    && body == declared_body
                    && return_type == declared_return_type =>
                {
                    return OutputExpr::ReadVar(name.clone());
                }
                _ => {}
            }
        }

        // Otherwise declare the function.
        let name = if use_unique_name {
            self.unique_name(prefix)
        } else {
            prefix.to_string()
        };
        let stmt = match function {
            OutputExpr::FunctionExpr {
                params,
                body,
                return_type,
                ..
            } => OutputStmt::DeclareFnStmt {
                name: name.clone(),
                params,
                body,
                return_type,
            },
            other => self.get_variable_declaration(name.clone(), other),
        };
        self.statements.push(stmt);
        OutputExpr::ReadVar(name)
    }

    /// Upstream `getConstLiteral`: literals other than long strings stay inline. Any other literal
    /// is tracked by key: it is shared (declared as a `const`) right away when `force_shared`,
    /// or else on its second request, which retroactively turns its first use into a reference
    /// too.
    pub fn get_const_literal(&mut self, literal: OutputExpr, force_shared: bool) -> ConstLiteral {
        if let OutputExpr::Literal(value) = literal.unwrap_span() {
            if !is_long_string_literal(value) {
                return ConstLiteral::Inline(literal);
            }
        }
        let key = literal_key(&literal);
        let shared = match self.literals.get(&key) {
            None => {
                self.literals.insert(key.clone(), None);
                force_shared
            }
            Some(name) => name.is_none(),
        };
        if shared {
            // Replace the expression with a variable.
            let name = self.fresh_name();
            let is_long_string = matches!(
                literal.unwrap_span(),
                OutputExpr::Literal(value) if is_long_string_literal(value)
            );
            let (value, usage) = if self.is_closure_compiler_enabled && is_long_string {
                // Closure always inlines a string literal at every usage, duplicating it. A
                // function returning a long string is shared instead, since function calls are
                // only inlined if the body is small enough to be worth it.
                (
                    OutputExpr::fn_expr_with_return_type(
                        None,
                        Vec::new(),
                        vec![OutputStmt::return_expr(literal.clone())],
                        Some("any".to_string()),
                    ),
                    OutputExpr::call(OutputExpr::ReadVar(name.clone()), Vec::new()),
                )
            } else {
                (literal.clone(), OutputExpr::ReadVar(name.clone()))
            };
            let declaration = self.get_variable_declaration(name, value);
            self.statements.push(declaration);
            self.literals.insert(key.clone(), Some(usage));
        }
        ConstLiteral::Fixup { key, literal }
    }

    /// The expression a [`ConstLiteral`] prints as, given the pool's current state.
    pub fn resolve_const_literal(&self, literal: &ConstLiteral) -> OutputExpr {
        match literal {
            ConstLiteral::Inline(expr) => expr.clone(),
            ConstLiteral::Fixup { key, literal } => match self.literals.get(key) {
                Some(Some(usage)) => usage.clone(),
                _ => literal.clone(),
            },
        }
    }

    /// Number of component-level constants.
    pub fn len(&self) -> usize {
        self.consts.len()
    }

    /// Whether any component-level constants have been allocated.
    pub fn is_empty(&self) -> bool {
        self.consts.is_empty()
    }
}

/// Upstream `isLongStringLiteral`: a string literal of at least
/// `POOL_INCLUSION_LENGTH_THRESHOLD_FOR_STRINGS` UTF-16 code units.
fn is_long_string_literal(value: &LiteralValue) -> bool {
    match value {
        LiteralValue::String(s) | LiteralValue::SingleQuoteString(s) => {
            s.encode_utf16().count() >= POOL_INCLUSION_LENGTH_THRESHOLD_FOR_STRINGS
        }
        _ => false,
    }
}

fn literal_key(expr: &OutputExpr) -> String {
    match expr.unwrap_span() {
        OutputExpr::Literal(LiteralValue::Null) => "null".to_string(),
        OutputExpr::Literal(LiteralValue::Undefined) => "undefined".to_string(),
        OutputExpr::Literal(LiteralValue::Bool(b)) => b.to_string(),
        OutputExpr::Literal(LiteralValue::Number(n)) => n.to_string(),
        OutputExpr::Literal(LiteralValue::String(s)) => format!("\"{}\"", s),
        OutputExpr::Literal(LiteralValue::SingleQuoteString(s)) => format!("'{}'", s),
        OutputExpr::LiteralArray(arr) => {
            let inner: Vec<String> = arr.iter().map(literal_key).collect();
            format!("[{}]", inner.join(","))
        }
        OutputExpr::LiteralMap(map) => {
            let inner: Vec<String> = map
                .iter()
                .map(|entry| match entry {
                    OutputLiteralMapEntry::Property {
                        key, quoted, value, ..
                    } => {
                        format!("{}:{}:{}", key, quoted, literal_key(value))
                    }
                    OutputLiteralMapEntry::Spread(v) => format!("...{}", literal_key(v)),
                })
                .collect();
            format!("{{{}}}", inner.join(","))
        }
        OutputExpr::Spread(e) => format!("...{}", literal_key(e)),
        OutputExpr::RegularExpression { pattern, flags } => format!("/{}/{}", pattern, flags),
        OutputExpr::ReadVar(v) => format!("read({})", v),
        OutputExpr::ExternalExpr { module, name } => match module {
            Some(m) => format!("import({}, {})", m, name),
            None => format!("import({})", name),
        },
        OutputExpr::WrappedNodeExpr(w) => format!("raw({})", w),
        _ => format!("{:?}", expr),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::stmt_to_js_single_quotes;

    fn long_string() -> OutputExpr {
        OutputExpr::single_quote_string("x".repeat(POOL_INCLUSION_LENGTH_THRESHOLD_FOR_STRINGS))
    }

    #[test]
    fn shares_long_strings_as_constants() {
        let mut pool = ConstantPool::new();
        let literal = pool.get_const_literal(long_string(), true);
        assert_eq!(
            pool.resolve_const_literal(&literal),
            OutputExpr::variable("_c0")
        );
        assert!(stmt_to_js_single_quotes(&pool.statements[0]).starts_with("const _c0 = 'xxx"));
    }

    #[test]
    fn wraps_long_strings_in_a_function_under_closure() {
        let mut pool = ConstantPool::with_closure_compiler(true);
        let literal = pool.get_const_literal(long_string(), true);
        assert_eq!(
            pool.resolve_const_literal(&literal),
            OutputExpr::call(OutputExpr::variable("_c0"), Vec::new())
        );
        let declaration = stmt_to_js_single_quotes(&pool.statements[0]);
        assert!(declaration.starts_with("let _c0 = function(): any {\n"));
        assert!(declaration.contains("return 'xxx"));
    }

    #[test]
    fn get_shared_const_uses_let_under_closure_and_const_otherwise() {
        let arr = OutputExpr::array(vec![OutputExpr::single_quote_string("content")]);
        let mut closure_pool = ConstantPool::with_closure_compiler(true);
        closure_pool.get_shared_const("k", arr.clone());
        assert_eq!(
            stmt_to_js_single_quotes(&closure_pool.statements[0]),
            "let _c0 = ['content'];\n"
        );

        let mut plain_pool = ConstantPool::new();
        plain_pool.get_shared_const("k", arr);
        assert_eq!(
            stmt_to_js_single_quotes(&plain_pool.statements[0]),
            "const _c0 = ['content'];\n"
        );
    }

    #[test]
    fn get_shared_final_const_always_uses_const_even_under_closure() {
        let regex = OutputExpr::regex("foo", "i");
        let mut closure_pool = ConstantPool::with_closure_compiler(true);
        let ref1 = closure_pool.get_shared_final_const("/foo/i", regex.clone());
        let ref2 = closure_pool.get_shared_final_const("/foo/i", regex);
        assert_eq!(ref1, OutputExpr::variable("_c0"));
        assert_eq!(ref2, OutputExpr::variable("_c0"));
        assert_eq!(closure_pool.statements.len(), 1);
        assert_eq!(
            stmt_to_js_single_quotes(&closure_pool.statements[0]),
            "const _c0 = /foo/i;\n"
        );
    }

    #[test]
    fn deduplicates_pure_fns_ignoring_source_span_wrappers() {
        use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile, ParseSourceSpan};
        use std::sync::Arc;

        let file = ParseSourceFile::new("{precision: 1}", "t.html");
        let span = ParseSourceSpan::new(
            ParseLocation::new(Arc::clone(&file), 12, 0, 12),
            ParseLocation::new(file, 13, 0, 13),
        );
        let with_span = OutputExpr::arrow_function(
            Vec::new(),
            OutputExpr::map(vec![(
                "precision",
                OutputExpr::number(1.0).with_span(crate::output::SourceSpan::new(span)),
            )]),
            Some("any".to_string()),
        );
        let without_span = OutputExpr::arrow_function(
            Vec::new(),
            OutputExpr::map(vec![("precision", OutputExpr::number(1.0))]),
            Some("any".to_string()),
        );

        let mut pool = ConstantPool::new();
        let first = pool.get_or_insert_pure_fn(with_span);
        let second = pool.get_or_insert_pure_fn(without_span);
        assert_eq!(first, "_c0");
        assert_eq!(second, "_c0");
        assert_eq!(pool.statements.len(), 1);
    }

    #[test]
    fn unique_name_without_forced_suffix_omits_zero_and_appends_one() {
        let mut pool = ConstantPool::new();
        assert_eq!(
            pool.unique_name_with_suffix("TestSqlFile_HostBindings", false),
            "TestSqlFile_HostBindings"
        );
        assert_eq!(
            pool.unique_name_with_suffix("TestSqlFile_HostBindings", false),
            "TestSqlFile_HostBindings1"
        );
        assert_eq!(
            pool.unique_name_with_suffix("TestSqlFile_HostBindings", false),
            "TestSqlFile_HostBindings2"
        );
    }
}
