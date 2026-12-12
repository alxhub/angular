//! Placeholder name registry, mirroring Angular's `i18n/serializers/placeholder.ts`.

use std::collections::HashMap;

use super::ast::JsMap;

fn tag_to_placeholder_name(upper_tag: &str) -> Option<&'static str> {
    Some(match upper_tag {
        "A" => "LINK",
        "B" => "BOLD_TEXT",
        "BR" => "LINE_BREAK",
        "EM" => "EMPHASISED_TEXT",
        "H1" => "HEADING_LEVEL1",
        "H2" => "HEADING_LEVEL2",
        "H3" => "HEADING_LEVEL3",
        "H4" => "HEADING_LEVEL4",
        "H5" => "HEADING_LEVEL5",
        "H6" => "HEADING_LEVEL6",
        "HR" => "HORIZONTAL_RULE",
        "I" => "ITALIC_TEXT",
        "LI" => "LIST_ITEM",
        "LINK" => "MEDIA_LINK",
        "OL" => "ORDERED_LIST",
        "P" => "PARAGRAPH",
        "Q" => "QUOTATION",
        "S" => "STRIKETHROUGH_TEXT",
        "SMALL" => "SMALL_TEXT",
        "SUB" => "SUBSTRIPT",
        "SUP" => "SUPERSCRIPT",
        "TBODY" => "TABLE_BODY",
        "TD" => "TABLE_CELL",
        "TFOOT" => "TABLE_FOOTER",
        "TH" => "TABLE_HEADER_CELL",
        "THEAD" => "TABLE_HEADER",
        "TR" => "TABLE_ROW",
        "TT" => "MONOSPACED_TEXT",
        "U" => "UNDERLINED_TEXT",
        "UL" => "UNORDERED_LIST",
        _ => return None,
    })
}

/// Creates unique names for placeholders with different content, returning the same name when
/// the content is identical.
#[derive(Debug, Default, Clone)]
pub struct PlaceholderRegistry {
    /// Counts the occurrences of each base name to generate unique names.
    place_holder_name_counts: HashMap<String, usize>,
    /// Maps signatures to placeholder names.
    signature_to_name: HashMap<String, String>,
}

impl PlaceholderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_start_tag_placeholder_name(
        &mut self,
        tag: &str,
        attrs: &JsMap<String>,
        is_void: bool,
    ) -> String {
        let signature = hash_tag(tag, attrs, is_void);
        if let Some(name) = self.signature_to_name.get(&signature) {
            return name.clone();
        }
        let upper_tag = tag.to_uppercase();
        let base_name = tag_base_name(&upper_tag);
        let name = if is_void {
            self.generate_unique_name(&base_name)
        } else {
            self.generate_unique_name(&format!("START_{}", base_name))
        };
        self.signature_to_name.insert(signature, name.clone());
        name
    }

    pub fn get_close_tag_placeholder_name(&mut self, tag: &str) -> String {
        let signature = hash_tag(&format!("/{}", tag), &JsMap::new(), false);
        if let Some(name) = self.signature_to_name.get(&signature) {
            return name.clone();
        }
        let upper_tag = tag.to_uppercase();
        let base_name = tag_base_name(&upper_tag);
        let name = self.generate_unique_name(&format!("CLOSE_{}", base_name));
        self.signature_to_name.insert(signature, name.clone());
        name
    }

    pub fn get_placeholder_name(&mut self, name: &str, content: &str) -> String {
        let upper_name = name.to_uppercase();
        let signature = format!("PH: {}={}", upper_name, content);
        if let Some(existing) = self.signature_to_name.get(&signature) {
            return existing.clone();
        }
        let unique_name = self.generate_unique_name(&upper_name);
        self.signature_to_name
            .insert(signature, unique_name.clone());
        unique_name
    }

    pub fn get_unique_placeholder(&mut self, name: &str) -> String {
        self.generate_unique_name(&name.to_uppercase())
    }

    pub fn get_start_block_placeholder_name(
        &mut self,
        name: &str,
        parameters: &[String],
    ) -> String {
        let signature = hash_block(name, parameters);
        if let Some(existing) = self.signature_to_name.get(&signature) {
            return existing.clone();
        }
        let placeholder =
            self.generate_unique_name(&format!("START_BLOCK_{}", to_snake_case(name)));
        self.signature_to_name
            .insert(signature, placeholder.clone());
        placeholder
    }

    pub fn get_close_block_placeholder_name(&mut self, name: &str) -> String {
        let signature = hash_block(&format!("close_{}", name), &[]);
        if let Some(existing) = self.signature_to_name.get(&signature) {
            return existing.clone();
        }
        let placeholder =
            self.generate_unique_name(&format!("CLOSE_BLOCK_{}", to_snake_case(name)));
        self.signature_to_name
            .insert(signature, placeholder.clone());
        placeholder
    }

    fn generate_unique_name(&mut self, base: &str) -> String {
        let Some(count) = self.place_holder_name_counts.get_mut(base) else {
            self.place_holder_name_counts.insert(base.to_string(), 1);
            return base.to_string();
        };
        let id = *count;
        *count += 1;
        format!("{}_{}", base, id)
    }
}

fn tag_base_name(upper_tag: &str) -> String {
    tag_to_placeholder_name(upper_tag)
        .map(str::to_string)
        .unwrap_or_else(|| format!("TAG_{}", upper_tag))
}

/// Generates a hash for a tag; does not take attribute order into account.
fn hash_tag(tag: &str, attrs: &JsMap<String>, is_void: bool) -> String {
    let mut names: Vec<&String> = attrs.keys().collect();
    names.sort();
    let str_attrs: String = names
        .into_iter()
        .map(|name| format!(" {}={}", name, attrs.get(name).map_or("", String::as_str)))
        .collect();
    let end = if is_void {
        "/>".to_string()
    } else {
        format!("></{}>", tag)
    };
    format!("<{}{}{}", tag, str_attrs, end)
}

fn hash_block(name: &str, parameters: &[String]) -> String {
    let params = if parameters.is_empty() {
        String::new()
    } else {
        let mut sorted = parameters.to_vec();
        sorted.sort();
        format!(" ({})", sorted.join("; "))
    };
    format!("@{}{} {{}}", name, params)
}

fn to_snake_case(name: &str) -> String {
    name.to_uppercase()
        .chars()
        .map(|c| {
            if c.is_ascii_uppercase() || c.is_ascii_digit() {
                c
            } else {
                '_'
            }
        })
        .collect()
}
