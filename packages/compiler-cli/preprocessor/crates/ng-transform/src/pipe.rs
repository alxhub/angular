//! Pipe definition and declaration compilers.

use oxc_span::Span;

/// Extracted metadata about a pipe class required for transformation.
#[derive(Debug, Clone)]
pub struct PipeMetadata {
    pub class_name: String,
    pub pipe_name: String,
    pub pure: bool,
    pub standalone: bool,
    pub type_params: Vec<String>,
    pub decorator_removal_span: Span,
    pub injectable_decorator_removal_span: Option<Span>,
    pub member_decorator_removal_spans: Vec<Span>,
    pub class_body_insert_pos: usize,
    pub class_after_pos: usize,
}

impl PipeMetadata {
    /// The class type formatted for declaration types (e.g. `GenericPipe<any>` or `UpcasePipe`).
    pub fn decl_class_type(&self) -> String {
        if self.type_params.is_empty() {
            self.class_name.clone()
        } else {
            let any_params = self
                .type_params
                .iter()
                .map(|_| "any")
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}<{}>", self.class_name, any_params)
        }
    }
}

/// Returns the TypeScript declaration type for `static ɵpipe`. Like `createPipeType`, a pipe
/// without a declared `name` gets `null` for the name type argument. `core` is the file's
/// namespace alias for `@angular/core`.
pub fn compile_pipe_declaration_type(
    core: &str,
    decl_class_type: &str,
    declared_name: Option<&str>,
    standalone: bool,
) -> String {
    let name_type = declared_name.map_or_else(
        || "null".to_string(),
        |name| crate::abstract_emitter::escape_identifier(name, true, false),
    );
    format!(
        "{}.ɵɵPipeDeclaration<{}, {}, {}>",
        core,
        decl_class_type,
        name_type,
        if standalone { "true" } else { "false" }
    )
}

/// Formats the complete `static ɵpipe: ...` class member, through `createStaticField`.
/// `pipe_name` is the registered name (the class name when none is declared, as in
/// `compilePipeFromMetadata`); `declared_name` is the decorator's `name`, if any. `core` is the
/// file's namespace alias for `@angular/core`.
#[allow(clippy::too_many_arguments)]
pub fn format_pipe_member(
    core: &str,
    class_name: &str,
    decl_class_type: &str,
    pipe_name: &str,
    declared_name: Option<&str>,
    pure: bool,
    standalone: bool,
    is_closure_compiler_enabled: bool,
) -> String {
    let decl_type = compile_pipe_declaration_type(core, decl_class_type, declared_name, standalone);
    let mut fields = vec![
        format!(
            "name: {}",
            crate::abstract_emitter::escape_identifier(pipe_name, true, false)
        ),
        format!("type: {class_name}"),
        format!("pure: {}", if pure { "true" } else { "false" }),
    ];
    if !standalone {
        fields.push("standalone: false".to_string());
    }
    let definition = format!("{core}.ɵɵdefinePipe({{{}}})", fields.join(", "));
    crate::module::create_static_field(
        "ɵpipe",
        &definition,
        Some(&decl_type),
        true,
        is_closure_compiler_enabled,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_pipe_definition_single_line_without_trailing_commas() {
        let member = format_pipe_member(
            "i0",
            "TestPipe",
            "TestPipe",
            "test-pipe",
            Some("test-pipe"),
            false,
            false,
            false,
        );
        assert!(
            member.contains("static ɵpipe: i0.ɵɵPipeDeclaration<TestPipe, 'test-pipe', false> =")
        );
        assert!(member.contains(
            "/*@__PURE__*/ i0.ɵɵdefinePipe({name: 'test-pipe', type: TestPipe, pure: false, standalone: false});"
        ));
    }
}
