//! Port of upstream `test/util_spec.ts`, for the helpers `util.rs` ports.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/test/util_spec.ts
//!
//! Not ported, as their subjects are not ported (see `util.rs`): `utf8encode` (Rust strings are
//! UTF-8; the cases are lone UTF-16 surrogates, which a Rust string cannot hold), `stringify()`
//! (prototype-less JavaScript objects), `getJitStandaloneDefaultForVersion` and
//! `getJitChangeDetectionDefaultForVersion` (JIT only).

use ng_template_parser::util::{escape_reg_exp, split_at_colon};
use regex::Regex;

mod split_at_colon {
    use super::*;

    #[test]
    fn should_split_when_a_single_colon_is_present() {
        assert_eq!(split_at_colon("a:b", [None, None]), [Some("a"), Some("b")]);
    }

    #[test]
    fn should_trim_parts() {
        assert_eq!(
            split_at_colon(" a : b ", [None, None]),
            [Some("a"), Some("b")]
        );
    }

    #[test]
    fn should_support_multiple_colons() {
        assert_eq!(
            split_at_colon("a:b:c", [None, None]),
            [Some("a"), Some("b:c")]
        );
    }

    #[test]
    fn should_use_the_default_value_when_no_colon_is_present() {
        assert_eq!(
            split_at_colon("ab", [Some("c"), Some("d")]),
            [Some("c"), Some("d")]
        );
    }
}

mod reg_exp {
    use super::*;

    fn find(pattern: &str, haystack: &str) -> bool {
        Regex::new(&escape_reg_exp(pattern))
            .expect("escaped pattern")
            .is_match(haystack)
    }

    #[test]
    fn should_escape_regexp() {
        assert!(find("b", "abc"));
        assert!(!find("b", "adc"));
        assert!(find("a.b", "a.b"));
        assert!(!find("a.b", "axb"));
    }
}
