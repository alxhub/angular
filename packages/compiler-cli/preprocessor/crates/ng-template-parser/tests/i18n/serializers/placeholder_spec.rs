//! Port of upstream `packages/compiler/test/i18n/serializers/placeholder_spec.ts`.

use ng_template_parser::i18n::placeholder::PlaceholderRegistry;
use ng_template_parser::i18n::JsMap;

fn attrs(entries: &[(&str, &str)]) -> JsMap<String> {
    let mut map = JsMap::new();
    for (k, v) in entries {
        map.insert(*k, v.to_string());
    }
    map
}

mod tag_placeholder {
    use super::*;

    #[test]
    fn should_generate_names_for_well_known_tags() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[]), false),
            "START_PARAGRAPH"
        );
        assert_eq!(reg.get_close_tag_placeholder_name("p"), "CLOSE_PARAGRAPH");
    }

    #[test]
    fn should_generate_names_for_custom_tags() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("my-cmp", &attrs(&[]), false),
            "START_TAG_MY-CMP"
        );
        assert_eq!(
            reg.get_close_tag_placeholder_name("my-cmp"),
            "CLOSE_TAG_MY-CMP"
        );
    }

    #[test]
    fn should_generate_the_same_name_for_the_same_tag() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[]), false),
            "START_PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[]), false),
            "START_PARAGRAPH"
        );
    }

    #[test]
    fn should_be_case_sensitive_for_tag_name() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[]), false),
            "START_PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("P", &attrs(&[]), false),
            "START_PARAGRAPH_1"
        );
        assert_eq!(reg.get_close_tag_placeholder_name("p"), "CLOSE_PARAGRAPH");
        assert_eq!(reg.get_close_tag_placeholder_name("P"), "CLOSE_PARAGRAPH_1");
    }

    #[test]
    fn should_generate_the_same_name_for_the_same_tag_with_the_same_attributes() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("foo", "a"), ("bar", "b")]), false),
            "START_PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("foo", "a"), ("bar", "b")]), false),
            "START_PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("bar", "b"), ("foo", "a")]), false),
            "START_PARAGRAPH"
        );
    }

    #[test]
    fn should_generate_different_names_for_the_same_tag_with_different_attributes() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("foo", "a"), ("bar", "b")]), false),
            "START_PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("foo", "a")]), false),
            "START_PARAGRAPH_1"
        );
    }

    #[test]
    fn should_be_case_sensitive_for_attributes() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("foo", "a"), ("bar", "b")]), false),
            "START_PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("fOo", "a"), ("bar", "b")]), false),
            "START_PARAGRAPH_1"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("fOo", "a"), ("bAr", "b")]), false),
            "START_PARAGRAPH_2"
        );
    }

    #[test]
    fn should_support_void_tags() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[]), true),
            "PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[]), true),
            "PARAGRAPH"
        );
        assert_eq!(
            reg.get_start_tag_placeholder_name("p", &attrs(&[("other", "true")]), true),
            "PARAGRAPH_1"
        );
    }
}

mod arbitrary_placeholders {
    use super::*;

    #[test]
    fn should_generate_the_same_name_given_the_same_name_and_content() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(reg.get_placeholder_name("name", "content"), "NAME");
        assert_eq!(reg.get_placeholder_name("name", "content"), "NAME");
    }

    #[test]
    fn should_generate_a_different_name_given_different_content() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(reg.get_placeholder_name("name", "content1"), "NAME");
        assert_eq!(reg.get_placeholder_name("name", "content2"), "NAME_1");
        assert_eq!(reg.get_placeholder_name("name", "content3"), "NAME_2");
    }

    #[test]
    fn should_generate_a_different_name_given_different_names() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(reg.get_placeholder_name("name1", "content"), "NAME1");
        assert_eq!(reg.get_placeholder_name("name2", "content"), "NAME2");
    }
}

mod block_placeholders {
    use super::*;

    #[test]
    fn should_generate_placeholders_for_a_plain_block() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_block_placeholder_name("if", &[]),
            "START_BLOCK_IF"
        );
        assert_eq!(reg.get_close_block_placeholder_name("if"), "CLOSE_BLOCK_IF");
    }

    #[test]
    fn should_generate_placeholders_for_a_block_with_spaces_in_its_name() {
        let mut reg = PlaceholderRegistry::new();
        assert_eq!(
            reg.get_start_block_placeholder_name("else if", &[]),
            "START_BLOCK_ELSE_IF"
        );
        assert_eq!(
            reg.get_close_block_placeholder_name("else if"),
            "CLOSE_BLOCK_ELSE_IF"
        );
    }
}
