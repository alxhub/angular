//! Port of upstream `packages/compiler/test/i18n/whitespace_sensitivity_spec.ts`.

use ng_template_parser::i18n::ast::Node;
use ng_template_parser::i18n::serializers::{Serializer, Xmb};
use ng_template_parser::i18n::MessageBundle;

/// `AssertableMessage`.
#[derive(Debug, PartialEq)]
pub(crate) struct AssertableMessage {
    pub(crate) id: String,
    text: String,
}

/// `debugSerializer`: serializes a message for easy assertion that the meaningful text did not
/// change. For example: This does not include expression source, because that is allowed to
/// change without affecting message IDs or extracted placeholders.
fn debug_serialize(node: &Node) -> String {
    let join = |children: &[Node]| {
        children
            .iter()
            .map(debug_serialize)
            .collect::<Vec<_>>()
            .join(", ")
    };
    match node {
        Node::Text(text) => text.value.clone(),
        Node::Container(container) => format!("[{}]", join(&container.children)),
        Node::Icu(icu) => {
            let str_cases: Vec<String> = icu
                .cases
                .iter()
                .map(|(k, case)| format!("{k} {{{}}}", debug_serialize(case)))
                .collect();
            format!(
                "{{{}, {}, {}}}",
                icu.expression,
                icu.icu_type,
                str_cases.join(", ")
            )
        }
        Node::TagPlaceholder(ph) => {
            if ph.is_void {
                format!(r#"<ph tag name="{}"/>"#, ph.start_name)
            } else {
                format!(
                    r#"<ph tag name="{}">{}</ph name="{}">"#,
                    ph.start_name,
                    join(&ph.children),
                    ph.close_name
                )
            }
        }
        Node::Placeholder(ph) => format!(r#"<ph name="{}"/>"#, ph.name),
        Node::IcuPlaceholder(ph) => format!(r#"<ph icu name="{}"/>"#, ph.name),
        Node::BlockPlaceholder(ph) => format!(
            r#"<ph block name="{}">{}</ph name="{}">"#,
            ph.start_name,
            join(&ph.children),
            ph.close_name
        ),
    }
}

/// `extractMessages`.
pub(crate) fn extract_messages(source: &str, preserve_whitespace: bool) -> Vec<AssertableMessage> {
    let mut bundle = MessageBundle::new(
        vec![], /* implicitTags */
        vec![], /* implicitAttrs */
        None,   /* locale */
        preserve_whitespace,
    );
    let errors = bundle.update_from_template(source, "url");
    assert!(errors.is_empty(), "Failed to parse template:\n{errors:?}");

    let xmb_serializer = Xmb;
    bundle
        .get_messages()
        .iter()
        .map(|message| AssertableMessage {
            id: xmb_serializer.digest(message),
            text: message.nodes.iter().map(debug_serialize).collect(),
        })
        .collect()
}

fn ids(messages: &[AssertableMessage]) -> Vec<&str> {
    messages.iter().map(|m| m.id.as_str()).collect()
}

pub(crate) const ONE_LINE: &str = r#"
<div i18n>Hello, World!</div>
<div i18n>Hello {{ abc }}</div>
<div i18n>Start {{ abc }} End</div>
<div i18n>{{ first }} middle {{ end }}</div>
<div i18n><a href="/foo">First Second</a></div>
<div i18n>Before <a href="/foo">First Second</a> After</div>
<div i18n><input type="text" /></div>
<div i18n>Before <input type="text" /> After</div>
<div i18n>{apples, plural, =1 {One apple.} =other {Many apples.}}</div>
<div i18n>{apples, plural, =other {{bananas, plural, =other{Many apples and bananas.}}}}</div>

i18nPreserveWhitespaceForLegacyExtraction does not support changing ICU case text.
Test case is disabled by omitting the i18n attribute.
<div>{apples, plural, =1 {One apple.} =other {Many apples.}}</div>
        "#;

pub(crate) const MULTI_LINE: &str = r#"
<div i18n>
  Hello, World!
</div>
<div i18n>
  Hello {{ abc }}
</div>
<div i18n>
  Start {{ abc }} End
</div>
<div i18n>
  {{ first }} middle {{ end }}
</div>
<div i18n>
  <a href="/foo">
    First
    Second
  </a>
</div>
<div i18n>
  Before
  <a href="/foo">
    First
    Second
  </a>
  After
</div>
<div i18n>
  <input type="text" />
</div>
<div i18n>
  Before
  <input type="text" />
  After
</div>
<div i18n>{
  apples, plural,
  =1 {One apple.}
  =other {Many apples.}
}</div>
<div i18n>{
  apples, plural,
  =other {{bananas, plural,
    =other{Many apples and bananas.}
  }}
}</div>

i18nPreserveWhitespaceForLegacyExtraction does not support changing ICU case text.
Test case is disabled by omitting the i18n attribute.
<div>{
  apples, plural,
  =1 {
    One
    apple.
  }
  =other {
    Many
    apples.
  }
}</div>
        "#;

pub(crate) const NOT_INDENTED: &str = r#"
<div i18n>
  Hello, World!
</div>
<div i18n>
  Hello {{ abc }}
</div>
<div i18n>
  Start {{ abc }} End
</div>
<div i18n>
  {{ first }} middle {{ end }}
</div>
<div i18n>
  <a href="/foo">
    Foo
  </a>
</div>
<div i18n>
  Before
  <a href="/foo">Link</a>
  After
</div>
<div i18n>
  <input type="text" />
</div>
<div i18n>
  Before <input type="text" /> After
</div>
<div i18n>{
  apples, plural,
  =1 {One apple.}
  =other {Many apples.}
}</div>
<div i18n>{
  apples, plural,
  =other {{bananas, plural,
    =other{Many apples and bananas.}
  }}
}</div>

i18nPreserveWhitespaceForLegacyExtraction does not support indenting ICU case text.
Test case is disabled by omitting the i18n attribute.
<div>{
  apples, plural,
  =1 {
    One
    apple.
  }
  =other {
    Many
    apples.
  }
}</div>
        "#;

pub(crate) const INDENTED: &str = r#"
<div id="container">
  <div i18n>
    Hello, World!
  </div>
  <div i18n>
    Hello {{ abc }}
  </div>
  <div i18n>
    Start {{ abc }} End
  </div>
  <div i18n>
    {{ first }} middle {{ end }}
  </div>
  <div i18n>
    <a href="/foo">
      Foo
    </a>
  </div>
  <div i18n>
    Before
    <a href="/foo">Link</a>
    After
  </div>
  <div i18n>
    <input type="text" />
  </div>
  <div i18n>
    Before <input type="text" /> After
  </div>
  <div i18n>{
    apples, plural,
    =1 {One apple.}
    =other {Many apples.}
  }</div>
  <div i18n>{
    apples, plural,
    =other {{bananas, plural,
      =other{Many apples and bananas.}
    }}
  }</div>

  i18nPreserveWhitespaceForLegacyExtraction does not support indenting ICU case text.
  Test case is disabled by omitting the i18n attribute.
  <div>{
    apples, plural,
    =1 {
      One
      apple.
    }
    =other {
      Many
      apples.
    }
  }</div>
</div>
        "#;

pub(crate) const WRAPPED_INITIAL: &str = r#"
<div i18n>
  This is a long message which maybe
  exceeds line length.
</div>
<div i18n>
  Hello {{ veryLongExpressionWhichMaybeExceedsLineLength | async }}
</div>
<div i18n>
  This is a long {{ abc }} which maybe
  exceeds line length.
</div>
<div i18n>
  {{ first }} long message {{ end }}
</div>
<div i18n>
  <a href="/foo" veryLongAttributeWhichMaybeExceedsLineLength>
    This is a long message which maybe
    exceeds line length.
  </a>
</div>
<div i18n>
  This is a
  long <a href="/foo" veryLongAttributeWhichMaybeExceedsLineLength>message</a> which
  maybe exceeds line length.
</div>
<div i18n>
  <input type="text" veryLongAttributeWhichMaybeExceedsLineLength />
</div>
<div i18n>
  Before <input type="text" veryLongAttributeWhichMaybeExceedsLineLength /> After
</div>

i18nPreserveWhitespaceForLegacyExtraction does not support line wrapping ICU case text.
Test case is disabled by omitting the i18n attribute.
<div>{
  apples, plural, =other {Very long text which maybe exceeds line length.}
}</div>
        "#;

pub(crate) const WRAPPED_ADJUSTED: &str = r#"
<div i18n>
  This is a long message which
  maybe exceeds line length.
</div>
<div i18n>
  Hello {{
    veryLongExpressionWhichMaybeExceedsLineLength
    | async
  }}
</div>
<div i18n>
  This is a long {{ abc }} which
  maybe exceeds line length.
</div>
<div i18n>
  {{ first }}
  long message
  {{ end }}
</div>
<div i18n>
  <a
      href="/foo"
      veryLongAttributeWhichMaybeExceedsLineLength>
    This is a long message which
    maybe exceeds line length.
  </a>
</div>
<div i18n>
  This is a long
  <a
      href="/foo"
      veryLongAttributeWhichMaybeExceedsLineLength>
    message
  </a>
  which maybe exceeds line length.
</div>
<div i18n>
  <input
    type="text"
    veryLongAttributeWhichMaybeExceedsLineLength
  />
</div>
<div i18n>
  Before
  <input
    type="text"
    veryLongAttributeWhichMaybeExceedsLineLength
  />
  After
</div>

i18nPreserveWhitespaceForLegacyExtraction does not support line wrapping ICU case text.
Test case is disabled by omitting the i18n attribute.
<div>{
  apples, plural, =other {
    Very long text which
    maybe exceeds line length.
  }
}</div>
        "#;

pub(crate) const UNTRIMMED: &str = r#"
<div i18n> Hello, World! </div>
<div i18n> Hello {{ abc }} </div>
<div i18n> Start {{ abc }} End </div>
<div i18n> {{ first }} middle {{ end }} </div>
<div i18n> <a href="/foo">Foo</a> </div>
<div i18n><a href="/foo"> Foo </a></div>
<div i18n> Before <a href="/foo">Link</a> After </div>
<div i18n> <input type="text" /> </div>
<div i18n> Before <input type="text" /> After </div>

i18nPreserveWhitespaceForLegacyExtraction does not support trimming ICU case text.
Test case is disabled by omitting the i18n attribute.
<div>Hello {
  apples, plural,
  =1 { One apple. }
  =other { Many apples. }
}</div>
        "#;

pub(crate) const TRIMMED: &str = r#"
<div i18n>Hello, World!</div>
<div i18n>Hello {{ abc }}</div>
<div i18n>Start {{ abc }} End</div>
<div i18n>{{ first }} middle {{ end }}</div>
<div i18n><a href="/foo">Foo</a></div>
<div i18n><a href="/foo">Foo</a></div>
<div i18n>Before <a href="/foo">Link</a> After</div>
<div i18n><input type="text" /></div>
<div i18n>Before <input type="text" /> After</div>

i18nPreserveWhitespaceForLegacyExtraction does not support trimming ICU case text.
Test case is disabled by omitting the i18n attribute.
<div>Hello {
  apples, plural,
  =1 {One apple.}
  =other {Many apples.}
}</div>
        "#;

mod i18n_preserve_whitespace_for_legacy_extraction {
    mod ignores_whitespace_changes_when_disabled {
        use super::super::*;

        #[test]
        fn from_converting_one_line_messages_to_block_messages() {
            let initial = extract_messages(ONE_LINE.trim(), false /* preserveWhitespace */);
            let multi_line =
                extract_messages(MULTI_LINE.trim(), false /* preserveWhitespace */);

            assert_eq!(multi_line.len(), 10);
            assert_eq!(ids(&multi_line), ids(&initial));
        }

        #[test]
        fn from_indenting_a_message() {
            let initial =
                extract_messages(NOT_INDENTED.trim(), false /* preserveWhitespace */);
            let indented = extract_messages(INDENTED.trim(), false /* preserveWhitespace */);

            assert_eq!(indented.len(), 10);
            assert_eq!(ids(&indented), ids(&initial));
        }

        #[test]
        fn from_adjusting_line_wrapping() {
            let initial =
                extract_messages(WRAPPED_INITIAL.trim(), false /* preserveWhitespace */);
            let adjusted =
                extract_messages(WRAPPED_ADJUSTED.trim(), false /* preserveWhitespace */);

            assert_eq!(adjusted.len(), 8);
            assert_eq!(ids(&adjusted), ids(&initial));
        }

        #[test]
        fn from_trimming_significant_whitespace() {
            let initial = extract_messages(UNTRIMMED.trim(), false /* preserveWhitespace */);
            let trimmed = extract_messages(TRIMMED.trim(), false /* preserveWhitespace */);

            assert_eq!(trimmed.len(), 9);
            assert_eq!(trimmed, initial);
        }
    }
}
