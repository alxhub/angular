//! Port of `packages/compiler-cli/preprocessor/src/dependency_templates.ts`: recovers
//! `ngContentSelectors` for source-file component dependencies before type-check block generation.
//!
//! `ng-analyze` does not parse templates, so only `.d.ts` component declarations carry
//! `ng_content_selectors` (extracted from the `NgContentSelectors` type argument of
//! `ɵɵComponentDeclaration`). For source-file component dependencies (`ng_content_selectors` is
//! `None`), we recover their `<ng-content>` selectors from their parsed template so
//! `TcbControlFlowContentProjectionOp` (`NG8011`) can check control-flow content projection.

use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

use ng_analyze::utils::Utf8ToUtf16;
use ng_analyze::{Analyzer, ClassMetadata, ComponentMetadata, DeclarationMetadata, FileId};

use crate::transform::{TcbTemplate, TransformOptions};

/// Identifies a component class within its declaring file: `(file_id, class_name, name_start)`
/// where `name_start` is the UTF-16 start offset of the class name (`DeclarationMetadata.name_span.start`).
///
/// The name alone is not enough because same-named classes can be declared in different scopes of
/// one file.
type DependencyComponentKey = (FileId, String, u32);

/// Thread-safe cache of parsed `ngContentSelectors` for source-file component dependencies, shared
/// across files compiled within the same [`crate::project::Project`].
#[derive(Debug, Default)]
pub struct DependencySelectorsCache {
    selectors: RwLock<HashMap<DependencyComponentKey, Vec<String>>>,
}

impl DependencySelectorsCache {
    pub fn new() -> Self {
        Self::default()
    }

    fn get(&self, key: &DependencyComponentKey) -> Option<Vec<String>> {
        self.selectors.read().unwrap().get(key).cloned()
    }

    fn contains(&self, key: &DependencyComponentKey) -> bool {
        self.selectors.read().unwrap().contains_key(key)
    }

    fn insert(&self, key: DependencyComponentKey, selectors: Vec<String>) {
        self.selectors.write().unwrap().insert(key, selectors);
    }

    /// Removes all cached selector entries belonging to `file_id` (used on incremental edits).
    pub fn invalidate_file(&self, file_id: FileId) {
        self.selectors
            .write()
            .unwrap()
            .retain(|(fid, _, _), _| *fid != file_id);
    }

    /// Clears all cached selector entries.
    pub fn clear(&self) {
        self.selectors.write().unwrap().clear();
    }
}

/// Whether `file_path` is a TypeScript declaration file (`.d.ts`, `.d.mts`, or `.d.cts`).
pub fn is_declaration_file_path(file_path: Option<&str>) -> bool {
    file_path
        .is_some_and(|p| p.ends_with(".d.ts") || p.ends_with(".d.mts") || p.ends_with(".d.cts"))
}

/// Whether `decl` is a source-file component whose `ngContentSelectors` must be recovered from
/// its template. Declaration files never carry templates, so legacy `.d.ts` components that omit
/// the `NgContentSelectors` type argument are skipped as well.
pub fn needs_ng_content_selectors(decl: &DeclarationMetadata) -> bool {
    decl.declaration_type == "component"
        && decl.ng_content_selectors.is_none()
        && !is_declaration_file_path(decl.file_path.as_deref())
}

/// Records the already-parsed `ng_content_selectors` of `classes` in `file_id` into `cache` so
/// downstream consumers of those components skip re-parsing their templates.
pub(crate) fn seed_cache_from_file(
    cache: &DependencySelectorsCache,
    file_id: FileId,
    source_text: &str,
    classes: &[ClassMetadata],
    tcb_templates: &HashMap<u32, TcbTemplate>,
) {
    if tcb_templates.is_empty() {
        return;
    }
    let offsets = Utf8ToUtf16::new(source_text);
    for cls in classes {
        let (Some(class_name), Some(name_span), Some(parsed)) = (
            cls.class_name.as_ref(),
            cls.name_span.as_ref(),
            tcb_templates.get(&cls.span.start),
        ) else {
            continue;
        };
        let name_start = to_utf16_offset(&offsets, name_span.start);
        cache.insert(
            (file_id, class_name.clone(), name_start),
            parsed.ng_content_selectors.clone(),
        );
    }
}

/// Resolves `ng_content_selectors` for `resolved_declarations` of each eligible component in
/// `classes`, returning a map from `cls.span.start` to its enriched declaration list for every
/// component that had at least one source-file component dependency populated.
///
/// Mirrors `resolveNgContentSelectors` in `src/dependency_templates.ts`:
/// - Same-file component dependencies reuse the already-parsed `tcb_templates` (falling back to
///   parsing the component's template when absent, e.g. a `jit: true` dependency).
/// - Cross-file source component dependencies are deduplicated per `(file_id, name, name_start)`,
///   fetched once per declaring file via the analyzer engine, and parsed with `ng_template_parser`.
/// - Input declaration slices are never mutated.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn resolve_ng_content_selectors_async(
    analyzer: &Analyzer,
    file_path: &str,
    file_id: FileId,
    source_text: &str,
    classes: &[ClassMetadata],
    tcb_templates: &HashMap<u32, TcbTemplate>,
    options: &TransformOptions,
    use_poisoned_data: bool,
    cache: Option<&DependencySelectorsCache>,
) -> HashMap<u32, Vec<DeclarationMetadata>> {
    let eligible_components: Vec<&ClassMetadata> = classes
        .iter()
        .filter(|cls| {
            cls.class_name.is_some()
                && cls
                    .component
                    .as_ref()
                    .is_some_and(|comp| !comp.is_jit && (!comp.is_poisoned || use_poisoned_data))
                && tcb_templates.contains_key(&cls.span.start)
        })
        .collect();

    if eligible_components.is_empty() {
        return HashMap::new();
    }

    let engine = analyzer.engine();

    // 1. Collect missing cross-file source component dependencies, grouped by declaring file.
    let mut missing: HashMap<FileId, HashSet<(String, u32)>> = HashMap::new();
    for cls in &eligible_components {
        let Some(component) = &cls.component else {
            continue;
        };
        for decl in component
            .resolved_declarations
            .as_deref()
            .unwrap_or_default()
        {
            if !needs_ng_content_selectors(decl) || is_same_file_decl(decl, file_path, file_id) {
                continue;
            }
            if engine.is_dts_file(decl.file_id) {
                continue;
            }
            let key = (decl.file_id, decl.name.clone(), decl.name_span.start);
            if cache.is_some_and(|c| c.contains(&key)) {
                continue;
            }
            missing
                .entry(decl.file_id)
                .or_default()
                .insert((decl.name.clone(), decl.name_span.start));
        }
    }

    // 2. Fetch metadata and parse templates for any uncached cross-file dependencies concurrently.
    let missing_entries: Vec<(FileId, HashSet<(String, u32)>)> = missing.into_iter().collect();
    let fetched_metadata = futures::future::join_all(
        missing_entries
            .iter()
            .map(|(dep_file_id, _)| engine.get_metadata_for_file_id(*dep_file_id)),
    )
    .await;

    let mut local_cross_file: HashMap<DependencyComponentKey, Vec<String>> = HashMap::new();
    let mut pending_cross_file_parses = Vec::new();
    for ((dep_file_id, class_ids), metadata_opt) in missing_entries.into_iter().zip(fetched_metadata)
    {
        let Some(metadata) = metadata_opt else {
            continue;
        };
        for (name, name_start) in class_ids {
            let Some(class_meta) = find_component_class_utf16(&metadata.classes, &name, name_start)
            else {
                continue;
            };
            let Some(dep_component) = class_meta.component.clone() else {
                continue;
            };
            let dep_file_path = metadata.file_path.clone();
            pending_cross_file_parses.push((
                dep_file_id,
                name,
                name_start,
                dep_component,
                dep_file_path,
            ));
        }
    }
    let parsed_cross_file = futures::future::join_all(pending_cross_file_parses.iter().map(
        |(_, _, _, dep_component, dep_file_path)| {
            parse_component_ng_content_selectors_async(dep_component, dep_file_path, analyzer, options)
        },
    ))
    .await;
    for ((dep_file_id, name, name_start, _, _), selectors) in pending_cross_file_parses
        .into_iter()
        .zip(parsed_cross_file)
    {
        let key = (dep_file_id, name, name_start);
        if let Some(cache) = cache {
            cache.insert(key.clone(), selectors.clone());
        }
        local_cross_file.insert(key, selectors);
    }

    // 3. Enrich each eligible component's `resolved_declarations` with resolved selectors.
    let mut content_offsets: Option<Utf8ToUtf16> = None;
    let mut same_file_fallback: HashMap<(String, u32), Vec<String>> = HashMap::new();
    let mut resolved_by_class: HashMap<u32, Vec<DeclarationMetadata>> = HashMap::new();

    for cls in &eligible_components {
        let Some(component) = &cls.component else {
            continue;
        };
        let declarations = component
            .resolved_declarations
            .as_deref()
            .unwrap_or_default();
        let mut enriched: Option<Vec<DeclarationMetadata>> = None;

        for (i, decl) in declarations.iter().enumerate() {
            if !needs_ng_content_selectors(decl) {
                continue;
            }

            let selectors = if is_same_file_decl(decl, file_path, file_id) {
                let offsets = content_offsets.get_or_insert_with(|| Utf8ToUtf16::new(source_text));
                if let Some(same_cls) =
                    find_component_class_utf8(classes, offsets, &decl.name, decl.name_span.start)
                {
                    if let Some(parsed) = tcb_templates.get(&same_cls.span.start) {
                        Some(parsed.ng_content_selectors.clone())
                    } else if let Some(same_comp) = same_cls.component.as_ref() {
                        let fallback_key = (decl.name.clone(), decl.name_span.start);
                        if let Some(cached) = same_file_fallback.get(&fallback_key) {
                            Some(cached.clone())
                        } else {
                            let parsed = parse_component_ng_content_selectors_async(
                                same_comp, file_path, analyzer, options,
                            )
                            .await;
                            same_file_fallback.insert(fallback_key, parsed.clone());
                            Some(parsed)
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                let key = (decl.file_id, decl.name.clone(), decl.name_span.start);
                local_cross_file
                    .get(&key)
                    .cloned()
                    .or_else(|| cache.and_then(|c| c.get(&key)))
            };

            let Some(selectors) = selectors else {
                continue;
            };
            let list = enriched.get_or_insert_with(|| declarations.to_vec());
            list[i].ng_content_selectors = Some(selectors);
        }

        if let Some(enriched) = enriched {
            resolved_by_class.insert(cls.span.start, enriched);
        }
    }

    resolved_by_class
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_ng_content_selectors(
    analyzer: &Analyzer,
    file_path: &str,
    file_id: FileId,
    source_text: &str,
    classes: &[ClassMetadata],
    tcb_templates: &HashMap<u32, TcbTemplate>,
    options: &TransformOptions,
    use_poisoned_data: bool,
    cache: Option<&DependencySelectorsCache>,
) -> HashMap<u32, Vec<DeclarationMetadata>> {
    futures::executor::block_on(resolve_ng_content_selectors_async(
        analyzer,
        file_path,
        file_id,
        source_text,
        classes,
        tcb_templates,
        options,
        use_poisoned_data,
        cache,
    ))
}

fn is_same_file_decl(decl: &DeclarationMetadata, file_path: &str, file_id: FileId) -> bool {
    match decl.file_path.as_deref() {
        None => true,
        Some(dep_path) => dep_path == file_path || decl.file_id == file_id,
    }
}

fn to_utf16_offset(offsets: &Utf8ToUtf16, mut byte_offset: u32) -> u32 {
    if let Some(mut converter) = offsets.converter() {
        converter.convert_offset(&mut byte_offset);
    }
    byte_offset
}

/// Finds a component class in `classes` whose spans are already in UTF-16 code units (as returned
/// by `QueryEngine::get_metadata_for_file_id_blocking`).
fn find_component_class_utf16<'a>(
    classes: &'a [ClassMetadata],
    name: &str,
    name_start_utf16: u32,
) -> Option<&'a ClassMetadata> {
    classes.iter().find(|c| {
        c.name_span.is_some_and(|s| s.start == name_start_utf16)
            && c.class_name.as_deref() == Some(name)
            && c.component.is_some()
    })
}

/// Finds a component class in `classes` whose spans are UTF-8 byte offsets (as projected in
/// `FileCompiler::analyze_and_project`), matching against `name_start_utf16` (`DeclarationMetadata.name_span.start`).
fn find_component_class_utf8<'a>(
    classes: &'a [ClassMetadata],
    offsets: &Utf8ToUtf16,
    name: &str,
    name_start_utf16: u32,
) -> Option<&'a ClassMetadata> {
    classes.iter().find(|c| {
        c.class_name.as_deref() == Some(name)
            && c.component.is_some()
            && c.name_span
                .is_some_and(|s| to_utf16_offset(offsets, s.start) == name_start_utf16)
    })
}

/// Parses `component`'s template (inline or external `templateUrl`) and returns its `<ng-content>`
/// selectors in declaration order.
async fn parse_component_ng_content_selectors_async(
    component: &ComponentMetadata,
    file_path: &str,
    analyzer: &Analyzer,
    options: &TransformOptions,
) -> Vec<String> {
    // `ng-analyze` already populates `component.template` for direct inline, indirect inline, and
    // loaded `templateUrl` templates. Fall back to reading `template_url` through `AnalysisHost`
    // only if `component.template` is absent.
    let loaded_external = if component.template.is_none() {
        if let Some(url) = component
            .template_url
            .as_ref()
            .filter(|url| !url.url.is_empty())
        {
            analyzer
                .engine()
                .read_resource(file_path, &url.url, ng_analyze::ResourceKind::Template)
                .await
                .and_then(|res| res.content)
        } else {
            None
        }
    } else {
        None
    };

    let Some(template) = component
        .template
        .as_deref()
        .or(loaded_external.as_deref())
        .filter(|t| !t.is_empty())
    else {
        return Vec::new();
    };

    let template_url = component
        .template_url
        .as_ref()
        .filter(|url| !url.resolved_path.is_empty())
        .map_or(file_path, |url| url.resolved_path.as_str());

    let parse_options = ng_template_parser::ParseTemplateOptions {
        preserve_whitespaces: component
            .preserve_whitespaces
            .or(options.preserve_whitespaces)
            .unwrap_or(false),
        ..crate::transform::template_parse_options(options)
    };

    ng_template_parser::parse_template(template, template_url, &parse_options).ng_content_selectors
}

const NG_CONTENT_TAG: &str = "<ng-content";

/// Fingerprints what `template` contributes to the components that use its component: its
/// `<ng-content>` tags, in order, which are all that `resolve_ng_content_selectors` reads off it.
///
/// Mirrors `ngContentSignature` in `src/dependency_templates.ts`: scans the text rather than
/// parsing it, skips HTML comments, and honors quoted attribute values so a `>` inside
/// `select="div > span"` does not end the tag early.
pub fn ng_content_signature(template: &str) -> String {
    let bytes = template.as_bytes();
    let len = bytes.len();
    let mut tags: Vec<&str> = Vec::new();
    let mut i = 0;

    while i < len {
        let Some(rel_start) = template[i..].find('<') else {
            break;
        };
        let start = i + rel_start;
        if template[start..].starts_with("<!--") {
            match template[start + 4..].find("-->") {
                Some(rel_end) => i = start + 4 + rel_end + 3,
                None => i = len,
            }
            continue;
        }
        if !is_ng_content_tag_start(template, start) {
            i = start + 1;
            continue;
        }
        // Scan to the `>` closing the tag, skipping quoted attribute values.
        let mut end = start + NG_CONTENT_TAG.len();
        let mut quote: Option<u8> = None;
        while end < len {
            let b = bytes[end];
            if let Some(q) = quote {
                if b == q {
                    quote = None;
                }
            } else if b == b'"' || b == b'\'' {
                quote = Some(b);
            } else if b == b'>' {
                break;
            }
            end += 1;
        }
        let slice_end = (end + 1).min(len);
        tags.push(&template[start..slice_end]);
        i = slice_end;
    }

    tags.join("\n")
}

/// Whether an `<ng-content` tag starts at byte offset `index`, rather than e.g. `<ng-container`.
fn is_ng_content_tag_start(template: &str, index: usize) -> bool {
    let end = index + NG_CONTENT_TAG.len();
    let Some(prefix) = template.get(index..end) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case(NG_CONTENT_TAG) {
        return false;
    }
    match template[end..].chars().next() {
        None => true,
        Some(ch) => ch.is_whitespace() || ch == '/' || ch == '>',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declaration_file_path_detection() {
        assert!(is_declaration_file_path(Some("/foo/bar.d.ts")));
        assert!(is_declaration_file_path(Some("/foo/bar.d.mts")));
        assert!(is_declaration_file_path(Some("/foo/bar.d.cts")));
        assert!(!is_declaration_file_path(Some("/foo/bar.ts")));
        assert!(!is_declaration_file_path(Some("/foo/bar.mts")));
        assert!(!is_declaration_file_path(None));
    }

    #[test]
    fn ng_content_signature_extracts_tags_in_order() {
        assert_eq!(
            ng_content_signature(
                r#"<!-- <ng-content select="[ignored]"/> -->
                <ng-container></ng-container>
                <ng-content/>
                <NG-CONTENT select="div > span"></NG-CONTENT>"#
            ),
            "<ng-content/>\n<NG-CONTENT select=\"div > span\">"
        );
    }

    #[test]
    fn ng_content_signature_handles_unclosed_comment_and_tag() {
        assert_eq!(ng_content_signature("<!-- <ng-content/>"), "");
        assert_eq!(ng_content_signature("<ng-content"), "<ng-content");
        assert_eq!(
            ng_content_signature("<ng-content select='a > b'"),
            "<ng-content select='a > b'"
        );
    }
}
