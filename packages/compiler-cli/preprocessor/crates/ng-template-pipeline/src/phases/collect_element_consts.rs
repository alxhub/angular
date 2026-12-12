//! Phase: Collect Element Consts (upstream `const_collection.ts`).
//!
//! Converts the semantic attributes of element-like operations (elements, templates) into
//! constant array expressions, and lifts them into the overall component `consts`.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/const_collection.ts

use std::collections::{HashMap, HashSet};

use ng_template_parser::core::{parse_selector_to_r3_selector, R3CssSelectorPart};

use crate::compilation::{CompilationJobKind, ComponentCompilationJob};
use crate::conversion::{literal_or_array_literal, LiteralType};
use crate::ir::{is_string_literal, BindingKind, CreateOp, XrefId};
use crate::output::{OutputExpr, TemplateLiteralElement};

/// Upstream `core.AttributeMarker`.
mod attribute_marker {
    pub const NAMESPACE_URI: f64 = 0.0;
    pub const CLASSES: f64 = 1.0;
    pub const STYLES: f64 = 2.0;
    pub const BINDINGS: f64 = 3.0;
    pub const TEMPLATE: f64 = 4.0;
    pub const PROJECT_AS: f64 = 5.0;
    pub const I18N: f64 = 6.0;
}

pub fn phase_collect_element_consts(job: &mut ComponentCompilationJob) {
    // Collect all extracted attributes.
    let mut all_element_attributes: HashMap<XrefId, ElementAttributes> = HashMap::new();
    // The order in which elements were first given an attribute, for the host binding case.
    let mut element_order: Vec<XrefId> = Vec::new();
    for unit in job.units_mut() {
        for id in unit.create.ids() {
            let Some(CreateOp::ExtractedAttribute(op)) = unit.create.get(id) else {
                continue;
            };
            let attributes = all_element_attributes.entry(op.target).or_insert_with(|| {
                element_order.push(op.target);
                ElementAttributes::default()
            });
            attributes.add(
                op.binding_kind,
                &op.name,
                op.expression.clone(),
                op.namespace.as_deref(),
                op.trusted_value_fn.clone(),
            );
            unit.create.remove(id);
        }
    }

    // Serialize the extracted attributes into the const array.
    match job.kind {
        CompilationJobKind::Tmpl => {
            let unit_xrefs: Vec<XrefId> = job.units().map(|unit| unit.xref).collect();
            for unit_xref in unit_xrefs {
                let ids = job.get_view(unit_xref).unwrap().create.ids();
                for id in ids {
                    let op = job.get_view(unit_xref).unwrap().create.get(id).unwrap();
                    // TODO: Simplify and combine these cases.
                    if let CreateOp::Projection { xref, .. } = op {
                        let Some(attributes) = all_element_attributes.get(xref) else {
                            continue;
                        };
                        let attr_array = serialize_attributes(attributes);
                        let OutputExpr::LiteralArray(entries) = &attr_array else {
                            unreachable!();
                        };
                        if entries.is_empty() {
                            continue;
                        }
                        let literal = job.pool.get_const_literal(attr_array, true);
                        let attributes_expr = job.pool.resolve_const_literal(&literal);
                        if let Some(CreateOp::Projection { attributes, .. }) =
                            job.get_view_mut(unit_xref).unwrap().create.get_mut(id)
                        {
                            *attributes = Some(attributes_expr);
                        }
                    } else if op.is_element_or_container_op() {
                        let xref = op.xref().unwrap();
                        let empty_view = match op {
                            CreateOp::RepeaterCreate {
                                empty_view_xref, ..
                            } => *empty_view_xref,
                            _ => None,
                        };
                        let const_index = get_const_index(job, &all_element_attributes, xref);
                        // TODO(dylhunn): `@for` loops with `@empty` blocks need to be special-cased
                        // here, because the slot consumer trait currently only supports one slot
                        // per consumer and we need two. This should be revisited when making the
                        // refactors mentioned in:
                        // https://github.com/angular/angular/pull/53620#discussion_r1430918822
                        let empty_attributes = empty_view.and_then(|empty_view| {
                            get_const_index(job, &all_element_attributes, empty_view)
                        });
                        let op = job
                            .get_view_mut(unit_xref)
                            .unwrap()
                            .create
                            .get_mut(id)
                            .unwrap();
                        set_const_index(op, const_index, empty_attributes);
                    }
                }
            }
        }
        CompilationJobKind::Host => {
            // TODO: If the host binding case further diverges, we may want to split it into its
            // own phase.
            for xref in element_order {
                if xref != job.root.xref {
                    panic!(
                        "An attribute would be const collected into the host binding's template function, but is not associated with the root xref."
                    );
                }
                let attr_array = serialize_attributes(&all_element_attributes[&xref]);
                if matches!(&attr_array, OutputExpr::LiteralArray(entries) if !entries.is_empty()) {
                    job.host_attrs = Some(attr_array);
                }
            }
        }
    }
}

/// Upstream `getConstIndex`.
fn get_const_index(
    job: &mut ComponentCompilationJob,
    all_element_attributes: &HashMap<XrefId, ElementAttributes>,
    xref: XrefId,
) -> Option<usize> {
    let attributes = all_element_attributes.get(&xref)?;
    let attr_array = serialize_attributes(attributes);
    match &attr_array {
        OutputExpr::LiteralArray(entries) if !entries.is_empty() => Some(job.add_const(attr_array)),
        _ => None,
    }
}

/// Sets `op.attributes` (and a repeater's `emptyAttributes`) of an element-like op.
fn set_const_index(op: &mut CreateOp, index: Option<usize>, empty_attributes: Option<usize>) {
    match op {
        CreateOp::ElementStart { const_index, .. }
        | CreateOp::Element { const_index, .. }
        | CreateOp::ContainerStart { const_index, .. }
        | CreateOp::Container { const_index, .. }
        | CreateOp::DomTemplate { const_index, .. }
        | CreateOp::ConditionalCreate { const_index, .. }
        | CreateOp::ConditionalBranchCreate { const_index, .. } => *const_index = index,
        CreateOp::RepeaterCreate {
            const_index,
            empty_const_index,
            empty_view_xref,
            ..
        } => {
            *const_index = index;
            if empty_view_xref.is_some() {
                *empty_const_index = empty_attributes;
            }
        }
        // `BoundaryCreateOp` reifies without attributes.
        _ => {}
    }
}

/// Container for all of the various kinds of attributes which are applied on an element
/// (upstream `ElementAttributes`).
#[derive(Default)]
struct ElementAttributes {
    known: HashMap<BindingKind, HashSet<String>>,
    // Property bindings are excluded here, because they need to be tracked in the same array to
    // maintain their order. They're tracked in the `property_bindings` array.
    by_kind: HashMap<BindingKind, Vec<OutputExpr>>,
    property_bindings: Vec<OutputExpr>,
    project_as: Option<String>,
}

impl ElementAttributes {
    fn by_kind(&self, kind: BindingKind) -> &[OutputExpr] {
        self.by_kind.get(&kind).map_or(&[], Vec::as_slice)
    }

    fn attributes(&self) -> &[OutputExpr] {
        self.by_kind(BindingKind::Attribute)
    }

    fn classes(&self) -> &[OutputExpr] {
        self.by_kind(BindingKind::ClassName)
    }

    fn styles(&self) -> &[OutputExpr] {
        self.by_kind(BindingKind::StyleProperty)
    }

    fn bindings(&self) -> &[OutputExpr] {
        &self.property_bindings
    }

    fn template(&self) -> &[OutputExpr] {
        self.by_kind(BindingKind::Template)
    }

    fn i18n(&self) -> &[OutputExpr] {
        self.by_kind(BindingKind::I18n)
    }

    fn is_known(&mut self, kind: BindingKind, name: &str) -> bool {
        !self.known.entry(kind).or_default().insert(name.to_string())
    }

    fn add(
        &mut self,
        kind: BindingKind,
        name: &str,
        value: Option<OutputExpr>,
        namespace: Option<&str>,
        trusted_value_fn: Option<OutputExpr>,
    ) {
        // TemplateDefinitionBuilder puts duplicate attribute, class, and style values into the
        // consts array. This seems inefficient, we can probably keep just the first one or the
        // last value (whichever actually gets applied when multiple values are listed for the
        // same attribute).
        let allow_duplicates = matches!(
            kind,
            BindingKind::Attribute | BindingKind::ClassName | BindingKind::StyleProperty
        );
        if !allow_duplicates && self.is_known(kind, name) {
            return;
        }

        // TODO: Can this be its own phase
        if name == "ngProjectAs" {
            let Some(project_as) = value.as_ref().and_then(literal_to_string) else {
                panic!("ngProjectAs must have a string literal value");
            };
            self.project_as = Some(project_as);
            // TODO: TemplateDefinitionBuilder allows `ngProjectAs` to also be assigned as a
            // literal attribute. Is this sane?
        }

        let array = self.array_for(kind);
        array.extend(get_attribute_name_literals(namespace, name));
        if matches!(kind, BindingKind::Attribute | BindingKind::StyleProperty) {
            let Some(value) = value else {
                panic!("Attribute, i18n attribute, & style element attributes must have a value");
            };
            match (trusted_value_fn, is_string_literal(&value)) {
                (Some(trusted_value_fn), Some(string)) => {
                    array.push(OutputExpr::TaggedTemplateLiteral {
                        tag: Box::new(trusted_value_fn),
                        template: Box::new(OutputExpr::TemplateLiteral {
                            elements: vec![TemplateLiteralElement::new(string)],
                            expressions: vec![],
                        }),
                    });
                }
                _ => array.push(value),
            }
        }
    }

    fn array_for(&mut self, kind: BindingKind) -> &mut Vec<OutputExpr> {
        if matches!(kind, BindingKind::Property | BindingKind::TwoWayProperty) {
            &mut self.property_bindings
        } else {
            self.by_kind.entry(kind).or_default()
        }
    }
}

/// The string upstream's `ngProjectAs` check reads from a literal (`value.value.toString()`).
fn literal_to_string(value: &OutputExpr) -> Option<String> {
    use crate::output::LiteralValue;
    match value.unwrap_span() {
        OutputExpr::Literal(LiteralValue::String(value))
        | OutputExpr::Literal(LiteralValue::SingleQuoteString(value)) => Some(value.clone()),
        _ => None,
    }
}

/// Gets an array of literal expressions representing the attribute's namespaced name (upstream
/// `getAttributeNameLiterals`).
fn get_attribute_name_literals(namespace: Option<&str>, name: &str) -> Vec<OutputExpr> {
    let name_literal = OutputExpr::single_quote_string(name);

    match namespace {
        Some(namespace) if !namespace.is_empty() => vec![
            OutputExpr::number(attribute_marker::NAMESPACE_URI),
            OutputExpr::single_quote_string(namespace),
            name_literal,
        ],
        _ => vec![name_literal],
    }
}

/// Serializes an `ElementAttributes` object into an array expression (upstream
/// `serializeAttributes`).
fn serialize_attributes(attributes: &ElementAttributes) -> OutputExpr {
    let mut attr_array: Vec<OutputExpr> = attributes.attributes().to_vec();

    if let Some(project_as) = &attributes.project_as {
        // Parse the attribute value into a CssSelectorList. Note that we only take the
        // first selector, because we don't support multiple selectors in ngProjectAs.
        let parsed_r3_selector = parse_selector_to_r3_selector(Some(project_as))
            .unwrap_or_else(|error| panic!("{error}"))
            .into_iter()
            .next()
            .unwrap_or_default();
        attr_array.push(OutputExpr::number(attribute_marker::PROJECT_AS));
        attr_array.push(literal_or_array_literal(&r3_selector_literal(
            &parsed_r3_selector,
        )));
    }
    if !attributes.classes().is_empty() {
        attr_array.push(OutputExpr::number(attribute_marker::CLASSES));
        attr_array.extend(attributes.classes().iter().cloned());
    }
    if !attributes.styles().is_empty() {
        attr_array.push(OutputExpr::number(attribute_marker::STYLES));
        attr_array.extend(attributes.styles().iter().cloned());
    }
    if !attributes.bindings().is_empty() {
        attr_array.push(OutputExpr::number(attribute_marker::BINDINGS));
        attr_array.extend(attributes.bindings().iter().cloned());
    }
    if !attributes.template().is_empty() {
        attr_array.push(OutputExpr::number(attribute_marker::TEMPLATE));
        attr_array.extend(attributes.template().iter().cloned());
    }
    if !attributes.i18n().is_empty() {
        attr_array.push(OutputExpr::number(attribute_marker::I18N));
        attr_array.extend(attributes.i18n().iter().cloned());
    }
    OutputExpr::LiteralArray(attr_array)
}

/// An `R3CssSelector` as the value `literalOrArrayLiteral` converts.
pub(crate) fn r3_selector_literal(selector: &[R3CssSelectorPart]) -> LiteralType {
    LiteralType::Array(
        selector
            .iter()
            .map(|part| match part {
                R3CssSelectorPart::String(value) => LiteralType::String(value.clone()),
                R3CssSelectorPart::Flags(flags) => LiteralType::Number(f64::from(*flags)),
            })
            .collect(),
    )
}
