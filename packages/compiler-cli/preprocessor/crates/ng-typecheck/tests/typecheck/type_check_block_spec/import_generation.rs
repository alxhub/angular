//! `describe('import generation')` of `type_check_block_spec.ts`.

use crate::testing::*;

const TEMPLATE: &str = r#"<div dir [test]="null"></div>"#;

fn directive() -> TestDeclaration {
    TestDirective {
        name: "Dir",
        selector: Some("[dir]"),
        inputs: vec![("test", signal_input("test", true))],
        ..Default::default()
    }
    .into()
}

#[test]
fn should_prefer_namespace_imports_in_type_check_files_for_new_imports() {
    let result = tcb(TEMPLATE, &[directive()]);

    assert_contains(&result, "import * as i1 from '@angular/core';");
    assert_contains(&result, "[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE]");
}

#[test]
#[ignore = "expects compiler-cli's inlining into the user's /test.ts, extending its @angular/core \
            import; ngp never edits the user's file: it copies it into the type-checking file and \
            adds namespace imports there (`import * as i0 from '@angular/core'`)"]
fn should_re_use_existing_imports_from_original_source_files() {
    // Upstream generates an inline TCB into `/test.ts` (which imports `Component` from
    // `@angular/core`) and expects the existing import to be extended to
    // `import { Component, ɵINPUT_SIGNAL_BRAND_WRITE_TYPE } from '@angular/core';` and the
    // brand to be referenced as `[ɵINPUT_SIGNAL_BRAND_WRITE_TYPE]`.
}

#[test]
#[ignore = "expects compiler-cli's TCB function names (`function _tcb_`); ngp's inlined TCBs are \
            `_tcb1`, `_tcb2`, ... (`_${typeCheckId}`), and the spec's setup() injects templates into \
            undecorated classes of a ts.Program"]
fn should_copy_source_content_to_shim_file_in_copysourcetotcb_mode() {
    // Upstream checks that the original `/test.ts` does not contain the TCB, and that the shim
    // file contains the copied `class AppComponent`, a `function _tcb_` and
    // `"" + (((this).hello`.
}

#[test]
#[ignore = "expects the shim's imports to avoid the copied source's identifiers (`i0_1`) and to \
            extend its @angular/core import, checked with TypeScript diagnostics; ngp's \
            TcbImportManager numbers namespace imports i0, i1, ... without reading the copied source \
            (a collision with its `import * as i0` is a known ngp limitation)"]
fn should_not_produce_conflicting_or_duplicate_imports_when_using_external_directives_and_signal_inputs_in_copysourcetotcb_mode(
) {
    // Upstream checks that the shim has no diagnostics, imports `./dir` as `i0_1` (avoiding the
    // copied source's `i0`), re-uses the copied `@angular/core` import as
    // `import { Component, ɵINPUT_SIGNAL_BRAND_WRITE_TYPE } from '@angular/core';`, and emits
    // `null! as i0_1.ExternalDir` and `_t1.data[ɵINPUT_SIGNAL_BRAND_WRITE_TYPE]`.
}

#[test]
#[ignore = "expects TypeScript's printed imports (`import * as i0 from './dir'` with no semicolon) \
            and checks the shim with TypeScript diagnostics; ngp writes the imports as text \
            (`import * as i0 from './dir';`), and no TypeScript checker runs here"]
fn should_not_produce_conflicting_namespace_imports_in_copysourcetotcb_mode_when_source_has_no_imports(
) {
    // Upstream checks that the shim has no diagnostics and contains
    // `import * as i0 from './dir'\nimport * as i1 from '@angular/core'\n`,
    // `null! as i0.ExternalDir` and `_t1.data[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE]`.
}
