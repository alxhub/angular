//! Hot module replacement (`_enableHmr`): a port of the TS pipeline's `src/hmr.ts` and of the
//! pieces of upstream it drives.
//!
//! After every component the TS pipeline appends an initializer that loads the component's
//! update module whenever the dev server reports a change (`compileHmrInitializer`), and exposes
//! `emitHmrUpdateModule` (`compileHmrUpdateCallback` / `getHmrUpdateDeclaration`) to compile the
//! standalone update module for a single component class. Both share dependency extraction over
//! what the component compiled to (`extractHmrDependenciesFromOutput`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/render3/r3_hmr_compiler.ts
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler-cli/src/ngtsc/hmr/src/extract_dependencies_output.ts

use std::collections::HashSet;

use ng_analyze::{ConstEnumMemberKind, ConstEnumMemberMetadata, TopLevelReferenceMetadata};
use ng_template_pipeline::output::{
    BinaryOperator, FnParam, OutputExpr, OutputLiteralMapEntry, OutputStmt, VarModifier,
};
use ng_template_pipeline::{
    visit_expressions_in_expression, DeferMetadata, ExpressionVisitor, VisitorContextFlag,
};
use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::{GetSpan, SourceType};

use crate::import_manager::ImportManager;

/// Upstream `R3HmrNamespaceDependency`: a module the update callback receives as a namespace.
#[derive(Debug, Clone, PartialEq)]
pub struct R3HmrNamespaceDependency {
    pub module_name: String,
    /// The local the update callback binds the namespace to (`ɵhmr<index>`).
    pub assigned_name: String,
}

/// An entry of upstream `R3HmrMetadata.localDependencies`: a file-local binding the update
/// callback receives, and the expression the initializer passes for it.
#[derive(Debug, Clone, PartialEq)]
pub struct R3HmrLocalDependency {
    pub name: String,
    pub runtime_representation: OutputExpr,
}

/// Upstream `R3HmrMetadata`.
#[derive(Debug, Clone, PartialEq)]
pub struct R3HmrMetadata {
    /// The component class.
    pub type_expr: OutputExpr,
    pub class_name: String,
    /// The file the component lives in, as the dev server identifies it.
    pub file_path: String,
    pub local_dependencies: Vec<R3HmrLocalDependency>,
    pub namespace_dependencies: Vec<R3HmrNamespaceDependency>,
}

/// What a component compiled to, kept for its HMR initializer (the TS pipeline's
/// `HmrComponentCompilation`).
pub struct HmrComponentCompilation {
    /// The printed `ɵcmp` initializer.
    pub definition: String,
    /// The `ɵfac` initializer.
    pub factory: OutputExpr,
    pub defer: DeferMetadata,
}

/// What a component compiled to, as far as HMR needs it (`HmrCompiledOutput`).
pub struct HmrCompiledOutput<'a> {
    /// The `ɵcmp` initializer. `format_component_definition` prints the definition as text
    /// rather than building it as an output AST, so its reads are found in that text.
    pub definition: &'a str,
    /// The `ɵfac` initializer.
    pub factory: &'a OutputExpr,
    /// How the `@defer` blocks load their dependencies.
    pub defer_block_metadata: &'a DeferMetadata,
    /// The `ɵsetClassMetadata` statement, unless TestBed support is off.
    pub class_metadata: Option<&'a OutputExpr>,
    /// The `ɵsetClassDebugInfo` statement.
    pub debug_info: Option<&'a OutputExpr>,
}

/// The inputs of [`extract_hmr_metadata`] (the TS pipeline's `HmrMetadataOptions`).
pub struct HmrMetadataOptions<'a> {
    pub class_name: &'a str,
    pub file_path: &'a str,
    /// The analyzer's root-scope reads inside the class's decorator metadata
    /// (`classMeta.topLevelReferences`).
    pub top_level_references: &'a [TopLevelReferenceMetadata],
    /// The file's root-scope runtime bindings (`topLevelValueBindings`).
    pub top_level_value_bindings: &'a [String],
    pub compiled: HmrCompiledOutput<'a>,
}

/// Port of `extractHmrMetadata` (`src/hmr.ts`): the metadata of the component's HMR
/// initializer, or `None` when HMR is unavailable for it (a const enum it reads has a member
/// that did not fold to a primitive).
pub fn extract_hmr_metadata(
    options: &HmrMetadataOptions<'_>,
    imports: &ImportManager,
) -> Result<Option<R3HmrMetadata>, String> {
    let Some(dependencies) = extract_hmr_dependencies_from_output(
        options.class_name,
        &options.compiled,
        options.top_level_references,
        &options
            .top_level_value_bindings
            .iter()
            .map(String::as_str)
            .collect(),
        imports,
    )?
    else {
        return Ok(None);
    };
    Ok(Some(R3HmrMetadata {
        type_expr: OutputExpr::variable(options.class_name),
        class_name: options.class_name.to_string(),
        file_path: options.file_path.to_string(),
        local_dependencies: dependencies.local,
        namespace_dependencies: dependencies.external,
    }))
}

/// The dependencies `extractHmrDependenciesFromOutput` returns.
struct HmrDependencies {
    local: Vec<R3HmrLocalDependency>,
    external: Vec<R3HmrNamespaceDependency>,
}

/// Port of `extractHmrDependenciesFromOutput`: visits what the component compiled to, in
/// upstream's order, then keeps the reads of the file's own bindings (other than the class) and
/// numbers the namespaces read.
fn extract_hmr_dependencies_from_output(
    class_name: &str,
    output: &HmrCompiledOutput<'_>,
    top_level_references: &[TopLevelReferenceMetadata],
    available_top_level: &HashSet<&str>,
    imports: &ImportManager,
) -> Result<Option<HmrDependencies>, String> {
    let mut visitor = PotentialTopLevelReadsVisitor::new(imports);
    visitor.visit_raw_source(output.definition)?;
    visitor.visit_expression(output.factory)?;
    if let Some(class_metadata) = output.class_metadata {
        visitor.visit_expression(class_metadata)?;
    }
    if let Some(debug_info) = output.debug_info {
        visitor.visit_expression(debug_info)?;
    }
    match output.defer_block_metadata {
        DeferMetadata::PerBlock { blocks } => {
            for loader in blocks.iter().filter_map(|(_, loader)| loader.as_ref()) {
                visitor.visit_expression(loader)?;
            }
        }
        DeferMetadata::PerComponent { dependencies_fn } => {
            if let Some(dependencies_fn) = dependencies_fn {
                visitor.visit_expression(dependencies_fn)?;
            }
        }
    }

    let mut local = Vec::new();
    let mut seen_locals: HashSet<&str> = HashSet::new();
    for read in &visitor.all_reads {
        let read_name = read.as_str();
        if read_name == class_name
            || seen_locals.contains(read_name)
            || !available_top_level.contains(read_name)
        {
            continue;
        }
        let Some(runtime_representation) =
            get_runtime_representation(read_name, top_level_references)
        else {
            return Ok(None);
        };
        local.push(R3HmrLocalDependency {
            name: read_name.to_string(),
            runtime_representation,
        });
        seen_locals.insert(read_name);
    }
    let external = visitor
        .namespace_reads
        .into_iter()
        .enumerate()
        .map(|(index, module_name)| R3HmrNamespaceDependency {
            module_name,
            assigned_name: format!("ɵhmr{index}"),
        })
        .collect();
    Ok(Some(HmrDependencies { local, external }))
}

/// Port of `READ_RESOLVER.getRuntimeRepresentation` (`src/hmr.ts`): a read is passed by
/// reference, except a const enum, whose values TypeScript inlines: it is passed as an object
/// literal of its members instead, or not at all (`None`) when one of them did not fold to a
/// primitive.
/// https://github.com/angular/angular/blob/e3ac727/packages/compiler-cli/src/ngtsc/hmr/src/extract_dependencies.ts#L96-L139
fn get_runtime_representation(
    name: &str,
    top_level_references: &[TopLevelReferenceMetadata],
) -> Option<OutputExpr> {
    // Only the analyzer's reads say whether a name is a const enum; a generated reference never
    // is one.
    let Some(const_enum) = top_level_references
        .iter()
        .find(|reference| reference.name == name && reference.is_const_enum)
    else {
        return Some(OutputExpr::variable(name));
    };
    let members = const_enum.const_enum_members.as_ref()?;
    Some(OutputExpr::LiteralMap(
        members
            .iter()
            .map(|member| {
                OutputLiteralMapEntry::property(&member.key, const_enum_member_value(member))
            })
            .collect(),
    ))
}

/// `constEnumMemberValue` (`src/hmr.ts`).
fn const_enum_member_value(member: &ConstEnumMemberMetadata) -> OutputExpr {
    match member.kind {
        ConstEnumMemberKind::String => OutputExpr::single_quote_string(&member.value),
        // The analyzer prints the number as JavaScript does, which `Number()` reads back.
        ConstEnumMemberKind::Number => {
            OutputExpr::number(member.value.parse::<f64>().unwrap_or(f64::NAN))
        }
        ConstEnumMemberKind::Boolean => OutputExpr::bool(member.value == "true"),
        ConstEnumMemberKind::Null => OutputExpr::null(),
        ConstEnumMemberKind::Undefined => OutputExpr::undefined(),
    }
}

/// Port of `PotentialTopLevelReadsVisitor` with the TS pipeline's `RawSourceTopLevelReadsVisitor`
/// override: collects the variables and namespaces an output AST reads, in visiting order.
struct PotentialTopLevelReadsVisitor<'i> {
    imports: &'i ImportManager,
    /// `allReads`: the name of every read, in order (duplicates included).
    all_reads: Vec<String>,
    /// `namespaceReads`: the modules referenced, in the order first referenced.
    namespace_reads: Vec<String>,
}

impl<'i> PotentialTopLevelReadsVisitor<'i> {
    fn new(imports: &'i ImportManager) -> Self {
        Self {
            imports,
            all_reads: Vec::new(),
            namespace_reads: Vec::new(),
        }
    }

    fn add_namespace_read(&mut self, module_name: &str) {
        if !self.namespace_reads.iter().any(|m| m == module_name) {
            self.namespace_reads.push(module_name.to_string());
        }
    }

    /// Visits `expr` the way upstream's `RecursiveAstVisitor` does. Only leaves are acted on,
    /// so the children-first order of [`visit_expressions_in_expression`] reads them in the same
    /// order.
    fn visit_expression(&mut self, expr: &OutputExpr) -> Result<(), String> {
        let mut leaves: Vec<&OutputExpr> = Vec::new();
        let visitor: &mut ExpressionVisitor<'_, '_> = &mut |e, _| {
            if matches!(
                e,
                OutputExpr::ReadVar(_)
                    | OutputExpr::ExternalExpr { .. }
                    | OutputExpr::WrappedNodeExpr(_)
            ) {
                leaves.push(e);
            }
        };
        visit_expressions_in_expression(expr, visitor, VisitorContextFlag::NONE);
        for leaf in leaves {
            match leaf {
                // `visitReadVarExpr`.
                OutputExpr::ReadVar(name) => self.all_reads.push(read_name(name).to_string()),
                // `visitExternalExpr`: a module reference, which this pipeline prints through
                // the module's namespace alias (`None` for module-less globals like `ngDevMode`).
                OutputExpr::ExternalExpr {
                    module: Some(namespace),
                    ..
                } => {
                    if let Some(module_name) =
                        namespace.strip_prefix(crate::module::UNRESOLVED_MODULE_PREFIX)
                    {
                        self.add_namespace_read(module_name);
                    } else if let Some(module_name) = self.imports.module_for_namespace(namespace) {
                        self.add_namespace_read(module_name);
                    }
                }
                // `visitWrappedNodeExpr` → `addWrappedNodeReads`.
                OutputExpr::WrappedNodeExpr(source) => self.visit_raw_source(source)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// `addWrappedNodeReads` for source text this pipeline re-emits verbatim (a `RawSource`):
    /// the file-level names it reads. The TS pipeline picks the analyzer's root-scope reads
    /// (`topLevelReferences`) whose spans fall inside the slice; this pipeline keeps the text
    /// rather than the spans, so the reads are the names the text leaves unbound, in source
    /// order (the order the analyzer's reads are sorted in). Generated namespace aliases in the
    /// text are namespace reads: no binding in the file can shadow one
    /// (`namespaceAliasConflicts`).
    // TODO(parity): for the component definition, which `format_component_definition` prints as
    // text, the generated code reads its own locals (`rf`, `ctx`, listener parameters); upstream
    // counts those `ReadVarExpr`s too, and so would pass a file-level binding of the same name.
    fn visit_raw_source(&mut self, source: &str) -> Result<(), String> {
        let allocator = Allocator::default();
        let wrapped = format!("({source});");
        let parsed = Parser::new(&allocator, &wrapped, SourceType::ts()).parse();
        if !parsed.diagnostics.is_empty() {
            return Err(format!(
                "HMR dependency extraction could not parse emitted code: {:?}",
                parsed.diagnostics
            ));
        }
        let semantic = SemanticBuilder::new()
            .with_build_nodes(true)
            .build(&parsed.program)
            .semantic;
        let scoping = semantic.scoping();
        let nodes = semantic.nodes();
        let mut reads: Vec<(u32, &str)> = scoping
            .root_unresolved_references()
            .iter()
            .flat_map(|(name, references)| {
                references.iter().filter_map(move |&reference_id| {
                    let reference = scoping.get_reference(reference_id);
                    reference.is_value().then(|| {
                        let span = nodes.get_node(reference.node_id()).span();
                        (span.start, name.as_str())
                    })
                })
            })
            .collect();
        reads.sort_by_key(|(start, _)| *start);
        for (_, name) in reads {
            match self.imports.module_for_namespace(name) {
                Some(module_name) => self.add_namespace_read(module_name),
                None => self.all_reads.push(name.to_string()),
            }
        }
        Ok(())
    }
}

/// `readName` (`src/hmr.ts`): the variable a (possibly dotted) read names.
fn read_name(name: &str) -> &str {
    name.split_once('.').map_or(name, |(head, _)| head)
}

/// Upstream `compileHmrInitializer`: an IIFE that loads the component's update module when the
/// dev server reports a change, and once on load. `emit_types` is the printer's `printTypes`,
/// under which `import.meta` reads get a `@ts-ignore` (it is only valid in ES2020 modules).
pub fn compile_hmr_initializer(
    meta: &R3HmrMetadata,
    imports: &mut ImportManager,
    emit_types: bool,
) -> OutputExpr {
    let module_name = "m";
    let data_name = "d";
    let timestamp_name = "t";
    let id_name = "id";
    let import_callback_name = format!("{}_HmrLoad", meta.class_name);
    let any = || Some("any".to_string());
    let param = |name: &str| FnParam::with_type(name, "any");
    let import_meta = || OutputExpr::variable("import").prop("meta");
    let namespaces = meta
        .namespace_dependencies
        .iter()
        .map(|dep| OutputExpr::variable(imports.get_or_create_namespace(&dep.module_name)))
        .collect();
    let default_read = OutputExpr::variable(module_name).prop("default");
    let replace_call = OutputExpr::call(
        core(imports, "ɵɵreplaceMetadata"),
        vec![
            meta.type_expr.clone(),
            default_read.clone(),
            OutputExpr::array(namespaces),
            OutputExpr::array(
                meta.local_dependencies
                    .iter()
                    .map(|l| l.runtime_representation.clone())
                    .collect(),
            ),
            import_meta(),
            OutputExpr::variable(id_name),
        ],
    );
    let replace_callback = OutputExpr::arrow_function(
        vec![param(module_name)],
        OutputExpr::binary(BinaryOperator::And, default_read, replace_call),
        any(),
    );
    let url = OutputExpr::call(
        core(imports, "ɵɵgetReplaceMetadataURL"),
        vec![
            OutputExpr::variable(id_name),
            OutputExpr::variable(timestamp_name),
            import_meta().prop("url"),
        ],
    );
    let import_callback = OutputStmt::DeclareFnStmt {
        name: import_callback_name.clone(),
        params: vec![param(timestamp_name)],
        body: with_import_meta_ts_ignore(
            emit_types,
            OutputExpr::call(
                dynamic_import(&url, "@vite-ignore", emit_types).prop("then"),
                vec![replace_callback],
            )
            .to_stmt(),
        ),
        return_type: any(),
    };
    let update_callback = OutputExpr::arrow_function(
        vec![param(data_name)],
        OutputExpr::binary(
            BinaryOperator::And,
            OutputExpr::binary(
                BinaryOperator::Identical,
                OutputExpr::variable(data_name).prop("id"),
                OutputExpr::variable(id_name),
            ),
            OutputExpr::call(
                OutputExpr::variable(import_callback_name.clone()),
                vec![OutputExpr::variable(data_name).prop("timestamp")],
            ),
        ),
        any(),
    );
    let initial_call = OutputExpr::call(
        OutputExpr::variable(import_callback_name),
        vec![OutputExpr::call(
            OutputExpr::variable("Date").prop("now"),
            Vec::new(),
        )],
    );
    let hot_read = import_meta().prop("hot");
    let hot_listener = OutputExpr::call(
        hot_read.clone().prop("on"),
        vec![
            OutputExpr::single_quote_string("angular:component-update"),
            update_callback,
        ],
    );
    let mut body = vec![
        OutputStmt::DeclareVarStmt {
            name: id_name.to_string(),
            value: Some(OutputExpr::single_quote_string(encode_uri_component(
                &format!("{}@{}", meta.file_path, meta.class_name),
            ))),
            modifier: VarModifier::Const,
            type_name: None,
        },
        import_callback,
        crate::metadata::dev_only_guarded_expression(initial_call).to_stmt(),
    ];
    body.extend(with_import_meta_ts_ignore(
        emit_types,
        crate::metadata::dev_only_guarded_expression(OutputExpr::binary(
            BinaryOperator::And,
            hot_read,
            hot_listener,
        ))
        .to_stmt(),
    ));
    OutputExpr::call(
        OutputExpr::arrow_function(Vec::new(), OutputExpr::Block(body), any()),
        Vec::new(),
    )
}

/// One compiled definition field passed to [`compile_hmr_update_callback`]
/// (`definitions` parameter of upstream `compileHmrUpdateCallback`).
pub struct HmrUpdateDefinition {
    /// Static field name on the class (e.g. `"ɵfac"`, `"ɵcmp"`).
    pub name: String,
    /// The field's initializer expression, if any.
    pub initializer: Option<OutputExpr>,
    /// Extra statements emitted after assigning `<ClassName>.<name> = <initializer>;`
    /// (e.g. `ɵsetClassMetadata`, `ɵsetClassDebugInfo`).
    pub statements: Vec<OutputStmt>,
}

/// Converts a compiled embedded view expression (`OutputExpr::FunctionExpr`) into a statement
/// (`function Name(...) { ... }`) suitable for emitting inside the HMR update callback body.
pub fn embedded_view_to_stmt(view: OutputExpr) -> OutputStmt {
    match view {
        OutputExpr::FunctionExpr {
            name: Some(name),
            params,
            body,
            return_type,
        } => OutputStmt::DeclareFnStmt {
            name,
            params,
            body,
            return_type,
        },
        other => other.to_stmt(),
    }
}

/// Port of upstream `compileHmrUpdateCallback` (`r3_hmr_compiler.ts`):
/// compiles `function <ClassName>_UpdateMetadata(<ClassName>, ɵɵnamespaces, ...locals) { ... }`.
pub fn compile_hmr_update_callback(
    definitions: Vec<HmrUpdateDefinition>,
    constant_statements: Vec<OutputStmt>,
    meta: &R3HmrMetadata,
) -> OutputStmt {
    let namespaces = "ɵɵnamespaces";
    let any = || Some("any".to_string());
    let param = |name: &str| FnParam::with_type(name, "any");

    let mut params = vec![param(&meta.class_name), param(namespaces)];
    for local in &meta.local_dependencies {
        params.push(param(&local.name));
    }

    let mut body: Vec<OutputStmt> = Vec::new();

    // Declare variables that read out the individual namespaces:
    // `const ɵhmr0: any = ɵɵnamespaces[0];`
    for (i, dep) in meta.namespace_dependencies.iter().enumerate() {
        body.push(OutputStmt::DeclareVarStmt {
            name: dep.assigned_name.clone(),
            value: Some(OutputExpr::variable(namespaces).key(OutputExpr::number(i as f64))),
            modifier: VarModifier::Const,
            type_name: any(),
        });
    }

    body.extend(constant_statements);

    for field in definitions {
        if let Some(initializer) = field.initializer {
            body.push(
                OutputExpr::binary(
                    BinaryOperator::Assign,
                    OutputExpr::variable(&meta.class_name).prop(field.name),
                    initializer,
                )
                .to_stmt(),
            );
            body.extend(field.statements);
        }
    }

    OutputStmt::DeclareFnStmt {
        name: format!("{}_UpdateMetadata", meta.class_name),
        params,
        body,
        return_type: any(),
    }
}

/// Port of `getHmrUpdateDeclaration` (`src/hmr.ts`): prints the update callback prefixed with
/// `export default `. `core_namespace` is the namespace alias bound to `@angular/core` inside the
/// update callback (e.g. `"ɵhmr0"`), so pipeline `CORE_MODULE` references inside
/// `constant_statements` and embedded views print through it.
pub fn get_hmr_update_declaration(
    definitions: Vec<HmrUpdateDefinition>,
    constant_statements: Vec<OutputStmt>,
    meta: &R3HmrMetadata,
    core_namespace: &str,
    emit_types: bool,
) -> String {
    let callback = compile_hmr_update_callback(definitions, constant_statements, meta);
    let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
        .with_single_quotes(true)
        .with_types(emit_types)
        .with_core_namespace(core_namespace);
    printer.print_stmt(&callback);
    format!("export default {}", printer.finish())
}

fn core(imports: &mut ImportManager, name: &str) -> OutputExpr {
    OutputExpr::external(Some(imports.get_or_create_namespace("@angular/core")), name)
}

/// `statement`, preceded by the `@ts-ignore` the TS pipeline's printer adds to a line reading
/// `import.meta` when it prints types (`ExpressionPrinter.visitReadPropExpr`).
fn with_import_meta_ts_ignore(emit_types: bool, statement: OutputStmt) -> Vec<OutputStmt> {
    let mut statements = Vec::new();
    if emit_types {
        statements.push(OutputStmt::Comment("// @ts-ignore".to_string()));
    }
    statements.push(statement);
    statements
}

/// Upstream `new o.DynamicImportExpr(url, null, urlComment)` as the TS pipeline's printer prints
/// it (`visitDynamicImportExpr`): `import(/* <urlComment> */ <url>)`. This pipeline's output AST
/// only has dynamic imports of a string URL, so the call is printed here.
fn dynamic_import(url: &OutputExpr, url_comment: &str, emit_types: bool) -> OutputExpr {
    let mut printer = ng_template_pipeline::output::OutputAstPrinter::new()
        .with_single_quotes(true)
        .with_types(emit_types);
    printer.print_expr(url);
    OutputExpr::wrapped(format!("import(/* {url_comment} */ {})", printer.finish()))
}

/// JavaScript's `encodeURIComponent`: every byte of the UTF-8 encoding is percent-escaped except
/// ASCII letters, digits and `-_.!~*'()`.
fn encode_uri_component(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use ng_template_pipeline::output::stmt_to_js_single_quotes;

    fn print(expr: &OutputExpr) -> String {
        stmt_to_js_single_quotes(&expr.clone().to_stmt())
    }

    #[test]
    fn encodes_uri_components_like_javascript() {
        assert_eq!(
            encode_uri_component("src/app.component.ts@AppComponent"),
            "src%2Fapp.component.ts%40AppComponent"
        );
        assert_eq!(encode_uri_component("a b-ü(!)"), "a%20b-%C3%BC(!)");
    }

    #[test]
    fn reads_free_names_in_source_order_and_namespaces_through_aliases() {
        let mut imports = ImportManager::new();
        let alias = imports.get_or_create_namespace("./other");
        let mut visitor = PotentialTopLevelReadsVisitor::new(&imports);
        visitor
            .visit_raw_source(&format!(
                "[{{provide: TOKEN, useFactory: (dep) => make(dep, {alias}.Helper)}}, Size.Large]"
            ))
            .unwrap();
        assert_eq!(visitor.all_reads, ["TOKEN", "make", "Size"]);
        assert_eq!(visitor.namespace_reads, ["./other"]);
    }

    #[test]
    fn module_less_globals_are_not_reads() {
        let mut imports = ImportManager::new();
        let guarded = crate::metadata::dev_only_guarded_expression(OutputExpr::call(
            core(&mut imports, "ɵsetClassDebugInfo"),
            vec![OutputExpr::variable("Cmp")],
        ));
        let mut visitor = PotentialTopLevelReadsVisitor::new(&imports);
        visitor.visit_expression(&guarded).unwrap();
        assert_eq!(visitor.all_reads, ["Cmp"]);
        assert_eq!(visitor.namespace_reads, ["@angular/core"]);
    }

    #[test]
    fn const_enums_are_passed_as_object_literals() {
        let reference = |members: Option<Vec<ConstEnumMemberMetadata>>| TopLevelReferenceMetadata {
            name: "Size".to_string(),
            span: ng_analyze::SpanMetadata { start: 0, end: 4 },
            is_const_enum: true,
            const_enum_members: members,
        };
        let members = vec![
            ConstEnumMemberMetadata {
                key: "Small".to_string(),
                kind: ConstEnumMemberKind::String,
                value: "small".to_string(),
            },
            ConstEnumMemberMetadata {
                key: "Big".to_string(),
                kind: ConstEnumMemberKind::Number,
                value: "2".to_string(),
            },
        ];
        let literal = get_runtime_representation("Size", &[reference(Some(members))]).unwrap();
        assert_eq!(print(&literal).trim_end(), "{Small: 'small', Big: 2};");
        // A member that did not fold disables HMR for the class.
        assert_eq!(get_runtime_representation("Size", &[reference(None)]), None);
        assert_eq!(
            get_runtime_representation("Other", &[]),
            Some(OutputExpr::variable("Other"))
        );
    }

    #[test]
    fn compiles_the_initializer() {
        let mut imports = ImportManager::new();
        let other = imports.get_or_create_namespace("./other");
        let meta = R3HmrMetadata {
            type_expr: OutputExpr::variable("Cmp"),
            class_name: "Cmp".to_string(),
            file_path: "app/cmp.ts".to_string(),
            local_dependencies: vec![R3HmrLocalDependency {
                name: "TOKEN".to_string(),
                runtime_representation: OutputExpr::variable("TOKEN"),
            }],
            namespace_dependencies: vec![
                R3HmrNamespaceDependency {
                    module_name: "@angular/core".to_string(),
                    assigned_name: "ɵhmr0".to_string(),
                },
                R3HmrNamespaceDependency {
                    module_name: "./other".to_string(),
                    assigned_name: "ɵhmr1".to_string(),
                },
            ],
        };
        let printed = print(&compile_hmr_initializer(&meta, &mut imports, true));
        assert!(
            printed.contains("const id = 'app%2Fcmp.ts%40Cmp';"),
            "{printed}"
        );
        assert!(
            printed.contains("function Cmp_HmrLoad(t: any): any {"),
            "{printed}"
        );
        assert!(
            printed.contains(&format!(
                "// @ts-ignore\n    import(/* @vite-ignore */ i0.ɵɵgetReplaceMetadataURL(id, t, import.meta.url)).then((m: any): any => m.default && i0.ɵɵreplaceMetadata(Cmp, m.default, [i0, {other}], [TOKEN], import.meta, id));"
            )),
            "{printed}"
        );
        assert!(printed.contains("Cmp_HmrLoad(Date.now())"), "{printed}");
        assert!(
            printed.contains("(typeof ngDevMode === 'undefined' || ngDevMode) && (import.meta.hot && import.meta.hot.on('angular:component-update', (d: any): any => d.id === id && Cmp_HmrLoad(d.timestamp)));"),
            "{printed}"
        );
    }

    struct TempProject {
        dir: std::path::PathBuf,
    }

    impl TempProject {
        fn new(name: &str, files: &[(&str, &str)], angular_options: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("ng-transform-hmr-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let mut ts_files = Vec::new();
            for (rel, content) in files {
                let path = dir.join(rel);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(&path, content).unwrap();
                if rel.ends_with(".ts") {
                    ts_files.push(format!("\"{rel}\""));
                }
            }
            let tsconfig = format!(
                r#"{{
  "compilerOptions": {{ "experimentalDecorators": true }},
  "angularCompilerOptions": {{ {angular_options} }},
  "files": [{}]
}}"#,
                ts_files.join(", ")
            );
            std::fs::write(dir.join("tsconfig.json"), tsconfig).unwrap();
            Self { dir }
        }

        fn open(&self) -> crate::project::Project {
            let tsconfig = self.dir.join("tsconfig.json");
            let config = crate::project::ProjectConfig::read(&tsconfig, false).unwrap();
            crate::project::Project::open(&tsconfig, config, true, &self.dir).unwrap()
        }

        fn path(&self, rel: &str) -> std::path::PathBuf {
            self.dir.join(rel)
        }
    }

    impl Drop for TempProject {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn emit_hmr_update_module_basic_component_and_disabled_returns_none() {
        let dep_ts = r#"
import {Directive, InjectionToken} from '@angular/core';

export const TOKEN = new InjectionToken<any>('token');

export function transformValue(value: string) {
  return parseInt(value);
}

@Directive({ selector: '[dep]' })
export class Dep {}
"#;
        let test_ts = r#"
import {Component, ViewChild, Input, Inject} from '@angular/core';
import {Dep, transformValue, TOKEN} from './dep';

@Component({
  selector: 'cmp',
  template: '<div dep></div>',
  imports: [Dep],
})
export class Cmp {
  @ViewChild(Dep) dep!: Dep;
  @Input({transform: transformValue}) value!: number;
  constructor(@Inject(TOKEN) readonly token: any) {}
}
"#;

        // Disabled by default -> returns None.
        let disabled =
            TempProject::new("disabled", &[("dep.ts", dep_ts), ("test.ts", test_ts)], "");
        assert_eq!(
            disabled
                .open()
                .emit_hmr_update_module(&disabled.path("test.ts"), "Cmp")
                .unwrap(),
            None
        );

        // Enabled -> emits full update callback.
        let enabled = TempProject::new(
            "basic",
            &[("dep.ts", dep_ts), ("test.ts", test_ts)],
            r#""_enableHmr": true"#,
        );
        let project = enabled.open();
        let hmr = project
            .emit_hmr_update_module(&enabled.path("test.ts"), "Cmp")
            .unwrap()
            .expect("expected HMR update module");

        assert!(
            hmr.contains(
                "export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, Dep: any, transformValue: any, TOKEN: any, Component: any, Inject: any, ViewChild: any, Input: any): any {"
            ),
            "{hmr}"
        );
        assert!(hmr.contains("const ɵhmr0: any = ɵɵnamespaces[0];"), "{hmr}");
        assert!(hmr.contains("Cmp.ɵfac = function Cmp_Factory"), "{hmr}");
        assert!(hmr.contains("Cmp.ɵcmp = ɵhmr0.ɵɵdefineComponent("), "{hmr}");
        assert!(hmr.contains("ɵhmr0.ɵsetClassMetadata(Cmp,"), "{hmr}");
        assert!(hmr.contains("ɵhmr0.ɵsetClassDebugInfo(Cmp,"), "{hmr}");
        assert!(
            !hmr.contains("import * as"),
            "HMR update module must not contain imports:\n{hmr}"
        );
        assert!(
            !hmr.contains("i0."),
            "HMR update module must not leak i0:\n{hmr}"
        );
    }

    #[test]
    fn emit_hmr_update_module_external_template_and_styles() {
        let test_ts = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'cmp',
  templateUrl: './cmp.html',
  styleUrls: ['./cmp.css'],
})
export class Cmp {}
"#;
        let tmp = TempProject::new(
            "external-resources",
            &[
                ("test.ts", test_ts),
                ("cmp.html", "<p>hello external</p>"),
                ("cmp.css", "p { color: red; }"),
            ],
            r#""_enableHmr": true"#,
        );
        let hmr = tmp
            .open()
            .emit_hmr_update_module(&tmp.path("test.ts"), "Cmp")
            .unwrap()
            .expect("expected HMR update module");

        assert!(
            hmr.contains("export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, Component: any): any {"),
            "{hmr}"
        );
        assert!(hmr.contains("ɵhmr0.ɵɵtext(1, 'hello external');"), "{hmr}");
        assert!(
            hmr.contains("styles: ['p[_ngcontent-%COMP%] { color: red; }']"),
            "{hmr}"
        );
        assert!(hmr.contains("template: \"<p>hello external</p>\""), "{hmr}");
        assert!(hmr.contains("styles: [\"p { color: red; }\"]"), "{hmr}");
    }

    #[test]
    fn emit_hmr_update_module_multiple_namespaces_and_non_standalone_ngmodule() {
        let dep_ts = r#"
import {Directive, NgModule} from '@angular/core';

@Directive({ selector: '[dep]', standalone: false })
export class Dep {}

@NgModule({ declarations: [Dep], exports: [Dep] })
export class DepModule {}
"#;
        let standalone_ts = r#"
import {Component} from '@angular/core';
import {DepModule} from './dep';

@Component({
  selector: 'cmp',
  template: '<div dep></div>',
  imports: [DepModule],
})
export class Cmp {}
"#;
        let tmp = TempProject::new(
            "multi-ns",
            &[("dep.ts", dep_ts), ("test.ts", standalone_ts)],
            r#""_enableHmr": true"#,
        );
        let hmr = tmp
            .open()
            .emit_hmr_update_module(&tmp.path("test.ts"), "Cmp")
            .unwrap()
            .expect("expected HMR update module");

        assert!(
            hmr.contains("export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, DepModule: any, Component: any): any {"),
            "{hmr}"
        );
        assert!(hmr.contains("const ɵhmr0: any = ɵɵnamespaces[0];"), "{hmr}");
        assert!(hmr.contains("const ɵhmr1: any = ɵɵnamespaces[1];"), "{hmr}");
        assert!(
            hmr.contains("dependencies: [DepModule, ɵhmr1.Dep]"),
            "{hmr}"
        );
        assert!(
            !hmr.contains("i1."),
            "HMR update module must not leak i1:\n{hmr}"
        );

        // Non-standalone component declared in another file's NgModule.
        let module_ts = r#"
import {NgModule} from '@angular/core';
import {Cmp} from './test';
import {DepModule} from './dep';

@NgModule({ imports: [DepModule], declarations: [Cmp], exports: [Cmp] })
export class CmpModule {}
"#;
        let non_standalone_ts = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'cmp',
  template: '',
  standalone: false,
})
export class Cmp {}
"#;
        let tmp_ns = TempProject::new(
            "non-standalone",
            &[
                ("dep.ts", dep_ts),
                ("test-module.ts", module_ts),
                ("test.ts", non_standalone_ts),
            ],
            r#""_enableHmr": true, "supportTestBed": false"#,
        );
        let hmr_ns = tmp_ns
            .open()
            .emit_hmr_update_module(&tmp_ns.path("test.ts"), "Cmp")
            .unwrap()
            .expect("expected HMR update module");
        assert!(
            hmr_ns.contains(
                "export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any): any {"
            ),
            "{hmr_ns}"
        );
        assert!(
            hmr_ns.contains("const ɵhmr0: any = ɵɵnamespaces[0];"),
            "{hmr_ns}"
        );
        assert!(
            hmr_ns.contains("const ɵhmr1: any = ɵɵnamespaces[1];"),
            "{hmr_ns}"
        );
        assert!(hmr_ns.contains("dependencies: [ɵhmr1.Dep]"), "{hmr_ns}");
    }

    #[test]
    fn emit_hmr_update_module_embedded_views_and_fresh_constant_pool() {
        let test_ts = r#"
import {Component} from '@angular/core';

@Component({
  selector: 'other',
  template: '<ng-content select="footer"/>',
})
export class OtherCmp {}

@Component({
  selector: 'cmp',
  template: '@if (true) {hello}<ng-content select="header"/><ng-content/>',
})
export class Cmp {}
"#;
        let tmp = TempProject::new(
            "embedded-and-consts",
            &[("test.ts", test_ts)],
            r#""_enableHmr": true"#,
        );
        let hmr = tmp
            .open()
            .emit_hmr_update_module(&tmp.path("test.ts"), "Cmp")
            .unwrap()
            .expect("expected HMR update module");

        assert!(
            hmr.contains("export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, Component: any): any {"),
            "{hmr}"
        );
        // Fresh constant pool starts at `_c0` even though `OtherCmp` preceded `Cmp` in the file.
        assert!(hmr.contains("const _c0 = [[['header']], '*'];"), "{hmr}");
        assert!(hmr.contains("const _c1 = ['header', '*'];"), "{hmr}");
        assert!(hmr.contains("ngContentSelectors: _c1"), "{hmr}");
        assert!(hmr.contains("ɵhmr0.ɵɵprojectionDef(_c0);"), "{hmr}");
        assert!(
            hmr.contains("function Cmp_Conditional_0_Template(rf: number, ctx: any): any {"),
            "{hmr}"
        );
        assert!(
            hmr.contains("ɵhmr0.ɵɵconditionalCreate(0, Cmp_Conditional_0_Template, 1, 0);"),
            "{hmr}"
        );
        assert!(hmr.contains("ɵhmr0.ɵɵtext(0, 'hello');"), "{hmr}");
        assert!(
            !hmr.contains("footer"),
            "OtherCmp constants must not leak into Cmp:\n{hmr}"
        );
    }

    #[test]
    fn emit_hmr_update_module_defer_and_deferred_imports() {
        let dep_ts = r#"
import {Directive} from '@angular/core';

@Directive({ selector: '[dep]' })
export class Dep {}
"#;
        let defer_ts = r#"
import {Component} from '@angular/core';
import {Dep} from './dep';

@Component({
  selector: 'cmp',
  template: '@defer (on timer(1000)) {<div dep></div>}',
  imports: [Dep],
})
export class Cmp {}
"#;
        let tmp = TempProject::new(
            "defer",
            &[("dep.ts", dep_ts), ("test.ts", defer_ts)],
            r#""_enableHmr": true"#,
        );
        let hmr = tmp
            .open()
            .emit_hmr_update_module(&tmp.path("test.ts"), "Cmp")
            .unwrap()
            .expect("expected HMR update module");
        assert!(
            hmr.contains("export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, Dep: any, Component: any): any {"),
            "{hmr}"
        );
        assert!(
            hmr.contains("const Cmp_Defer_1_DepsFn = (): any => [Dep];"),
            "{hmr}"
        );
        assert!(
            hmr.contains("function Cmp_Defer_0_Template(rf: number, ctx: any): any {"),
            "{hmr}"
        );
        assert!(
            hmr.contains("ɵhmr0.ɵɵdefer(1, 0, Cmp_Defer_1_DepsFn);"),
            "{hmr}"
        );
        assert!(!hmr.contains("import("), "{hmr}");

        // Explicit `deferredImports` with `onlyExplicitDeferDependencyImports: true`.
        let deferred_imports_ts = r#"
import {Component} from '@angular/core';
import {Dep} from './dep';

@Component({
  selector: 'cmp',
  template: '@defer (name block; on timer(1000)) {<div dep></div>}',
  // @ts-ignore
  deferredImports: {block: [Dep]},
})
export class Cmp {}
"#;
        let tmp_di = TempProject::new(
            "deferred-imports",
            &[("dep.ts", dep_ts), ("test.ts", deferred_imports_ts)],
            r#""_enableHmr": true, "onlyExplicitDeferDependencyImports": true"#,
        );
        let project_di = tmp_di.open();
        let chunks = project_di.chunks().unwrap();
        let test_path = tmp_di.path("test.ts");
        let chunk = chunks
            .iter()
            .find(|c| {
                c.files
                    .iter()
                    .any(|f| std::path::Path::new(&f.file_path) == test_path)
            })
            .expect("test.ts chunk");
        let chunk_ctx = project_di.prepare_chunk(chunk);
        let content = project_di.read_file(&test_path).unwrap();
        let compiled = project_di
            .compile_file(&test_path, &content, &chunk_ctx)
            .unwrap();

        assert!(
            compiled.diagnostics.is_empty(),
            "unexpected diagnostics: {:?}",
            compiled.diagnostics
        );
        assert!(
            compiled.code.contains("import {Dep} from './dep';"),
            "{}",
            compiled.code
        );
        assert!(
            compiled
                .code
                .contains("const Cmp_Defer_1_DepsFn = (): any => [Dep];"),
            "{}",
            compiled.code
        );
        assert!(
            !compiled.code.contains("dependencies:"),
            "{}",
            compiled.code
        );
        assert!(
            !compiled.code.contains("ɵsetClassMetadataAsync"),
            "{}",
            compiled.code
        );
        assert!(
            compiled.code.contains(
                "ɵɵreplaceMetadata(Cmp, m.default, [i0], [Component, Dep], import.meta, id)"
            ),
            "{}",
            compiled.code
        );

        let hmr_di = project_di
            .emit_hmr_update_module(&test_path, "Cmp")
            .unwrap()
            .expect("expected HMR update module");
        assert!(
            hmr_di.contains("export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, Component: any, Dep: any): any {"),
            "{hmr_di}"
        );
        assert!(
            hmr_di.contains("const Cmp_Defer_1_DepsFn = (): any => [Dep];"),
            "{hmr_di}"
        );
        assert!(!hmr_di.contains("import("), "{hmr_di}");
        if let Some(tcb) = &compiled.tcb {
            // TCB must not leave bare `Dep` without an import.
            assert!(
                !tcb.code.contains(" Dep") || tcb.code.contains("import * as"),
                "TCB:\n{}",
                tcb.code
            );
        }
    }

    #[test]
    fn emit_hmr_update_module_type_arguments_and_cross_file_const_enum() {
        let deps_ts = r#"
const numberThree = 3;

export const enum Foo {
  one,
  two = '2',
  three = numberThree
}
"#;
        let test_ts = r#"
import {Component, InjectionToken, viewChild, TemplateRef} from '@angular/core';
import {Foo} from './deps';

const token = new InjectionToken<number>('TEST');

@Component({
  template: '<ng-template #template/>',
  providers: [{
    provide: token,
    useValue: Foo.three
  }]
})
export class Cmp {
  template = viewChild('template', {
    read: TemplateRef<unknown>,
  });
}
"#;
        let tmp = TempProject::new(
            "type-args-and-const-enum",
            &[("deps.ts", deps_ts), ("test.ts", test_ts)],
            r#""_enableHmr": true"#,
        );
        let project = tmp.open();
        let test_path = tmp.path("test.ts");
        let chunks = project.chunks().unwrap();
        let chunk = chunks
            .iter()
            .find(|c| {
                c.files
                    .iter()
                    .any(|f| std::path::Path::new(&f.file_path) == test_path)
            })
            .expect("test.ts chunk");
        let chunk_ctx = project.prepare_chunk(chunk);
        let content = project.read_file(&test_path).unwrap();
        let compiled = project
            .compile_file(&test_path, &content, &chunk_ctx)
            .unwrap();
        assert!(
            compiled.code.contains(
                "ɵɵreplaceMetadata(Cmp, m.default, [i0], [TemplateRef, token, {one: 0, two: '2', three: 3}, Component], import.meta, id)"
            ),
            "{}",
            compiled.code
        );

        let hmr = project
            .emit_hmr_update_module(&test_path, "Cmp")
            .unwrap()
            .expect("expected HMR update module");
        assert!(
            hmr.contains("export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, TemplateRef: any, token: any, Foo: any, Component: any): any {"),
            "{hmr}"
        );
    }

    #[test]
    fn emit_hmr_update_module_support_test_bed_false_and_const_enum() {
        let test_ts = r#"
import {Component, Inject, Attribute, InjectionToken, forwardRef} from '@angular/core';

const TOKEN = new InjectionToken<number>('TEST');
const ATTR = 'some-attr';

export const enum Foo {
  one,
  two = '2',
}

@Component({ template: '' })
export class Cmp {
  constructor(
    @Inject(forwardRef(() => TOKEN)) token: number,
    @Inject(Foo.two) viaEnum: string,
    @Attribute(ATTR) attr: string,
  ) {}
}
"#;
        let tmp = TempProject::new(
            "no-testbed-const-enum",
            &[("test.ts", test_ts)],
            r#""_enableHmr": true, "supportTestBed": false"#,
        );
        let hmr = tmp
            .open()
            .emit_hmr_update_module(&tmp.path("test.ts"), "Cmp")
            .unwrap()
            .expect("expected HMR update module");

        assert!(
            hmr.contains("export default function Cmp_UpdateMetadata(Cmp: any, ɵɵnamespaces: any, forwardRef: any, TOKEN: any, Foo: any, ATTR: any): any {"),
            "{hmr}"
        );
        assert!(!hmr.contains("ɵsetClassMetadata"), "{hmr}");
        assert!(hmr.contains("ɵhmr0.ɵsetClassDebugInfo(Cmp,"), "{hmr}");
    }

    #[test]
    fn emit_hmr_update_module_non_component_and_error_cases_return_none() {
        let test_ts = r#"
import {Component, Directive} from '@angular/core';

@Directive({ selector: '[dir]' })
export class Dir {}

export class Plain {}

@Component({
  selector: 'broken',
  template: '{{#invalid}}',
})
export class BrokenCmp {}
"#;
        let tmp = TempProject::new(
            "none-cases",
            &[("test.ts", test_ts)],
            r#""_enableHmr": true"#,
        );
        let project = tmp.open();
        let path = tmp.path("test.ts");
        assert_eq!(project.emit_hmr_update_module(&path, "Dir").unwrap(), None);
        assert_eq!(
            project.emit_hmr_update_module(&path, "Plain").unwrap(),
            None
        );
        assert_eq!(
            project.emit_hmr_update_module(&path, "BrokenCmp").unwrap(),
            None
        );
        assert_eq!(
            project
                .emit_hmr_update_module(&path, "DoesNotExist")
                .unwrap(),
            None
        );
        assert_eq!(
            project
                .emit_hmr_update_module(&tmp.path("missing.ts"), "Cmp")
                .unwrap(),
            None
        );
    }
}
