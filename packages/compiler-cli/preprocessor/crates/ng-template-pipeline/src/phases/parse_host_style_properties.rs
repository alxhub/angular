//! Phase: Parse Host Style Properties (upstream `host_style_property_parsing.ts`).
//!
//! Host bindings are compiled using a different parser entrypoint, and are parsed quite
//! differently as a result. Therefore, we need to do some extra parsing for host style properties,
//! as compared to non-host style properties.
//! TODO: Unify host bindings and non-host bindings in the parser.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/host_style_property_parsing.ts

use ng_template_parser::util::namespace_css_variable;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{BindingKind, UpdateOp};

const STYLE_DOT: &str = "style.";
const CLASS_DOT: &str = "class.";
const BANG_IMPORTANT: &str = "!important";

pub fn phase_parse_host_style_properties(job: &mut ComponentCompilationJob) {
    job.root.update.for_each_mut(|_id, op| {
        let UpdateOp::Binding(op) = op else {
            return;
        };
        if op.binding_kind != BindingKind::Property {
            return;
        }

        if let Some(name) = op.name.strip_prefix(STYLE_DOT) {
            op.binding_kind = BindingKind::StyleProperty;
            let name = if !is_css_custom_property(name) {
                hyphenate(name)
            } else {
                namespace_css_variable(name)
            };

            let (property, suffix) = parse_property(&name);
            op.name = property;
            op.unit = suffix;
        } else if let Some(name) = op.name.strip_prefix(CLASS_DOT) {
            op.binding_kind = BindingKind::ClassName;
            // Class names can contain dots (e.g. `px-3.5`), so there is no suffix to split off.
            op.name = strip_important(name).to_string();
        }
    });
}

/// Checks whether property name is a custom CSS property (upstream `isCssCustomProperty`).
/// See: https://www.w3.org/TR/css-variables-1
fn is_css_custom_property(name: &str) -> bool {
    name.starts_with("--")
}

/// Upstream `hyphenate`.
fn hyphenate(value: &str) -> String {
    super::parse_extracted_styles::hyphenate(value)
}

/// Upstream `stripImportant`.
fn strip_important(name: &str) -> &str {
    match name.find(BANG_IMPORTANT) {
        Some(important_index) => &name[..important_index],
        None => name,
    }
}

/// Upstream `parseProperty`.
fn parse_property(name: &str) -> (String, Option<String>) {
    let name = strip_important(name);

    match name.rfind('.') {
        Some(unit_index) if unit_index > 0 => (
            name[..unit_index].to_string(),
            Some(name[unit_index + 1..].to_string()),
        ),
        _ => (name.to_string(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{BindingOp, XrefId};
    use crate::output::{ConstantPool, OutputExpr};

    fn binding(name: &str) -> UpdateOp {
        BindingOp::create(
            XrefId(0),
            BindingKind::Property,
            name,
            OutputExpr::string("v"),
            None,
            Vec::new(),
            false,
            false,
            None,
            None,
        )
    }

    #[test]
    fn test_parse_host_style_and_class_properties() {
        let mut job = ComponentCompilationJob::new("TestCmp", ConstantPool::new());
        for name in [
            "style.backgroundColor",
            "style.backgroundColor!important",
            "style.width!important",
            "style.width.px",
            "style.width.px!important",
            "style.--custom-color",
            "style.--myVar!important",
            "class.active",
            "class.active!important",
            "class.px-3.5",
            "innerHTML!important",
            "style!important",
            "class!important",
            "style!foo",
            "class!foo",
            "href!important",
            "id",
        ] {
            job.root.update.push_back(binding(name));
        }

        phase_parse_host_style_properties(&mut job);

        let ops: Vec<(BindingKind, String, Option<String>)> = job
            .root
            .update
            .iter()
            .map(|op| match op {
                UpdateOp::Binding(op) => (op.binding_kind, op.name.clone(), op.unit.clone()),
                other => panic!("unexpected op {other:?}"),
            })
            .collect();
        let expected = [
            (BindingKind::StyleProperty, "background-color", None),
            (BindingKind::StyleProperty, "background-color", None),
            (BindingKind::StyleProperty, "width", None),
            (BindingKind::StyleProperty, "width", Some("px")),
            (BindingKind::StyleProperty, "width", Some("px")),
            // `namespaceCssVariable`.
            (BindingKind::StyleProperty, "--%NS%custom-color", None),
            (BindingKind::StyleProperty, "--%NS%myVar", None),
            (BindingKind::ClassName, "active", None),
            (BindingKind::ClassName, "active", None),
            (BindingKind::ClassName, "px-3.5", None),
            (BindingKind::Property, "innerHTML!important", None),
            (BindingKind::Property, "style!important", None),
            (BindingKind::Property, "class!important", None),
            (BindingKind::Property, "style!foo", None),
            (BindingKind::Property, "class!foo", None),
            (BindingKind::Property, "href!important", None),
            (BindingKind::Property, "id", None),
        ];
        let expected: Vec<(BindingKind, String, Option<String>)> = expected
            .into_iter()
            .map(|(kind, name, unit)| (kind, name.to_string(), unit.map(str::to_string)))
            .collect();
        assert_eq!(ops, expected);
    }
}
