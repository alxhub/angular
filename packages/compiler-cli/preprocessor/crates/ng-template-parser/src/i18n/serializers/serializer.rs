//! The serializer interface and placeholder name mapping, mirroring Angular's
//! `i18n/serializers/serializer.ts`.

use std::collections::HashMap;

use crate::i18n::ast::{Message, Node};

/// A message file format (`Serializer`).
///
/// TODO(parity): `load` (reading a translation file back into i18n nodes, for
/// `TranslationBundle`) is not ported: it needs the XML parser, and no compiler path here
/// consumes translations at compile time.
pub trait Serializer {
    /// Serializes the messages. In the input messages:
    /// - the `placeholders` and `placeholder_to_message` properties are irrelevant,
    /// - the `id` is the message id that the serializer is expected to use,
    /// - placeholder names are already mapped to public names using the provided mapper.
    fn write(&self, messages: &[Message], locale: Option<&str>) -> String;

    /// The id of a message in this format.
    fn digest(&self, message: &Message) -> String;

    /// Creates a name mapper, see [`PlaceholderMapper`]. `None` means that no name mapping is
    /// used.
    fn create_name_mapper(&self, _message: &Message) -> Option<Box<dyn PlaceholderMapper>> {
        None
    }
}

/// Converts placeholder names from internal to serialized representation and back
/// (`PlaceholderMapper`). Used by serialization formats that put constraints on the placeholder
/// names.
pub trait PlaceholderMapper {
    fn to_public_name(&self, internal_name: &str) -> Option<String>;

    fn to_internal_name(&self, public_name: &str) -> Option<String>;
}

/// A mapper that transforms internal names to public names with a function
/// (`SimplePlaceholderMapper`).
#[derive(Debug, Default)]
pub struct SimplePlaceholderMapper {
    internal_to_public: HashMap<String, String>,
    public_to_next_id: HashMap<String, Option<usize>>,
    public_to_internal: HashMap<String, String>,
}

impl SimplePlaceholderMapper {
    /// Creates a mapping from the message.
    pub fn new(message: &Message, map_name: fn(&str) -> String) -> Self {
        let mut mapper = Self::default();
        for node in &message.nodes {
            mapper.visit(node, map_name);
        }
        mapper
    }

    /// `RecurseVisitor`, recording the placeholder names in visit order.
    fn visit(&mut self, node: &Node, map_name: fn(&str) -> String) {
        match node {
            Node::Text(_) => {}
            Node::Container(container) => {
                for child in &container.children {
                    self.visit(child, map_name);
                }
            }
            Node::Icu(icu) => {
                for case in icu.cases.values() {
                    self.visit(case, map_name);
                }
            }
            Node::TagPlaceholder(ph) => {
                self.visit_placeholder_name(&ph.start_name, map_name);
                for child in &ph.children {
                    self.visit(child, map_name);
                }
                self.visit_placeholder_name(&ph.close_name, map_name);
            }
            Node::Placeholder(ph) => self.visit_placeholder_name(&ph.name, map_name),
            Node::BlockPlaceholder(ph) => {
                self.visit_placeholder_name(&ph.start_name, map_name);
                for child in &ph.children {
                    self.visit(child, map_name);
                }
                self.visit_placeholder_name(&ph.close_name, map_name);
            }
            Node::IcuPlaceholder(ph) => self.visit_placeholder_name(&ph.name, map_name),
        }
    }

    fn visit_placeholder_name(&mut self, internal_name: &str, map_name: fn(&str) -> String) {
        if internal_name.is_empty() || self.internal_to_public.contains_key(internal_name) {
            return;
        }

        let mut public_name = map_name(internal_name);

        if self.public_to_internal.contains_key(&public_name) {
            // Create a new name when it has already been used. A name created that way has no
            // counter of its own: upstream then reads `undefined` and stores `NaN` (`None`).
            let suffix = match self.public_to_next_id.get(&public_name) {
                Some(Some(next_id)) => next_id.to_string(),
                Some(None) => "NaN".to_string(),
                None => "undefined".to_string(),
            };
            let next = self
                .public_to_next_id
                .get(&public_name)
                .copied()
                .flatten()
                .map(|next_id| next_id + 1);
            self.public_to_next_id.insert(public_name.clone(), next);
            public_name = format!("{public_name}_{suffix}");
        } else {
            self.public_to_next_id.insert(public_name.clone(), Some(1));
        }

        self.internal_to_public
            .insert(internal_name.to_string(), public_name.clone());
        self.public_to_internal
            .insert(public_name, internal_name.to_string());
    }
}

impl PlaceholderMapper for SimplePlaceholderMapper {
    fn to_public_name(&self, internal_name: &str) -> Option<String> {
        self.internal_to_public.get(internal_name).cloned()
    }

    fn to_internal_name(&self, public_name: &str) -> Option<String> {
        self.public_to_internal.get(public_name).cloned()
    }
}
