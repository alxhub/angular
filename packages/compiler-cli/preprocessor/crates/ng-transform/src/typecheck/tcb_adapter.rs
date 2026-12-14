//! Adapts the analyzer's metadata to the type check block generator's inputs (the TS pipeline's
//! `src/tcb_adapter.ts`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use indexmap::IndexMap;
use ng_analyze::{
    AngularFieldMetadata, DeclarationMetadata, ExpressionValueKindMetadata,
    ExpressionValueMetadata, HostDirectiveBinding, InputMetadata, OutputMetadata,
    ResolvedHostDirectiveMetadata, TypeParameterMetadata, TypeRefMetadata,
};
use ng_template_parser::core::SchemaMetadata;
use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher, SelectorlessMatcher};
use ng_template_parser::expression_parser::ast::AbsoluteSourceSpan;
use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile, ParseSourceSpan};
use ng_template_parser::property_mapping::{ClassPropertyMapping, InputOrOutput};
use ng_template_parser::r3_ast::{HostElement, Node};
use ng_template_parser::render3::view::t2_api::{
    BoundTarget, LegacyAnimationTriggerNames, MatchSource, Target, TargetHost,
};
use ng_template_parser::render3::view::t2_binder::{DirectiveMatcher, R3TargetBinder};
use ng_typecheck::api::{
    TcbComponentMetadata, TcbDirectiveMetadata, TcbInputMapping, TcbPipeMetadata,
    TcbReferenceMetadata, TcbSpanOffsets, TcbTypeCheckBlockMetadata, TcbTypeParameter,
    TemplateGuardMeta, TemplateGuardType, TypeCheckId,
};
use ng_typecheck::host_bindings::{
    create_host_element, HostBindingDecorator, HostElementType, HostListenerDecorator,
    HostObjectLiteralBinding, SourceNode, StaticSourceNode, StaticSourceNodeKind,
};

use crate::typecheck::tcb::{NgpTypeCheckingConfig, TcbTargetInput};

/// `content.substring(start, end)`, clamped as JavaScript clamps it.
fn substring(content: &str, start: u32, end: u32) -> String {
    let len = content.len();
    let (start, end) = (start as usize, end as usize);
    let (start, end) = (start.min(len), end.min(len));
    let (start, end) = if start > end {
        (end, start)
    } else {
        (start, end)
    };
    content.get(start..end).unwrap_or_default().to_string()
}

/// `createInputPropertyMapping`.
pub fn create_input_property_mapping(
    metadata: &[&InputMetadata],
    content: Option<&str>,
) -> ClassPropertyMapping<TcbInputMapping> {
    let mut obj: IndexMap<String, TcbInputMapping> = IndexMap::new();

    for item in metadata {
        let class_prop = item.name.clone();
        let binding_name = item.alias.clone().unwrap_or_else(|| class_prop.clone());
        let mut mapping = TcbInputMapping {
            class_property_name: class_prop.clone(),
            binding_property_name: binding_name,
            is_signal: item.is_signal,
            required: item.required,
            transform_type: None,
        };

        if let (Some(transform), Some(content)) = (&item.transform, content) {
            if transform.kind == "type" {
                if let Some(type_span) = &transform.type_span {
                    mapping.transform_type =
                        Some(substring(content, type_span.start, type_span.end));
                } else if transform.span.end > transform.span.start {
                    // ngtsc: a transform without parameters implicitly accepts `unknown`.
                    mapping.transform_type = Some("unknown".to_string());
                }
            }
        }

        obj.insert(class_prop, mapping);
    }

    ClassPropertyMapping::from_mappings(obj)
}

/// `createOutputPropertyMapping`.
pub fn create_output_property_mapping(metadata: &[&OutputMetadata]) -> ClassPropertyMapping {
    let mut obj: IndexMap<String, InputOrOutput> = IndexMap::new();

    for item in metadata {
        let class_prop = item.name.clone();
        let binding_name = item.alias.clone().unwrap_or_else(|| class_prop.clone());

        obj.insert(
            class_prop.clone(),
            InputOrOutput {
                class_property_name: class_prop,
                binding_property_name: binding_name,
                is_signal: false,
            },
        );
    }

    ClassPropertyMapping::from_mappings(obj)
}

fn filter_input_mappings(
    source: &ClassPropertyMapping<TcbInputMapping>,
    allowed: Option<&[HostDirectiveBinding]>,
) -> ClassPropertyMapping<TcbInputMapping> {
    let mut result: IndexMap<String, TcbInputMapping> = IndexMap::new();

    for HostDirectiveBinding {
        public_name,
        binding_name,
    } in allowed.unwrap_or_default()
    {
        let Some(bindings) = source.get_by_binding_property_name(public_name) else {
            continue;
        };
        for binding in bindings {
            result.insert(
                binding.class_property_name.clone(),
                TcbInputMapping {
                    class_property_name: binding.class_property_name.clone(),
                    binding_property_name: binding_name.clone(),
                    is_signal: binding.is_signal,
                    required: binding.required,
                    transform_type: binding.transform_type.clone(),
                },
            );
        }
    }

    ClassPropertyMapping::from_mappings(result)
}

fn filter_output_mappings(
    source: &ClassPropertyMapping,
    allowed: Option<&[HostDirectiveBinding]>,
) -> ClassPropertyMapping {
    let mut result: IndexMap<String, InputOrOutput> = IndexMap::new();

    for HostDirectiveBinding {
        public_name,
        binding_name,
    } in allowed.unwrap_or_default()
    {
        let Some(bindings) = source.get_by_binding_property_name(public_name) else {
            continue;
        };
        for binding in bindings {
            result.insert(
                binding.class_property_name.clone(),
                InputOrOutput {
                    class_property_name: binding.class_property_name.clone(),
                    binding_property_name: binding_name.clone(),
                    is_signal: binding.is_signal,
                },
            );
        }
    }

    ClassPropertyMapping::from_mappings(result)
}

/// The directives a host's `resolvedHostDirectives` put on every element the host matches, each
/// chain's inner host directives first. Mirrors ngtsc's `HostDirectivesResolver.resolve`
/// (`resolveHostDirectives`).
///
/// The analyzer attaches these to the declaration that hosts them, not to the template scope. A
/// host directive is not a member of the consumer's scope, so it is only ever registered
/// alongside its host and never under its own selector.
pub fn resolve_host_directives(
    resolved_host_directives: Option<&[ResolvedHostDirectiveMetadata]>,
    file_path: &str,
    requires_inline: bool,
    content: Option<&str>,
    consumer_path: Option<&str>,
    ancestors: &mut HashSet<String>,
    type_param_refs: &mut TypeParamRefs,
) -> Vec<TcbDirectiveMetadata> {
    let Some(resolved_host_directives) = resolved_host_directives.filter(|r| !r.is_empty()) else {
        return Vec::new();
    };

    let mut results = Vec::new();

    for hd in resolved_host_directives {
        let host_decl = &hd.directive;
        let host_decl_path = host_decl.file_path.as_deref().unwrap_or(file_path);
        let host_key = format!("{}#{}", host_decl_path, host_decl.name);
        if !ancestors.insert(host_key.clone()) {
            continue;
        }

        // Recursively resolve chained host directives first
        let chained = resolve_host_directives(
            host_decl.resolved_host_directives.as_deref(),
            host_decl_path,
            requires_inline,
            content,
            consumer_path,
            ancestors,
            type_param_refs,
        );
        ancestors.remove(&host_key);
        results.extend(chained);

        let host_meta = declaration_to_metadata(
            host_decl,
            host_decl_path,
            requires_inline,
            content,
            consumer_path,
            type_param_refs,
        );

        let mapped_inputs = filter_input_mappings(&host_meta.inputs, hd.inputs.as_deref());
        let mapped_outputs = filter_output_mappings(&host_meta.outputs, hd.outputs.as_deref());

        results.push(TcbDirectiveMetadata {
            match_source: MatchSource::HostDirective,
            inputs: mapped_inputs,
            outputs: mapped_outputs,
            ..host_meta
        });
    }

    results
}

/// The type references of the type parameters of each directive, keyed by the directive's
/// reference key: ngp's `ExtendedTcbTypeParameter.typeRefs`, which `TcbEnvironmentImpl` reads to
/// qualify the parameters when it writes a type constructor. Upstream's `TcbTypeParameter` has
/// no room for them, so they travel beside the directive metadata.
pub type TypeParamRefs = HashMap<String, Vec<Option<Vec<TypeRefMetadata>>>>;

/// How the binder matches the target's directives, over indices into
/// [`AdaptedTcbInput::directives`].
enum MatcherSpec {
    Selector(Vec<(Vec<CssSelector>, Vec<usize>)>),
    Selectorless(IndexMap<String, Vec<usize>>),
}

/// What `adaptTcbInput` builds before binding: the directive metadata the matcher registers and
/// the host element, owned here because the bound target borrows them.
pub struct AdaptedTcbInput {
    pub directives: Vec<TcbDirectiveMetadata>,
    matcher: MatcherSpec,
    pub host_element: Option<HostElement>,
    /// The directives on the host element: the target's host directives, then the target itself.
    host_directives: Vec<usize>,
    pub pipes: Option<HashMap<String, TcbPipeMetadata>>,
    pub target_meta: TcbComponentMetadata,
    pub id: TypeCheckId,
    pub schemas: Vec<SchemaMetadata>,
    pub is_standalone: bool,
    pub preserve_whitespaces: bool,
    pub type_param_refs: TypeParamRefs,
    /// The target's `foreignImports`, matched by `createForeignComponentMatcher`.
    foreign_imports: Option<Vec<ng_analyze::ForeignImportMetadata>>,
}

impl AdaptedTcbInput {
    /// The binder `adaptTcbInput` creates over its matcher.
    pub fn binder(&self) -> R3TargetBinder<'_, TcbDirectiveMetadata> {
        let matcher = match &self.matcher {
            MatcherSpec::Selector(entries) => {
                let mut selector_matcher = SelectorMatcher::<Vec<&TcbDirectiveMetadata>>::new();
                for (selectors, directives) in entries {
                    selector_matcher.add_selectables(
                        selectors,
                        directives.iter().map(|&i| &self.directives[i]).collect(),
                    );
                }
                DirectiveMatcher::SelectorMatcher(selector_matcher)
            }
            MatcherSpec::Selectorless(registry) => {
                let registry = registry
                    .iter()
                    .map(|(name, directives)| {
                        (
                            name.clone(),
                            directives.iter().map(|&i| &self.directives[i]).collect(),
                        )
                    })
                    .collect();
                DirectiveMatcher::SelectorlessMatcher(SelectorlessMatcher::new(registry))
            }
        };
        R3TargetBinder::new(
            Some(matcher),
            crate::directive_meta::create_foreign_component_matcher(
                self.foreign_imports.as_deref(),
            ),
        )
    }

    /// The target `adaptTcbInput` binds.
    pub fn target<'a>(&'a self, template_nodes: &'a [Node]) -> Target<'a, TcbDirectiveMetadata> {
        Target {
            template: Some(template_nodes),
            host: self.host_element.as_ref().map(|node| TargetHost {
                node,
                directives: self
                    .host_directives
                    .iter()
                    .map(|&i| &self.directives[i])
                    .collect(),
            }),
        }
    }

    /// The `tcbMeta` of the bound target, whose span comments record offsets through
    /// `span_offsets`.
    pub fn tcb_meta<'a>(
        &'a self,
        bound_target: &'a dyn BoundTarget<'a, TcbDirectiveMetadata>,
        span_offsets: &'a dyn TcbSpanOffsets,
    ) -> TcbTypeCheckBlockMetadata<'a> {
        TcbTypeCheckBlockMetadata {
            id: self.id.clone(),
            bound_target,
            pipes: self.pipes.as_ref(),
            schemas: self.schemas.clone(),
            is_standalone: self.is_standalone,
            preserve_whitespaces: self.preserve_whitespaces,
            span_offsets,
        }
    }
}

/// `adaptTcbInput`, up to the binding: the caller binds with [`AdaptedTcbInput::binder`] and
/// [`AdaptedTcbInput::target`].
pub fn adapt_tcb_input(
    target: &TcbTargetInput<'_>,
    type_check_id: &str,
    file_path: &str,
    config: &NgpTypeCheckingConfig,
    requires_inline: bool,
    content: Option<&str>,
) -> AdaptedTcbInput {
    let is_standalone = target.is_standalone;
    let is_selectorless = target.own_declaration.declaration_type == "component"
        && is_standalone
        && target.selectorless_enabled;

    let mut directives: Vec<TcbDirectiveMetadata> = Vec::new();
    let mut type_param_refs = TypeParamRefs::new();
    let push = |directives: &mut Vec<TcbDirectiveMetadata>, meta: TcbDirectiveMetadata| {
        directives.push(meta);
        directives.len() - 1
    };

    let declarations: Vec<&DeclarationMetadata> = if is_standalone {
        std::iter::once(&target.own_declaration)
            .chain(target.declarations.iter().filter(|d| {
                !(d.name == target.own_declaration.name
                    && d.r#ref.local_alias.as_deref() == Some(target.own_declaration.name.as_str())
                    && d.r#ref.consumer_import.is_none())
            }))
            .collect()
    } else {
        target.declarations.iter().collect()
    };

    let matcher = if is_selectorless {
        let mut registry: IndexMap<String, Vec<usize>> = IndexMap::new();
        for decl in &declarations {
            if decl.declaration_type != "directive" && decl.declaration_type != "component" {
                continue;
            }
            let decl_path = decl.file_path.as_deref().unwrap_or(file_path);
            let meta = declaration_to_metadata(
                decl,
                decl_path,
                requires_inline,
                content,
                Some(file_path),
                &mut type_param_refs,
            );
            let host_directives = resolve_host_directives(
                decl.resolved_host_directives.as_deref(),
                decl_path,
                requires_inline,
                content,
                Some(file_path),
                &mut HashSet::new(),
                &mut type_param_refs,
            );
            let mut entry: Vec<usize> = host_directives
                .into_iter()
                .map(|hd| push(&mut directives, hd))
                .collect();
            entry.push(push(&mut directives, meta));
            registry.entry(decl.name.clone()).or_default().extend(entry);
        }
        MatcherSpec::Selectorless(registry)
    } else {
        let mut entries: Vec<(Vec<CssSelector>, Vec<usize>)> = Vec::new();
        for decl in &declarations {
            if decl.declaration_type != "directive" && decl.declaration_type != "component" {
                continue;
            }
            let Some(selector) = decl.selector.as_deref().filter(|s| !s.is_empty()) else {
                continue;
            };
            let decl_path = decl.file_path.as_deref().unwrap_or(file_path);
            let host_directives = resolve_host_directives(
                decl.resolved_host_directives.as_deref(),
                decl_path,
                requires_inline,
                content,
                Some(file_path),
                &mut HashSet::new(),
                &mut type_param_refs,
            );
            let mut entry: Vec<usize> = host_directives
                .into_iter()
                .map(|hd| push(&mut directives, hd))
                .collect();
            let meta = declaration_to_metadata(
                decl,
                decl_path,
                requires_inline,
                content,
                Some(file_path),
                &mut type_param_refs,
            );
            entry.push(push(&mut directives, meta));
            // Upstream's `CssSelector.parse` throws on an invalid selector; the analyzer reports
            // those, so such a declaration matches nothing here.
            let selectors = CssSelector::parse(selector).unwrap_or_default();
            entries.push((selectors, entry));
        }
        MatcherSpec::Selector(entries)
    };

    let host_directives_on_target = resolve_host_directives(
        target.own_declaration.resolved_host_directives.as_deref(),
        file_path,
        requires_inline,
        content,
        Some(file_path),
        &mut HashSet::new(),
        &mut type_param_refs,
    );

    let host = if config.type_check_host_bindings {
        adapt_host_element(target, content)
    } else {
        None
    };
    let host_directives = if host.is_some() {
        let mut indices: Vec<usize> = host_directives_on_target
            .into_iter()
            .map(|hd| push(&mut directives, hd))
            .collect();
        let own = declaration_to_metadata(
            &target.own_declaration,
            file_path,
            requires_inline,
            content,
            Some(file_path),
            &mut type_param_refs,
        );
        indices.push(push(&mut directives, own));
        indices
    } else {
        Vec::new()
    };

    let mut pipes: Option<HashMap<String, TcbPipeMetadata>> = None;

    if let Some(pipe_registry) = &target.pipe_registry {
        for (name, meta) in pipe_registry {
            let is_same_file = meta.file_path.as_deref() == Some(file_path);
            let is_local = (requires_inline && is_same_file) || meta.import_path.is_none();
            let module_name = if is_local {
                None
            } else {
                meta.import_path.clone()
            };
            pipes.get_or_insert_with(HashMap::new).insert(
                name.clone(),
                TcbPipeMetadata {
                    name: name.clone(),
                    r#ref: TcbReferenceMetadata {
                        key: match &meta.import_path {
                            Some(import_path) => format!("{}#{}", import_path, meta.class_name),
                            None => format!("{}#{}", file_path, meta.class_name),
                        },
                        name: meta.class_name.clone(),
                        module_name,
                        is_local,
                        unexported_diagnostic: None,
                        node_name_span: None,
                        node_file_path: None,
                    },
                    is_explicitly_deferred: meta.is_explicitly_deferred,
                    deferred_blocks: meta
                        .deferred_blocks
                        .as_ref()
                        .map(|blocks| blocks.iter().cloned().collect()),
                },
            );
        }
    }

    let type_parameters = map_type_parameters(target.type_parameters);
    let type_arguments = type_parameters.as_ref().map(|params| {
        if config.base.use_context_generic_type {
            params.iter().map(|p| p.name.clone()).collect()
        } else {
            vec!["any".to_string(); params.len()]
        }
    });

    let typecheck_import = target
        .class_meta
        .r#ref
        .as_ref()
        .and_then(|r| r.typecheck_import.as_ref());
    let is_local = requires_inline || typecheck_import.is_none();
    let module_name = if is_local {
        None
    } else {
        typecheck_import.map(|i| i.specifier.clone())
    };

    let target_meta = TcbComponentMetadata {
        r#ref: TcbReferenceMetadata {
            key: match typecheck_import {
                Some(import) => format!("{}#{}", import.specifier, target.class_name),
                None => format!("{}#{}", file_path, target.class_name),
            },
            name: target.class_name.clone(),
            module_name,
            is_local,
            unexported_diagnostic: None,
            node_name_span: None,
            node_file_path: None,
        },
        type_parameters,
        type_arguments,
    };

    AdaptedTcbInput {
        directives,
        matcher,
        host_element: host,
        host_directives,
        pipes,
        target_meta,
        id: type_check_id.to_string(),
        schemas: target.schemas.clone(),
        is_standalone: target.is_standalone,
        preserve_whitespaces: target.preserve_whitespaces.unwrap_or(false),
        type_param_refs,
        foreign_imports: target.foreign_imports.map(<[_]>::to_vec),
    }
}

/// `createSpan`: a span of the given offsets in a dummy file, its locations on line 0.
fn create_span(file: &Arc<ParseSourceFile>, start: u32, end: u32) -> ParseSourceSpan {
    let (start, end) = (start as usize, end as usize);
    ParseSourceSpan::new(
        ParseLocation::new(file.clone(), start, 0, start),
        ParseLocation::new(file.clone(), end, 0, end),
    )
}

/// `isStaticSourceNode`.
fn is_static_source_node(node: &ExpressionValueMetadata) -> bool {
    matches!(
        node.kind,
        ExpressionValueKindMetadata::Identifier | ExpressionValueKindMetadata::String
    )
}

fn adapt_host_element(target: &TcbTargetInput<'_>, content: Option<&str>) -> Option<HostElement> {
    // We don't use the name for anything so just pass a dummy one.
    let file = ParseSourceFile::new("", "hostTcb.ts");
    let mut object_literal_bindings: Vec<HostObjectLiteralBinding> = Vec::new();
    let mut host_binding_decorators: Vec<HostBindingDecorator> = Vec::new();
    let mut host_listener_decorators: Vec<HostListenerDecorator> = Vec::new();

    for prop in target.host_properties {
        if !is_static_source_node(&prop.key)
            || prop.value.kind != ExpressionValueKindMetadata::String
        {
            continue;
        }

        object_literal_bindings.push(HostObjectLiteralBinding {
            key: adapt_source_node(&prop.key, &file, content),
            value: adapt_source_node(&prop.value, &file, content),
            source_span: create_span(
                &file,
                prop.key.source_span.start,
                prop.value.source_span.end,
            ),
        });
    }

    for decorator in target.host_bindings {
        // ngtsc only type-checks `@HostBinding`s on property declarations; those on getters and
        // setters are emitted but never reach the type-check block (upstream 69f705cf2d).
        // https://github.com/angular/angular/blob/cda8962/packages/compiler-cli/src/ngtsc/annotations/directive/src/shared.ts#L681-L682
        if decorator.is_accessor || !is_static_source_node(&decorator.member_name) {
            continue;
        }

        host_binding_decorators.push(HostBindingDecorator {
            member_name: adapt_static_source_node(&decorator.member_name, &file, content),
            member_span: create_span(
                &file,
                decorator.member_span.start,
                decorator.member_span.end,
            ),
            decorator_span: create_span(
                &file,
                decorator.decorator_span.start,
                decorator.decorator_span.end,
            ),
            arguments: decorator
                .arguments
                .iter()
                .map(|arg| adapt_source_node(arg, &file, content))
                .collect(),
        });
    }

    for decorator in target.host_listeners {
        let Some(event_name) = decorator
            .event_name
            .as_ref()
            .filter(|e| e.kind == ExpressionValueKindMetadata::String)
        else {
            continue;
        };
        if !is_static_source_node(&decorator.method_name) {
            continue;
        }

        host_listener_decorators.push(HostListenerDecorator {
            event_name: Some(SourceNode::Static(adapt_static_source_node(
                event_name, &file, content,
            ))),
            member_name: adapt_static_source_node(&decorator.method_name, &file, content),
            member_span: create_span(
                &file,
                decorator.member_span.start,
                decorator.member_span.end,
            ),
            decorator_span: create_span(
                &file,
                decorator.decorator_span.start,
                decorator.decorator_span.end,
            ),
            arguments: decorator
                .args
                .iter()
                .map(|arg| adapt_source_node(arg, &file, content))
                .collect(),
        });
    }

    let own = &target.own_declaration;
    create_host_element(
        if own.declaration_type == "directive" {
            HostElementType::Directive
        } else {
            HostElementType::Component
        },
        own.selector.as_deref().filter(|s| !s.is_empty()),
        &create_span(&file, own.name_span.start, own.name_span.end),
        &object_literal_bindings,
        &host_binding_decorators,
        &host_listener_decorators,
    )
}

/// `adaptSourceNode` of a node known to be static (`as StaticSourceNode`).
fn adapt_static_source_node(
    node: &ExpressionValueMetadata,
    file: &Arc<ParseSourceFile>,
    content: Option<&str>,
) -> StaticSourceNode {
    match adapt_source_node(node, file, content) {
        SourceNode::Static(node) => node,
        SourceNode::Unspecified { .. } => unreachable!("checked with isStaticSourceNode"),
    }
}

fn adapt_source_node(
    node: &ExpressionValueMetadata,
    file: &Arc<ParseSourceFile>,
    content: Option<&str>,
) -> SourceNode {
    let source_span = create_span(file, node.source_span.start, node.source_span.end);
    let source = content
        .map(|content| substring(content, node.source_span.start, node.source_span.end))
        .unwrap_or_default();

    if is_static_source_node(node) {
        return SourceNode::Static(StaticSourceNode {
            kind: if node.kind == ExpressionValueKindMetadata::String {
                StaticSourceNodeKind::String
            } else {
                StaticSourceNodeKind::Identifier
            },
            text: node.text.clone().unwrap_or_default(),
            source,
            source_span,
        });
    }

    SourceNode::Unspecified { source_span }
}

/// The inputs among a declaration's fields, the names its coercion fields name, and whether an
/// input is coerced (ngp marks `isCoerced` on the inputs it finds a coercion for).
fn inputs_and_coercions(fields: &[AngularFieldMetadata]) -> (Vec<&InputMetadata>, HashSet<&str>) {
    let mut inputs_list: Vec<&InputMetadata> = Vec::new();
    let mut coercions: HashSet<&str> = HashSet::new();
    for f in fields {
        if f.kind == "input" {
            if let Some(input) = &f.input {
                inputs_list.push(input);
            }
        } else if f.kind == "coercion" {
            if let Some(coercion) = &f.coercion {
                coercions.insert(coercion);
            }
        }
    }
    (inputs_list, coercions)
}

fn declaration_to_metadata(
    decl: &DeclarationMetadata,
    file_path: &str,
    requires_inline: bool,
    content: Option<&str>,
    consumer_path: Option<&str>,
    type_param_refs: &mut TypeParamRefs,
) -> TcbDirectiveMetadata {
    // TODO: This TcbDirectiveMetadata is largely a stub. Many properties are hardcoded
    // to false, empty sets, or null (like isStandalone, typeParameters, ngTemplateGuards, etc).
    let is_same_file = consumer_path == Some(file_path);
    // The TCB is inlined into a copy of the consumer's file, which declares this directive too.
    let is_inlined_same_file = requires_inline && is_same_file;
    let typecheck_import = decl.r#ref.typecheck_import.as_ref();
    // A reference the emit strategy could not import (`invalidReason`, e.g. an unexported host
    // directive from a package) is not local: the TCB reports it instead.
    let is_local =
        is_inlined_same_file || (typecheck_import.is_none() && decl.r#ref.invalid_reason.is_none());
    let module_name = if is_local {
        None
    } else {
        typecheck_import.map(|i| i.specifier.clone())
    };
    let symbol_name = if is_local {
        decl.name.clone()
    } else {
        typecheck_import
            .map(|i| i.symbol.clone())
            .unwrap_or_else(|| decl.name.clone())
    };
    let fields: &[AngularFieldMetadata] = decl
        .flattened_fields
        .as_deref()
        .or(decl.fields.as_deref())
        .unwrap_or_default();

    let key = match typecheck_import {
        Some(import) => format!("{}#{}", import.specifier, symbol_name),
        None => format!("{}#{}", file_path, symbol_name),
    };

    let (inputs_list, coercions) = inputs_and_coercions(fields);
    let outputs_list: Vec<&OutputMetadata> = fields
        .iter()
        .filter(|f| f.kind == "output")
        .filter_map(|f| f.output.as_ref())
        .collect();

    let coerced_input_fields: HashSet<String> = inputs_list
        .iter()
        .filter(|i| {
            !i.is_signal
                && (i.transform.is_some() || i.is_coerced || coercions.contains(i.name.as_str()))
        })
        .map(|i| i.name.clone())
        .collect();
    let field_inputs = || {
        fields
            .iter()
            .filter(|f| f.kind == "input")
            .filter_map(|f| f.input.as_ref())
    };

    let type_parameters = map_type_parameters(decl.type_parameters.as_deref());
    if let Some(params) = &decl.type_parameters {
        type_param_refs.insert(
            key.clone(),
            params.iter().map(|p| p.type_refs.clone()).collect(),
        );
    }

    TcbDirectiveMetadata {
        match_source: MatchSource::Selector,
        r#ref: TcbReferenceMetadata {
            key,
            name: symbol_name,
            module_name,
            is_local,
            unexported_diagnostic: decl.r#ref.invalid_reason.clone(),
            node_file_path: Some(file_path.to_string()),
            node_name_span: Some(AbsoluteSourceSpan::new(
                decl.name_span.start as usize,
                decl.name_span.end as usize,
            )),
        },
        name: decl.name.clone(),
        selector: decl.selector.clone().filter(|s| !s.is_empty()),
        is_component: decl.declaration_type == "component",
        is_generic: decl.type_parameters.as_ref().is_some_and(|p| !p.is_empty()),
        is_structural: decl.is_structural,
        is_standalone: decl.is_standalone.unwrap_or(false),
        is_explicitly_deferred: decl.is_explicitly_deferred,
        deferred_blocks: decl
            .deferred_blocks
            .as_ref()
            .map(|blocks| blocks.iter().cloned().collect()),
        preserve_whitespaces: false,
        export_as: decl.export_as.clone(),
        type_parameters,
        inputs: create_input_property_mapping(
            &inputs_list,
            if is_inlined_same_file { content } else { None },
        ),
        outputs: create_output_property_mapping(&outputs_list),
        // A type constructor whose bounds reference types the directive's file does not export
        // can only be written where those types are in scope (compiler-cli splices it into the
        // class as `ngTypeCtor`, which ngp does not). An inlined TCB is in a copy of that very
        // file, so its type constructor is emitted there like any other (upstream's preprocessor,
        // fffcdc54ce "inline type constructor when dependency are in the same file").
        requires_inline_type_ctor: decl.has_non_exported_bounds && !is_inlined_same_file,
        ng_template_guards: decl
            .ng_template_guards
            .iter()
            .map(|g| TemplateGuardMeta {
                input_name: g.input_name.clone(),
                r#type: if g.type_ == "binding" {
                    TemplateGuardType::Binding
                } else {
                    TemplateGuardType::Invocation
                },
            })
            .collect(),
        has_ng_template_context_guard: decl.has_ng_template_context_guard,
        has_ng_field_directive: decl.has_ng_field_directive,
        coerced_input_fields,
        restricted_input_fields: field_inputs()
            .filter(|i| i.is_restricted)
            .map(|i| i.name.clone())
            .collect(),
        string_literal_input_fields: field_inputs()
            .filter(|i| i.is_literal)
            .map(|i| i.name.clone())
            .collect(),
        undeclared_input_fields: field_inputs()
            .filter(|i| i.property_span.is_none())
            .map(|i| i.name.clone())
            .collect(),
        public_methods: decl.public_methods.iter().cloned().collect(),
        ng_content_selectors: decl.ng_content_selectors.clone(),
        animation_trigger_names: decl.animation_trigger_names.as_ref().map(|names| {
            LegacyAnimationTriggerNames {
                includes_dynamic_animations: names.includes_dynamic_animations,
                static_trigger_names: names.static_trigger_names.clone(),
            }
        }),
    }
}

fn map_type_parameters(params: Option<&[TypeParameterMetadata]>) -> Option<Vec<TcbTypeParameter>> {
    params.map(|params| {
        params
            .iter()
            .map(|p| TcbTypeParameter {
                name: p.name.clone(),
                representation: p.representation.clone(),
                representation_with_default: p.representation_with_default.clone(),
            })
            .collect()
    })
}
