//! A minimal XML document model and printer, mirroring Angular's
//! `i18n/serializers/xml_helper.ts`.

/// An XML node (`xml.Node`). Attribute values and text are stored escaped, as upstream's
/// constructors escape them.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Declaration(Declaration),
    Doctype(Doctype),
    Tag(Tag),
    Text(Text),
}

/// `<?xml … ?>` (`xml.Declaration`).
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    pub attrs: Vec<(String, String)>,
}

impl Declaration {
    pub fn new(unescaped_attrs: &[(&str, &str)]) -> Self {
        Self {
            attrs: escape_attrs(unescaped_attrs),
        }
    }
}

/// `<!DOCTYPE root [dtd]>` (`xml.Doctype`).
#[derive(Debug, Clone, PartialEq)]
pub struct Doctype {
    pub root_tag: String,
    pub dtd: String,
}

/// An element (`xml.Tag`).
#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub name: String,
    /// In insertion order (`Object.keys`); attribute names are never integer-like.
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Tag {
    pub fn new(
        name: impl Into<String>,
        unescaped_attrs: &[(&str, &str)],
        children: Vec<Node>,
    ) -> Self {
        Self {
            name: name.into(),
            attrs: escape_attrs(unescaped_attrs),
            children,
        }
    }

    /// The (escaped) value of an attribute (`tag.attrs[name]`).
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Text (`xml.Text`).
#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    pub value: String,
}

impl Text {
    pub fn new(unescaped_value: &str) -> Self {
        Self {
            value: escape_xml(unescaped_value),
        }
    }
}

impl Node {
    pub fn tag(
        name: impl Into<String>,
        unescaped_attrs: &[(&str, &str)],
        children: Vec<Node>,
    ) -> Self {
        Node::Tag(Tag::new(name, unescaped_attrs, children))
    }

    pub fn text(unescaped_value: &str) -> Self {
        Node::Text(Text::new(unescaped_value))
    }

    /// A line break followed by `ws` spaces (`xml.CR`).
    pub fn cr(ws: usize) -> Self {
        Node::Text(Text {
            value: format!("\n{}", " ".repeat(ws)),
        })
    }
}

fn escape_attrs(unescaped_attrs: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut attrs: Vec<(String, String)> = Vec::with_capacity(unescaped_attrs.len());
    for (key, value) in unescaped_attrs {
        let value = escape_xml(value);
        // Re-assigning a key keeps its position, as for an object.
        match attrs.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value,
            None => attrs.push((key.to_string(), value)),
        }
    }
    attrs
}

/// Serializes the nodes (`serialize`).
pub fn serialize(nodes: &[Node]) -> String {
    let mut out = String::new();
    for node in nodes {
        write_node(node, &mut out);
    }
    out
}

fn write_node(node: &Node, out: &mut String) {
    match node {
        Node::Tag(tag) => {
            out.push('<');
            out.push_str(&tag.name);
            write_attributes(&tag.attrs, out);
            if tag.children.is_empty() {
                out.push_str("/>");
                return;
            }
            out.push('>');
            for child in &tag.children {
                write_node(child, out);
            }
            out.push_str("</");
            out.push_str(&tag.name);
            out.push('>');
        }
        Node::Text(text) => out.push_str(&text.value),
        Node::Declaration(decl) => {
            out.push_str("<?xml");
            write_attributes(&decl.attrs, out);
            out.push_str(" ?>");
        }
        Node::Doctype(doctype) => {
            out.push_str("<!DOCTYPE ");
            out.push_str(&doctype.root_tag);
            out.push_str(" [\n");
            out.push_str(&doctype.dtd);
            out.push_str("\n]>");
        }
    }
}

fn write_attributes(attrs: &[(String, String)], out: &mut String) {
    for (name, value) in attrs {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        out.push_str(value);
        out.push('"');
    }
}

/// Escapes `&`, `"`, `'`, `<` and `>` with entities (`escapeXml`).
pub fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
    out
}
