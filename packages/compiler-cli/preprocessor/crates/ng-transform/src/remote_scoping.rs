//! Remote scoping: a port of the TS pipeline's `HybridCompiler.prepareChunk`
//! (`src/hybrid_compiler.ts`), which decides which components of a compilation chunk get their
//! scope set by their NgModule (`ɵɵsetComponentScope`) instead of carrying their own dependency
//! list, and of the `compileNgModuleDef` (`src/processor.ts`) loop that turns that decision into
//! the NgModule's scope targets.
//!
//! The reference compiler does the same in its component handler: a component whose
//! dependencies would close an import cycle is remotely scoped.
//! https://github.com/angular/angular/blob/c1829f6/packages/compiler-cli/src/ngtsc/annotations/component/src/handler.ts#L1266-L1269

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use ng_analyze::{
    AnalysisResult, ClassMetadata, DeclarationMetadata, FileId, NgDiagnostic, NgModuleMetadata,
    NgRelatedInformation, ReferenceMetadata,
};
use ng_template_parser::r3_ast::Node;

use ng_template_parser::render3::view::t2_api::BoundTarget;

use crate::directive_meta::{bind_template, selector_binder, MinimalDirectiveMeta};
use crate::module::{ref_name, ScopeTarget};

/// A file of the chunk, with the parsed template of each of its component classes (indexed like
/// `analysis.classes`; `None` for other classes and templates that did not parse).
pub struct ChunkFile {
    pub analysis: AnalysisResult,
    pub templates: Vec<Option<Vec<Node>>>,
}

/// Template dependencies matched in a component's template (both eager and deferred),
/// mirroring `usedDirectivesOf` and `usedPipesOf` in `incremental.ts`.
#[derive(Clone, Debug, Default)]
pub struct UsedTemplateDeclarations {
    pub directives: Vec<DeclarationMetadata>,
    pub pipes: Vec<DeclarationMetadata>,
}

/// `ChunkContext` (`src/file_analysis.ts`), keyed `filePath#ClassName` as the TS pipeline keys
/// it.
#[derive(Default)]
pub struct ChunkContext {
    pub remote_scoped_classes: HashSet<String>,
    /// Every file of the chunk (`metadataMap`), in chunk order.
    pub metadata_map: Vec<AnalysisResult>,
    pub eagerly_used_declarations: HashMap<String, Vec<DeclarationMetadata>>,
    /// All template-used directives and pipes per component (`filePath#ClassName`), used by
    /// incremental emit tracking.
    pub used_template_declarations: HashMap<String, UsedTemplateDeclarations>,
    /// Components (keyed `filePath#ClassName`) that failed partial-mode cycle checking (`NG3003`)
    /// and should not emit `ɵcmp` / `ɵfac`.
    pub cyclic_classes: HashSet<String>,
    /// Per-file `NG3003` cycle diagnostics produced in partial mode, with UTF-16 spans.
    pub cycle_diagnostics: HashMap<String, Vec<NgDiagnostic>>,
}

fn class_key(file_path: &str, class_name: &str) -> String {
    format!("{file_path}#{class_name}")
}

impl ChunkContext {
    pub fn is_remote_scoped(&self, file_path: &str, class_name: &str) -> bool {
        self.remote_scoped_classes
            .contains(&class_key(file_path, class_name))
    }

    pub fn is_cyclic(&self, file_path: &str, class_name: &str) -> bool {
        self.cyclic_classes
            .contains(&class_key(file_path, class_name))
    }
}

/// The eagerly used declarations (for remote scoping) and all template-used declarations (for
/// incremental emit tracking) of a component, derived in a single template binding pass.
fn analyze_template_declarations(
    consumer_path: &str,
    declarations: &[DeclarationMetadata],
    template: &[Node],
) -> (Vec<DeclarationMetadata>, UsedTemplateDeclarations) {
    let metas: Vec<MinimalDirectiveMeta> = declarations
        .iter()
        .enumerate()
        .filter_map(|(index, decl)| {
            let selector = decl.selector.as_deref().filter(|s| !s.is_empty())?;
            Some(MinimalDirectiveMeta::new(
                index,
                &decl.name,
                selector,
                decl.declaration_type == "component",
                decl.export_as.as_deref(),
                &decl.r#ref,
                // `ref.key` only tells host directives apart, and none are registered here.
                None,
            ))
        })
        .collect();
    let binder = selector_binder(&metas, None);
    let bound = bind_template(&binder, template);
    // Every match of this matcher has `MatchSource.Selector`: host directives are not in it.
    // Match by exact declaration index so an unused directive sharing a class name with a used
    // one in another file is never mistakenly treated as eager.
    let eager_dirs: HashSet<usize> = bound
        .get_eagerly_used_directives()
        .into_iter()
        .map(|meta| meta.declaration)
        .collect();
    let eager_pipes: HashSet<String> = bound.get_eagerly_used_pipes().into_iter().collect();

    // Pipe name -> declaration, last one wins, in the order the names first appear (a `Map`).
    let mut pipe_name_to_decl: Vec<(&String, &DeclarationMetadata)> = Vec::new();
    for decl in declarations {
        let Some(pipe_name) = decl
            .pipe_name
            .as_ref()
            .filter(|_| decl.declaration_type == "pipe")
        else {
            continue;
        };
        match pipe_name_to_decl.iter_mut().find(|(n, _)| *n == pipe_name) {
            Some(entry) => entry.1 = decl,
            None => pipe_name_to_decl.push((pipe_name, decl)),
        }
    }

    let eager_dir_decls = declarations
        .iter()
        .enumerate()
        .filter(|(index, d)| {
            d.declaration_type != "pipe"
                && d.declaration_type != "ngmodule"
                && eager_dirs.contains(index)
        })
        .map(|(_, d)| d);
    let eager_pipe_decls = pipe_name_to_decl
        .iter()
        .filter(|(name, _)| eager_pipes.contains(name.as_str()))
        .map(|(_, decl)| *decl);
    let eager: Vec<DeclarationMetadata> =
        eager_dir_decls.chain(eager_pipe_decls).cloned().collect();

    // All template-used directives & pipes (matching `usedDirectivesOf` / `usedPipesOf` in
    // `incremental.ts`), keyed by `filePath#name` in scope order.
    let used_dir_ids: HashSet<String> = bound
        .get_used_directives()
        .into_iter()
        .map(|meta| {
            let decl = &declarations[meta.declaration];
            format!(
                "{}#{}",
                decl.file_path.as_deref().unwrap_or(consumer_path),
                decl.name
            )
        })
        .collect();
    let used_directives = if used_dir_ids.is_empty() {
        Vec::new()
    } else {
        declarations
            .iter()
            .filter(|decl| {
                (decl.declaration_type == "directive" || decl.declaration_type == "component")
                    && used_dir_ids.contains(&format!(
                        "{}#{}",
                        decl.file_path.as_deref().unwrap_or(consumer_path),
                        decl.name
                    ))
            })
            .cloned()
            .collect()
    };

    let used_pipe_names: HashSet<String> = bound.get_used_pipes().into_iter().collect();
    let used_pipes = if used_pipe_names.is_empty() {
        Vec::new()
    } else {
        declarations
            .iter()
            .filter(|decl| {
                decl.declaration_type == "pipe"
                    && decl
                        .pipe_name
                        .as_ref()
                        .is_some_and(|name| used_pipe_names.contains(name))
            })
            .cloned()
            .collect()
    };

    (
        eager,
        UsedTemplateDeclarations {
            directives: used_directives,
            pipes: used_pipes,
        },
    )
}

/// Port of `HybridCompiler.prepareChunk`'s remote scoping and partial-mode `NG3003` cycle check.
pub fn prepare_chunk(
    files: Vec<ChunkFile>,
    static_edges: Option<&HashMap<String, Vec<FileId>>>,
    is_partial: bool,
    read_file_text: impl Fn(&str) -> Option<String>,
) -> ChunkContext {
    let mut context = ChunkContext::default();

    // 2. Identify template dependencies of components in the chunk and check cycleProne.
    let chunk_file_ids: HashSet<FileId> = files.iter().map(|f| f.analysis.file_id).collect();
    let file_id_to_path: HashMap<FileId, String> = files
        .iter()
        .map(|f| (f.analysis.file_id, f.analysis.file_path.clone()))
        .collect();
    let mut dynamic_graph: BTreeMap<FileId, BTreeSet<FileId>> = BTreeMap::new();

    // 2a. Pre-seed graph with intra-chunk static TypeScript import edges from Rust
    for (from_id, targets) in static_edges.into_iter().flatten() {
        let Ok(from_id) = from_id.parse::<FileId>() else {
            continue;
        };
        let edges = dynamic_graph.entry(from_id).or_default();
        for &target in targets {
            if chunk_file_ids.contains(&target) && target != from_id {
                edges.insert(target);
            }
        }
    }

    for file in &files {
        let analysis = &file.analysis;
        for (class, template) in analysis.classes.iter().zip(&file.templates) {
            let (Some(component), Some(class_name), Some(template)) =
                (&class.component, &class.class_name, template)
            else {
                continue;
            };
            let key = class_key(&analysis.file_path, class_name);

            // Remote scoping replaces the component's own dependency list, so it carries the
            // eager set only: deferred dependencies keep their dynamic imports and do not create
            // static cycles.
            let resolved = component.resolved_declarations.as_deref().unwrap_or(&[]);
            let (eager_decls, used_decls) =
                analyze_template_declarations(&analysis.file_path, resolved, template);

            if !is_partial {
                context
                    .eagerly_used_declarations
                    .insert(key.clone(), eager_decls.clone());
            }
            context
                .used_template_declarations
                .insert(key.clone(), used_decls);

            // A standalone component outside any NgModule imports its dependencies directly;
            // ngtsc never remote-scopes it.
            if component.standalone && component.declaring_ng_module.is_none() {
                continue;
            }

            if is_partial {
                // In partial mode, remote scoping (`ɵɵsetComponentScope`) is forbidden. Any
                // cyclic eager template dependency is a fatal NG3003 error.
                if let Some(cycle_diag) = build_partial_cycle_diagnostic(
                    analysis,
                    class,
                    &eager_decls,
                    &chunk_file_ids,
                    &file_id_to_path,
                    &dynamic_graph,
                ) {
                    context.cyclic_classes.insert(key);
                    context
                        .cycle_diagnostics
                        .entry(analysis.file_path.clone())
                        .or_default()
                        .push(cycle_diag);
                    continue;
                }
                record_synthetic_import_edges(
                    &mut dynamic_graph,
                    analysis.file_id,
                    &eager_decls,
                    &chunk_file_ids,
                );
                continue;
            }

            // Check if any eagerly used dependency without an existing local binding is
            // statically cycleProne or closes a cycle with the edges added so far.
            let has_static_cycle = eager_decls
                .iter()
                .any(|d| d.r#ref.local_alias.is_none() && d.cycle_prone == Some(true));
            if has_static_cycle {
                context.remote_scoped_classes.insert(key);
                continue;
            }

            // Sequential cycle breaking (`CycleHandlingStrategy.RemoteScoping`): a component whose
            // eager imports would close a cycle with the edges added so far is remote-scoped, and
            // its edges stay out of the graph, so only the edge-closing component is.
            let creates_cycle = eager_decls.iter().any(|decl| {
                decl.r#ref.local_alias.is_none()
                    && chunk_file_ids.contains(&decl.file_id)
                    && decl.file_id != analysis.file_id
                    && has_graph_path(&dynamic_graph, decl.file_id, analysis.file_id)
            });
            if creates_cycle {
                context.remote_scoped_classes.insert(key);
                continue;
            }

            // Add eager dependencies to local dynamic graph only when not remote-scoped
            record_synthetic_import_edges(
                &mut dynamic_graph,
                analysis.file_id,
                &eager_decls,
                &chunk_file_ids,
            );
        }
    }

    // Convert UTF-8 byte spans in `cycle_diagnostics` (and their cross-file `relatedInformation`)
    // to UTF-16 code-unit offsets so they match the wire diagnostic format everywhere.
    if !context.cycle_diagnostics.is_empty() {
        let mut text_cache: HashMap<String, String> = HashMap::new();
        for diags in context.cycle_diagnostics.values_mut() {
            for diag in diags.iter() {
                if let Some(path) = &diag.file_path {
                    if !text_cache.contains_key(path) {
                        if let Some(text) = read_file_text(path) {
                            text_cache.insert(path.clone(), text);
                        }
                    }
                }
                for rel in &diag.related_information {
                    if !text_cache.contains_key(&rel.file_path) {
                        if let Some(text) = read_file_text(&rel.file_path) {
                            text_cache.insert(rel.file_path.clone(), text);
                        }
                    }
                }
            }
            crate::diagnostics::convert_spans_to_utf16(diags, |path| {
                path.and_then(|p| text_cache.get(p))
                    .map_or("", String::as_str)
            });
        }
    }

    context.metadata_map = files.into_iter().map(|f| f.analysis).collect();
    context
}

fn record_synthetic_import_edges(
    dynamic_graph: &mut BTreeMap<FileId, BTreeSet<FileId>>,
    from_file_id: FileId,
    eager_decls: &[DeclarationMetadata],
    chunk_file_ids: &HashSet<FileId>,
) {
    let edges = dynamic_graph.entry(from_file_id).or_default();
    for decl in eager_decls {
        if decl.r#ref.local_alias.is_none()
            && chunk_file_ids.contains(&decl.file_id)
            && decl.file_id != from_file_id
        {
            edges.insert(decl.file_id);
        }
    }
}

/// Port of `buildPartialCycleDiagnostic` (`src/hybrid_compiler.ts`).
fn build_partial_cycle_diagnostic(
    file: &AnalysisResult,
    class_meta: &ClassMetadata,
    eager_decls: &[DeclarationMetadata],
    chunk_file_ids: &HashSet<FileId>,
    file_id_to_path: &HashMap<FileId, String>,
    dynamic_graph: &BTreeMap<FileId, BTreeSet<FileId>>,
) -> Option<NgDiagnostic> {
    let mut related_information: Vec<NgRelatedInformation> = Vec::new();
    for decl in eager_decls {
        if decl.file_id == file.file_id || decl.r#ref.local_alias.is_some() {
            continue;
        }
        let mut cycle_path: Option<Vec<String>> = decl.cycle_path.clone();
        if cycle_path.is_none() && chunk_file_ids.contains(&decl.file_id) {
            if let Some(id_path) = find_graph_path(dynamic_graph, decl.file_id, file.file_id) {
                let mut paths = Vec::with_capacity(id_path.len() + 1);
                paths.push(file.file_path.clone());
                for id in id_path {
                    paths.push(
                        file_id_to_path
                            .get(&id)
                            .cloned()
                            .unwrap_or_else(|| id.to_string()),
                    );
                }
                cycle_path = Some(paths);
            }
        }
        if let Some(cycle_path) = cycle_path {
            let type_label = match decl.declaration_type.as_str() {
                "component" => "component",
                "pipe" => "pipe",
                _ => "directive",
            };
            related_information.push(NgRelatedInformation {
                file_path: decl
                    .file_path
                    .clone()
                    .unwrap_or_else(|| file.file_path.clone()),
                span: decl.name_span,
                message_text: format!(
                    "The {type_label} '{}' is used in the template but importing it would create a cycle: {}",
                    decl.name,
                    cycle_path.join(" -> ")
                ),
            });
        }
    }

    if related_information.is_empty() {
        return None;
    }

    Some(NgDiagnostic {
        category: crate::diagnostics::DiagnosticCategory::Error as u8,
        code: crate::diagnostics::ErrorCode::ImportCycleDetected as u32,
        message_text: "One or more import cycles would need to be created to compile this component, which is not supported by the current compiler configuration.".to_string(),
        file_path: Some(file.file_path.clone()),
        span: Some(class_meta.name_span.unwrap_or(class_meta.span)),
        next: Vec::new(),
        related_information,
    })
}

/// Port of `hasGraphPath` (`src/hybrid_compiler.ts`): whether `target` is reachable from `start`.
pub fn has_graph_path(
    graph: &BTreeMap<FileId, BTreeSet<FileId>>,
    start: FileId,
    target: FileId,
) -> bool {
    find_graph_path(graph, start, target).is_some()
}

/// Port of `findGraphPath` (`src/hybrid_compiler.ts`): shortest BFS path from `start` to `target`.
fn find_graph_path(
    graph: &BTreeMap<FileId, BTreeSet<FileId>>,
    start: FileId,
    target: FileId,
) -> Option<Vec<FileId>> {
    if start == target {
        return Some(vec![start]);
    }
    let mut visited = HashSet::from([start]);
    let mut parent: HashMap<FileId, FileId> = HashMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(current) = queue.pop_front() {
        let Some(neighbors) = graph.get(&current) else {
            continue;
        };
        for &neighbor in neighbors {
            if neighbor == target {
                let mut path = vec![target];
                let mut node = current;
                while node != start {
                    path.push(node);
                    node = parent[&node];
                }
                path.push(start);
                path.reverse();
                return Some(path);
            }
            if visited.insert(neighbor) {
                parent.insert(neighbor, current);
                queue.push_back(neighbor);
            }
        }
    }
    None
}

/// Port of `findCyclicNodes` (`src/hybrid_compiler.ts`): the nodes on a cycle, i.e. members of a
/// strongly connected component of more than one node, or with an edge to themselves (Tarjan's
/// algorithm). `prepare_chunk` now breaks cycles sequentially (`has_graph_path`); this stays in
/// step with the TS export, which its tests still cover.
#[cfg_attr(not(test), allow(dead_code))]
pub fn find_cyclic_nodes(graph: &BTreeMap<FileId, BTreeSet<FileId>>) -> HashSet<FileId> {
    struct Tarjan<'g> {
        graph: &'g BTreeMap<FileId, BTreeSet<FileId>>,
        index: HashMap<FileId, usize>,
        low_link: HashMap<FileId, usize>,
        on_stack: HashSet<FileId>,
        stack: Vec<FileId>,
        next_index: usize,
        cyclic: HashSet<FileId>,
    }

    impl Tarjan<'_> {
        fn visit(&mut self, node: FileId) {
            self.index.insert(node, self.next_index);
            self.low_link.insert(node, self.next_index);
            self.next_index += 1;
            self.stack.push(node);
            self.on_stack.insert(node);

            let graph = self.graph;
            for &neighbor in graph.get(&node).into_iter().flatten() {
                if neighbor == node {
                    // A one-node cycle, which an SCC of size one cannot express.
                    self.cyclic.insert(neighbor);
                } else if !self.index.contains_key(&neighbor) {
                    self.visit(neighbor);
                    let low = self.low_link[&node].min(self.low_link[&neighbor]);
                    self.low_link.insert(node, low);
                } else if self.on_stack.contains(&neighbor) {
                    let low = self.low_link[&node].min(self.index[&neighbor]);
                    self.low_link.insert(node, low);
                }
            }

            if self.low_link[&node] != self.index[&node] {
                return;
            }
            // The node roots a strongly connected component: itself and everything stacked
            // above it.
            let mut component = Vec::new();
            while let Some(member) = self.stack.pop() {
                self.on_stack.remove(&member);
                component.push(member);
                if member == node {
                    break;
                }
            }
            if component.len() > 1 {
                self.cyclic.extend(component);
            }
        }
    }

    let mut tarjan = Tarjan {
        graph,
        index: HashMap::new(),
        low_link: HashMap::new(),
        on_stack: HashSet::new(),
        stack: Vec::new(),
        next_index: 0,
        cyclic: HashSet::new(),
    };
    for &root in graph.keys() {
        if !tarjan.index.contains_key(&root) {
            tarjan.visit(root);
        }
    }
    tarjan.cyclic
}

/// The scope targets of `compileNgModuleDef` (`src/processor.ts`): every remotely scoped
/// component of the chunk this NgModule declares, with the eager directives and pipes its
/// `ɵɵsetComponentScope` lists, in the projection the analyzer made for the declaring NgModule
/// (`refInDeclaringModule`).
pub fn scope_targets(
    context: &ChunkContext,
    class_meta: &ClassMetadata,
    ng_module: &NgModuleMetadata,
    file_path: &str,
) -> Vec<ScopeTarget> {
    let mut scope_targets = Vec::new();
    for file_meta in &context.metadata_map {
        let cached_path = &file_meta.file_path;
        for other_class in &file_meta.classes {
            let Some(comp_class_name) = &other_class.class_name else {
                continue;
            };
            let Some(comp) = &other_class.component else {
                continue;
            };
            let declared_here = comp
                .declaring_ng_module
                .as_ref()
                .is_some_and(|m| m.symbol_id == class_meta.symbol_id && m.file_path == file_path);
            if !context.is_remote_scoped(cached_path, comp_class_name) || !declared_here {
                continue;
            }

            // The component itself is one of this module's declarations, so it is already in
            // this file's frame.
            let Some(comp_decl) = ng_module
                .declarations
                .iter()
                .flatten()
                .find(|d| ref_name(d) == comp_class_name)
            else {
                continue;
            };

            // Every reference below is emitted into this file, not the component's, so it must
            // use the projection the analyzer made for the declaring NgModule.
            let eager = context
                .eagerly_used_declarations
                .get(&class_key(cached_path, comp_class_name))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let refs: Vec<(&str, &ReferenceMetadata)> = eager
                .iter()
                .filter_map(|d| {
                    d.ref_in_declaring_module
                        .as_ref()
                        .map(|r| (d.declaration_type.as_str(), r))
                })
                .collect();
            scope_targets.push(ScopeTarget {
                component: comp_decl.clone(),
                directive_refs: refs
                    .iter()
                    .filter(|(t, _)| *t == "directive" || *t == "component")
                    .map(|(_, r)| (*r).clone())
                    .collect(),
                pipe_refs: refs
                    .iter()
                    .filter(|(t, _)| *t == "pipe")
                    .map(|(_, r)| (*r).clone())
                    .collect(),
            });
        }
    }
    scope_targets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nodes_on_cycles() {
        let graph: BTreeMap<FileId, BTreeSet<FileId>> = [
            (1, BTreeSet::from([2])),
            (2, BTreeSet::from([1, 3])),
            (3, BTreeSet::from([4])),
            (4, BTreeSet::from([4])),
            (5, BTreeSet::from([1])),
        ]
        .into_iter()
        .collect();
        let cyclic = find_cyclic_nodes(&graph);
        assert_eq!(cyclic, HashSet::from([1, 2, 4]));
    }
}
