//! Tag definitions shared by the HTML and XML parsers, and namespaced-name helpers.
//!
//! Port of `@angular/compiler/src/ml_parser/tags.ts`.

/// Upstream `TagContentType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagContentType {
    RawText,
    EscapableRawText,
    ParsableData,
}

/// Upstream `TagDefinition`.
pub trait TagDefinition: Sync {
    fn closed_by_parent(&self) -> bool;
    fn implicit_namespace_prefix(&self) -> Option<&str>;
    fn is_void(&self) -> bool;
    fn ignore_first_lf(&self) -> bool;
    fn can_self_close(&self) -> bool;
    fn prevent_namespace_inheritance(&self) -> bool;

    fn is_closed_by_child(&self, name: &str) -> bool;
    fn get_content_type(&self, prefix: Option<&str>) -> TagContentType;
}

/// The tag definition resolver the lexer and parser are configured with (upstream
/// `(tagName: string) => TagDefinition`).
pub type GetTagDefinition = fn(&str) -> &'static dyn TagDefinition;

// Namespace helpers of upstream `ml_parser/tags.ts`.
// https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/ml_parser/tags.ts

/// Splits a full element name (`:ns:name`) into its namespace prefix and local name
/// (`splitNsName`). A name that does not start with `:` has no namespace.
///
/// A name that starts with `:` but has no second `:` is an error when `fatal` is set (upstream
/// throws `Unsupported format "<name>" expecting ":namespace:name"`); otherwise it is returned
/// as a local name without namespace.
pub fn split_ns_name(element_name: &str, fatal: bool) -> Result<(Option<&str>, &str), String> {
    let Some(rest) = element_name.strip_prefix(':') else {
        return Ok((None, element_name));
    };
    // `colon_index` is relative to `rest`; upstream's `colonIndex === 1` (an empty namespace,
    // as in `::name`) is `0` here.
    match rest.find(':') {
        Some(colon_index) if colon_index > 0 => {
            Ok((Some(&rest[..colon_index]), &rest[colon_index + 1..]))
        }
        _ => {
            if fatal {
                return Err(format!(
                    "Unsupported format \"{element_name}\" expecting \":namespace:name\""
                ));
            }
            Ok((None, element_name))
        }
    }
}

/// The local name of `tag_name` (`splitNsName(tagName)[1]`), for the `isNg*` predicates. Upstream
/// throws on a malformed `:ns` name; such a name is not an Angular element, so it is `None` here.
fn local_name_of(tag_name: &str) -> Option<&str> {
    split_ns_name(tag_name, true).ok().map(|(_, name)| name)
}

/// `<ng-container>` tags work the same regardless the namespace (`isNgContainer`).
pub fn is_ng_container(tag_name: &str) -> bool {
    local_name_of(tag_name) == Some("ng-container")
}

/// `<ng-content>` tags work the same regardless the namespace (`isNgContent`).
pub fn is_ng_content(tag_name: &str) -> bool {
    local_name_of(tag_name) == Some("ng-content")
}

/// `<ng-template>` tags work the same regardless the namespace (`isNgTemplate`).
pub fn is_ng_template(tag_name: &str) -> bool {
    local_name_of(tag_name) == Some("ng-template")
}

/// The namespace prefix of a full name, if any (`getNsPrefix`). Errors as
/// [`split_ns_name`] with `fatal` set.
pub fn get_ns_prefix(full_name: Option<&str>) -> Result<Option<&str>, String> {
    match full_name {
        None => Ok(None),
        Some(full_name) => Ok(split_ns_name(full_name, true)?.0),
    }
}

/// Joins a namespace prefix and a local name into a full name (`mergeNsAndName`): `:prefix:name`,
/// or just `local_name` when `prefix` is empty.
pub fn merge_ns_and_name(prefix: &str, local_name: &str) -> String {
    if prefix.is_empty() {
        local_name.to_string()
    } else {
        format!(":{prefix}:{local_name}")
    }
}
