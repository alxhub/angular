//! Port of upstream `packages/compiler/test/i18n/digest_spec.ts`.

mod digest {
    use ng_template_parser::i18n::digest::digest;
    use ng_template_parser::i18n::{JsMap, Message};

    #[test]
    fn must_return_the_id_if_its_explicit() {
        let message = Message::new(
            vec![],
            JsMap::new(),
            JsMap::new(),
            String::new(),
            String::new(),
            "i".to_string(),
        );
        assert_eq!(message.id, "i");
        assert_eq!(digest(&message), "i");
    }
}

/// `result.slice(-size)` on a string whose characters are all in the BMP (one UTF-16 code unit
/// each), as the fixtures below are.
fn js_slice_last(s: &str, size: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    assert!(chars.iter().all(|c| c.len_utf16() == 1));
    chars[chars.len().saturating_sub(size)..].iter().collect()
}

/// Upstream's "arbitrary string size" loop, with `hash` as the hash function under test.
fn arbitrary_size_input(hash: impl Fn(&str) -> String) -> String {
    let prefix = "你好，世界";
    let prefix_len = prefix.chars().count();
    let mut result = hash(prefix);
    let mut size = prefix_len;
    while size < 5000 {
        result = format!("{prefix}{}", hash(&result));
        while result.chars().count() < size {
            result = format!("{result}{result}");
        }
        result = js_slice_last(&result, size);
        size += 101;
    }
    result
}

mod sha1 {
    use ng_template_parser::i18n::digest::sha1;

    use super::arbitrary_size_input;

    #[test]
    fn should_work_on_empty_strings() {
        assert_eq!(sha1(""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    }

    #[test]
    fn should_returns_the_sha1_of_hello_world() {
        assert_eq!(sha1("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }

    #[test]
    fn should_returns_the_sha1_of_unicode_strings() {
        assert_eq!(
            sha1("你好，世界"),
            "3becb03b015ed48050611c8d7afe4b88f70d5a20"
        );
    }

    #[test]
    fn should_support_arbitrary_string_size() {
        let result = arbitrary_size_input(sha1);
        assert_eq!(sha1(&result), "24c2dae5c1ac6f604dbe670a60290d7ce6320b45");
    }
}

mod decimal_fingerprint {
    use ng_template_parser::i18n::digest::compute_msg_id;

    use super::arbitrary_size_input;

    #[test]
    fn should_work_on_well_known_inputs_w_o_meaning() {
        let fixtures = [
            ("  Spaced  Out  ", "3976450302996657536"),
            ("Last Name", "4407559560004943843"),
            ("First Name", "6028371114637047813"),
            ("View", "2509141182388535183"),
            (
                "START_BOLDNUMEND_BOLD of START_BOLDmillionsEND_BOLD",
                "29997634073898638",
            ),
            (
                "The customer's credit card was authorized for AMOUNT and passed all risk checks.",
                "6836487644149622036",
            ),
            ("Hello world!", "3022994926184248873"),
            ("Jalape\u{00f1}o", "8054366208386598941"),
            ("The set of SET_NAME is {XXX, ...}.", "135956960462609535"),
            ("NAME took a trip to DESTINATION.", "768490705511913603"),
            ("by AUTHOR (YEAR)", "7036633296476174078"),
            ("", "4416290763660062288"),
        ];

        for (msg, id) in fixtures {
            assert_eq!(compute_msg_id(msg, ""), id, "message {msg:?}");
        }
    }

    #[test]
    fn should_work_on_well_known_inputs_with_meaning() {
        let fixtures = [
            ("7790835225175622807", "Last Name", "Gmail UI"),
            ("1809086297585054940", "First Name", "Gmail UI"),
            ("3993998469942805487", "View", "Gmail UI"),
        ];

        for (id, msg, meaning) in fixtures {
            assert_eq!(compute_msg_id(msg, meaning), id, "message {msg:?}");
        }
    }

    #[test]
    fn should_support_arbitrary_string_size() {
        let result = arbitrary_size_input(|s| compute_msg_id(s, ""));
        assert_eq!(compute_msg_id(&result, ""), "2122606631351252558");
    }
}
