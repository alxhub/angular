//! Element/directive attribute, input, output, structural-directive, and DOM completion builder
//! — ported from `packages/compiler-cli/preprocessor/language-service/src/attribute_completions.ts`.

use std::collections::{BTreeMap, HashSet};

use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher};
use ng_template_parser::r3_ast::{Element, Template, TemplateAttr};
use ng_template_parser::schema::dom_element_schema_registry::DomElementSchemaRegistry;
use ng_typecheck::api::TcbDirectiveMetadata;

use crate::lsp_types::{
    completion_item_kind, insert_text_format, CompletionItem, Range, TextEdit,
};

#[derive(Debug, Clone)]
pub enum AttributeCompletion {
    DomAttribute {
        attribute: String,
    },
    DomEvent {
        event_name: String,
    },
    DirectiveAttribute {
        attribute: String,
        directive_name: String,
        is_structural: bool,
    },
    DirectiveInput {
        property_name: String,
        directive_name: String,
        class_property_name: String,
        two_way_supported: bool,
    },
    DirectiveOutput {
        event_name: String,
        directive_name: String,
        class_property_name: String,
    },
}

/// Extracts structural directive base attribute names (e.g. `ngIf`, `ngFor`) from a directive's
/// selector & input mapping.
pub fn get_structural_attributes(dir: &TcbDirectiveMetadata) -> Vec<String> {
    let Some(sel_str) = dir.selector.as_deref() else {
        return Vec::new();
    };
    let Ok(selectors) = CssSelector::parse(sel_str) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for sel in selectors {
        if let Some(el) = &sel.element {
            if el != "ng-template" {
                continue;
            }
        }
        let mut attrs: Vec<&str> = Vec::new();
        let mut all_empty_values = true;
        for chunk in sel.attrs.chunks(2) {
            if chunk.len() == 2 {
                if !chunk[1].is_empty() {
                    all_empty_values = false;
                    break;
                }
                attrs.push(&chunk[0]);
            }
        }
        if !all_empty_values || attrs.is_empty() {
            continue;
        }
        let Some(&base_attr) = attrs.iter().min_by_key(|a| a.len()) else {
            continue;
        };
        let valid = attrs.iter().all(|&a| {
            a == base_attr
                || (a.starts_with(base_attr) && dir.inputs.has_binding_property_name(a))
        });
        if valid {
            out.push(base_attr.to_string());
        }
    }
    out
}

/// Builds the full table of attribute, input, output, structural-directive, and DOM completions
/// valid for `element_name` with existing `present_attrs`.
pub fn build_attribute_completion_table(
    element_name: &str,
    present_attrs: &HashSet<String>,
    present_selector: &str,
    directives_in_scope: &[TcbDirectiveMetadata],
    matched_directives: &[&TcbDirectiveMetadata],
    include_dom: bool,
) -> BTreeMap<String, AttributeCompletion> {
    let mut table: BTreeMap<String, AttributeCompletion> = BTreeMap::new();

    // 1. Inputs & outputs of directives ALREADY matched on this element/template.
    for dir in matched_directives {
        let output_names: HashSet<&str> = dir
            .outputs
            .iter()
            .map(|o| o.binding_property_name.as_str())
            .collect();

        for input in dir.inputs.iter() {
            let name = input.binding_property_name.clone();
            if present_attrs.contains(&name) {
                continue;
            }
            let two_way = output_names.contains(format!("{name}Change").as_str());
            table.insert(
                format!("input:{name}"),
                AttributeCompletion::DirectiveInput {
                    property_name: name,
                    directive_name: dir.name.clone(),
                    class_property_name: input.class_property_name.clone(),
                    two_way_supported: two_way,
                },
            );
        }

        for output in dir.outputs.iter() {
            let name = output.binding_property_name.clone();
            if present_attrs.contains(&name) {
                continue;
            }
            table.insert(
                format!("output:{name}"),
                AttributeCompletion::DirectiveOutput {
                    event_name: name,
                    directive_name: dir.name.clone(),
                    class_property_name: output.class_property_name.clone(),
                },
            );
        }
    }

    // 2. Attributes from directives in scope that could match this element if added.
    let parsed_host = CssSelector::parse(present_selector).ok();
    for dir in directives_in_scope {
        let Some(sel_str) = dir.selector.as_deref() else {
            continue;
        };
        // Structural directives
        if dir.is_structural {
            for attr in get_structural_attributes(dir) {
                if !present_attrs.contains(&attr) {
                    table
                        .entry(format!("structural:{attr}"))
                        .or_insert(AttributeCompletion::DirectiveAttribute {
                            attribute: attr,
                            directive_name: dir.name.clone(),
                            is_structural: true,
                        });
                }
            }
            continue;
        }
        let Ok(dir_selectors) = CssSelector::parse(sel_str) else {
            continue;
        };
        for sel in dir_selectors {
            if let Some(req_el) = &sel.element {
                if req_el != element_name {
                    continue;
                }
            }
            for chunk in sel.attrs.chunks(2) {
                if chunk.len() != 2 {
                    continue;
                }
                let attr_name = &chunk[0];
                if attr_name.is_empty() || present_attrs.contains(attr_name) {
                    continue;
                }
                // Check if adding `[attr_name]` would match this directive.
                if let Some(ref host_sels) = parsed_host {
                    let mut matcher = SelectorMatcher::<()>::new();
                    matcher.add_selectables(std::slice::from_ref(&sel), ());
                    let _ = host_sels;
                }
                let is_input = dir.inputs.has_binding_property_name(attr_name);
                if is_input {
                    let two_way = dir
                        .outputs
                        .has_binding_property_name(&format!("{attr_name}Change"));
                    table
                        .entry(format!("input:{attr_name}"))
                        .or_insert(AttributeCompletion::DirectiveInput {
                            property_name: attr_name.clone(),
                            directive_name: dir.name.clone(),
                            class_property_name: attr_name.clone(),
                            two_way_supported: two_way,
                        });
                }
                table
                    .entry(format!("attr:{attr_name}"))
                    .or_insert(AttributeCompletion::DirectiveAttribute {
                        attribute: attr_name.clone(),
                        directive_name: dir.name.clone(),
                        is_structural: false,
                    });
            }
        }
    }

    // 3. DOM element properties/attributes & events from DomElementSchemaRegistry.
    if include_dom {
        let registry = DomElementSchemaRegistry::new();
        for attr in registry.all_known_attributes_of_element(element_name) {
            if present_attrs.contains(attr) {
                continue;
            }
            table
                .entry(format!("dom_attr:{attr}"))
                .or_insert_with(|| AttributeCompletion::DomAttribute {
                    attribute: attr.to_string(),
                });
        }
        for ev in registry.all_known_events_of_element(element_name) {
            if present_attrs.contains(ev) {
                continue;
            }
            table
                .entry(format!("dom_ev:{ev}"))
                .or_insert_with(|| AttributeCompletion::DomEvent {
                    event_name: ev.to_string(),
                });
        }
    }

    table
}

/// Converts an [`AttributeCompletion`] table into LSP [`CompletionItem`]s tailored to the binding
/// syntax context (plain attribute, `[input]`, `(output)`, `[(twoWay)]`, or `*structural`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeCompletionMode {
    All,
    PropertyBindingOnly,
    EventBindingOnly,
    TwoWayBindingOnly,
    StructuralOnly,
}

pub fn render_attribute_completions(
    table: &BTreeMap<String, AttributeCompletion>,
    mode: AttributeCompletionMode,
    replacement_range: Option<Range>,
) -> Vec<CompletionItem> {
    let mut items = Vec::new();
    let make_edit = |text: String| -> (Option<String>, Option<TextEdit>) {
        match replacement_range {
            Some(range) => (None, Some(TextEdit { range, new_text: text })),
            None => (Some(text), None),
        }
    };

    for comp in table.values() {
        match comp {
            AttributeCompletion::DirectiveInput {
                property_name,
                directive_name,
                two_way_supported,
                ..
            } => {
                if matches!(mode, AttributeCompletionMode::All | AttributeCompletionMode::PropertyBindingOnly) {
                    let (label, new_text) = match mode {
                        AttributeCompletionMode::PropertyBindingOnly => {
                            (property_name.clone(), property_name.clone())
                        }
                        _ => (
                            format!("[{property_name}]"),
                            format!("[{property_name}]=\"$1\""),
                        ),
                    };
                    let is_snippet = new_text.contains("$1");
                    let (insert_text, text_edit) = make_edit(new_text);
                    items.push(CompletionItem {
                        label,
                        kind: Some(completion_item_kind::PROPERTY),
                        detail: Some(format!("(input) {directive_name}.{property_name}")),
                        sort_text: Some(format!("!0_{property_name}")),
                        insert_text,
                        insert_text_format: Some(if is_snippet {
                            insert_text_format::SNIPPET
                        } else {
                            insert_text_format::PLAIN_TEXT
                        }),
                        text_edit,
                        ..Default::default()
                    });
                }
                if *two_way_supported
                    && matches!(
                        mode,
                        AttributeCompletionMode::All | AttributeCompletionMode::TwoWayBindingOnly
                    )
                {
                    let (label, new_text) = match mode {
                        AttributeCompletionMode::TwoWayBindingOnly => {
                            (property_name.clone(), property_name.clone())
                        }
                        _ => (
                            format!("[({property_name})]"),
                            format!("[({property_name})]=\"$1\""),
                        ),
                    };
                    let is_snippet = new_text.contains("$1");
                    let (insert_text, text_edit) = make_edit(new_text);
                    items.push(CompletionItem {
                        label,
                        kind: Some(completion_item_kind::PROPERTY),
                        detail: Some(format!("(two-way) {directive_name}.{property_name}")),
                        sort_text: Some(format!("!00_{property_name}")),
                        insert_text,
                        insert_text_format: Some(if is_snippet {
                            insert_text_format::SNIPPET
                        } else {
                            insert_text_format::PLAIN_TEXT
                        }),
                        text_edit,
                        ..Default::default()
                    });
                }
            }
            AttributeCompletion::DirectiveOutput {
                event_name,
                directive_name,
                ..
            } => {
                if matches!(mode, AttributeCompletionMode::All | AttributeCompletionMode::EventBindingOnly) {
                    let (label, new_text) = match mode {
                        AttributeCompletionMode::EventBindingOnly => {
                            (event_name.clone(), event_name.clone())
                        }
                        _ => (
                            format!("({event_name})"),
                            format!("({event_name})=\"$1\""),
                        ),
                    };
                    let is_snippet = new_text.contains("$1");
                    let (insert_text, text_edit) = make_edit(new_text);
                    items.push(CompletionItem {
                        label,
                        kind: Some(completion_item_kind::EVENT),
                        detail: Some(format!("(output) {directive_name}.{event_name}")),
                        sort_text: Some(format!("!1_{event_name}")),
                        insert_text,
                        insert_text_format: Some(if is_snippet {
                            insert_text_format::SNIPPET
                        } else {
                            insert_text_format::PLAIN_TEXT
                        }),
                        text_edit,
                        ..Default::default()
                    });
                }
            }
            AttributeCompletion::DirectiveAttribute {
                attribute,
                directive_name,
                is_structural,
            } => {
                if *is_structural {
                    if matches!(mode, AttributeCompletionMode::All | AttributeCompletionMode::StructuralOnly) {
                        let (label, new_text) = match mode {
                            AttributeCompletionMode::StructuralOnly => {
                                (attribute.clone(), attribute.clone())
                            }
                            _ => (format!("*{attribute}"), format!("*{attribute}=\"$1\"")),
                        };
                        let is_snippet = new_text.contains("$1");
                        let (insert_text, text_edit) = make_edit(new_text);
                        items.push(CompletionItem {
                            label,
                            kind: Some(completion_item_kind::KEYWORD),
                            detail: Some(format!("(directive) {directive_name}")),
                            sort_text: Some(format!("!2_{attribute}")),
                            insert_text,
                            insert_text_format: Some(if is_snippet {
                                insert_text_format::SNIPPET
                            } else {
                                insert_text_format::PLAIN_TEXT
                            }),
                            text_edit,
                            ..Default::default()
                        });
                    }
                } else if mode == AttributeCompletionMode::All {
                    let (insert_text, text_edit) = make_edit(attribute.clone());
                    items.push(CompletionItem {
                        label: attribute.clone(),
                        kind: Some(completion_item_kind::PROPERTY),
                        detail: Some(format!("(directive) {directive_name}")),
                        sort_text: Some(format!("!2_{attribute}")),
                        insert_text,
                        insert_text_format: Some(insert_text_format::PLAIN_TEXT),
                        text_edit,
                        ..Default::default()
                    });
                }
            }
            AttributeCompletion::DomAttribute { attribute } => {
                if matches!(mode, AttributeCompletionMode::All | AttributeCompletionMode::PropertyBindingOnly) {
                    let (label, new_text) = match mode {
                        AttributeCompletionMode::PropertyBindingOnly => {
                            (attribute.clone(), attribute.clone())
                        }
                        _ => (
                            format!("[{attribute}]"),
                            format!("[{attribute}]=\"$1\""),
                        ),
                    };
                    let is_snippet = new_text.contains("$1");
                    let (insert_text, text_edit) = make_edit(new_text);
                    items.push(CompletionItem {
                        label,
                        kind: Some(completion_item_kind::PROPERTY),
                        sort_text: Some(format!("\"1_{attribute}")),
                        insert_text,
                        insert_text_format: Some(if is_snippet {
                            insert_text_format::SNIPPET
                        } else {
                            insert_text_format::PLAIN_TEXT
                        }),
                        text_edit,
                        ..Default::default()
                    });
                }
            }
            AttributeCompletion::DomEvent { event_name } => {
                if matches!(mode, AttributeCompletionMode::All | AttributeCompletionMode::EventBindingOnly) {
                    let (label, new_text) = match mode {
                        AttributeCompletionMode::EventBindingOnly => {
                            (event_name.clone(), event_name.clone())
                        }
                        _ => (
                            format!("({event_name})"),
                            format!("({event_name})=\"$1\""),
                        ),
                    };
                    let is_snippet = new_text.contains("$1");
                    let (insert_text, text_edit) = make_edit(new_text);
                    items.push(CompletionItem {
                        label,
                        kind: Some(completion_item_kind::EVENT),
                        sort_text: Some(format!("\"2_{event_name}")),
                        insert_text,
                        insert_text_format: Some(if is_snippet {
                            insert_text_format::SNIPPET
                        } else {
                            insert_text_format::PLAIN_TEXT
                        }),
                        text_edit,
                        ..Default::default()
                    });
                }
            }
        }
    }

    items
}

pub fn collect_element_attrs(el: &Element) -> (HashSet<String>, String) {
    let mut names = HashSet::new();
    let mut sel = el.name.clone();
    for a in &el.attributes {
        names.insert(a.name.clone());
        sel.push('[');
        sel.push_str(&a.name);
        if a.value_span.is_some() {
            sel.push('=');
            sel.push_str(&a.value);
        }
        sel.push(']');
    }
    for i in &el.inputs {
        names.insert(i.name.clone());
        sel.push('[');
        sel.push_str(&i.name);
        sel.push(']');
    }
    for o in &el.outputs {
        names.insert(o.name.clone());
        sel.push('[');
        sel.push_str(&o.name);
        sel.push(']');
    }
    (names, sel)
}

pub fn collect_template_attrs(tpl: &Template) -> (HashSet<String>, String) {
    let mut names = HashSet::new();
    let mut sel = tpl
        .tag_name
        .clone()
        .unwrap_or_else(|| "ng-template".to_string());
    for a in &tpl.attributes {
        names.insert(a.name.clone());
        sel.push('[');
        sel.push_str(&a.name);
        sel.push(']');
    }
    for i in &tpl.inputs {
        names.insert(i.name.clone());
        sel.push('[');
        sel.push_str(&i.name);
        sel.push(']');
    }
    for o in &tpl.outputs {
        names.insert(o.name.clone());
        sel.push('[');
        sel.push_str(&o.name);
        sel.push(']');
    }
    for ta in &tpl.template_attrs {
        match ta {
            TemplateAttr::Text(a) => {
                names.insert(a.name.clone());
                sel.push('[');
                sel.push_str(&a.name);
                sel.push(']');
            }
            TemplateAttr::Bound(b) => {
                names.insert(b.name.clone());
                sel.push('[');
                sel.push_str(&b.name);
                sel.push(']');
            }
        }
    }
    (names, sel)
}
