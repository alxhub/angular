//! i18n Message ID Digest and Fingerprinting
//!
//! Replicates Angular's Jenkins-style hash32/mix and 64-bit fingerprinting
//! for generating canonical decimal message IDs, and the message serializers used to compute
//! them (`i18n/digest.ts`).

use super::ast::{Icu, Message, Node};

#[inline]
fn mix(mut a: u32, mut b: u32, mut c: u32) -> (u32, u32, u32) {
    a = a.wrapping_sub(b);
    a = a.wrapping_sub(c);
    a ^= c >> 13;
    b = b.wrapping_sub(c);
    b = b.wrapping_sub(a);
    b ^= a << 8;
    c = c.wrapping_sub(a);
    c = c.wrapping_sub(b);
    c ^= b >> 13;
    a = a.wrapping_sub(b);
    a = a.wrapping_sub(c);
    a ^= c >> 12;
    b = b.wrapping_sub(c);
    b = b.wrapping_sub(a);
    b ^= a << 16;
    c = c.wrapping_sub(a);
    c = c.wrapping_sub(b);
    c ^= b >> 5;
    a = a.wrapping_sub(b);
    a = a.wrapping_sub(c);
    a ^= c >> 3;
    b = b.wrapping_sub(c);
    b = b.wrapping_sub(a);
    b ^= a << 10;
    c = c.wrapping_sub(a);
    c = c.wrapping_sub(b);
    c ^= b >> 15;
    (a, b, c)
}

fn hash32(bytes: &[u8], mut c: u32) -> u32 {
    let length = bytes.len() as u32;
    let mut a: u32 = 0x9e3779b9;
    let mut b: u32 = 0x9e3779b9;
    let mut index = 0;
    let end = if bytes.len() >= 12 {
        bytes.len() - 12
    } else {
        0
    };

    if bytes.len() >= 12 {
        while index <= end {
            let u32_a = u32::from_le_bytes(bytes[index..index + 4].try_into().unwrap());
            let u32_b = u32::from_le_bytes(bytes[index + 4..index + 8].try_into().unwrap());
            let u32_c = u32::from_le_bytes(bytes[index + 8..index + 12].try_into().unwrap());
            a = a.wrapping_add(u32_a);
            b = b.wrapping_add(u32_b);
            c = c.wrapping_add(u32_c);
            let res = mix(a, b, c);
            a = res.0;
            b = res.1;
            c = res.2;
            index += 12;
        }
    }

    let remainder = bytes.len() - index;
    c = c.wrapping_add(length);

    if remainder >= 4 {
        let u32_a = u32::from_le_bytes(bytes[index..index + 4].try_into().unwrap());
        a = a.wrapping_add(u32_a);
        index += 4;
        if remainder >= 8 {
            let u32_b = u32::from_le_bytes(bytes[index..index + 4].try_into().unwrap());
            b = b.wrapping_add(u32_b);
            index += 4;
            if remainder >= 9 {
                c = c.wrapping_add((bytes[index] as u32) << 8);
                index += 1;
            }
            if remainder >= 10 {
                c = c.wrapping_add((bytes[index] as u32) << 16);
                index += 1;
            }
            if remainder == 11 {
                c = c.wrapping_add((bytes[index] as u32) << 24);
            }
        } else {
            if remainder >= 5 {
                b = b.wrapping_add(bytes[index] as u32);
                index += 1;
            }
            if remainder >= 6 {
                b = b.wrapping_add((bytes[index] as u32) << 8);
                index += 1;
            }
            if remainder == 7 {
                b = b.wrapping_add((bytes[index] as u32) << 16);
            }
        }
    } else {
        if remainder >= 1 {
            a = a.wrapping_add(bytes[index] as u32);
            index += 1;
        }
        if remainder >= 2 {
            a = a.wrapping_add((bytes[index] as u32) << 8);
            index += 1;
        }
        if remainder == 3 {
            a = a.wrapping_add((bytes[index] as u32) << 16);
        }
    }

    mix(a, b, c).2
}

pub fn fingerprint(str_val: &str) -> u64 {
    let bytes = str_val.as_bytes();
    let mut hi = hash32(bytes, 0);
    let mut lo = hash32(bytes, 102072);
    if hi == 0 && (lo == 0 || lo == 1) {
        hi ^= 0x130f9bef;
        lo ^= 0x949fb528;
    }
    ((hi as u64) << 32) | (lo as u64)
}

pub fn compute_msg_id(msg: &str, meaning: &str) -> String {
    let mut msg_fingerprint = fingerprint(msg);
    if !meaning.is_empty() {
        msg_fingerprint = (msg_fingerprint << 1) | ((msg_fingerprint >> 63) & 1);
        msg_fingerprint = msg_fingerprint.wrapping_add(fingerprint(meaning));
    }
    (msg_fingerprint & 0x7fff_ffff_ffff_ffff).to_string()
}

/// Computes the legacy 40-character hex SHA-1 digest used by Angular's `digest(message)`:
/// `sha1(serializeNodes(message.nodes).join('') + '[' + message.meaning + ']')`.
pub fn compute_legacy_digest(msg: &str, meaning: &str) -> String {
    sha1(&format!("{}[{}]", msg, meaning))
}

pub fn sha1(input: &str) -> String {
    let bytes = input.as_bytes();
    let bit_len = (bytes.len() as u64) * 8;

    let mut padded = Vec::with_capacity((bytes.len() + 9).div_ceil(64) * 64);
    padded.extend_from_slice(bytes);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xefcdab89;
    let mut h2: u32 = 0x98badcfe;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xc3d2e1f0;

    for chunk in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for (i, word) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let mut a = h0;
        let mut b = h1;
        let mut c = h2;
        let mut d = h3;
        let mut e = h4;

        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5a827999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdcu32),
                _ => (b ^ c ^ d, 0xca62c1d6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    format!("{:08x}{:08x}{:08x}{:08x}{:08x}", h0, h1, h2, h3, h4)
}

/// Returns the message id, or computes it using the XLIFF1 digest (`digest`).
pub fn digest(message: &Message) -> String {
    if !message.id.is_empty() {
        return message.id.clone();
    }
    compute_digest(message)
}

/// Computes the message id using the XLIFF1 digest (`computeDigest`).
pub fn compute_digest(message: &Message) -> String {
    let serialized: String = serialize_nodes(&message.nodes).concat();
    compute_legacy_digest(&serialized, &message.meaning)
}

/// Returns the message id, or computes it using the XLIFF2/XMB/$localize digest
/// (`decimalDigest`).
pub fn decimal_digest(message: &Message) -> String {
    if !message.id.is_empty() {
        return message.id.clone();
    }
    compute_decimal_digest(message)
}

/// Computes the message id using the XLIFF2/XMB/$localize digest (`computeDecimalDigest`). ICU
/// expressions are ignored so that ids stay stable when only the expression changes.
pub fn compute_decimal_digest(message: &Message) -> String {
    let parts: String = message
        .nodes
        .iter()
        .map(|n| serialize_node(n, true))
        .collect();
    compute_msg_id(&parts, &message.meaning)
}

/// Serializes i18n nodes to an xml-like format used to compute legacy ids (`serializeNodes`).
pub fn serialize_nodes(nodes: &[Node]) -> Vec<String> {
    nodes.iter().map(|n| serialize_node(n, false)).collect()
}

/// `_SerializerVisitor` (and `_SerializerIgnoreIcuExpVisitor` when `ignore_icu_expressions`).
fn serialize_node(node: &Node, ignore_icu_expressions: bool) -> String {
    let join = |children: &[Node], sep: &str| -> String {
        children
            .iter()
            .map(|c| serialize_node(c, ignore_icu_expressions))
            .collect::<Vec<_>>()
            .join(sep)
    };
    match node {
        Node::Text(t) => t.value.clone(),
        Node::Container(c) => format!("[{}]", join(&c.children, ", ")),
        Node::Icu(icu) => serialize_icu(icu, ignore_icu_expressions),
        Node::TagPlaceholder(ph) => {
            if ph.is_void {
                format!("<ph tag name=\"{}\"/>", ph.start_name)
            } else {
                format!(
                    "<ph tag name=\"{}\">{}</ph name=\"{}\">",
                    ph.start_name,
                    join(&ph.children, ", "),
                    ph.close_name
                )
            }
        }
        Node::Placeholder(ph) => {
            if ph.value.is_empty() {
                format!("<ph name=\"{}\"/>", ph.name)
            } else {
                format!("<ph name=\"{}\">{}</ph>", ph.name, ph.value)
            }
        }
        Node::IcuPlaceholder(ph) => format!(
            "<ph icu name=\"{}\">{}</ph>",
            ph.name,
            serialize_icu(&ph.value, ignore_icu_expressions)
        ),
        Node::BlockPlaceholder(ph) => format!(
            "<ph block name=\"{}\">{}</ph name=\"{}\">",
            ph.start_name,
            join(&ph.children, ", "),
            ph.close_name
        ),
    }
}

fn serialize_icu(icu: &Icu, ignore_icu_expressions: bool) -> String {
    let cases: Vec<String> = icu
        .cases
        .iter()
        .map(|(k, v)| format!("{} {{{}}}", k, serialize_node(v, ignore_icu_expressions)))
        .collect();
    if ignore_icu_expressions {
        format!("{{{}, {}}}", icu.icu_type, cases.join(", "))
    } else {
        format!(
            "{{{}, {}, {}}}",
            icu.expression,
            icu.icu_type,
            cases.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_msg_id() {
        assert_eq!(compute_msg_id("label", ""), "8915674564851115041");
        assert_eq!(compute_msg_id("introduction", "m"), "8809028065680254561");
        let xml = "\n    <ph tag name=\"TAG_IMG\"/>\n    <ph tag name=\"START_TAG_OTHER-COMPONENT\"></ph name=\"CLOSE_TAG_OTHER-COMPONENT\">\n    <ph tag name=\"START_TAG_NG-TEMPLATE\"></ph name=\"CLOSE_TAG_NG-TEMPLATE\">\n    <ph tag name=\"START_TAG_NG-CONTAINER\"></ph name=\"CLOSE_TAG_NG-CONTAINER\">\n    <ph tag name=\"START_TAG_NG-CONTENT\"></ph name=\"CLOSE_TAG_NG-CONTENT\">\n  ";
        assert_eq!(compute_msg_id(xml, ""), "9160312708998185306");
        assert_eq!(
            compute_msg_id("[Hello , <ph name=\"INTERPOLATION\">value</ph>]", ""),
            "4986895904639400025"
        );
        assert_eq!(
            compute_msg_id("[Hello, , <ph name=\"INTERPOLATION\">name</ph>, !]", ""),
            "3837190144703024674"
        );
        assert_eq!(
            compute_msg_id(
                "Hello, <ph tag name=\"START_BOLD_TEXT\">World</ph name=\"CLOSE_BOLD_TEXT\">!",
                ""
            ),
            "4904146394253881807"
        );
        assert_eq!(compute_msg_id("[Interpolation: , <ph name=\"INTERPOLATION\"> one </ph>, \u{a0}Interpolation: , <ph name=\"INTERPOLATION_1\"> two </ph>]", ""), "62163643690480935");
        assert_eq!(compute_msg_id("\n  pre-p\n  <ph tag name=\"START_PARAGRAPH\">\n    in-p\n  </ph name=\"CLOSE_PARAGRAPH\">\n  post-p\n", ""), "746691779703689280");
        assert_eq!(
            compute_msg_id(
                "\n      [\n      The result is , <ph name=\"INTERPOLATION\">result</ph>, \n    ]",
                ""
            ),
            "5917233897031232074"
        );
        assert_eq!(compute_msg_id("\n      \n      <ph tag name=\"START_TAG_NG-TEMPLATE\">[The result is , <ph name=\"INTERPOLATION\">result</ph>]</ph name=\"CLOSE_TAG_NG-TEMPLATE\">\n    ", ""), "2787201391422886295");
        assert_eq!(compute_msg_id("\n      [\n      The result is , <ph name=\"INTERPOLATION\">result</ph>, \n      ]<ph tag name=\"START_TAG_NG-TEMPLATE\">[To repeat, the result is , <ph name=\"INTERPOLATION\">result</ph>]</ph name=\"CLOSE_TAG_NG-TEMPLATE\">\n    ", ""), "4767697818648227077");
        assert_eq!(
            compute_msg_id(
                "[  pre-title , <ph name=\"INTERPOLATION\">titleValue</ph>,   post-title]",
                ""
            ),
            "5931834392893391168"
        );
        assert_eq!(
            compute_msg_id(
                "[  pre-body , <ph name=\"INTERPOLATION\">bodyValue</ph>,   post-body]",
                ""
            ),
            "348594345054242680"
        );
    }
}
