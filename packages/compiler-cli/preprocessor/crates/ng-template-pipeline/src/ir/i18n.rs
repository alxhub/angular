//! i18n-specific IR data structures, mirroring the i18n parts of Angular's
//! `template/pipeline/ir/src/ops/create.ts` and `enums.ts`.

use std::sync::Arc;

use ng_template_parser::i18n::Message;

use super::ops::XrefId;
use crate::output::OutputExpr;

/// Flags that describe an i18n param value; they determine how the value is serialized into the
/// final params map (`I18nParamValueFlags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct I18nParamValueFlags(pub u8);

impl I18nParamValueFlags {
    pub const NONE: Self = Self(0b0000);
    /// This value represents an element tag.
    pub const ELEMENT_TAG: Self = Self(0b1);
    /// This value represents a template tag.
    pub const TEMPLATE_TAG: Self = Self(0b10);
    /// This value represents the opening of a tag.
    pub const OPEN_TAG: Self = Self(0b0100);
    /// This value represents the closing of a tag.
    pub const CLOSE_TAG: Self = Self(0b1000);
    /// This value represents an i18n expression index.
    pub const EXPRESSION_INDEX: Self = Self(0b10000);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
}

impl std::ops::BitOr for I18nParamValueFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for I18nParamValueFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// The value of an i18n param: a slot number / expression index, or a compound value of an element
/// slot and a template slot (for elements with structural directives).
#[derive(Debug, Clone, PartialEq)]
pub enum I18nParamValueKind {
    Index(usize),
    ElementAndTemplate { element: usize, template: usize },
}

/// A single value in an i18n param map (`I18nParamValue`).
#[derive(Debug, Clone, PartialEq)]
pub struct I18nParamValue {
    pub value: I18nParamValueKind,
    /// The sub-template index associated with the value.
    pub sub_template_index: Option<usize>,
    pub flags: I18nParamValueFlags,
}

/// An insertion-ordered map, mirroring the JavaScript `Map` used by Angular for i18n params.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedMap<V> {
    entries: Vec<(String, V)>,
}

impl<V> Default for OrderedMap<V> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<V> OrderedMap<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: impl Into<String>, value: V) {
        let key = key.into();
        if let Some(entry) = self.entries.iter_mut().find(|(k, _)| *k == key) {
            entry.1 = value;
        } else {
            self.entries.push((key, value));
        }
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Returns a mutable reference to the value for `key`, inserting `default()` if missing.
    pub fn entry_or_insert_with(&mut self, key: &str, default: impl FnOnce() -> V) -> &mut V {
        let idx = match self.entries.iter().position(|(k, _)| k == key) {
            Some(idx) => idx,
            None => {
                self.entries.push((key.to_string(), default()));
                self.entries.len() - 1
            }
        };
        &mut self.entries[idx].1
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &V)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.entries.iter().map(|(_, v)| v)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Sorts the entries by key, matching upstream JavaScript `[...map.entries()].sort()`, which
    /// stringifies each `[key, o.Expression]` pair as `"${key},[object Object]"` (comparing UTF-16
    /// code units, so e.g. `"ERROR COUNT LABEL"` sorts before `"ERROR COUNT"` because `' '` (32) <
    /// `','` (44), and `"date in DD MM, YYYY"` sorts before `"date in DD MM"` because `' '` (32) <
    /// `'['` (91)).
    pub fn sort_by_key(&mut self) {
        const VALUE_SUFFIX: &[u16] = &[
            b',' as u16,
            b'[' as u16,
            b'o' as u16,
            b'b' as u16,
            b'j' as u16,
            b'e' as u16,
            b'c' as u16,
            b't' as u16,
            b' ' as u16,
            b'O' as u16,
            b'b' as u16,
            b'j' as u16,
            b'e' as u16,
            b'c' as u16,
            b't' as u16,
            b']' as u16,
        ];
        self.entries.sort_by(|a, b| {
            a.0.encode_utf16()
                .chain(VALUE_SUFFIX.iter().copied())
                .cmp(b.0.encode_utf16().chain(VALUE_SUFFIX.iter().copied()))
        });
    }
}

/// i18n placeholder names associated with an element, template or view inside an i18n block
/// (the `i18nPlaceholder` of an op: a `TagPlaceholder` or `BlockPlaceholder`).
#[derive(Debug, Clone, PartialEq)]
pub struct I18nPlaceholderRef {
    pub start_name: String,
    /// The closing placeholder name; empty for void (self-closing) tags.
    pub close_name: String,
}

impl I18nPlaceholderRef {
    pub fn from_meta(meta: &ng_template_parser::i18n::I18nMeta) -> Option<Self> {
        if let Some(tag) = meta.as_tag_placeholder() {
            return Some(Self {
                start_name: tag.start_name.clone(),
                close_name: tag.close_name.clone(),
            });
        }
        let block = meta.as_block_placeholder()?;
        Some(Self {
            start_name: block.start_name.clone(),
            close_name: block.close_name.clone(),
        })
    }
}

/// An i18n message extracted for inclusion in the consts array (`I18nMessageOp`).
#[derive(Debug, Clone, PartialEq)]
pub struct I18nMessageData {
    pub xref: XrefId,
    /// The context from which this message was extracted.
    pub i18n_context: XrefId,
    /// The i18n block this message was extracted from; `None` for i18n attribute messages.
    pub i18n_block: Option<XrefId>,
    pub message: Arc<Message>,
    /// The placeholder used for this message when it is referenced in another message.
    pub message_placeholder: Option<String>,
    pub needs_postprocessing: bool,
    pub params: OrderedMap<OutputExpr>,
    pub postprocessing_params: OrderedMap<OutputExpr>,
    /// Sub-messages referenced by this message.
    pub sub_messages: Vec<XrefId>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_map_sort_matches_js_tuple_to_string_order() {
        let mut map = OrderedMap::new();
        map.insert("ERROR COUNT", 1);
        map.insert("ERROR COUNT LABEL", 2);
        map.sort_by_key();
        let keys: Vec<&str> = map.iter().map(|(k, _)| k.as_str()).collect();
        // In JS `[...map.entries()].sort()`, `"ERROR COUNT LABEL,[object Object]"` <
        // `"ERROR COUNT,[object Object]"` because `' '` (32) < `','` (44).
        assert_eq!(keys, vec!["ERROR COUNT LABEL", "ERROR COUNT"]);

        let mut comma_map = OrderedMap::new();
        comma_map.insert("date in DD MM", 1);
        comma_map.insert("date in DD MM, YYYY", 2);
        comma_map.sort_by_key();
        let comma_keys: Vec<&str> = comma_map.iter().map(|(k, _)| k.as_str()).collect();
        // `"date in DD MM, YYYY,[object Object]"` < `"date in DD MM,[object Object]"` because
        // `' '` (32) < `'['` (91).
        assert_eq!(comma_keys, vec!["date in DD MM, YYYY", "date in DD MM"]);
    }
}
