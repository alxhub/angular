//! `describe('experimental DOM checking via lib.dom.d.ts')` of `type_check_block_spec.ts`.

use ng_typecheck::api::TypeCheckingConfig;

use crate::testing::*;

#[test]
fn should_translate_unclaimed_bindings_to_their_property_equivalent() {
    let template = r#"<label [for]="'test'"></label>"#;
    let r = tcb_with_config(template, &[], |c| {
        *c = TypeCheckingConfig {
            check_type_of_dom_bindings: true,
            ..all_enabled_config()
        }
    });
    assert_contains(&r, r#"_t1["htmlFor"] = ("test");"#);
}
