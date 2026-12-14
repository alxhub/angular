//! Records the diagnostics the type check block generator finds while translating a template
//! (port of ngp's `src/oob.ts`).

use std::cell::RefCell;
use std::collections::HashSet;

use ng_analyze::ErrorCode;
use ng_template_parser::expression_parser::ast::{
    AbsoluteSourceSpan, BindingPipe, BindingType, PropertyRead, AST,
};
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::{
    BoundAttribute, BoundEvent, DeferredTrigger, Directive, Element, ForLoopBlock, LetDeclaration,
    Reference, Variable,
};
use ng_template_parser::render3::view::t2_api::{DirectiveOwner, InputOrOutputKind};
use ng_typecheck::api::{TcbDirectiveMetadata, TcbSpanFile};
use ng_typecheck::oob::{
    ControlFlowNode, FormFieldBinding, OutOfBandDiagnosticCategory, OutOfBandDiagnosticRecorder,
    OutputConsumer, UnclaimedBinding,
};

use crate::dependency_templates::is_declaration_file_path;

use super::diagnostic::{Diagnostic, DiagnosticRelatedInformation};

/// Fallback code for generic template errors that do not have a dedicated `ErrorCode` member.
const GENERIC_TEMPLATE_ERROR_CODE: u32 = 8000;

/// The span a diagnostic is reported on (`ParseSourceSpan | AbsoluteSourceSpan`).
enum DiagnosticSpan<'a> {
    Parse(&'a ParseSourceSpan),
    Absolute(AbsoluteSourceSpan),
}

impl DiagnosticSpan<'_> {
    fn offsets(self) -> (usize, usize) {
        match self {
            DiagnosticSpan::Parse(span) => (span.start.offset, span.end.offset),
            DiagnosticSpan::Absolute(span) => (span.start, span.end),
        }
    }
}

impl<'a> From<&'a ParseSourceSpan> for DiagnosticSpan<'a> {
    fn from(span: &'a ParseSourceSpan) -> Self {
        DiagnosticSpan::Parse(span)
    }
}

impl From<AbsoluteSourceSpan> for DiagnosticSpan<'_> {
    fn from(span: AbsoluteSourceSpan) -> Self {
        DiagnosticSpan::Absolute(span)
    }
}

/// `node.startSourceSpan` of an element-like node; host elements, which have no start tag,
/// fall back to their `sourceSpan` (`(element as any).startSourceSpan ?? element.sourceSpan`).
fn start_source_span<'a>(node: DirectiveOwner<'a>) -> &'a ParseSourceSpan {
    match node {
        DirectiveOwner::Element(n) => &n.start_source_span,
        DirectiveOwner::Template(n) => &n.start_source_span,
        DirectiveOwner::Component(n) => &n.start_source_span,
        DirectiveOwner::Directive(n) => &n.start_source_span,
        DirectiveOwner::HostElement(n) => &n.source_span,
    }
}

/// Span covering only the tag name of a node (`getTagNameSpan`), since highlighting the entire
/// start tag can be noisy. Falls back to the whole start tag for nodes without a name
/// (e.g. `<ng-template>`).
fn get_tag_name_span(node: DirectiveOwner<'_>) -> ParseSourceSpan {
    let name = match node {
        DirectiveOwner::Element(e) => Some(e.name.as_str()),
        DirectiveOwner::Directive(d) => Some(d.name.as_str()),
        DirectiveOwner::Component(c) => Some(c.component_name.as_str()),
        DirectiveOwner::Template(_) | DirectiveOwner::HostElement(_) => None,
    };

    let start_span = start_source_span(node);
    match name {
        None => start_span.clone(),
        Some(name) => {
            let start = start_span.start.move_by(1);
            let end = start_span.end.move_by(
                start.offset as isize + name.len() as isize - start_span.end.offset as isize,
            );
            ParseSourceSpan::new(start, end)
        }
    }
}

/// Common pipes that can be suggested to users (`pipeSuggestions`).
fn pipe_suggestion(name: &str) -> Option<&'static str> {
    match name {
        "async" => Some("AsyncPipe"),
        "uppercase" => Some("UpperCasePipe"),
        "lowercase" => Some("LowerCasePipe"),
        "json" => Some("JsonPipe"),
        "slice" => Some("SlicePipe"),
        "number" => Some("DecimalPipe"),
        "percent" => Some("PercentPipe"),
        "titlecase" => Some("TitleCasePipe"),
        "currency" => Some("CurrencyPipe"),
        "date" => Some("DatePipe"),
        "i18nPlural" => Some("I18nPluralPipe"),
        "i18nSelect" => Some("I18nSelectPipe"),
        "keyvalue" => Some("KeyValuePipe"),
        _ => None,
    }
}

/// Collects the out-of-band diagnostics of a type check block (ngp
/// `OutOfBandDiagnosticRecorderImpl`).
#[derive(Debug, Default)]
pub struct OutOfBandDiagnosticRecorderImpl {
    diagnostics: RefCell<Vec<Diagnostic>>,
    /// Tracks which `BindingPipe` nodes have already been recorded as invalid, so only one
    /// diagnostic is ever produced per node (`recordedPipes`).
    recorded_pipes: RefCell<HashSet<PipeKey>>,
}

/// Identifies a `BindingPipe` node for [`OutOfBandDiagnosticRecorderImpl::recorded_pipes`].
///
/// Upstream keys the set on the node object. The TCB generator here hands out references to
/// the same node, but not always the same address (the AST may be cloned while generating), so the
/// node is identified by its type check block and its spans, which no two pipes of one template
/// share.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PipeKey {
    type_check_id: String,
    source_span: (usize, usize),
    name_span: (usize, usize),
}

impl PipeKey {
    fn new(type_check_id: &str, ast: &BindingPipe) -> Self {
        Self {
            type_check_id: type_check_id.to_string(),
            source_span: (ast.source_span.start, ast.source_span.end),
            name_span: (ast.name_span.start, ast.name_span.end),
        }
    }
}

impl OutOfBandDiagnosticRecorderImpl {
    pub fn new() -> Self {
        Self::default()
    }

    /// The diagnostics recorded so far.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        self.diagnostics.borrow().clone()
    }

    /// Consumes the recorder, returning the diagnostics it recorded.
    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.diagnostics.into_inner()
    }

    fn push_diagnostic<'a>(
        &self,
        type_check_id: &str,
        message: String,
        span: impl Into<DiagnosticSpan<'a>>,
        category: OutOfBandDiagnosticCategory,
        code: Option<u32>,
        file: TcbSpanFile,
    ) {
        let (start, end) = span.into().offsets();

        self.diagnostics.borrow_mut().push(Diagnostic {
            type_check_id: type_check_id.to_string(),
            message,
            start,
            end,
            category,
            code,
            file,
            source_file_path: None,
            related_information: Vec::new(),
        });
    }

    fn push_error_with_related<'a>(
        &self,
        id: &str,
        message: String,
        span: impl Into<DiagnosticSpan<'a>>,
        code: u32,
        related_information: Vec<DiagnosticRelatedInformation>,
    ) {
        let (start, end) = span.into().offsets();

        self.diagnostics.borrow_mut().push(Diagnostic {
            type_check_id: id.to_string(),
            message,
            start,
            end,
            category: OutOfBandDiagnosticCategory::Error,
            code: Some(code),
            file: TcbSpanFile::Template,
            source_file_path: None,
            related_information,
        });
    }

    /// Reports a generic error with `code` (defaulting to 8000) on `span` of the class's file (the
    /// TCB generator reports its own failures on the class).
    pub fn error(&self, id: &str, message: &str, span: AbsoluteSourceSpan) {
        self.error_with_code(id, message, span, GENERIC_TEMPLATE_ERROR_CODE);
    }

    /// Reports a class-level error with an explicit Angular error `code`.
    pub fn error_with_code(&self, id: &str, message: &str, span: AbsoluteSourceSpan, code: u32) {
        self.push_diagnostic(
            id,
            message.to_string(),
            span,
            OutOfBandDiagnosticCategory::Error,
            Some(code),
            TcbSpanFile::Class,
        );
    }

    fn push_error<'a>(
        &self,
        id: &str,
        message: String,
        span: impl Into<DiagnosticSpan<'a>>,
        code: u32,
    ) {
        self.push_diagnostic(
            id,
            message,
            span,
            OutOfBandDiagnosticCategory::Error,
            Some(code),
            TcbSpanFile::Template,
        );
    }
}

impl OutOfBandDiagnosticRecorder for OutOfBandDiagnosticRecorderImpl {
    fn missing_reference_target(&self, id: &str, r#ref: &Reference) {
        self.push_error(
            id,
            format!("No directive found with exportAs '{}'.", r#ref.value.trim()),
            r#ref.value_span.as_ref().unwrap_or(&r#ref.source_span),
            ErrorCode::MISSING_REFERENCE_TARGET.code(),
        );
    }

    fn missing_pipe(&self, id: &str, ast: &BindingPipe, is_standalone: bool) {
        let key = PipeKey::new(id, ast);
        if self.recorded_pipes.borrow().contains(&key) {
            return;
        }

        let mut error_msg = format!("No pipe found with name '{}'.", ast.name);

        if let Some(suggested_class_name) = pipe_suggestion(&ast.name) {
            let suggested_import = "@angular/common";
            if is_standalone {
                error_msg.push_str(&format!(
                    "\nTo fix this, import the \"{suggested_class_name}\" class from \"{suggested_import}\" and add it to the \"imports\" array of the component."
                ));
            } else {
                error_msg.push_str(&format!(
                    "\nTo fix this, import the \"{suggested_class_name}\" class from \"{suggested_import}\" and add it to the \"imports\" array of the module declaring the component."
                ));
            }
        }

        self.push_error(id, error_msg, ast.name_span, ErrorCode::MISSING_PIPE.code());
        self.recorded_pipes.borrow_mut().insert(key);
    }

    fn deferred_pipe_used_eagerly(
        &self,
        id: &str,
        ast: &BindingPipe,
        current_block_name: Option<&str>,
        declared_blocks: Option<&[String]>,
    ) {
        let key = PipeKey::new(id, ast);
        if self.recorded_pipes.borrow().contains(&key) {
            return;
        }

        let error_msg = match (current_block_name, declared_blocks) {
            (Some(current_block_name), Some(declared_blocks)) if !declared_blocks.is_empty() => {
                format!(
                    "Pipe '{name}' was imported via `@Component.deferredImports` under block '{blocks}', \
                     but is used in a `@defer` block configured for '{current_block_name}'. \
                     To fix this, add '{name}' to 'deferredImports.{current_block_name}'.",
                    name = ast.name,
                    blocks = declared_blocks.join(", "),
                )
            }
            _ => format!(
                "Pipe '{name}' was imported via `@Component.deferredImports`, \
                 but was used outside of a `@defer` block in a template. To fix this, either \
                 use the '{name}' pipe inside of a `@defer` block or import this dependency \
                 using the `@Component.imports` field.",
                name = ast.name,
            ),
        };

        self.push_error(
            id,
            error_msg,
            ast.name_span,
            ErrorCode::DEFERRED_PIPE_USED_EAGERLY.code(),
        );
        self.recorded_pipes.borrow_mut().insert(key);
    }

    fn deferred_component_used_eagerly(
        &self,
        id: &str,
        element: DirectiveOwner<'_>,
        dir_meta: &TcbDirectiveMetadata,
        current_block_name: Option<&str>,
        declared_blocks: Option<&[String]>,
    ) {
        let element_name = match element {
            DirectiveOwner::Element(e) => e.name.as_str(),
            DirectiveOwner::Template(t) => t.tag_name.as_deref().unwrap_or("ng-template"),
            DirectiveOwner::Component(c) => c.tag_name.as_deref().unwrap_or("ng-template"),
            DirectiveOwner::Directive(_) | DirectiveOwner::HostElement(_) => "ng-template",
        };
        let kind = if dir_meta.is_component {
            "Component"
        } else {
            "Directive"
        };
        let name = &dir_meta.name;
        let usage = if dir_meta.is_component {
            format!("used as element '{element_name}'")
        } else {
            format!("used on element '{element_name}'")
        };

        let error_msg = match (current_block_name, declared_blocks) {
            (Some(current_block_name), Some(declared_blocks)) if !declared_blocks.is_empty() => {
                format!(
                    "{kind} '{name}' ({usage}) was imported via `@Component.deferredImports` \
                     under block '{blocks}', but is used in a `@defer` block configured for '{current_block_name}'. \
                     To fix this, add '{name}' to 'deferredImports.{current_block_name}'.",
                    blocks = declared_blocks.join(", "),
                )
            }
            _ => format!(
                "{kind} '{name}' ({usage}) was imported via `@Component.deferredImports`, \
                 but was used outside of a `@defer` block in a template. To fix this, either \
                 use the '{element_name}' element inside of a `@defer` block or \
                 import '{name}' using the `@Component.imports` field."
            ),
        };

        self.push_error(
            id,
            error_msg,
            start_source_span(element),
            ErrorCode::DEFERRED_DIRECTIVE_USED_EAGERLY.code(),
        );
    }

    fn duplicate_template_var(&self, id: &str, variable: &Variable, first_decl: &Variable) {
        self.push_error_with_related(
            id,
            format!(
                "Cannot redeclare variable '{}' as it was previously declared elsewhere for the same template.",
                variable.name
            ),
            &variable.source_span,
            ErrorCode::DUPLICATE_VARIABLE_DECLARATION.code(),
            vec![DiagnosticRelatedInformation {
                message: format!("The variable '{}' was first declared here.", first_decl.name),
                start: first_decl.source_span.start.offset,
                end: first_decl.source_span.end.offset,
                source_file_path: None,
                file: TcbSpanFile::Template,
            }],
        );
    }

    fn suboptimal_type_inference(&self, id: &str, variables: &[&Variable]) {
        let mut diagnostic_var: Option<&Variable> = None;
        for variable in variables {
            if diagnostic_var.is_none()
                || variable.value.is_empty()
                || variable.value == "$implicit"
            {
                diagnostic_var = Some(variable);
            }
        }
        let Some(diagnostic_var) = diagnostic_var else {
            return;
        };
        let mut var_identification = format!("'{}'", diagnostic_var.name);
        if variables.len() == 2 {
            var_identification += " (and 1 other)";
        } else if variables.len() > 2 {
            var_identification += &format!(" (and {} others)", variables.len() - 1);
        }
        self.push_diagnostic(
            id,
            format!(
                "This structural directive supports advanced type inference, but the current compiler \
                 configuration prevents its usage. The variable {var_identification} will have type \
                 'any' as a result.\n\nConsider enabling the 'strictTemplates' option in your \
                 tsconfig.json for better type inference within this template."
            ),
            &diagnostic_var.key_span,
            OutOfBandDiagnosticCategory::Warning,
            Some(ErrorCode::SUGGEST_SUBOPTIMAL_TYPE_INFERENCE.code()),
            TcbSpanFile::Template,
        );
    }

    fn split_two_way_binding(
        &self,
        id: &str,
        input: &BoundAttribute,
        output: &BoundEvent,
        input_consumer: &TcbDirectiveMetadata,
        output_consumer: OutputConsumer<'_>,
    ) {
        let mut related_information = Vec::new();

        if let (Some(node_name_span), Some(node_file_path)) = (
            input_consumer.r#ref.node_name_span,
            input_consumer
                .r#ref
                .node_file_path
                .as_deref()
                .filter(|p| !p.is_empty()),
        ) {
            let kind = if input_consumer.is_component {
                "component"
            } else {
                "directive"
            };
            related_information.push(DiagnosticRelatedInformation {
                message: format!(
                    "The property half of the binding is to the '{}' {kind}.",
                    input_consumer.name
                ),
                start: node_name_span.start,
                end: node_name_span.end,
                source_file_path: Some(node_file_path.to_string()),
                file: TcbSpanFile::Class,
            });
        }

        match output_consumer {
            OutputConsumer::Element(el) => {
                let mut message = format!(
                    "The event half of the binding is to a native event called '{}' on the <{}> DOM element.",
                    input.name, el.name
                );
                if !is_declaration_file_path(input_consumer.r#ref.node_file_path.as_deref()) {
                    message.push_str(&format!(
                        "\n \n Are you missing an output declaration called '{}'?",
                        output.name
                    ));
                }
                related_information.push(DiagnosticRelatedInformation {
                    message,
                    start: el.source_span.start.offset + 1,
                    end: el.source_span.start.offset + el.name.len() + 1,
                    source_file_path: None,
                    file: TcbSpanFile::Template,
                });
            }
            OutputConsumer::Directive(output_consumer) => {
                if let (Some(node_name_span), Some(node_file_path)) = (
                    output_consumer.r#ref.node_name_span,
                    output_consumer
                        .r#ref
                        .node_file_path
                        .as_deref()
                        .filter(|p| !p.is_empty()),
                ) {
                    let kind = if output_consumer.is_component {
                        "component"
                    } else {
                        "directive"
                    };
                    related_information.push(DiagnosticRelatedInformation {
                        message: format!(
                            "The event half of the binding is to the '{}' {kind}.",
                            output_consumer.name
                        ),
                        start: node_name_span.start,
                        end: node_name_span.end,
                        source_file_path: Some(node_file_path.to_string()),
                        file: TcbSpanFile::Class,
                    });
                }
            }
        }

        self.push_error_with_related(
            id,
            format!(
                "The property and event halves of the two-way binding '{}' are not bound \
                 to the same target.\n            \
                 Find more at https://angular.dev/guide/templates/two-way-binding",
                input.name
            ),
            &input.key_span,
            ErrorCode::SPLIT_TWO_WAY_BINDING.code(),
            related_information,
        );
    }

    fn missing_required_inputs(
        &self,
        id: &str,
        element: DirectiveOwner<'_>,
        directive_name: &str,
        is_component: bool,
        input_aliases: &[String],
    ) {
        let alias_string = input_aliases
            .iter()
            .map(|n| format!("'{n}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let type_ = if is_component {
            "component"
        } else {
            "directive"
        };

        self.push_error(
            id,
            format!(
                "Required input{} {alias_string} from {type_} {directive_name} must be specified.",
                if input_aliases.len() == 1 { "" } else { "s" }
            ),
            &get_tag_name_span(element),
            ErrorCode::MISSING_REQUIRED_INPUTS.code(),
        );
    }

    fn illegal_for_loop_track_access(&self, id: &str, block: &ForLoopBlock, access: &PropertyRead) {
        let message_vars = std::iter::once(&block.item)
            .chain(
                block
                    .context_variables
                    .iter()
                    .filter(|v| v.value == "$index"),
            )
            .map(|v| format!("'{}'", v.name))
            .collect::<Vec<_>>()
            .join(", ");
        self.push_error(
            id,
            format!(
                "Cannot access '{}' inside of a track expression. \
                 Only {message_vars} and properties on the containing component are available to this expression.",
                access.name
            ),
            access.source_span,
            ErrorCode::ILLEGAL_FOR_LOOP_TRACK_ACCESS.code(),
        );
    }

    fn inaccessible_deferred_trigger_element(&self, id: &str, trigger: &DeferredTrigger) {
        let reference = match trigger {
            DeferredTrigger::Hover(t) => t.reference.as_deref(),
            DeferredTrigger::Interaction(t) => t.reference.as_deref(),
            DeferredTrigger::Viewport(t) => t.reference.as_deref(),
            _ => None,
        };
        let message = match reference {
            None => "Trigger cannot find reference. Make sure that the @defer block has a @placeholder with at least one root element node.".to_string(),
            Some(reference) => format!(
                "Trigger cannot find reference \"{reference}\".\nCheck that an element \
                 with #{reference} exists in the same template and it's accessible \
                 from the @defer block.\nDeferred blocks can only access triggers in same view, \
                 a parent embedded view or the root view of the @placeholder block."
            ),
        };
        self.push_error(
            id,
            message,
            trigger.source_span(),
            ErrorCode::INACCESSIBLE_DEFERRED_TRIGGER_ELEMENT.code(),
        );
    }

    fn control_flow_preventing_content_projection(
        &self,
        id: &str,
        category: OutOfBandDiagnosticCategory,
        projection_node: DirectiveOwner<'_>,
        component_name: &str,
        slot_selector: &str,
        control_flow_node: ControlFlowNode<'_>,
        preserves_whitespaces: bool,
    ) {
        let name_span = match control_flow_node {
            ControlFlowNode::IfBlockBranch(n) => &n.name_span,
            ControlFlowNode::SwitchBlockCase(n) => &n.name_span,
            ControlFlowNode::SwitchBlockCaseGroup(n) => &n.name_span,
            ControlFlowNode::ForLoopBlock(n) => &n.name_span,
            ControlFlowNode::ForLoopBlockEmpty(n) => &n.name_span,
            ControlFlowNode::BoundaryBlock(n) => &n.name_span,
        };
        let name_text = name_span.to_string();
        let block_name = match name_text.trim() {
            "" => "block",
            trimmed => trimmed,
        };
        let selector = slot_selector;
        let mut msg = format!(
            "Node matches the \"{selector}\" slot of the \"{component_name}\" component, but will not be projected into the specific slot because the surrounding {block_name} has more than one node at its root. To project the node in the right slot, you can:\n\n\
             1. Wrap the content of the {block_name} block in an <ng-container ngProjectAs=\"{selector}\"> to explicitly target the \"{selector}\" slot. Use this when all nodes in the block should be projected into the same slot.\n\
             2. Split the content of the {block_name} block across multiple {block_name} blocks such that each one only has a single projectable node at its root. Use this when nodes in the block target different slots.\n\
             3. Remove all content from the {block_name} block, except for the node being projected.\n"
        );
        if preserves_whitespaces {
            msg += "\nNote: the host component has `preserveWhitespaces: true` which may cause whitespace to affect content projection.\n";
        }
        msg += "\nThis check can be disabled using the `extendedDiagnostics.checks.controlFlowPreventingContentProjection = \"suppress\"` compiler option.";
        self.push_diagnostic(
            id,
            msg,
            start_source_span(projection_node),
            category,
            Some(ErrorCode::CONTROL_FLOW_PREVENTING_CONTENT_PROJECTION.code()),
            TcbSpanFile::Template,
        );
    }

    fn illegal_write_to_let_declaration(&self, id: &str, node: &AST, target: &LetDeclaration) {
        self.push_error(
            id,
            format!("Cannot assign to @let declaration '{}'.", target.name),
            node.source_span(),
            ErrorCode::ILLEGAL_LET_WRITE.code(),
        );
    }

    fn let_used_before_definition(&self, id: &str, node: &PropertyRead, target: &LetDeclaration) {
        self.push_error(
            id,
            format!(
                "Cannot read @let declaration '{}' before it has been defined.",
                target.name
            ),
            node.source_span,
            ErrorCode::LET_USED_BEFORE_DEFINITION.code(),
        );
    }

    fn conflicting_declaration(&self, id: &str, decl: &LetDeclaration) {
        self.push_error(
            id,
            format!(
                "Cannot declare @let called '{}' as there is another symbol in the template with the same name.",
                decl.name
            ),
            &decl.source_span,
            ErrorCode::CONFLICTING_LET_DECLARATION.code(),
        );
    }

    fn missing_named_template_dependency(&self, id: &str, node: DirectiveOwner<'_>) {
        let name = match node {
            DirectiveOwner::Directive(d) => d.name.as_str(),
            DirectiveOwner::Component(c) => c.component_name.as_str(),
            // Only components and directives are reported; upstream reads the missing
            // `componentName` of any other node as `undefined`.
            DirectiveOwner::Element(_)
            | DirectiveOwner::Template(_)
            | DirectiveOwner::HostElement(_) => "undefined",
        };
        self.push_error(
            id,
            format!(
                "Cannot find name \"{name}\". \
                 Selectorless references are only supported to classes or non-type import statements."
            ),
            start_source_span(node),
            2024, // MISSING_NAMED_TEMPLATE_DEPENDENCY
        );
    }

    fn incorrect_template_dependency_type(&self, id: &str, node: DirectiveOwner<'_>) {
        self.push_error(
            id,
            "Incorrect reference type. Type must be a standalone @Component or @Directive."
                .to_string(),
            start_source_span(node),
            2025, // INCORRECT_NAMED_TEMPLATE_DEPENDENCY_TYPE
        );
    }

    fn unclaimed_directive_binding(
        &self,
        id: &str,
        directive: &Directive,
        node: UnclaimedBinding<'_>,
    ) {
        let (name, span) = match node {
            UnclaimedBinding::BoundAttribute(n) => (&n.name, &n.key_span),
            UnclaimedBinding::TextAttribute(n) => {
                (&n.name, n.key_span.as_ref().unwrap_or(&n.source_span))
            }
            UnclaimedBinding::BoundEvent(n) => (&n.name, &n.key_span),
        };
        self.push_error(
            id,
            format!(
                "Directive {} does not have an input or output named \"{name}\". \
                 Bindings to directives must target existing inputs or outputs.",
                directive.name
            ),
            span,
            8018, // UNCLAIMED_DIRECTIVE_BINDING
        );
    }

    fn defer_implicit_trigger_missing_placeholder(&self, id: &str, trigger: &DeferredTrigger) {
        self.push_error(
            id,
            "Trigger with no target can only be placed on an @defer that has a @placeholder block"
                .to_string(),
            trigger.source_span(),
            ErrorCode::DEFER_IMPLICIT_TRIGGER_MISSING_PLACEHOLDER.code(),
        );
    }

    fn defer_implicit_trigger_invalid_placeholder(&self, id: &str, trigger: &DeferredTrigger) {
        self.push_error(
            id,
            "Trigger with no target can only be placed on an @defer that has a \
             @placeholder block with exactly one root element node"
                .to_string(),
            trigger.source_span(),
            ErrorCode::DEFER_IMPLICIT_TRIGGER_INVALID_PLACEHOLDER.code(),
        );
    }

    fn form_field_unsupported_binding(&self, id: &str, node: FormFieldBinding<'_>) {
        let (message, span) = match node {
            FormFieldBinding::BoundAttribute(node) => {
                let name = match node.type_ {
                    BindingType::Property => format!("[{}]", node.name),
                    BindingType::Attribute => format!("[attr.{}]", node.name),
                    BindingType::TwoWay => format!("[({})]", node.name),
                    // We shouldn't hit this, but we have this logic as a fallback.
                    _ => node.name.clone(),
                };
                (
                    format!(
                        "Binding to '{name}' is not allowed on nodes using the '[formField]' directive"
                    ),
                    &node.source_span,
                )
            }
            FormFieldBinding::TextAttribute(node) => (
                format!(
                    "Setting the '{}' attribute is not allowed on nodes using the '[formField]' directive",
                    node.name
                ),
                &node.source_span,
            ),
        };

        self.push_error(
            id,
            message,
            span,
            ErrorCode::FORM_FIELD_UNSUPPORTED_BINDING.code(),
        );
    }

    fn multiple_matching_components(
        &self,
        id: &str,
        element: &Element,
        component_names: &[String],
    ) {
        let names = component_names
            .iter()
            .map(|n| format!("'{n}'"))
            .collect::<Vec<_>>()
            .join(", ");
        self.push_error(
            id,
            format!(
                "Multiple components match node with tagname {}: {names}.",
                element.name
            ),
            &element.start_source_span,
            ErrorCode::MULTIPLE_MATCHING_COMPONENTS.code(),
        );
    }

    fn conflicting_host_directive_binding(
        &self,
        id: &str,
        node: DirectiveOwner<'_>,
        directive_name: &str,
        kind: InputOrOutputKind,
        class_property_name: &str,
        aliases: &[String],
    ) {
        let (capitalized_kind, lowercase_kind) = match kind {
            InputOrOutputKind::Input => ("Input", "input"),
            InputOrOutputKind::Output => ("Output", "output"),
        };
        let aliases = aliases
            .iter()
            .map(|a| format!("\"{a}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let message = format!(
            "{capitalized_kind} declared in {directive_name}.{class_property_name} \
             is exposed under the following conflicting names: {aliases}. \
             An {lowercase_kind} can only be exposed under a single name."
        );

        self.push_error(
            id,
            message,
            &get_tag_name_span(node),
            ErrorCode::CONFLICTING_HOST_DIRECTIVE_BINDING.code(),
        );
    }
}

#[cfg(test)]
mod tests {
    use ng_template_parser::r3_ast::{DeferredTriggerKind, Node};
    use ng_template_parser::{parse_template, ParseTemplateOptions};

    use super::*;

    fn parse(template: &str) -> Vec<Node> {
        let parsed = parse_template(template, "test.html", &ParseTemplateOptions::default());
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        parsed.nodes
    }

    fn element(node: &Node) -> &Element {
        let Node::Element(element) = node else {
            panic!("expected an element, got {node:?}");
        };
        element
    }

    fn pipe(node: &Node) -> BindingPipe {
        nth_pipe(node, 0)
    }

    /// The pipe of the `index`-th expression interpolated in `node`.
    fn nth_pipe(node: &Node, index: usize) -> BindingPipe {
        let Node::BoundText(text) = node else {
            panic!("expected bound text, got {node:?}");
        };
        let AST::Interpolation(interpolation) = &text.value.ast else {
            panic!("expected an interpolation");
        };
        let AST::BindingPipe(pipe) = &interpolation.expressions[index] else {
            panic!("expected a pipe");
        };
        pipe.clone()
    }

    fn single(recorder: &OutOfBandDiagnosticRecorderImpl) -> Diagnostic {
        let mut diagnostics = recorder.diagnostics();
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        diagnostics.remove(0)
    }

    #[test]
    fn error_reports_code_8000_on_the_absolute_span() {
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.error("tcb1", "Something failed", AbsoluteSourceSpan::new(3, 9));
        assert_eq!(
            single(&recorder),
            Diagnostic {
                type_check_id: "tcb1".to_string(),
                category: OutOfBandDiagnosticCategory::Error,
                code: Some(8000),
                message: "Something failed".to_string(),
                start: 3,
                end: 9,
                file: TcbSpanFile::Class,
                source_file_path: None,
                related_information: Vec::new(),
            }
        );
    }

    #[test]
    fn missing_reference_target_uses_the_trimmed_value_and_its_span() {
        let template = r#"<div #a="foo "></div>"#;
        let nodes = parse(template);
        let r#ref = &element(&nodes[0]).references[0];
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.missing_reference_target("tcb1", r#ref);
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.code, Some(8003));
        assert_eq!(
            diagnostic.message,
            "No directive found with exportAs 'foo'."
        );
        assert_eq!(&template[diagnostic.start..diagnostic.end], "foo ");
    }

    #[test]
    fn pipe_diagnostics() {
        let template = "{{ value | foo }}{{ value | bar }}{{ value | baz }}";
        let nodes = parse(template);
        let (foo, bar, baz) = (
            nth_pipe(&nodes[0], 0),
            nth_pipe(&nodes[0], 1),
            nth_pipe(&nodes[0], 2),
        );
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.missing_pipe("tcb1", &foo, true);
        recorder.deferred_pipe_used_eagerly("tcb1", &bar, None, None);
        recorder.deferred_pipe_used_eagerly(
            "tcb1",
            &baz,
            Some("main"),
            Some(&["a".to_string(), "b".to_string()]),
        );
        let diagnostics = recorder.diagnostics();
        assert_eq!(diagnostics.len(), 3);
        assert_eq!(diagnostics[0].code, Some(8004));
        assert_eq!(diagnostics[0].message, "No pipe found with name 'foo'.");
        assert_eq!(&template[diagnostics[0].start..diagnostics[0].end], "foo");
        assert_eq!(diagnostics[1].code, Some(8012));
        assert_eq!(
            diagnostics[1].message,
            "Pipe 'bar' was imported via `@Component.deferredImports`, but was used outside of a \
             `@defer` block in a template. To fix this, either use the 'bar' pipe inside of a \
             `@defer` block or import this dependency using the `@Component.imports` field."
        );
        assert_eq!(
            diagnostics[2].message,
            "Pipe 'baz' was imported via `@Component.deferredImports` under block 'a, b', but is \
             used in a `@defer` block configured for 'main'. To fix this, add 'baz' to \
             'deferredImports.main'."
        );
    }

    #[test]
    fn pipe_diagnostics_are_recorded_once_per_node() {
        let template = "{{ value | foo }}";
        let nodes = parse(template);
        let foo = pipe(&nodes[0]);
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.missing_pipe("tcb1", &foo, true);
        // A clone is the same node to the recorder (the TCB generator may visit a copy).
        recorder.missing_pipe("tcb1", &foo.clone(), true);
        recorder.deferred_pipe_used_eagerly("tcb1", &foo, None, None);
        assert_eq!(single(&recorder).code, Some(8004));

        // The same spans in another type check block are another node.
        recorder.missing_pipe("tcb2", &foo, true);
        assert_eq!(recorder.diagnostics().len(), 2);
    }

    #[test]
    fn missing_pipe_suggests_common_pipes() {
        let template = "{{ value | async }}{{ value | date }}";
        let nodes = parse(template);
        let (async_pipe, date_pipe) = (nth_pipe(&nodes[0], 0), nth_pipe(&nodes[0], 1));
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.missing_pipe("tcb1", &async_pipe, true);
        recorder.missing_pipe("tcb1", &date_pipe, false);
        let diagnostics = recorder.diagnostics();
        assert_eq!(diagnostics.len(), 2);
        assert_eq!(diagnostics[0].code, Some(8004));
        assert_eq!(
            diagnostics[0].message,
            "No pipe found with name 'async'.\n\
             To fix this, import the \"AsyncPipe\" class from \"@angular/common\" \
             and add it to the \"imports\" array of the component."
        );
        assert_eq!(diagnostics[1].code, Some(8004));
        assert_eq!(
            diagnostics[1].message,
            "No pipe found with name 'date'.\n\
             To fix this, import the \"DatePipe\" class from \"@angular/common\" \
             and add it to the \"imports\" array of the module declaring the component."
        );
    }

    #[test]
    fn missing_required_inputs_highlights_the_tag_name() {
        let template = "<my-comp></my-comp><ng-template></ng-template>";
        let nodes = parse(template);
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.missing_required_inputs(
            "tcb1",
            DirectiveOwner::Element(element(&nodes[0])),
            "MyComp",
            true,
            &["a".to_string()],
        );
        let Node::Template(template_node) = &nodes[1] else {
            panic!("expected a template");
        };
        recorder.missing_required_inputs(
            "tcb1",
            DirectiveOwner::Template(template_node),
            "MyDir",
            false,
            &["a".to_string(), "b".to_string()],
        );
        let diagnostics = recorder.diagnostics();
        assert_eq!(diagnostics[0].code, Some(8008));
        assert_eq!(
            diagnostics[0].message,
            "Required input 'a' from component MyComp must be specified."
        );
        assert_eq!(
            &template[diagnostics[0].start..diagnostics[0].end],
            "my-comp"
        );
        assert_eq!(
            diagnostics[1].message,
            "Required inputs 'a', 'b' from directive MyDir must be specified."
        );
        assert_eq!(
            &template[diagnostics[1].start..diagnostics[1].end],
            "<ng-template>"
        );
    }

    #[test]
    fn suboptimal_type_inference_is_a_warning_on_the_implicit_variable() {
        let template = r#"<ng-template let-a="x" let-b let-c="y"></ng-template>"#;
        let nodes = parse(template);
        let Node::Template(template_node) = &nodes[0] else {
            panic!("expected a template");
        };
        let variables: Vec<&Variable> = template_node.variables.iter().collect();
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.suboptimal_type_inference("tcb1", &variables);
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.category, OutOfBandDiagnosticCategory::Warning);
        assert_eq!(diagnostic.code, Some(10002));
        assert_eq!(
            diagnostic.message,
            "This structural directive supports advanced type inference, but the current compiler \
             configuration prevents its usage. The variable 'b' (and 2 others) will have type \
             'any' as a result.\n\nConsider enabling the 'strictTemplates' option in your \
             tsconfig.json for better type inference within this template."
        );
        assert_eq!(&template[diagnostic.start..diagnostic.end], "b");
    }

    #[test]
    fn illegal_for_loop_track_access_lists_the_item_and_index() {
        let template = "@for (item of items; track foo) {}";
        let nodes = parse(template);
        let Node::ForLoopBlock(block) = &nodes[0] else {
            panic!("expected a for loop");
        };
        let AST::PropertyRead(access) = &block.track_by.as_ref().unwrap().ast else {
            panic!("expected a property read");
        };
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.illegal_for_loop_track_access("tcb1", block, access);
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.code, Some(8009));
        assert_eq!(
            diagnostic.message,
            "Cannot access 'foo' inside of a track expression. Only 'item', '$index' and \
             properties on the containing component are available to this expression."
        );
        assert_eq!(&template[diagnostic.start..diagnostic.end], "foo");
    }

    #[test]
    fn inaccessible_deferred_trigger_element_mentions_the_reference() {
        let template = "@defer (on hover(trigger)) {}";
        let nodes = parse(template);
        let Node::DeferredBlock(block) = &nodes[0] else {
            panic!("expected a defer block");
        };
        let trigger = block.triggers.get(DeferredTriggerKind::Hover).unwrap();
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.inaccessible_deferred_trigger_element("tcb1", trigger);
        recorder.defer_implicit_trigger_missing_placeholder("tcb1", trigger);
        let diagnostics = recorder.diagnostics();
        assert_eq!(diagnostics[0].code, Some(8010));
        assert_eq!(
            diagnostics[0].message,
            "Trigger cannot find reference \"trigger\".\nCheck that an element with #trigger \
             exists in the same template and it's accessible from the @defer block.\nDeferred \
             blocks can only access triggers in same view, a parent embedded view or the root \
             view of the @placeholder block."
        );
        assert_eq!(
            (diagnostics[0].start, diagnostics[0].end),
            (
                trigger.source_span().start.offset,
                trigger.source_span().end.offset
            )
        );
        assert_eq!(diagnostics[1].code, Some(8019));
    }

    #[test]
    fn control_flow_preventing_content_projection_names_the_block() {
        let template = "@if (a) {<div></div><span></span>}";
        let nodes = parse(template);
        let Node::IfBlock(block) = &nodes[0] else {
            panic!("expected an if block");
        };
        let branch = &block.branches[0];
        let div = element(&branch.children[0]);
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.control_flow_preventing_content_projection(
            "tcb1",
            OutOfBandDiagnosticCategory::Warning,
            DirectiveOwner::Element(div),
            "MyComp",
            "div",
            ControlFlowNode::IfBlockBranch(branch),
            true,
        );
        let diagnostic = single(&recorder);
        let block_name = branch.name_span.to_string().trim().to_string();
        assert!(!block_name.is_empty());
        assert_eq!(diagnostic.category, OutOfBandDiagnosticCategory::Warning);
        assert_eq!(diagnostic.code, Some(8011));
        assert_eq!(
            diagnostic.message,
            format!(
                "Node matches the \"div\" slot of the \"MyComp\" component, but will not be projected into the specific slot because the surrounding {block_name} has more than one node at its root. To project the node in the right slot, you can:\n\n\
                 1. Wrap the content of the {block_name} block in an <ng-container ngProjectAs=\"div\"> to explicitly target the \"div\" slot. Use this when all nodes in the block should be projected into the same slot.\n\
                 2. Split the content of the {block_name} block across multiple {block_name} blocks such that each one only has a single projectable node at its root. Use this when nodes in the block target different slots.\n\
                 3. Remove all content from the {block_name} block, except for the node being projected.\n\
                 \nNote: the host component has `preserveWhitespaces: true` which may cause whitespace to affect content projection.\n\
                 \nThis check can be disabled using the `extendedDiagnostics.checks.controlFlowPreventingContentProjection = \"suppress\"` compiler option."
            )
        );
        assert_eq!(&template[diagnostic.start..diagnostic.end], "<div>");
    }

    fn directive_meta(
        name: &str,
        is_component: bool,
        node_name_span: Option<AbsoluteSourceSpan>,
        node_file_path: Option<&str>,
    ) -> TcbDirectiveMetadata {
        TcbDirectiveMetadata {
            r#ref: ng_typecheck::api::TcbReferenceMetadata {
                name: name.to_string(),
                module_name: None,
                is_local: true,
                unexported_diagnostic: None,
                key: name.to_string(),
                node_name_span,
                node_file_path: node_file_path.map(str::to_string),
            },
            name: name.to_string(),
            selector: None,
            is_component,
            is_generic: false,
            is_structural: false,
            is_standalone: true,
            is_explicitly_deferred: false,
            deferred_blocks: None,
            preserve_whitespaces: false,
            export_as: None,
            match_source: ng_template_parser::render3::view::t2_api::MatchSource::Selector,
            type_parameters: None,
            inputs: Default::default(),
            outputs: Default::default(),
            requires_inline_type_ctor: false,
            ng_template_guards: Vec::new(),
            has_ng_template_context_guard: false,
            has_ng_field_directive: false,
            coerced_input_fields: Default::default(),
            restricted_input_fields: Default::default(),
            string_literal_input_fields: Default::default(),
            undeclared_input_fields: Default::default(),
            public_methods: Default::default(),
            ng_content_selectors: None,
            animation_trigger_names: None,
        }
    }

    #[test]
    fn split_two_way_binding_reports_code_8007_on_key_span() {
        let template = r#"<child-cmp [(value)]="val"></child-cmp>"#;
        let nodes = parse(template);
        let el = element(&nodes[0]);
        let input = &el.inputs[0];
        let output = &el.outputs[0];
        let child_cmp = directive_meta(
            "ChildCmp",
            true,
            Some(AbsoluteSourceSpan::new(100, 108)),
            Some("/test.ts"),
        );
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.split_two_way_binding(
            "tcb1",
            input,
            output,
            &child_cmp,
            OutputConsumer::Element(el),
        );
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.code, Some(8007));
        assert_eq!(
            diagnostic.message,
            "The property and event halves of the two-way binding 'value' are not bound \
             to the same target.\n            \
             Find more at https://angular.dev/guide/templates/two-way-binding"
        );
        assert_eq!(&template[diagnostic.start..diagnostic.end], "value");
        assert_eq!(diagnostic.related_information.len(), 2);
        assert_eq!(
            diagnostic.related_information[0],
            DiagnosticRelatedInformation {
                message: "The property half of the binding is to the 'ChildCmp' component."
                    .to_string(),
                start: 100,
                end: 108,
                source_file_path: Some("/test.ts".to_string()),
                file: TcbSpanFile::Class,
            }
        );
        let el_related = &diagnostic.related_information[1];
        assert_eq!(
            el_related.message,
            "The event half of the binding is to a native event called 'value' on the <child-cmp> DOM element.\n \n Are you missing an output declaration called 'valueChange'?"
        );
        assert_eq!(&template[el_related.start..el_related.end], "child-cmp");
        assert_eq!(el_related.source_file_path, None);
        assert_eq!(el_related.file, TcbSpanFile::Template);
    }

    #[test]
    fn split_two_way_binding_element_omits_output_hint_for_declaration_file() {
        let template = r#"<child-cmp [(value)]="val"></child-cmp>"#;
        let nodes = parse(template);
        let el = element(&nodes[0]);
        let input = &el.inputs[0];
        let output = &el.outputs[0];
        let child_cmp = directive_meta(
            "ChildCmp",
            true,
            Some(AbsoluteSourceSpan::new(10, 18)),
            Some("/lib/child.d.ts"),
        );
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.split_two_way_binding(
            "tcb1",
            input,
            output,
            &child_cmp,
            OutputConsumer::Element(el),
        );
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.related_information.len(), 2);
        assert_eq!(
            diagnostic.related_information[1].message,
            "The event half of the binding is to a native event called 'value' on the <child-cmp> DOM element."
        );
    }

    #[test]
    fn split_two_way_binding_reports_related_information_for_two_directives() {
        let template = r#"<child-cmp [(value)]="val"></child-cmp>"#;
        let nodes = parse(template);
        let el = element(&nodes[0]);
        let input = &el.inputs[0];
        let output = &el.outputs[0];
        let child_cmp = directive_meta(
            "ChildCmp",
            true,
            Some(AbsoluteSourceSpan::new(100, 108)),
            Some("/test.ts"),
        );
        let child_dir = directive_meta(
            "ChildCmpDir",
            false,
            Some(AbsoluteSourceSpan::new(50, 61)),
            Some("/dir.ts"),
        );
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.split_two_way_binding(
            "tcb1",
            input,
            output,
            &child_cmp,
            OutputConsumer::Directive(&child_dir),
        );
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.code, Some(8007));
        assert_eq!(&template[diagnostic.start..diagnostic.end], "value");
        assert_eq!(
            diagnostic.related_information,
            vec![
                DiagnosticRelatedInformation {
                    message: "The property half of the binding is to the 'ChildCmp' component."
                        .to_string(),
                    start: 100,
                    end: 108,
                    source_file_path: Some("/test.ts".to_string()),
                    file: TcbSpanFile::Class,
                },
                DiagnosticRelatedInformation {
                    message: "The event half of the binding is to the 'ChildCmpDir' directive."
                        .to_string(),
                    start: 50,
                    end: 61,
                    source_file_path: Some("/dir.ts".to_string()),
                    file: TcbSpanFile::Class,
                },
            ]
        );
    }

    #[test]
    fn split_two_way_binding_skips_missing_directive_location() {
        let template = r#"<input [(value)]="val">"#;
        let nodes = parse(template);
        let el = element(&nodes[0]);
        let input = &el.inputs[0];
        let output = &el.outputs[0];
        let dummy_dir = directive_meta("DummyDir", false, None, None);
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.split_two_way_binding(
            "tcb1",
            input,
            output,
            &dummy_dir,
            OutputConsumer::Element(el),
        );
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.related_information.len(), 1);
        assert_eq!(
            &template
                [diagnostic.related_information[0].start..diagnostic.related_information[0].end],
            "input"
        );
    }

    #[test]
    fn split_two_way_binding_end_to_end_component_and_element() {
        let source = r#"
import {Component, Input, NgModule} from '@angular/core';

@Component({
  selector: 'test',
  template: '<child-cmp [(value)]="counterValue"></child-cmp>',
  standalone: false,
})
export class TestCmp {
  counterValue = 0;
}

@Component({
  selector: 'child-cmp',
  template: '',
  standalone: false,
})
export class ChildCmp {
  @Input() value = 0;
}

@NgModule({
  declarations: [TestCmp, ChildCmp],
})
export class Module {}
"#;
        let output = crate::transform_component_file_with_diagnostics(
            source,
            "/test.ts",
            crate::TransformOptions {
                option_diagnostics: Some(Vec::new()),
                ..Default::default()
            },
            false,
        )
        .expect("transform failed");
        assert_eq!(output.diagnostics.len(), 1, "{:?}", output.diagnostics);
        let diag = &output.diagnostics[0];
        assert_eq!(diag.code, 8007);
        let span = diag.span.expect("span");
        assert_eq!(&source[span.start as usize..span.end as usize], "value");
        assert_eq!(diag.related_information.len(), 2);
        let r0 = &diag.related_information[0];
        assert_eq!(r0.file_path, "/test.ts");
        assert_eq!(
            &source[r0.span.start as usize..r0.span.end as usize],
            "ChildCmp"
        );
        assert_eq!(
            r0.message_text,
            "The property half of the binding is to the 'ChildCmp' component."
        );
        let r1 = &diag.related_information[1];
        assert_eq!(r1.file_path, "/test.ts");
        assert_eq!(
            &source[r1.span.start as usize..r1.span.end as usize],
            "child-cmp"
        );
        assert_eq!(
            r1.message_text,
            "The event half of the binding is to a native event called 'value' on the <child-cmp> DOM element.\n \n Are you missing an output declaration called 'valueChange'?"
        );
    }

    #[test]
    fn split_two_way_binding_end_to_end_different_directives() {
        let source = r#"
import {Component, Input, NgModule, Output, Directive} from '@angular/core';

@Component({
  selector: 'test',
  template: '<child-cmp [(value)]="counterValue"></child-cmp>',
  standalone: false,
})
export class TestCmp {
  counterValue = 0;
}

@Directive({
  selector: 'child-cmp',
  standalone: false,
})
export class ChildCmpDir {
  @Output() valueChange: any;
}

@Component({
  selector: 'child-cmp',
  template: '',
  standalone: false,
})
export class ChildCmp {
  @Input() value = 0;
}

@NgModule({
  declarations: [TestCmp, ChildCmp, ChildCmpDir],
})
export class Module {}
"#;
        let output = crate::transform_component_file_with_diagnostics(
            source,
            "/test.ts",
            crate::TransformOptions {
                option_diagnostics: Some(Vec::new()),
                ..Default::default()
            },
            false,
        )
        .expect("transform failed");
        assert_eq!(output.diagnostics.len(), 1, "{:?}", output.diagnostics);
        let diag = &output.diagnostics[0];
        assert_eq!(diag.code, 8007);
        let span = diag.span.expect("span");
        assert_eq!(&source[span.start as usize..span.end as usize], "value");
        assert_eq!(diag.related_information.len(), 2);
        let r0 = &diag.related_information[0];
        assert_eq!(r0.file_path, "/test.ts");
        assert_eq!(
            &source[r0.span.start as usize..r0.span.end as usize],
            "ChildCmp"
        );
        assert_eq!(
            r0.message_text,
            "The property half of the binding is to the 'ChildCmp' component."
        );
        let r1 = &diag.related_information[1];
        assert_eq!(r1.file_path, "/test.ts");
        assert_eq!(
            &source[r1.span.start as usize..r1.span.end as usize],
            "ChildCmpDir"
        );
        assert_eq!(
            r1.message_text,
            "The event half of the binding is to the 'ChildCmpDir' directive."
        );
    }

    #[test]
    fn form_field_unsupported_binding_messages() {
        let template = r#"<input [value]="x" [attr.foo]="y" [(checked)]="z" type="text">"#;
        let nodes = parse(template);
        let input = element(&nodes[0]);
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.form_field_unsupported_binding(
            "tcb1",
            FormFieldBinding::BoundAttribute(&input.inputs[0]),
        );
        recorder.form_field_unsupported_binding(
            "tcb1",
            FormFieldBinding::BoundAttribute(&input.inputs[1]),
        );
        recorder.form_field_unsupported_binding(
            "tcb1",
            FormFieldBinding::BoundAttribute(&input.inputs[2]),
        );
        recorder.form_field_unsupported_binding(
            "tcb1",
            FormFieldBinding::TextAttribute(&input.attributes[0]),
        );
        let messages: Vec<_> = recorder
            .diagnostics()
            .into_iter()
            .map(|d| {
                assert_eq!(d.code, Some(8022));
                d.message
            })
            .collect();
        assert_eq!(
            messages,
            [
                "Binding to '[value]' is not allowed on nodes using the '[formField]' directive",
                "Binding to '[attr.foo]' is not allowed on nodes using the '[formField]' directive",
                "Binding to '[(checked)]' is not allowed on nodes using the '[formField]' directive",
                "Setting the 'type' attribute is not allowed on nodes using the '[formField]' directive",
            ]
        );
    }

    #[test]
    fn let_declaration_diagnostics() {
        let template = "@let foo = 1; {{ foo }}";
        let nodes = parse(template);
        let Node::LetDeclaration(decl) = &nodes[0] else {
            panic!("expected a let declaration");
        };
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.conflicting_declaration("tcb1", decl);
        recorder.illegal_write_to_let_declaration("tcb1", &decl.value.ast, decl);
        let diagnostics = recorder.diagnostics();
        assert_eq!(diagnostics[0].code, Some(8017));
        assert_eq!(
            diagnostics[0].message,
            "Cannot declare @let called 'foo' as there is another symbol in the template with the same name."
        );
        assert_eq!(diagnostics[1].code, Some(8015));
        assert_eq!(
            diagnostics[1].message,
            "Cannot assign to @let declaration 'foo'."
        );
        assert_eq!(&template[diagnostics[1].start..diagnostics[1].end], "1");
    }

    #[test]
    fn multiple_matching_components_lists_the_names() {
        let template = "<my-comp></my-comp>";
        let nodes = parse(template);
        let comp = element(&nodes[0]);
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.multiple_matching_components("tcb1", comp, &["A".to_string(), "B".to_string()]);
        let diagnostic = single(&recorder);
        assert_eq!(diagnostic.code, Some(8023));
        assert_eq!(
            diagnostic.message,
            "Multiple components match node with tagname my-comp: 'A', 'B'."
        );
        assert_eq!(&template[diagnostic.start..diagnostic.end], "<my-comp>");
    }

    #[test]
    fn conflicting_host_directive_binding_reports_code_8024_on_tag_name() {
        let template = "<my-comp></my-comp><ng-template></ng-template>";
        let nodes = parse(template);
        let recorder = OutOfBandDiagnosticRecorderImpl::new();
        recorder.conflicting_host_directive_binding(
            "tcb1",
            DirectiveOwner::Element(element(&nodes[0])),
            "DuplicateHostDir",
            InputOrOutputKind::Input,
            "inp",
            &["foo".to_string(), "alias".to_string()],
        );
        let Node::Template(template_node) = &nodes[1] else {
            panic!("expected a template");
        };
        recorder.conflicting_host_directive_binding(
            "tcb1",
            DirectiveOwner::Template(template_node),
            "DuplicateHostDir",
            InputOrOutputKind::Output,
            "myEvent",
            &["myEvent".to_string(), "alias".to_string()],
        );
        let diagnostics = recorder.diagnostics();
        assert_eq!(diagnostics.len(), 2);
        assert_eq!(diagnostics[0].code, Some(8024));
        assert_eq!(
            diagnostics[0].message,
            "Input declared in DuplicateHostDir.inp is exposed under the following conflicting names: \"foo\", \"alias\". An input can only be exposed under a single name."
        );
        assert_eq!(
            &template[diagnostics[0].start..diagnostics[0].end],
            "my-comp"
        );
        assert_eq!(diagnostics[1].code, Some(8024));
        assert_eq!(
            diagnostics[1].message,
            "Output declared in DuplicateHostDir.myEvent is exposed under the following conflicting names: \"myEvent\", \"alias\". An output can only be exposed under a single name."
        );
        assert_eq!(
            &template[diagnostics[1].start..diagnostics[1].end],
            "<ng-template>"
        );
    }
}
