//! The i18n message AST, mirroring Angular's `i18n/i18n_ast.ts`.

use std::sync::Arc;

use oxc_span::Span;

/// An insertion-ordered string-keyed map with JavaScript object key semantics: re-assigning an
/// existing key keeps its original position, and integer-like keys are enumerated first in
/// ascending numeric order (as `Object.keys()` does). Used wherever Angular relies on object key
/// order (ICU cases, placeholder maps).
#[derive(Debug, Clone, PartialEq)]
pub struct JsMap<V> {
    entries: Vec<(String, V)>,
}

impl<V> Default for JsMap<V> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

/// Parses a canonical array index (`"0"`, `"12"`, but not `"012"` or `"=1"`), as used by
/// JavaScript to order integer-like object keys.
fn array_index(key: &str) -> Option<u32> {
    if key.is_empty() || (key.len() > 1 && key.starts_with('0')) {
        return None;
    }
    if !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = key.parse().ok()?;
    if n >= u32::MAX as u64 {
        return None;
    }
    Some(n as u32)
}

impl<V> JsMap<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: impl Into<String>, value: V) {
        let key = key.into();
        if let Some(entry) = self.entries.iter_mut().find(|(k, _)| *k == key) {
            entry.1 = value;
            return;
        }
        let Some(idx) = array_index(&key) else {
            self.entries.push((key, value));
            return;
        };
        // Integer-like keys are kept sorted ahead of all other keys.
        let pos = self
            .entries
            .iter()
            .position(|(k, _)| array_index(k).is_none_or(|other| other > idx))
            .unwrap_or(self.entries.len());
        self.entries.insert(pos, (key, value));
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut V> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.entries.iter().any(|(k, _)| k == key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &V)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&String, &mut V)> {
        self.entries.iter_mut().map(|(k, v)| (&*k, v))
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.entries.iter().map(|(k, _)| k)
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
}

/// The text contents of a placeholder as it appears in the template, with its source span
/// (`MessagePlaceholder`).
#[derive(Debug, Clone, PartialEq)]
pub struct MessagePlaceholder {
    pub text: String,
    pub span: Span,
    /// The template source covered by `span` (`sourceSpan.toString()`).
    pub source: String,
    /// Upstream `sourceSpan`: the full span, which the R3 transform parses ICU vars against.
    pub source_span: crate::parse_util::ParseSourceSpan,
}

/// A translatable message (`i18n.Message`).
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub nodes: Vec<Node>,
    /// Maps placeholder names to their static content.
    pub placeholders: JsMap<MessagePlaceholder>,
    /// Maps placeholder names to messages (used for nested ICU messages).
    pub placeholder_to_message: JsMap<Arc<Message>>,
    pub meaning: String,
    pub description: String,
    pub custom_id: String,
    pub id: String,
    /// The ids to use if there is no custom id and `enableI18nLegacyMessageIdFormat` is set.
    pub legacy_ids: Vec<String>,
    /// The message serialized to the `$localize` message string format.
    pub message_string: String,
    /// The template source covered by the message nodes, concatenated
    /// (`nodes.map(n => n.sourceSpan.toString()).join('')`).
    pub nodes_source: String,
    /// Where the message comes from (`sources`). Upstream computes it in the `Message`
    /// constructor from the nodes' `ParseSourceSpan`s; the nodes here only carry offsets, so the
    /// factory fills it in when it knows the template's file ([`crate::i18n::I18nMessageFactory::
    /// with_source_file`]). Messages merged by id in a [`crate::i18n::MessageBundle`] accumulate
    /// the sources of every occurrence.
    pub sources: Vec<MessageSpan>,
}

/// The location of a message in a template (`MessageSpan`). Lines and columns are 1-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSpan {
    pub file_path: String,
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    /// Upstream sets this to the *start* column (`endCol: nodes[0].sourceSpan.start.col + 1`);
    /// kept as is, since the serializers never read it.
    pub end_col: usize,
}

impl Message {
    pub fn new(
        nodes: Vec<Node>,
        placeholders: JsMap<MessagePlaceholder>,
        placeholder_to_message: JsMap<Arc<Message>>,
        meaning: String,
        description: String,
        custom_id: String,
    ) -> Self {
        let message_string = serialize_message(&nodes);
        Self {
            nodes,
            placeholders,
            placeholder_to_message,
            meaning,
            description,
            id: custom_id.clone(),
            custom_id,
            legacy_ids: Vec::new(),
            message_string,
            nodes_source: String::new(),
            sources: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Text(Text),
    Container(Container),
    Icu(Icu),
    TagPlaceholder(TagPlaceholder),
    Placeholder(Placeholder),
    IcuPlaceholder(IcuPlaceholder),
    BlockPlaceholder(BlockPlaceholder),
}

impl Node {
    pub fn span(&self) -> Span {
        match self {
            Node::Text(n) => n.span,
            Node::Container(n) => n.span,
            Node::Icu(n) => n.span,
            Node::TagPlaceholder(n) => n.span,
            Node::Placeholder(n) => n.span,
            Node::IcuPlaceholder(n) => n.span,
            Node::BlockPlaceholder(n) => n.span,
        }
    }

    pub fn source_span(&self) -> Option<&crate::parse_util::ParseSourceSpan> {
        match self {
            Node::Text(n) => n.source_span.as_ref(),
            Node::Container(n) => n.source_span.as_ref(),
            Node::Icu(n) => n.source_span.as_ref(),
            Node::TagPlaceholder(n) => n.source_span.as_ref(),
            Node::Placeholder(n) => n.source_span.as_ref(),
            Node::IcuPlaceholder(n) => n.source_span.as_ref(),
            Node::BlockPlaceholder(n) => n.source_span.as_ref(),
        }
    }

    pub fn set_source_span(&mut self, source_span: Option<crate::parse_util::ParseSourceSpan>) {
        match self {
            Node::Text(n) => n.source_span = source_span,
            Node::Container(n) => n.source_span = source_span,
            Node::Icu(n) => n.source_span = source_span,
            Node::TagPlaceholder(n) => n.source_span = source_span,
            Node::Placeholder(n) => n.source_span = source_span,
            Node::IcuPlaceholder(n) => n.source_span = source_span,
            Node::BlockPlaceholder(n) => n.source_span = source_span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    pub value: String,
    pub span: Span,
    pub source_span: Option<crate::parse_util::ParseSourceSpan>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Container {
    pub children: Vec<Node>,
    pub span: Span,
    pub source_span: Option<crate::parse_util::ParseSourceSpan>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Icu {
    pub expression: String,
    pub icu_type: String,
    pub cases: JsMap<Node>,
    pub span: Span,
    pub source_span: Option<crate::parse_util::ParseSourceSpan>,
    pub expression_placeholder: Option<String>,
    /// The placeholder name used to reference this ICU from its parent message (e.g. `ICU_1`).
    /// Angular stores this as an ad-hoc `name` property set by the `I18nMetaVisitor`.
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TagPlaceholder {
    pub tag: String,
    pub attrs: JsMap<String>,
    pub start_name: String,
    pub close_name: String,
    pub children: Vec<Node>,
    pub is_void: bool,
    pub span: Span,
    pub start_span: Option<Span>,
    pub end_span: Option<Span>,
    pub source_span: Option<crate::parse_util::ParseSourceSpan>,
    pub start_source_span: Option<crate::parse_util::ParseSourceSpan>,
    pub end_source_span: Option<crate::parse_util::ParseSourceSpan>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placeholder {
    pub value: String,
    pub name: String,
    pub span: Span,
    pub source_span: Option<crate::parse_util::ParseSourceSpan>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IcuPlaceholder {
    pub value: Box<Icu>,
    pub name: String,
    pub span: Span,
    pub source_span: Option<crate::parse_util::ParseSourceSpan>,
    /// A message computed from a previous processing pass (see `setI18nRefs()` in Angular).
    pub previous_message: Option<Arc<Message>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockPlaceholder {
    pub name: String,
    pub parameters: Vec<String>,
    pub start_name: String,
    pub close_name: String,
    pub children: Vec<Node>,
    pub span: Span,
    pub start_span: Option<Span>,
    pub end_span: Option<Span>,
    pub source_span: Option<crate::parse_util::ParseSourceSpan>,
    pub start_source_span: Option<crate::parse_util::ParseSourceSpan>,
    pub end_source_span: Option<crate::parse_util::ParseSourceSpan>,
}

/// i18n metadata attached to template AST nodes (`I18nMeta`): either the root `Message` of a
/// translated section, or the message `Node` corresponding to a nested template node.
#[derive(Debug, Clone, PartialEq)]
pub enum I18nMeta {
    Message(Arc<Message>),
    Node(Arc<Node>),
}

impl I18nMeta {
    /// Returns the message, if this metadata is a root `Message`.
    pub fn as_message(&self) -> Option<&Arc<Message>> {
        match self {
            I18nMeta::Message(m) => Some(m),
            I18nMeta::Node(_) => None,
        }
    }

    /// Returns the node, if this metadata is a nested message `Node`.
    pub fn as_node(&self) -> Option<&Node> {
        match self {
            I18nMeta::Message(_) => None,
            I18nMeta::Node(n) => Some(n),
        }
    }

    pub fn as_tag_placeholder(&self) -> Option<&TagPlaceholder> {
        match self.as_node()? {
            Node::TagPlaceholder(t) => Some(t),
            _ => None,
        }
    }

    pub fn as_block_placeholder(&self) -> Option<&BlockPlaceholder> {
        match self.as_node()? {
            Node::BlockPlaceholder(b) => Some(b),
            _ => None,
        }
    }

    pub fn as_container(&self) -> Option<&Container> {
        match self.as_node()? {
            Node::Container(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_icu_placeholder(&self) -> Option<&IcuPlaceholder> {
        match self.as_node()? {
            Node::IcuPlaceholder(i) => Some(i),
            _ => None,
        }
    }
}

/// Serializes message nodes to the `$localize` backtick string format (`serializeMessage`).
pub fn serialize_message(nodes: &[Node]) -> String {
    nodes.iter().map(localize_message_string).collect()
}

fn localize_message_string(node: &Node) -> String {
    match node {
        Node::Text(t) => t.value.clone(),
        Node::Container(c) => c.children.iter().map(localize_message_string).collect(),
        Node::Icu(icu) => {
            let cases: Vec<String> = icu
                .cases
                .iter()
                .map(|(k, v)| format!("{} {{{}}}", k, localize_message_string(v)))
                .collect();
            format!(
                "{{{}, {}, {}}}",
                icu.expression_placeholder.as_deref().unwrap_or("undefined"),
                icu.icu_type,
                cases.join(" ")
            )
        }
        Node::TagPlaceholder(ph) => {
            let children: String = ph.children.iter().map(localize_message_string).collect();
            format!("{{${}}}{}{{${}}}", ph.start_name, children, ph.close_name)
        }
        Node::Placeholder(ph) => format!("{{${}}}", ph.name),
        Node::IcuPlaceholder(ph) => format!("{{${}}}", ph.name),
        Node::BlockPlaceholder(ph) => {
            let children: String = ph.children.iter().map(localize_message_string).collect();
            format!("{{${}}}{}{{${}}}", ph.start_name, children, ph.close_name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_map_orders_integer_keys_first() {
        let mut m = JsMap::new();
        m.insert("other", 1);
        m.insert("20", 2);
        m.insert("=0", 3);
        m.insert("10", 4);
        m.insert("other", 5);
        let keys: Vec<&String> = m.keys().collect();
        assert_eq!(keys, vec!["10", "20", "other", "=0"]);
        assert_eq!(m.get("other"), Some(&5));
    }
}
