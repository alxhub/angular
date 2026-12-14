//! Port of `packages/compiler/test/expression_parser/utils/span.ts`.

use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile, ParseSourceSpan};

/// Gets a fake `ParseSourceSpan` for testing purposes (upstream `getFakeSpan()`, whose
/// `fileName` defaults to `'test.html'`).
pub fn get_fake_span() -> ParseSourceSpan {
    get_fake_span_in("test.html")
}

/// Upstream `getFakeSpan(fileName)`.
pub fn get_fake_span_in(file_name: &str) -> ParseSourceSpan {
    let file = ParseSourceFile::new("", file_name);
    let location = ParseLocation::new(file, 0, 0, 0);
    ParseSourceSpan::new(location.clone(), location)
}
