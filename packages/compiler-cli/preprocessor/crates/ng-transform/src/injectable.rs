//! Injectable and Service definition and declaration compilers.

use oxc_span::Span;

/// Information about a dependency in `deps`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepInfo {
    pub token: String,
    pub flags: u32,
}

/// Extracted metadata about an injectable or service class required for transformation.
#[derive(Debug, Clone)]
pub struct InjectableMetadata {
    pub class_name: String,
    pub decl_class_type: String,
    pub is_service: bool,
    pub provided_in: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: Option<String>,
    /// The `useValue` expression (forwardRef-unwrapped), when the decorator provides one.
    pub use_value: Option<String>,
    /// The `useExisting` token expression (forwardRef-unwrapped), when the decorator provides one.
    pub use_existing: Option<String>,
    pub deps: Option<Vec<DepInfo>>,
    pub auto_provided: Option<bool>,
    pub is_provided_in_forward_ref: bool,
    pub decorator_removal_span: Span,
    pub member_decorator_removal_spans: Vec<Span>,
    pub class_body_insert_pos: usize,
    pub class_after_pos: usize,
    pub line_number: u32,
}

/// Formats the complete `static ɵprov: ...` class member for an `@Injectable` or `@Service`,
/// through `createStaticField`. `core` is the file's namespace alias for `@angular/core`.
pub fn format_injectable_prov_member(
    core: &str,
    meta: &InjectableMetadata,
    is_closure_compiler_enabled: bool,
) -> String {
    // The declared type of the `ɵprov` field (`createInjectableType`'s printed type in the TS
    // pipeline).
    let prov_type = format!("{core}.ɵɵInjectableDeclaration<any>");
    crate::module::create_static_field(
        "ɵprov",
        &format_injectable_prov_definition(core, meta),
        Some(&prov_type),
        true,
        is_closure_compiler_enabled,
    )
}

/// The `ɵɵdefineInjectable(...)` (or `ɵɵdefineService(...)`) call initializing `ɵprov`.
fn format_injectable_prov_definition(core: &str, meta: &InjectableMetadata) -> String {
    if meta.is_service {
        let mut fields = vec![format!("token: {}", meta.class_name)];
        if let Some(ref factory_expr) = meta.use_factory {
            fields.push(format!("factory: (): any => ({factory_expr})()"));
        } else {
            fields.push(format!("factory: {}.ɵfac", meta.class_name));
        }
        if meta.auto_provided == Some(false) {
            fields.push("autoProvided: false".to_string());
        }
        return format!("{core}.ɵɵdefineService({{{}}})", fields.join(", "));
    }

    let mut fields = vec![format!("token: {}", meta.class_name)];

    // Upstream `compileInjectable` checks `useClass`, `useFactory`, `useValue` and `useExisting`
    // in that order, but the decorator handler only ever sets one of them, preferring `useValue`,
    // then `useExisting`, then `useClass`, then `useFactory` (`extractInjectableMetadata`); the
    // adapter applies the same precedence when filling `InjectableMetadata`.
    // https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/injectable_compiler_2.ts#L101-L116
    if let Some(ref value) = meta.use_value {
        fields.push(format_expression_factory(&meta.class_name, value));
    } else if let Some(ref existing) = meta.use_existing {
        // `useExisting` is an `inject` call on the existing token.
        fields.push(format_expression_factory(
            &meta.class_name,
            &format!("{core}.ɵɵinject({existing})"),
        ));
    } else if let Some(ref target_class) = meta.use_class {
        if let Some(deps) = &meta.deps {
            let injected_args: Vec<String> = deps
                .iter()
                .map(|d| {
                    if d.flags == 0 {
                        format!("{core}.ɵɵinject({})", d.token)
                    } else {
                        format!("{core}.ɵɵinject({}, {})", d.token, d.flags)
                    }
                })
                .collect();
            let injected_args_str = injected_args.join(", ");
            fields.push(format!(
                "factory: function {}_Factory(__ngFactoryType__: any): any {{\n  let __ngConditionalFactory__: any = null;\n  if (__ngFactoryType__) {{\n    __ngConditionalFactory__ = new __ngFactoryType__();\n  }} else {{\n    /* @ts-ignore */\n    __ngConditionalFactory__ = new {}({});\n  }}\n  return __ngConditionalFactory__;\n}}",
                meta.class_name, target_class, injected_args_str
            ));
        } else {
            fields.push(format!(
                "factory: (__ngFactoryType__: any): any => {}.ɵfac(__ngFactoryType__)",
                target_class
            ));
        }
    } else {
        match (&meta.use_factory, &meta.deps) {
            (Some(factory_expr), Some(deps)) => {
                let injected_args: Vec<String> = deps
                    .iter()
                    .map(|d| {
                        if d.flags == 0 {
                            format!("{core}.ɵɵinject({})", d.token)
                        } else {
                            format!("{core}.ɵɵinject({}, {})", d.token, d.flags)
                        }
                    })
                    .collect();
                let injected_args_str = injected_args.join(", ");

                let factory_call = if is_identifier_like(factory_expr) {
                    format!("{}({})", factory_expr, injected_args_str)
                } else {
                    format!("({})({})", factory_expr, injected_args_str)
                };

                fields.push(format!(
                    "factory: function {}_Factory(__ngFactoryType__: any): any {{\n  let __ngConditionalFactory__: any = null;\n  if (__ngFactoryType__) {{\n    __ngConditionalFactory__ = new __ngFactoryType__();\n  }} else {{\n    /* @ts-ignore */\n    __ngConditionalFactory__ = {};\n  }}\n  return __ngConditionalFactory__;\n}}",
                    meta.class_name, factory_call
                ));
            }
            (Some(factory_expr), None) => {
                let call = if is_identifier_like(factory_expr) {
                    format!("{}()", factory_expr)
                } else {
                    format!("({})()", factory_expr)
                };
                fields.push(format!("factory: (): any => {}", call));
            }
            (None, _) => {
                fields.push(format!("factory: {}.ɵfac", meta.class_name));
            }
        }
    }

    if meta.is_provided_in_forward_ref {
        if let Some(target) = &meta.provided_in {
            fields.push(format!(
                "providedIn: {core}.forwardRef((): any => {target})"
            ));
        }
    } else if let Some(provided_in) = &meta.provided_in {
        fields.push(format!(
            "providedIn: {}",
            format_provided_in_value(provided_in)
        ));
    }

    format!("{core}.ɵɵdefineInjectable({{{}}})", fields.join(", "))
}

/// Formats the `factory` property `compileFactoryFunction` produces for an expression factory
/// (`R3ExpressionFactoryMetadata`) with no constructor dependencies: a conditional factory that
/// instantiates a requested subtype, or evaluates `expression` otherwise.
/// https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_factory.ts
fn format_expression_factory(class_name: &str, expression: &str) -> String {
    format!(
        "factory: function {name}_Factory(__ngFactoryType__: any): any {{\n  let __ngConditionalFactory__: any = null;\n  if (__ngFactoryType__) {{\n    __ngConditionalFactory__ = new (__ngFactoryType__ || {name})();\n  }} else {{\n    /* @ts-ignore */\n    __ngConditionalFactory__ = {expression};\n  }}\n  return __ngConditionalFactory__;\n}}",
        name = class_name,
        expression = expression
    )
}

fn format_provided_in_value(raw: &str) -> String {
    let trimmed = raw.trim();
    if (trimmed.starts_with('\'') && trimmed.ends_with('\''))
        || (trimmed.starts_with('"') && trimmed.ends_with('"'))
    {
        let inner = trimmed.trim_matches(|c| c == '\'' || c == '"');
        format!("'{}'", inner)
    } else if trimmed == "root" || trimmed == "platform" || trimmed == "any" {
        format!("'{}'", trimmed)
    } else {
        trimmed.to_string()
    }
}

fn is_identifier_like(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() {
        return false;
    }
    let mut chars = s.chars();
    let first = chars.next().unwrap();
    if !first.is_alphabetic() && first != '_' && first != '$' {
        return false;
    }
    chars.all(|c| c.is_alphanumeric() || c == '_' || c == '$')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_meta() -> InjectableMetadata {
        InjectableMetadata {
            class_name: "MyService".into(),
            decl_class_type: "MyService".into(),
            is_service: false,
            provided_in: Some("'root'".into()),
            use_class: None,
            use_factory: None,
            use_value: None,
            use_existing: None,
            deps: None,
            auto_provided: None,
            is_provided_in_forward_ref: false,
            decorator_removal_span: Span::default(),
            member_decorator_removal_spans: Vec::new(),
            class_body_insert_pos: 0,
            class_after_pos: 0,
            line_number: 1,
        }
    }

    #[test]
    fn formats_injectable_single_line_without_trailing_commas() {
        let def = format_injectable_prov_definition("i0", &base_meta());
        assert_eq!(
            def,
            "i0.ɵɵdefineInjectable({token: MyService, factory: MyService.ɵfac, providedIn: 'root'})"
        );

        let mut fwd = base_meta();
        fwd.provided_in = Some("Mod".into());
        fwd.is_provided_in_forward_ref = true;
        assert_eq!(
            format_injectable_prov_definition("i0", &fwd),
            "i0.ɵɵdefineInjectable({token: MyService, factory: MyService.ɵfac, providedIn: i0.forwardRef((): any => Mod)})"
        );
    }
}
