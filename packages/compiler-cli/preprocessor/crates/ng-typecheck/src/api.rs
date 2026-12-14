//! The metadata and environment the type check block generator consumes (upstream
//! `typecheck/api.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/api.ts

use std::collections::{HashMap, HashSet};

use ng_template_parser::core::SchemaMetadata;
use ng_template_parser::expression_parser::ast::AbsoluteSourceSpan;
use ng_template_parser::property_mapping::{
    ClassPropertyMapping, ClassPropertyName, InputOrOutput, IsInputOrOutput,
};
use ng_template_parser::render3::view::t2_api::{
    BoundTarget, DirectiveMeta, LegacyAnimationTriggerNames, MatchSource,
};

use crate::ops::codegen::TcbExpr;

/// Upstream `TypeCtorMetadata`.
#[derive(Debug, Clone)]
pub struct TypeCtorMetadata {
    /// The name of the requested type constructor function.
    pub fn_name: String,
    /// Whether to generate a body for the function or not.
    pub body: bool,
    /// Input, output, and query field names in the type which should be included as constructor
    /// input (upstream `fields.inputs`).
    pub fields_inputs: ClassPropertyMapping<TcbInputMapping>,
    /// Field names which have type coercion enabled.
    pub coerced_input_fields: HashSet<String>,
}

/// Upstream `TcbReferenceMetadata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcbReferenceMetadata {
    /// The name of the class.
    pub name: String,
    /// The module path where the symbol is located, or `None` if local/ambient.
    pub module_name: Option<String>,
    /// True if the symbol successfully emitted locally (no external import required).
    pub is_local: bool,
    /// If the reference could not be externally emitted, this string holds the diagnostic reason
    /// why.
    pub unexported_diagnostic: Option<String>,
    /// Key used to uniquely identify the target of this reference.
    pub key: TcbReferenceKey,
    /// The `AbsoluteSourceSpan` of the target's node name, if available.
    pub node_name_span: Option<AbsoluteSourceSpan>,
    /// The absolute path to the file containing the reference node, if available.
    pub node_file_path: Option<String>,
}

/// Upstream `TcbReferenceKey` (a branded string).
pub type TcbReferenceKey = String;

/// Upstream `TcbTypeParameter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcbTypeParameter {
    pub name: String,
    pub representation: String,
    pub representation_with_default: String,
}

/// Upstream `TcbInputMapping`: an `InputOrOutput` that knows whether it is required and its
/// transform type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcbInputMapping {
    pub class_property_name: ClassPropertyName,
    pub binding_property_name: String,
    pub is_signal: bool,
    pub required: bool,
    /// AST-free string representation of the transform type of the input, if available.
    pub transform_type: Option<String>,
}

impl IsInputOrOutput for TcbInputMapping {
    fn class_property_name(&self) -> &str {
        &self.class_property_name
    }
    fn binding_property_name(&self) -> &str {
        &self.binding_property_name
    }
    fn is_signal(&self) -> bool {
        self.is_signal
    }
}

impl From<InputOrOutput> for TcbInputMapping {
    fn from(io: InputOrOutput) -> Self {
        Self {
            class_property_name: io.class_property_name,
            binding_property_name: io.binding_property_name,
            is_signal: io.is_signal,
            required: false,
            transform_type: None,
        }
    }
}

/// Upstream `TcbPipeMetadata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcbPipeMetadata {
    pub name: String,
    pub r#ref: TcbReferenceMetadata,
    pub is_explicitly_deferred: bool,
    pub deferred_blocks: Option<HashSet<String>>,
}

/// Represents the type of a template guard (upstream `TemplateGuardMeta['type']`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateGuardType {
    /// A call to the template guard function is emitted so that its return type can result in
    /// narrowing of the input type.
    Invocation,
    /// The input binding expression itself is used as template guard.
    Binding,
}

/// Metadata that describes a template guard for one of the directive's inputs (upstream
/// `TemplateGuardMeta`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateGuardMeta {
    /// The input name that this guard should be applied to.
    pub input_name: String,
    /// Represents the type of the template guard.
    pub r#type: TemplateGuardType,
}

/// Upstream `TcbDirectiveMetadata`.
#[derive(Debug, Clone)]
pub struct TcbDirectiveMetadata {
    pub r#ref: TcbReferenceMetadata,
    pub name: String,
    pub selector: Option<String>,
    pub is_component: bool,
    pub is_generic: bool,
    pub is_structural: bool,
    pub is_standalone: bool,
    pub is_explicitly_deferred: bool,
    pub deferred_blocks: Option<HashSet<String>>,
    pub preserve_whitespaces: bool,
    pub export_as: Option<Vec<String>>,
    pub match_source: MatchSource,
    /// Type parameters of the directive, if available.
    pub type_parameters: Option<Vec<TcbTypeParameter>>,
    pub inputs: ClassPropertyMapping<TcbInputMapping>,
    pub outputs: ClassPropertyMapping<InputOrOutput>,
    pub requires_inline_type_ctor: bool,
    pub ng_template_guards: Vec<TemplateGuardMeta>,
    pub has_ng_template_context_guard: bool,
    pub has_ng_field_directive: bool,
    pub coerced_input_fields: HashSet<ClassPropertyName>,
    pub restricted_input_fields: HashSet<ClassPropertyName>,
    pub string_literal_input_fields: HashSet<ClassPropertyName>,
    pub undeclared_input_fields: HashSet<ClassPropertyName>,
    pub public_methods: HashSet<String>,
    pub ng_content_selectors: Option<Vec<String>>,
    pub animation_trigger_names: Option<LegacyAnimationTriggerNames>,
}

impl DirectiveMeta for TcbDirectiveMetadata {
    type Input = TcbInputMapping;

    fn name(&self) -> &str {
        &self.name
    }
    fn ref_key(&self) -> &str {
        &self.r#ref.key
    }
    fn selector(&self) -> Option<&str> {
        self.selector.as_deref()
    }
    fn is_component(&self) -> bool {
        self.is_component
    }
    fn inputs(&self) -> &ClassPropertyMapping<TcbInputMapping> {
        &self.inputs
    }
    fn outputs(&self) -> &ClassPropertyMapping<InputOrOutput> {
        &self.outputs
    }
    fn export_as(&self) -> Option<&[String]> {
        self.export_as.as_deref()
    }
    fn is_structural(&self) -> bool {
        self.is_structural
    }
    fn ng_content_selectors(&self) -> Option<&[String]> {
        self.ng_content_selectors.as_deref()
    }
    fn preserve_whitespaces(&self) -> bool {
        self.preserve_whitespaces
    }
    fn animation_trigger_names(&self) -> Option<&LegacyAnimationTriggerNames> {
        self.animation_trigger_names.as_ref()
    }
    fn match_source(&self) -> MatchSource {
        self.match_source
    }
    fn with_inputs_and_outputs(
        &self,
        inputs: ClassPropertyMapping<TcbInputMapping>,
        outputs: ClassPropertyMapping<InputOrOutput>,
    ) -> Self {
        Self {
            inputs,
            outputs,
            ..self.clone()
        }
    }
}

/// Upstream `TcbComponentMetadata`.
#[derive(Debug, Clone)]
pub struct TcbComponentMetadata {
    pub r#ref: TcbReferenceMetadata,
    pub type_parameters: Option<Vec<TcbTypeParameter>>,
    pub type_arguments: Option<Vec<String>>,
}

/// Upstream `TcbTypeCheckBlockMetadata`.
pub struct TcbTypeCheckBlockMetadata<'a> {
    pub id: TypeCheckId,
    pub bound_target: &'a dyn BoundTarget<'a, TcbDirectiveMetadata>,
    pub pipes: Option<&'a HashMap<String, TcbPipeMetadata>>,
    pub schemas: Vec<SchemaMetadata>,
    pub is_standalone: bool,
    pub preserve_whitespaces: bool,
    /// How the offsets of the template's and host bindings' spans are written into the block's
    /// span comments. Not in upstream, whose spans already hold the offsets it writes (see
    /// [`TcbSpanOffsets`]).
    pub span_offsets: &'a dyn TcbSpanOffsets,
}

/// The text a span the type check block records points into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcbSpanFile {
    /// The text the template was parsed from: the component's file for a template literal lexed
    /// in place in it, else the template's own text (a `templateUrl` file, or the string an
    /// inline template evaluated to).
    Template,
    /// The TypeScript file declaring the class, which its host bindings are parsed from.
    Class,
}

/// Re-expresses the offsets of the spans a type check block records (its `/*start,end*/` span
/// comments) in the unit upstream records them in.
///
/// Upstream's template and host binding spans are offsets into JavaScript strings, so they count
/// UTF-16 code units, and its span comments carry them as they are. The template parser here
/// indexes Rust strings, so its spans are UTF-8 byte offsets into the text they were parsed from;
/// an implementation maps such an offset into `file` to the offset upstream would hold.
pub trait TcbSpanOffsets {
    fn tcb_offset(&self, file: TcbSpanFile, offset: usize) -> usize;
}

/// Records the parser's UTF-8 byte offsets as they are, which equal upstream's offsets for ASCII
/// text (all of upstream's specs).
#[derive(Debug, Clone, Copy, Default)]
pub struct Utf8SpanOffsets;

impl TcbSpanOffsets for Utf8SpanOffsets {
    fn tcb_offset(&self, _file: TcbSpanFile, offset: usize) -> usize {
        offset
    }
}

/// Upstream `TypeCheckId` (a branded string).
pub type TypeCheckId = String;

/// Interface representing the environment needed for TCB generation (upstream
/// `TcbEnvironment`).
///
/// This allows us to avoid depending on the full `Environment` class from `compiler-cli` which
/// depends on TypeScript APIs. Implementations keep their state (imports, type constructors, pipe
/// instances) behind interior mutability, since the generator reaches the environment from deep
/// inside re-entrant op execution.
pub trait TcbEnvironment {
    fn config(&self) -> &TypeCheckingConfig;
    /// Upstream `referenceTcbValue`; `Err` is the error upstream throws.
    fn reference_tcb_value(&self, r#ref: &TcbReferenceMetadata) -> Result<TcbExpr, String>;
    fn reference_external_symbol(&self, module_name: &str, name: &str) -> TcbExpr;
    /// Upstream `pipeInst`; `Err` is the error upstream throws.
    fn pipe_inst(&self, pipe_meta: &TcbPipeMetadata) -> Result<TcbExpr, String>;
    /// Upstream `typeCtorFor`; `Err` is the error upstream throws.
    fn type_ctor_for(&self, dir: &TcbDirectiveMetadata) -> Result<TcbExpr, String>;
    fn get_prelude_statements(&self) -> Vec<TcbExpr>;
}

/// How strictly a diagnostic kind is reported (`'error' | 'warning' | 'suppress'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCategoryLabel {
    Error,
    Warning,
    Suppress,
}

/// Upstream `TypeCheckingConfig`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeCheckingConfig {
    /// Whether to check the left-hand side type of binding operations.
    pub check_type_of_input_bindings: bool,
    /// Whether to honor the access modifiers on input bindings for the component/directive.
    pub honor_access_modifiers_for_input_bindings: bool,
    /// Whether to use strict null types for input bindings for directives.
    pub strict_null_input_bindings: bool,
    /// Whether to check text attributes that happen to be consumed by a directive or component.
    pub check_type_of_attributes: bool,
    /// Whether to check the left-hand side type of binding operations to DOM properties.
    pub check_type_of_dom_bindings: bool,
    /// Whether to infer the type of the `$event` variable in event bindings for directive outputs
    /// or animation events.
    pub check_type_of_output_events: bool,
    /// Whether to infer the type of the `$event` variable in event bindings for animations.
    pub check_type_of_animation_events: bool,
    /// Whether to infer the type of the `$event` variable in event bindings to DOM events.
    pub check_type_of_dom_events: bool,
    /// Whether to report event bindings on elements with matched directives whose name matches
    /// neither an output of the matched directives nor a known native DOM event.
    pub check_unclaimed_event_names: bool,
    /// Whether to infer the type of local references to DOM elements.
    pub check_type_of_dom_references: bool,
    /// Whether to infer the type of local references.
    pub check_type_of_non_dom_references: bool,
    /// Whether to adjust the output of the TCB to ensure compatibility with the
    /// `TemplateTypeChecker`.
    pub enable_template_type_checker: bool,
    /// Whether to include type information from pipes in the type-checking operation.
    pub check_type_of_pipes: bool,
    /// Whether to narrow the types of template contexts.
    pub apply_template_context_guards: bool,
    /// Whether to use a strict type for null-safe navigation operations.
    pub strict_safe_navigation_types: bool,
    /// Whether to descend into template bodies and check any bindings there.
    pub check_template_bodies: bool,
    /// Whether to always apply DOM schema checks in template bodies, independently of the
    /// `checkTemplateBodies` setting.
    pub always_check_schema_in_template_bodies: bool,
    /// Whether to check if control flow syntax will prevent a node from being projected.
    pub control_flow_preventing_content_projection: DiagnosticCategoryLabel,
    /// Whether to check if `@Component.imports` contains unused symbols.
    pub unused_standalone_imports: DiagnosticCategoryLabel,
    /// Whether to use any generic types of the context component.
    pub use_context_generic_type: bool,
    /// Whether or not to infer types for object and array literals in the template.
    pub strict_literal_types: bool,
    /// Whether to use inline type constructors.
    pub use_inline_type_constructors: bool,
    /// Whether the type of two-way bindings should be widened to allow `WritableSignal`.
    pub allow_signals_in_two_way_bindings: bool,
    /// Whether the type of DOM events should be asserted with '@angular/core' 'ɵassertType'.
    pub allow_dom_event_assertion: bool,
    /// Whether to descend into the bodies of control flow blocks (`@if`, `@switch` and `@for`).
    pub check_control_flow_bodies: bool,
    /// Whether to validate unknown element tags even when matched by attribute directives.
    pub check_unknown_elements: bool,
    /// Whether to check if unknown properties are bound to `<ng-template>`.
    pub check_type_of_ng_template_bindings: bool,
}
