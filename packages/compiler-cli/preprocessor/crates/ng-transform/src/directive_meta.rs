//! The directive metadata the TS pipeline registers with `R3TargetBinder`'s selector matcher:
//! `MinimalDirectiveMeta`, as `createDirectiveMeta` (`src/compiler-utils.ts`) creates it for a
//! declaration.

use ng_analyze::ReferenceMetadata;
use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher, SelectorlessMatcher};
use ng_template_parser::property_mapping::{ClassPropertyMapping, InputOrOutput};
use ng_template_parser::r3_ast::Node;
use ng_template_parser::render3::view::t2_api::{
    DirectiveMeta, ForeignComponentMeta, LegacyAnimationTriggerNames, MatchSource, Target,
};
use ng_template_parser::render3::view::t2_binder::{
    DirectiveMatcher, R3BoundTarget, R3TargetBinder,
};

/// `MinimalDirectiveMeta`: the metadata `createDirectiveMeta(decl, undefined, undefined,
/// filePath)` creates, matched by selector and claiming no inputs or outputs.
///
/// The TS pipeline maps the objects the binder returns back to their declarations by identity
/// (`metaToDecl`); here each one carries the index of its declaration in the caller's list.
#[derive(Debug, Clone)]
pub struct MinimalDirectiveMeta {
    /// The index of the declaration this metadata was created for.
    pub declaration: usize,
    name: String,
    selector: String,
    is_component: bool,
    export_as: Option<Vec<String>>,
    ref_key: String,
    inputs: ClassPropertyMapping,
    outputs: ClassPropertyMapping,
}

impl MinimalDirectiveMeta {
    /// `createDirectiveMeta(decl, undefined, undefined, filePath)` for the declaration at
    /// `declaration`, which has a selector.
    pub fn new(
        declaration: usize,
        name: &str,
        selector: &str,
        is_component: bool,
        export_as: Option<&[String]>,
        r#ref: &ReferenceMetadata,
        file_path: Option<&str>,
    ) -> Self {
        let ref_key = match (&r#ref.typecheck_import, &r#ref.consumer_import, file_path) {
            (Some(typecheck_import), _, _) => format!("{}#{name}", typecheck_import.specifier),
            (None, Some(consumer_import), _) => format!("{}#{name}", consumer_import.specifier),
            (None, None, Some(file_path)) => format!("{file_path}#{name}"),
            (None, None, None) => name.to_string(),
        };
        Self {
            declaration,
            name: name.to_string(),
            selector: selector.to_string(),
            is_component,
            export_as: export_as.map(<[String]>::to_vec),
            ref_key,
            inputs: ClassPropertyMapping::empty(),
            outputs: ClassPropertyMapping::empty(),
        }
    }
}

impl DirectiveMeta for MinimalDirectiveMeta {
    type Input = InputOrOutput;

    fn name(&self) -> &str {
        &self.name
    }
    fn ref_key(&self) -> &str {
        &self.ref_key
    }
    fn selector(&self) -> Option<&str> {
        Some(&self.selector)
    }
    fn is_component(&self) -> bool {
        self.is_component
    }
    fn inputs(&self) -> &ClassPropertyMapping {
        &self.inputs
    }
    fn outputs(&self) -> &ClassPropertyMapping {
        &self.outputs
    }
    fn export_as(&self) -> Option<&[String]> {
        self.export_as.as_deref()
    }
    fn is_structural(&self) -> bool {
        false
    }
    fn ng_content_selectors(&self) -> Option<&[String]> {
        None
    }
    fn preserve_whitespaces(&self) -> bool {
        false
    }
    fn animation_trigger_names(&self) -> Option<&LegacyAnimationTriggerNames> {
        None
    }
    fn match_source(&self) -> MatchSource {
        MatchSource::Selector
    }
    fn with_inputs_and_outputs(
        &self,
        inputs: ClassPropertyMapping,
        outputs: ClassPropertyMapping,
    ) -> Self {
        Self {
            inputs,
            outputs,
            ..self.clone()
        }
    }
}

/// The TS pipeline's `matcher.addSelectables(CssSelector.parse(selector), [meta])` for each
/// metadata. Upstream's `CssSelector.parse` throws on an invalid selector, which the analyzer
/// reports; such a declaration matches nothing here.
pub fn selector_matcher(
    metas: &[MinimalDirectiveMeta],
) -> SelectorMatcher<Vec<&MinimalDirectiveMeta>> {
    let mut matcher = SelectorMatcher::new();
    for meta in metas {
        let Ok(css_selectors) = CssSelector::parse(&meta.selector) else {
            continue;
        };
        matcher.add_selectables(&css_selectors, vec![meta]);
    }
    matcher
}

/// `new R3TargetBinder(matcher, foreignComponentMatcher)` over the given metadata.
pub fn selector_binder(
    metas: &[MinimalDirectiveMeta],
    foreign_component_matcher: Option<SelectorlessMatcher<ForeignComponentMeta>>,
) -> R3TargetBinder<'_, MinimalDirectiveMeta> {
    R3TargetBinder::new(
        Some(DirectiveMatcher::SelectorMatcher(selector_matcher(metas))),
        foreign_component_matcher,
    )
}

/// Port of `createForeignComponentMatcher` (`src/compiler-utils.ts`): the selectorless matcher
/// `R3TargetBinder` uses to recognize foreign components (one registry entry per
/// `foreignImports` name), or `None` when there are none (upstream 684a89027b).
/// https://github.com/angular/angular/blob/e3ac727/packages/compiler-cli/src/ngtsc/metadata/src/util.ts#L384-L396
pub fn create_foreign_component_matcher(
    foreign_imports: Option<&[ng_analyze::ForeignImportMetadata]>,
) -> Option<SelectorlessMatcher<ForeignComponentMeta>> {
    let foreign_imports = foreign_imports.filter(|imports| !imports.is_empty())?;
    let registry = foreign_imports
        .iter()
        .map(|foreign| {
            (
                foreign.name.clone(),
                vec![ForeignComponentMeta {
                    name: foreign.name.clone(),
                }],
            )
        })
        .collect();
    Some(SelectorlessMatcher::new(registry))
}

/// `binder.bind({template})`.
pub fn bind_template<'a>(
    binder: &'a R3TargetBinder<'a, MinimalDirectiveMeta>,
    template: &'a [Node],
) -> R3BoundTarget<'a, MinimalDirectiveMeta> {
    binder.bind(Target {
        template: Some(template),
        host: None,
    })
}
