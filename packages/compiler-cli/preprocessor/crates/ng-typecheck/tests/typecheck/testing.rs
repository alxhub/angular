//! Port of the `tcb()` helper of `packages/compiler-cli/src/ngtsc/typecheck/testing/index.ts` and
//! the test declarations of `testing/src/test_support.ts`, with the parts of compiler-cli that
//! helper drives: `TypeCheckFile` (`src/type_check_file.ts`), `Environment`
//! (`src/environment.ts`), `ReferenceEmitEnvironment` (`src/reference_emit_environment.ts`),
//! `generateTypeCtorDeclarationFn` (`src/type_constructor.ts`), `adaptTypeCheckBlockMetadata`
//! (`src/tcb_adapter.ts`) and `HostDirectivesResolver`
//! (`metadata/src/host_directives_resolver.ts`).
//!
//! Upstream builds a `ts.Program` from a synthetic source file holding a class for the component
//! (`export class Test<T extends string> {}`) and one per declaration, and resolves references
//! to those classes with a `ReferenceEmitter` of a `LocalIdentifierStrategy` and a
//! `RelativePathStrategy` into the type-checking file `/type-check-file.ts`. No TypeScript
//! program exists here, so the facts upstream reads from the program are computed from the test
//! declarations the same way upstream's synthetic code makes them true:
//!
//! - every class lives in `/synthetic.ts` unless the declaration names another `file`, so a
//!   reference emits as an import of `./synthetic` (or the relative path of that file);
//! - the component class and every directive class are declared `<T extends string>` (pipes only
//!   when `is_generic`), unless the declaration describes its own type parameters in place of
//!   upstream's `code` (see [`TestTypeParam`]);
//! - a directive class has an `[ɵNgFieldDirective]` member exactly when `has_ng_field_directive`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/typecheck/testing/index.ts

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use ng_template_parser::core::SchemaMetadata;
use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher, SelectorlessMatcher};
use ng_template_parser::expression_parser::ast::{BindingPipe, PropertyRead, AST};
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::property_mapping::{ClassPropertyMapping, InputOrOutput, MappedValue};
use ng_template_parser::r3_ast::{
    BoundAttribute, BoundEvent, DeferredTrigger, Directive, Element, ForLoopBlock, HostElement,
    LetDeclaration, Reference, Variable,
};
use ng_template_parser::render3::util::is_unsafe_object_key;
use ng_template_parser::render3::view::t2_api::{
    BoundTarget, DirectiveOwner, InputOrOutputKind, MatchSource, Target,
};
use ng_template_parser::render3::view::t2_binder::{DirectiveMatcher, R3TargetBinder};
use ng_template_parser::render3::view::template::{parse_template, ParseTemplateOptions};
use ng_typecheck::api::{
    DiagnosticCategoryLabel, TcbComponentMetadata, TcbDirectiveMetadata, TcbEnvironment,
    TcbInputMapping, TcbPipeMetadata, TcbReferenceKey, TcbReferenceMetadata,
    TcbTypeCheckBlockMetadata, TcbTypeParameter, TemplateGuardMeta, TemplateGuardType,
    TypeCheckingConfig, TypeCtorMetadata, Utf8SpanOffsets,
};
use ng_typecheck::oob::{
    ControlFlowNode, FormFieldBinding, OutOfBandDiagnosticCategory, OutOfBandDiagnosticRecorder,
    OutputConsumer, UnclaimedBinding,
};
use ng_typecheck::ops::codegen::TcbExpr;
use ng_typecheck::schema::DomSchemaChecker;
use ng_typecheck::type_check_block::generate_type_check_block;
use regex::Regex;

/// The file upstream's `tcb()` declares the component and test classes in.
const SYNTHETIC_FILE: &str = "/synthetic.ts";

/// `TCB_FILE_IMPORT_GRAPH_PREPARE_IDENTIFIERS` (`R3Identifiers.InputSignalBrandWriteType`).
const TCB_FILE_IMPORT_GRAPH_PREPARE_IDENTIFIERS: &[(&str, &str)] =
    &[("@angular/core", "ɵINPUT_SIGNAL_BRAND_WRITE_TYPE")];

/// `R3Identifiers.UnwrapDirectiveSignalInputs`.
const UNWRAP_DIRECTIVE_SIGNAL_INPUTS: (&str, &str) =
    ("@angular/core", "ɵUnwrapDirectiveSignalInputs");

/// `TCB_FUNCTION_PREFIX`.
const TCB_FUNCTION_PREFIX: &str = "_tcb";

/// `ALL_ENABLED_CONFIG`.
pub fn all_enabled_config() -> TypeCheckingConfig {
    TypeCheckingConfig {
        apply_template_context_guards: true,
        check_template_bodies: true,
        check_control_flow_bodies: true,
        always_check_schema_in_template_bodies: true,
        check_type_of_input_bindings: true,
        honor_access_modifiers_for_input_bindings: true,
        strict_null_input_bindings: true,
        check_type_of_attributes: true,
        // Feature is still in development.
        // TODO(alxhub): enable when DOM checking via lib.dom.d.ts is further along.
        check_type_of_dom_bindings: false,
        check_type_of_output_events: true,
        check_type_of_animation_events: true,
        check_type_of_dom_events: true,
        // Requires an explicit opt-in in production as well, since the check is heuristic.
        check_unclaimed_event_names: false,
        check_type_of_dom_references: true,
        check_type_of_non_dom_references: true,
        check_type_of_pipes: true,
        strict_safe_navigation_types: true,
        use_context_generic_type: true,
        strict_literal_types: true,
        enable_template_type_checker: false,
        use_inline_type_constructors: true,
        control_flow_preventing_content_projection: DiagnosticCategoryLabel::Warning,
        unused_standalone_imports: DiagnosticCategoryLabel::Warning,
        allow_signals_in_two_way_bindings: true,
        allow_dom_event_assertion: true,
        check_unknown_elements: true,
        check_type_of_ng_template_bindings: true,
    }
}

/// The `fullConfig` of `tcb()` before the caller's partial config is spread over it. The
/// `BASE_CONFIG` of `type_check_block_spec.ts` is the same configuration.
pub fn tcb_base_config() -> TypeCheckingConfig {
    TypeCheckingConfig {
        apply_template_context_guards: true,
        check_type_of_input_bindings: true,
        honor_access_modifiers_for_input_bindings: false,
        strict_null_input_bindings: true,
        check_type_of_attributes: true,
        check_type_of_dom_bindings: false,
        check_type_of_output_events: true,
        check_type_of_animation_events: true,
        check_type_of_dom_events: true,
        check_unclaimed_event_names: false,
        check_type_of_dom_references: true,
        check_type_of_non_dom_references: true,
        check_type_of_pipes: true,
        check_template_bodies: true,
        check_control_flow_bodies: true,
        always_check_schema_in_template_bodies: true,
        control_flow_preventing_content_projection: DiagnosticCategoryLabel::Warning,
        unused_standalone_imports: DiagnosticCategoryLabel::Warning,
        strict_safe_navigation_types: true,
        use_context_generic_type: true,
        strict_literal_types: true,
        enable_template_type_checker: false,
        use_inline_type_constructors: true,
        allow_signals_in_two_way_bindings: true,
        allow_dom_event_assertion: true,
        check_unknown_elements: true,
        check_type_of_ng_template_bindings: true,
    }
}

/// An input of a [`TestDirective`]: the string shorthand (a binding property name) or a full
/// `InputMapping` (`TestDirective['inputs'][string]`).
#[derive(Debug, Clone)]
pub enum TestInput {
    Name(&'static str),
    Mapping {
        class_property_name: &'static str,
        binding_property_name: &'static str,
        required: bool,
        is_signal: bool,
        /// The printed type of the input's `transform`, as upstream's `tcb_adapter.ts` prints it
        /// (`tempPrint(translateType(new TransplantedType(input.transform.type)))`).
        transform_type: Option<&'static str>,
    },
}

impl From<&'static str> for TestInput {
    fn from(name: &'static str) -> Self {
        TestInput::Name(name)
    }
}

/// Inputs given in upstream's `{fieldName: 'bindingName'}` shorthand.
pub fn inputs(entries: &[(&'static str, &'static str)]) -> Vec<(&'static str, TestInput)> {
    entries
        .iter()
        .map(|&(field, binding)| (field, TestInput::Name(binding)))
        .collect()
}

/// A signal input (`{classPropertyName, bindingPropertyName, required, isSignal: true,
/// transform: null}`) whose class property and binding names are both `name`.
pub fn signal_input(name: &'static str, required: bool) -> TestInput {
    TestInput::Mapping {
        class_property_name: name,
        binding_property_name: name,
        required,
        is_signal: true,
        transform_type: None,
    }
}

/// A type parameter of a declaration's class, for declarations that replace upstream's
/// synthesized class with their own `code`.
#[derive(Debug, Clone)]
pub struct TestTypeParam {
    pub name: &'static str,
    /// The constraint as the `TypeParameterEmitter` would print it into the type-checking file.
    pub constraint: Option<&'static str>,
    pub default: Option<&'static str>,
    /// Whether the `TypeParameterEmitter` can emit the parameter into the type-checking file,
    /// i.e. every type it references can be referenced from there.
    pub emittable: bool,
}

/// `TestDirective`.
#[derive(Debug, Clone, Default)]
pub struct TestDirective {
    pub name: &'static str,
    pub selector: Option<&'static str>,
    /// The file the class is declared in; [`SYNTHETIC_FILE`] when `None`.
    pub file: Option<&'static str>,
    pub inputs: Vec<(&'static str, TestInput)>,
    pub outputs: Vec<(&'static str, &'static str)>,
    pub export_as: Option<Vec<&'static str>>,
    pub is_component: bool,
    pub is_generic: bool,
    pub is_standalone: bool,
    pub has_ng_template_context_guard: bool,
    pub ng_template_guards: Vec<TemplateGuardMeta>,
    pub coerced_input_fields: Vec<&'static str>,
    pub restricted_input_fields: Vec<&'static str>,
    pub string_literal_input_fields: Vec<&'static str>,
    pub undeclared_input_fields: Vec<&'static str>,
    pub public_methods: Vec<&'static str>,
    pub ng_content_selectors: Option<Vec<&'static str>>,
    pub preserve_whitespaces: bool,
    pub host_directives: Vec<TestHostDirective>,
    pub has_ng_field_directive: bool,
    /// The type parameters of the class when the declaration brings its own `code`; `None` for
    /// upstream's synthesized `export class Name<T extends string> {}`.
    pub type_params: Option<Vec<TestTypeParam>>,
}

/// An entry of `TestDirective.hostDirectives`.
#[derive(Debug, Clone, Default)]
pub struct TestHostDirective {
    pub directive: TestDirective,
    pub inputs: Vec<&'static str>,
    pub outputs: Vec<&'static str>,
}

/// `TestPipe`.
#[derive(Debug, Clone, Default)]
pub struct TestPipe {
    pub name: &'static str,
    pub pipe_name: &'static str,
    pub file: Option<&'static str>,
    /// Upstream only uses it to declare the synthesized class `<T extends string>`, which no
    /// part of the pipe's metadata reflects.
    #[allow(dead_code)]
    pub is_generic: bool,
}

/// `TestDeclaration`.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum TestDeclaration {
    Directive(TestDirective),
    Pipe(TestPipe),
}

impl From<TestDirective> for TestDeclaration {
    fn from(directive: TestDirective) -> Self {
        TestDeclaration::Directive(directive)
    }
}

impl From<TestPipe> for TestDeclaration {
    fn from(pipe: TestPipe) -> Self {
        TestDeclaration::Pipe(pipe)
    }
}

/// A template guard (`{inputName, type}`).
pub fn guard(input_name: &str, r#type: TemplateGuardType) -> TemplateGuardMeta {
    TemplateGuardMeta {
        input_name: input_name.to_string(),
        r#type,
    }
}

/// The `options` of `tcb()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TcbOptions {
    pub emit_spans: bool,
}

/// `tcb(template, declarations)`.
pub fn tcb(template: &str, declarations: &[TestDeclaration]) -> String {
    tcb_full(
        template,
        declarations,
        |_| {},
        TcbOptions::default(),
        ParseTemplateOptions::default(),
    )
}

/// `tcb(template, declarations, config)`: `config` edits the full configuration, which is how a
/// `Partial<TypeCheckingConfig>` spread over it is written here.
pub fn tcb_with_config(
    template: &str,
    declarations: &[TestDeclaration],
    config: impl FnOnce(&mut TypeCheckingConfig),
) -> String {
    tcb_full(
        template,
        declarations,
        config,
        TcbOptions::default(),
        ParseTemplateOptions::default(),
    )
}

/// `tcb(template, declarations, undefined, {emitSpans: true})`.
pub fn tcb_with_spans(template: &str, declarations: &[TestDeclaration]) -> String {
    tcb_full(
        template,
        declarations,
        |_| {},
        TcbOptions { emit_spans: true },
        ParseTemplateOptions::default(),
    )
}

/// `tcb(template, declarations, config, options, templateParserOptions)`.
pub fn tcb_full(
    template: &str,
    declarations: &[TestDeclaration],
    config: impl FnOnce(&mut TypeCheckingConfig),
    options: TcbOptions,
    template_parser_options: ParseTemplateOptions,
) -> String {
    let template_url = "synthetic.html";
    let selectorless_enabled = template_parser_options.enable_selectorless;
    let parsed = parse_template(template, template_url, &template_parser_options);
    if !parsed.errors.is_empty() {
        let errors: Vec<String> = parsed.errors.iter().map(|e| e.to_string()).collect();
        panic!("Template parse errors: \n{}", errors.join("\n"));
    }

    let mut full_config = tcb_base_config();
    config(&mut full_config);

    let env = TypeCheckFile::new(full_config);

    let prepared = prepare_declarations(declarations, selectorless_enabled);
    let binder = prepared.binder();
    let bound_target = binder.bind(Target {
        template: Some(&parsed.nodes),
        host: None,
    });

    let pipes = adapt_pipes(&prepared.pipes, &bound_target);
    let meta = TcbTypeCheckBlockMetadata {
        id: "tcb".to_string(),
        bound_target: &bound_target,
        pipes: Some(&pipes),
        schemas: Vec::<SchemaMetadata>::new(),
        is_standalone: false,
        preserve_whitespaces: false,
        span_offsets: &Utf8SpanOffsets,
    };

    env.add_type_check_block(&meta, &NoopSchemaChecker, &NoopOobRecorder);

    let mut rendered = env.render();

    if !options.emit_spans {
        let comments = Regex::new(r"\s+/\*[\s\S]*?\*/").expect("valid regex");
        rendered = comments.replace_all(&rendered, "").into_owned();
    }

    let whitespace = Regex::new(r"\s+").expect("valid regex");
    whitespace.replace_all(&rendered, " ").into_owned()
}

/// The relative module specifier `RelativePathStrategy` emits for a class declared in `file`,
/// imported from the type-checking file `/type-check-file.ts`.
fn module_specifier(file: &str) -> String {
    let stem = file
        .strip_suffix(".d.ts")
        .or_else(|| file.strip_suffix(".ts"))
        .unwrap_or(file);
    let stem = stem.strip_prefix('/').unwrap_or(stem);
    format!("./{stem}")
}

/// `extractReferenceMetadata` of a class declared in `file`: `RelativePathStrategy` emits an
/// `ExternalExpr`, so the reference is non-local and imported from the file's module. The key is
/// upstream's `${nodeFilePath}#${nodeNameSpan.start}`, for which the class name stands in as the
/// position of the class within its file.
fn reference(name: &str, file: Option<&str>) -> TcbReferenceMetadata {
    let file = file.unwrap_or(SYNTHETIC_FILE);
    TcbReferenceMetadata {
        name: name.to_string(),
        module_name: Some(module_specifier(file)),
        is_local: false,
        unexported_diagnostic: None,
        key: format!("{file}#{name}"),
        node_name_span: None,
        node_file_path: Some(file.to_string()),
    }
}

/// The `<T extends string>` of upstream's synthesized classes.
fn default_type_params() -> Vec<TestTypeParam> {
    vec![TestTypeParam {
        name: "T",
        constraint: Some("string"),
        default: None,
        emittable: true,
    }]
}

/// `generateTcbTypeParameters` of type parameters, printed as `tempPrint` prints a
/// `ts.TypeParameterDeclaration`.
fn generate_tcb_type_parameters(params: &[TestTypeParam]) -> Vec<TcbTypeParameter> {
    params
        .iter()
        .map(|p| {
            let mut representation = p.name.to_string();
            if let Some(constraint) = p.constraint {
                representation.push_str(&format!(" extends {constraint}"));
            }
            if let Some(default) = p.default {
                representation.push_str(&format!(" = {default}"));
            }
            let representation_with_default = if p.default.is_some() {
                representation.clone()
            } else {
                format!("{representation} = any")
            };
            TcbTypeParameter {
                name: p.name.to_string(),
                representation,
                representation_with_default,
            }
        })
        .collect()
}

/// `adaptGenerics` with the type parameters of a class: `(typeParameters, typeArguments)`.
fn adapt_generics(
    params: &[TestTypeParam],
    config: &TypeCheckingConfig,
) -> (Option<Vec<TcbTypeParameter>>, Option<Vec<String>>) {
    if params.is_empty() {
        return (None, None);
    }
    // `TcbGenericContextBehavior.UseEmitter`, unless `useContextGenericType` is disabled, in which
    // case `FallbackToAny`. Either way the type parameters are those of the class (the emitter
    // only rewrites type references, which the test parameters already spell as emitted).
    let type_parameters = generate_tcb_type_parameters(params);
    let type_arguments = if config.use_context_generic_type {
        type_parameters.iter().map(|p| p.name.clone()).collect()
    } else {
        vec!["any".to_string(); params.len()]
    };
    (Some(type_parameters), Some(type_arguments))
}

/// `getDirectiveMetaFromDeclaration` followed by `convertDir` of `adaptTypeCheckBlockMetadata`.
fn directive_meta(decl: &TestDirective) -> TcbDirectiveMetadata {
    let type_params = decl.type_params.clone().unwrap_or_else(default_type_params);
    // `adaptGenerics` falls back to `FallbackToAny` when `useContextGenericType` is disabled,
    // which keeps the same type parameters, so the configuration does not matter for directives.
    let (type_parameters, _) = adapt_generics(&type_params, &tcb_base_config());
    let input_entries: Vec<(String, MappedValue<TcbInputMapping>)> = decl
        .inputs
        .iter()
        .map(|(field, input)| {
            let value = match input {
                // `fromMappedObject` of the string shorthand, then `toJointMappedObject` keeps
                // `required: false` and no transform.
                TestInput::Name(binding) => MappedValue::BindingPropertyName(binding.to_string()),
                TestInput::Mapping {
                    class_property_name,
                    binding_property_name,
                    required,
                    is_signal,
                    transform_type,
                } => MappedValue::Mapping(TcbInputMapping {
                    class_property_name: class_property_name.to_string(),
                    binding_property_name: binding_property_name.to_string(),
                    is_signal: *is_signal,
                    required: *required,
                    transform_type: transform_type.map(str::to_string),
                }),
            };
            (field.to_string(), value)
        })
        .collect();
    TcbDirectiveMetadata {
        r#ref: reference(decl.name, decl.file),
        name: decl.name.to_string(),
        selector: decl.selector.map(str::to_string),
        is_component: decl.is_component,
        is_generic: decl.is_generic,
        is_structural: false,
        is_standalone: decl.is_standalone,
        is_explicitly_deferred: false,
        deferred_blocks: None,
        preserve_whitespaces: decl.preserve_whitespaces,
        export_as: decl
            .export_as
            .as_ref()
            .map(|e| e.iter().map(|s| s.to_string()).collect()),
        match_source: MatchSource::Selector,
        // `requiresInlineTypeCtor`: the generic bounds can't all be emitted.
        requires_inline_type_ctor: !type_params.iter().all(|p| p.emittable),
        type_parameters,
        inputs: ClassPropertyMapping::from_mapped_object(input_entries),
        outputs: ClassPropertyMapping::from_mapped_object(decl.outputs.iter().map(
            |(field, binding)| {
                (
                    field.to_string(),
                    MappedValue::BindingPropertyName(binding.to_string()),
                )
            },
        )),
        ng_template_guards: decl.ng_template_guards.clone(),
        has_ng_template_context_guard: decl.has_ng_template_context_guard,
        has_ng_field_directive: decl.has_ng_field_directive,
        coerced_input_fields: to_set(&decl.coerced_input_fields),
        restricted_input_fields: to_set(&decl.restricted_input_fields),
        string_literal_input_fields: to_set(&decl.string_literal_input_fields),
        undeclared_input_fields: to_set(&decl.undeclared_input_fields),
        public_methods: to_set(&decl.public_methods),
        ng_content_selectors: decl
            .ng_content_selectors
            .as_ref()
            .map(|s| s.iter().map(|s| s.to_string()).collect()),
        animation_trigger_names: None,
    }
}

fn to_set(values: &[&str]) -> HashSet<String> {
    values.iter().map(|s| s.to_string()).collect()
}

/// `parseInputOutputMappingArray`: `'field'` or `'field: property'` entries as
/// `{field: property}`, in entry order.
fn parse_input_output_mapping_array(values: &[&str]) -> IndexMap<String, String> {
    let mut results = IndexMap::new();
    for value in values {
        let mut parts = value.splitn(2, ':').map(str::trim);
        let field = parts.next().unwrap_or_default().to_string();
        let property = parts.next().filter(|p| !p.is_empty());
        let property = property.map_or_else(|| field.clone(), str::to_string);
        results.insert(field, property);
    }
    results
}

/// `HostDirectivesResolver.filterMappings`.
fn filter_mappings<M: ng_template_parser::property_mapping::IsInputOrOutput + Clone, T>(
    source: &ClassPropertyMapping<M>,
    allowed_properties: &IndexMap<String, String>,
    value_resolver: impl Fn(&str, &M) -> T,
) -> Vec<(String, T)> {
    let mut result: IndexMap<String, T> = IndexMap::new();
    for (public_name, alias) in allowed_properties {
        let Some(bindings) = source.get_by_binding_property_name(public_name) else {
            continue;
        };
        for binding in bindings {
            result.insert(
                binding.class_property_name().to_string(),
                value_resolver(alias, binding),
            );
        }
    }
    result.into_iter().collect()
}

/// `HostDirectivesResolver.walkHostDirectives`.
fn walk_host_directives(directives: &[TestHostDirective], results: &mut Vec<TcbDirectiveMetadata>) {
    for current in directives {
        let host_meta = directive_meta(&current.directive);

        if !current.directive.host_directives.is_empty() {
            walk_host_directives(&current.directive.host_directives, results);
        }

        let allowed_inputs = parse_input_output_mapping_array(&current.inputs);
        let allowed_outputs = parse_input_output_mapping_array(&current.outputs);
        let inputs = filter_mappings(
            &host_meta.inputs,
            &allowed_inputs,
            |binding_name, binding| {
                MappedValue::Mapping(TcbInputMapping {
                    binding_property_name: binding_name.to_string(),
                    ..binding.clone()
                })
            },
        );
        let outputs = filter_mappings(&host_meta.outputs, &allowed_outputs, |binding_name, _| {
            MappedValue::<InputOrOutput>::BindingPropertyName(binding_name.to_string())
        });
        results.push(TcbDirectiveMetadata {
            match_source: MatchSource::HostDirective,
            inputs: ClassPropertyMapping::from_mapped_object(inputs),
            outputs: ClassPropertyMapping::from_mapped_object(outputs),
            ..host_meta
        });
    }
}

/// `HostDirectivesResolver.resolve`.
fn resolve_host_directives(decl: &TestDirective) -> Vec<TcbDirectiveMetadata> {
    let mut results = Vec::new();
    if !decl.host_directives.is_empty() {
        walk_host_directives(&decl.host_directives, &mut results);
    }
    results
}

/// What `prepareDeclarations` returns: the directive metadata (owned here, borrowed by the
/// matcher) and pipes.
struct PreparedDeclarations {
    directives: Vec<TcbDirectiveMetadata>,
    /// Selector matcher entries (selector, indices into `directives`) or the selectorless
    /// registry (name, indices).
    matcher: PreparedMatcher,
    pipes: IndexMap<String, TcbPipeMetadata>,
}

enum PreparedMatcher {
    Selector(Vec<(Vec<CssSelector>, Vec<usize>)>),
    Selectorless(HashMap<String, Vec<usize>>),
}

impl PreparedDeclarations {
    fn binder(&self) -> R3TargetBinder<'_, TcbDirectiveMetadata> {
        let matcher = match &self.matcher {
            PreparedMatcher::Selector(entries) => {
                let mut matcher = SelectorMatcher::new();
                for (selector, indices) in entries {
                    matcher.add_selectables(
                        selector,
                        indices.iter().map(|&i| &self.directives[i]).collect(),
                    );
                }
                DirectiveMatcher::SelectorMatcher(matcher)
            }
            PreparedMatcher::Selectorless(registry) => {
                let registry = registry
                    .iter()
                    .map(|(name, indices)| {
                        (
                            name.clone(),
                            indices.iter().map(|&i| &self.directives[i]).collect(),
                        )
                    })
                    .collect();
                DirectiveMatcher::SelectorlessMatcher(SelectorlessMatcher::new(registry))
            }
        };
        // `foreignComponents` defaults to `[]`, whose matcher matches nothing.
        R3TargetBinder::new(Some(matcher), None)
    }
}

/// `prepareDeclarations`.
fn prepare_declarations(
    declarations: &[TestDeclaration],
    selectorless_enabled: bool,
) -> PreparedDeclarations {
    let mut pipes = IndexMap::new();
    let mut directives: Vec<TcbDirectiveMetadata> = Vec::new();
    // Each registered directive, with the indices of its resolved host directives.
    let mut registered: Vec<(usize, Vec<usize>)> = Vec::new();

    for decl in declarations {
        match decl {
            TestDeclaration::Directive(decl) => {
                let meta_index = directives.len();
                directives.push(directive_meta(decl));
                let mut host_indices = Vec::new();
                for host_meta in resolve_host_directives(decl) {
                    host_indices.push(directives.len());
                    directives.push(host_meta);
                }
                registered.push((meta_index, host_indices));
            }
            TestDeclaration::Pipe(decl) => {
                pipes.insert(
                    decl.pipe_name.to_string(),
                    TcbPipeMetadata {
                        name: decl.pipe_name.to_string(),
                        r#ref: reference(decl.name, decl.file),
                        is_explicitly_deferred: false,
                        deferred_blocks: None,
                    },
                );
            }
        }
    }

    let matcher = if selectorless_enabled {
        let mut registry = HashMap::new();
        for (meta, hosts) in &registered {
            let mut entry = vec![*meta];
            entry.extend(hosts.iter().copied());
            registry.insert(directives[*meta].name.clone(), entry);
        }
        PreparedMatcher::Selectorless(registry)
    } else {
        let mut entries = Vec::new();
        for (meta, hosts) in &registered {
            let selector = directives[*meta].selector.clone().unwrap_or_default();
            let selector = CssSelector::parse(&selector).unwrap_or_else(|e| panic!("{e}"));
            let mut matches: Vec<usize> = hosts.clone();
            matches.push(*meta);
            entries.push((selector, matches));
        }
        PreparedMatcher::Selector(entries)
    };

    PreparedDeclarations {
        directives,
        matcher,
        pipes,
    }
}

/// The `pipes` of `adaptTypeCheckBlockMetadata`: the used pipes the scope declares.
fn adapt_pipes<'a>(
    pipes: &IndexMap<String, TcbPipeMetadata>,
    bound_target: &dyn BoundTarget<'a, TcbDirectiveMetadata>,
) -> HashMap<String, TcbPipeMetadata> {
    let mut result = HashMap::new();
    for pipe_name in bound_target.get_used_pipes() {
        let Some(pipe) = pipes.get(&pipe_name) else {
            continue;
        };
        if result.contains_key(&pipe_name) {
            continue;
        }
        result.insert(pipe_name, pipe.clone());
    }
    result
}

/// `TypeCheckFile` (an `Environment` whose `ImportManager` forces namespace imports).
pub struct TypeCheckFile {
    config: TypeCheckingConfig,
    next_tcb_id: Cell<usize>,
    tcb_statements: RefCell<Vec<String>>,
    /// `ImportManager` namespace imports: module specifier to alias, in insertion order.
    imports: RefCell<IndexMap<String, String>>,
    next_pipe_inst: Cell<usize>,
    next_type_ctor: Cell<usize>,
    type_ctors: RefCell<HashMap<TcbReferenceKey, String>>,
    type_ctor_statements: RefCell<Vec<TcbExpr>>,
    pipe_insts: RefCell<HashMap<TcbReferenceKey, String>>,
    pipe_inst_statements: RefCell<Vec<TcbExpr>>,
}

impl TypeCheckFile {
    pub fn new(config: TypeCheckingConfig) -> Self {
        Self {
            config,
            next_tcb_id: Cell::new(1),
            tcb_statements: RefCell::new(Vec::new()),
            imports: RefCell::new(IndexMap::new()),
            next_pipe_inst: Cell::new(1),
            next_type_ctor: Cell::new(1),
            type_ctors: RefCell::new(HashMap::new()),
            type_ctor_statements: RefCell::new(Vec::new()),
            pipe_insts: RefCell::new(HashMap::new()),
            pipe_inst_statements: RefCell::new(Vec::new()),
        }
    }

    /// `ImportManager.addImport` with `forceGenerateNamespacesForNewImports`: the alias of the
    /// module's namespace import.
    fn add_import(&self, module_specifier: &str) -> String {
        let mut imports = self.imports.borrow_mut();
        if let Some(alias) = imports.get(module_specifier) {
            return alias.clone();
        }
        let alias = format!("i{}", imports.len());
        imports.insert(module_specifier.to_string(), alias.clone());
        alias
    }

    /// `addTypeCheckBlock` for the `Test` component with `TcbGenericContextBehavior.UseEmitter`.
    pub fn add_type_check_block<'a>(
        &'a self,
        meta: &TcbTypeCheckBlockMetadata<'a>,
        dom_schema_checker: &'a dyn DomSchemaChecker,
        oob_recorder: &'a dyn OutOfBandDiagnosticRecorder,
    ) {
        let id = self.next_tcb_id.get();
        self.next_tcb_id.set(id + 1);
        let fn_id = format!("{TCB_FUNCTION_PREFIX}{id}");
        let (type_parameters, type_arguments) =
            adapt_generics(&default_type_params(), &self.config);
        let component = TcbComponentMetadata {
            r#ref: reference("Test", None),
            type_parameters,
            type_arguments,
        };
        let r#fn = generate_type_check_block(
            self,
            &component,
            &fn_id,
            meta,
            dom_schema_checker,
            oob_recorder,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        self.tcb_statements.borrow_mut().push(r#fn);
    }

    /// `render()`.
    pub fn render(&self) -> String {
        let mut source = String::new();

        // `ensureTypeCheckFilePreparationImports`.
        for (module_name, _) in TCB_FILE_IMPORT_GRAPH_PREPARE_IDENTIFIERS {
            self.add_import(module_name);
        }
        let imports: Vec<String> = self
            .imports
            .borrow()
            .iter()
            .map(|(module, alias)| format!("import * as {alias} from '{module}';"))
            .collect();
        source.push_str(&imports.join("\n"));

        source.push('\n');

        for expr in self.pipe_inst_statements.borrow().iter() {
            source.push_str(&format!("{};\n", expr.print()));
        }

        for expr in self.type_ctor_statements.borrow().iter() {
            source.push_str(&format!("{};\n", expr.print()));
        }

        source.push('\n');

        for stmt in self.tcb_statements.borrow().iter() {
            source.push_str(stmt);
            source.push('\n');
        }

        source.push_str("\nexport const IS_A_MODULE = true;\n");

        source
    }
}

impl TcbEnvironment for TypeCheckFile {
    fn config(&self) -> &TypeCheckingConfig {
        &self.config
    }

    /// `ReferenceEmitEnvironment.referenceTcbValue`.
    fn reference_tcb_value(&self, r#ref: &TcbReferenceMetadata) -> Result<TcbExpr, String> {
        if r#ref.unexported_diagnostic.is_some() || r#ref.is_local || r#ref.module_name.is_none() {
            if let Some(diagnostic) = &r#ref.unexported_diagnostic {
                return Err(format!(
                    "Unable to import symbol {}.\n  {diagnostic}",
                    r#ref.name
                ));
            }
            return Ok(TcbExpr::new(r#ref.name.clone()));
        }
        let module_name = r#ref.module_name.as_deref().expect("checked above");
        Ok(self.reference_external_symbol(module_name, &r#ref.name))
    }

    /// `ReferenceEmitEnvironment.referenceExternalSymbol`.
    fn reference_external_symbol(&self, module_name: &str, name: &str) -> TcbExpr {
        let alias = self.add_import(module_name);
        TcbExpr::new(format!("{alias}.{name}"))
    }

    /// `Environment.pipeInst`.
    fn pipe_inst(&self, pipe: &TcbPipeMetadata) -> Result<TcbExpr, String> {
        if let Some(pipe_inst) = self.pipe_insts.borrow().get(&pipe.r#ref.key) {
            return Ok(TcbExpr::new(pipe_inst.clone()));
        }

        let pipe_type = self.reference_tcb_value(&pipe.r#ref)?;
        let id = self.next_pipe_inst.get();
        self.next_pipe_inst.set(id + 1);
        let pipe_inst_id = format!("_pipe{id}");
        self.pipe_insts
            .borrow_mut()
            .insert(pipe.r#ref.key.clone(), pipe_inst_id.clone());
        self.pipe_inst_statements
            .borrow_mut()
            .push(TcbExpr::new(format!(
                "var {pipe_inst_id} = null! as {}",
                pipe_type.print()
            )));
        Ok(TcbExpr::new(pipe_inst_id))
    }

    /// `Environment.typeCtorFor`.
    fn type_ctor_for(&self, dir: &TcbDirectiveMetadata) -> Result<TcbExpr, String> {
        if let Some(type_ctor) = self.type_ctors.borrow().get(&dir.r#ref.key) {
            return Ok(TcbExpr::new(type_ctor.clone()));
        }

        if dir.requires_inline_type_ctor {
            // The constructor has already been created inline, we just need to construct a
            // reference to it.
            let type_ctor_expr = format!(
                "{}.ngTypeCtor",
                self.reference_tcb_value(&dir.r#ref)?.print()
            );
            self.type_ctors
                .borrow_mut()
                .insert(dir.r#ref.key.clone(), type_ctor_expr.clone());
            return Ok(TcbExpr::new(type_ctor_expr));
        }

        let id = self.next_type_ctor.get();
        self.next_type_ctor.set(id + 1);
        let fn_name = format!("_ctor{id}");
        let node_type_ref = self.reference_tcb_value(&dir.r#ref)?;
        let meta = TypeCtorMetadata {
            fn_name: fn_name.clone(),
            body: true,
            fields_inputs: dir.inputs.clone(),
            // TODO: support queries
            coerced_input_fields: dir.coerced_input_fields.clone(),
        };

        let type_ctor = generate_type_ctor_declaration_fn(
            self,
            &meta,
            &node_type_ref,
            dir.type_parameters.as_deref(),
        );
        self.type_ctor_statements.borrow_mut().push(type_ctor);
        self.type_ctors
            .borrow_mut()
            .insert(dir.r#ref.key.clone(), fn_name.clone());
        Ok(TcbExpr::new(fn_name))
    }

    /// `TypeCheckFile.getPreludeStatements`: the declarations are hoisted to the top of the file.
    fn get_prelude_statements(&self) -> Vec<TcbExpr> {
        Vec::new()
    }
}

/// `generateTypeCtorDeclarationFn`.
fn generate_type_ctor_declaration_fn(
    env: &dyn TcbEnvironment,
    meta: &TypeCtorMetadata,
    node_type_ref: &TcbExpr,
    type_params: Option<&[TcbTypeParameter]>,
) -> TcbExpr {
    let type_args = generate_generic_args(type_params);
    let type_ref_with_generics = format!("{}{}", node_type_ref.print(), type_args);
    let init_param =
        construct_type_ctor_parameter(env, meta, &node_type_ref.print(), &type_ref_with_generics);
    let type_parameters = type_parameters_with_default_types(type_params);

    let source = if meta.body {
        let fn_type = format!("{type_parameters}({init_param}) => {type_ref_with_generics}");
        format!("const {}: {fn_type} = null!", meta.fn_name)
    } else {
        format!(
            "declare function {}{type_parameters}({init_param}): {type_ref_with_generics}",
            meta.fn_name
        )
    };

    TcbExpr::new(source)
}

/// `constructTypeCtorParameter`.
fn construct_type_ctor_parameter(
    env: &dyn TcbEnvironment,
    meta: &TypeCtorMetadata,
    type_ref: &str,
    type_ref_with_generics: &str,
) -> String {
    let mut init_type: Option<String> = None;

    let mut plain_keys: Vec<String> = Vec::new();
    let mut coerced_keys: Vec<String> = Vec::new();
    let mut signal_input_keys: Vec<String> = Vec::new();

    for input in meta.fields_inputs.iter() {
        let class_property_name = &input.class_property_name;
        if input.is_signal {
            signal_input_keys.push(TcbExpr::quote_and_escape(class_property_name));
        } else if !meta.coerced_input_fields.contains(class_property_name) {
            plain_keys.push(TcbExpr::quote_and_escape(class_property_name));
        } else {
            let prop_name = format!("ngAcceptInputType_{class_property_name}");
            let is_unsafe = is_unsafe_object_key(class_property_name);
            let access = if is_unsafe {
                format!("[{}]", TcbExpr::quote_and_escape(&prop_name))
            } else {
                format!(".{prop_name}")
            };
            let coercion_type = match &input.transform_type {
                Some(transform_type) => transform_type.clone(),
                None => format!("typeof {type_ref}{access}"),
            };
            let key = if is_unsafe {
                TcbExpr::quote_and_escape(class_property_name)
            } else {
                class_property_name.clone()
            };
            coerced_keys.push(format!("{key}: {coercion_type}"));
        }
    }

    if !plain_keys.is_empty() {
        // Construct a union of all the field names.
        init_type = Some(format!(
            "Pick<{type_ref_with_generics}, {}>",
            plain_keys.join(" | ")
        ));
    }
    if !coerced_keys.is_empty() {
        let mut coerced_literal = String::from("{\n");
        for key in &coerced_keys {
            coerced_literal.push_str(&format!("{key};\n"));
        }
        coerced_literal.push('}');
        init_type = Some(match init_type {
            Some(init_type) => format!("{init_type} & {coerced_literal}"),
            None => coerced_literal,
        });
    }
    if !signal_input_keys.is_empty() {
        let key_type_union = signal_input_keys.join(" | ");

        // Construct the UnwrapDirectiveSignalInputs<rawType, keyTypeUnion>.
        let unwrap_ref = env.reference_external_symbol(
            UNWRAP_DIRECTIVE_SIGNAL_INPUTS.0,
            UNWRAP_DIRECTIVE_SIGNAL_INPUTS.1,
        );
        let unwrap_expr = format!(
            "{}<{type_ref_with_generics}, {key_type_union}>",
            unwrap_ref.print()
        );
        init_type = Some(match init_type {
            Some(init_type) => format!("{init_type} & {unwrap_expr}"),
            None => unwrap_expr,
        });
    }

    // Special case - no inputs, outputs, or other fields which could influence the result type.
    let init_type = init_type.unwrap_or_else(|| "{}".to_string());

    // Create the 'init' parameter itself.
    format!("init: {init_type}")
}

/// `generateGenericArgs`.
fn generate_generic_args(type_parameters: Option<&[TcbTypeParameter]>) -> String {
    match type_parameters {
        Some(params) if !params.is_empty() => format!(
            "<{}>",
            params
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        _ => String::new(),
    }
}

/// `typeParametersWithDefaultTypes`.
fn type_parameters_with_default_types(params: Option<&[TcbTypeParameter]>) -> String {
    match params {
        Some(params) if !params.is_empty() => format!(
            "<{}>",
            params
                .iter()
                .map(|p| p.representation_with_default.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        _ => String::new(),
    }
}

/// `NoopSchemaChecker`.
pub struct NoopSchemaChecker;

impl DomSchemaChecker for NoopSchemaChecker {
    fn check_element(&self, _: &str, _: &str, _: &ParseSourceSpan, _: &[SchemaMetadata], _: bool) {}
    fn check_template_element_property(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &ParseSourceSpan,
        _: &[SchemaMetadata],
        _: bool,
    ) {
    }
    fn check_template_element_event(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &ParseSourceSpan,
        _: &[SchemaMetadata],
        _: bool,
    ) {
    }
    fn check_host_element_property(
        &self,
        _: &str,
        _: &HostElement,
        _: &str,
        _: &ParseSourceSpan,
        _: &[SchemaMetadata],
    ) {
    }
}

/// `NoopOobRecorder`.
pub struct NoopOobRecorder;

impl OutOfBandDiagnosticRecorder for NoopOobRecorder {
    fn missing_reference_target(&self, _: &str, _: &Reference) {}
    fn missing_pipe(&self, _: &str, _: &BindingPipe, _: bool) {}
    fn deferred_pipe_used_eagerly(
        &self,
        _: &str,
        _: &BindingPipe,
        _: Option<&str>,
        _: Option<&[String]>,
    ) {
    }
    fn deferred_component_used_eagerly(
        &self,
        _: &str,
        _: DirectiveOwner<'_>,
        _: &TcbDirectiveMetadata,
        _: Option<&str>,
        _: Option<&[String]>,
    ) {
    }
    fn duplicate_template_var(&self, _: &str, _: &Variable, _: &Variable) {}
    fn suboptimal_type_inference(&self, _: &str, _: &[&Variable]) {}
    fn split_two_way_binding(
        &self,
        _: &str,
        _: &BoundAttribute,
        _: &BoundEvent,
        _: &TcbDirectiveMetadata,
        _: OutputConsumer<'_>,
    ) {
    }
    fn missing_required_inputs(
        &self,
        _: &str,
        _: DirectiveOwner<'_>,
        _: &str,
        _: bool,
        _: &[String],
    ) {
    }
    fn illegal_for_loop_track_access(&self, _: &str, _: &ForLoopBlock, _: &PropertyRead) {}
    fn inaccessible_deferred_trigger_element(&self, _: &str, _: &DeferredTrigger) {}
    fn control_flow_preventing_content_projection(
        &self,
        _: &str,
        _: OutOfBandDiagnosticCategory,
        _: DirectiveOwner<'_>,
        _: &str,
        _: &str,
        _: ControlFlowNode<'_>,
        _: bool,
    ) {
    }
    fn illegal_write_to_let_declaration(&self, _: &str, _: &AST, _: &LetDeclaration) {}
    fn let_used_before_definition(&self, _: &str, _: &PropertyRead, _: &LetDeclaration) {}
    fn conflicting_declaration(&self, _: &str, _: &LetDeclaration) {}
    fn missing_named_template_dependency(&self, _: &str, _: DirectiveOwner<'_>) {}
    fn incorrect_template_dependency_type(&self, _: &str, _: DirectiveOwner<'_>) {}
    fn unclaimed_directive_binding(&self, _: &str, _: &Directive, _: UnclaimedBinding<'_>) {}
    fn defer_implicit_trigger_missing_placeholder(&self, _: &str, _: &DeferredTrigger) {}
    fn defer_implicit_trigger_invalid_placeholder(&self, _: &str, _: &DeferredTrigger) {}
    fn form_field_unsupported_binding(&self, _: &str, _: FormFieldBinding<'_>) {}
    fn multiple_matching_components(&self, _: &str, _: &Element, _: &[String]) {}
    fn conflicting_host_directive_binding(
        &self,
        _: &str,
        _: DirectiveOwner<'_>,
        _: &str,
        _: InputOrOutputKind,
        _: &str,
        _: &[String],
    ) {
    }
}

/// `expect(actual).toContain(expected)`.
#[track_caller]
pub fn assert_contains(actual: &str, expected: &str) {
    assert!(
        actual.contains(expected),
        "expected\n  {actual}\nto contain\n  {expected}"
    );
}

/// `expect(actual).not.toContain(expected)`.
#[track_caller]
pub fn assert_not_contains(actual: &str, expected: &str) {
    assert!(
        !actual.contains(expected),
        "expected\n  {actual}\nnot to contain\n  {expected}"
    );
}

/// Upstream `TypeCheckContextImpl.addInlineTypeCtor` followed by `finalize()`, under ngp's design
/// for inline type constructors.
///
/// compiler-cli splices the type constructor into the class of the user's file as a static
/// `ngTypeCtor` method (`generateInlineTypeCtor`), then re-creates the program and reads the
/// method back. ngp never edits the user's file: a type constructor that has to be written where
/// the class's local types are in scope goes into the file's type-checking file, which is then a
/// copy of the user's file (`combineTcbContent`), declared by `generateTypeCtorDeclarationFn` of
/// an inline `TcbEnvironmentImpl` next to the class. This runs that emission on `meta`, for the
/// class `class_name` with the given type parameters (`(name, constraint)`), and returns the
/// declaration, which the specs read instead of the method.
pub fn add_inline_type_ctor(
    class_name: &str,
    type_parameters: &[(&str, Option<&str>)],
    meta: &TypeCtorMetadata,
) -> String {
    use ng_transform::typecheck::tcb::{
        generate_type_ctor_declaration_fn, ExtendedTcbTypeParameter, TcbEnvironmentImpl,
        TcbImportManager,
    };

    let import_manager = TcbImportManager::default();
    let env = TcbEnvironmentImpl::new(all_enabled_config(), &import_manager, true);
    // The class is declared in the copied file, so its name and its type parameters' bounds are
    // written as they are (`isLocal`).
    let type_params: Vec<ExtendedTcbTypeParameter> = type_parameters
        .iter()
        .map(|(name, constraint)| {
            let representation = match constraint {
                Some(constraint) => format!("{name} extends {constraint}"),
                None => name.to_string(),
            };
            ExtendedTcbTypeParameter {
                param: TcbTypeParameter {
                    name: name.to_string(),
                    representation_with_default: format!("{representation} = any"),
                    representation,
                },
                type_refs: None,
            }
        })
        .collect();
    generate_type_ctor_declaration_fn(
        &env,
        meta,
        &TcbExpr::new(class_name),
        (!type_params.is_empty()).then_some(type_params.as_slice()),
    )
    .print()
}
