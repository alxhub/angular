//! `describe('signal forms')` of `type_check_block_spec.ts`.

use crate::testing::*;

/// The `FieldMock` of the `beforeEach`.
///
/// Note: We don't use `bestGuessOwningModule` here because the test setup evaluates this mock via
/// a local shim file (`/synthetic.ngtypecheck.ts`), forcing the reference emitter to resolve it as
/// a relative local import (`./synthetic`). This completely overwrites any pseudo-module specifier
/// we pass in, meaning `isFieldDirective` will ALWAYS fall back to scanning for the
/// `ɵNgFieldDirective` property.
fn field_mock() -> TestDeclaration {
    TestDirective {
        name: "FormField",
        selector: Some("[formField]"),
        has_ng_field_directive: true,
        inputs: inputs(&[("field", "formField")]),
        ..Default::default()
    }
    .into()
}

/// A `CustomControl` directive with the given (non-required) signal inputs and outputs.
fn custom_control(
    signal_inputs: &[&'static str],
    outputs: &[(&'static str, &'static str)],
) -> TestDeclaration {
    TestDirective {
        name: "CustomControl",
        selector: Some("custom-control"),
        inputs: signal_inputs
            .iter()
            .map(|&name| (name, signal_input(name, false)))
            .collect(),
        outputs: outputs.to_vec(),
        ..Default::default()
    }
    .into()
}

#[test]
fn should_generate_a_string_field_for_an_input_without_a_type() {
    let block = tcb(r#"<input [formField]="f"/>"#, &[field_mock()]);
    assert_contains(
        &block,
        "var _t1 = null! as { (): string; set: (v: string) => void; } | { (): number | null; set: (v: number | null) => void; };",
    );
    assert_contains(&block, "_t1 = ((this).f)().value;");
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

/// `should generate all possible type for input with a dynamic `type``
#[test]
fn should_generate_all_possible_type_for_input_with_a_dynamic_type() {
    let block = tcb(r#"<input [type]="expr" [formField]="f"/>"#, &[field_mock()]);
    assert_contains(
        &block,
        "var _t1 = null! as string | number | boolean | Date | null;",
    );
    assert_contains(&block, "_t1 = ((this).f)().value();");
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

/// `should generate all possible type for input with a dynamic attribute `type` binding`
#[test]
fn should_generate_all_possible_type_for_input_with_a_dynamic_attribute_type_binding() {
    let block = tcb(
        r#"<input [attr.type]="expr" [formField]="f"/>"#,
        &[field_mock()],
    );
    assert_contains(
        &block,
        "var _t1 = null! as string | number | boolean | Date | null;",
    );
    assert_contains(&block, "_t1 = ((this).f)().value();");
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

/// The body of `it(`should generate a '${expectedType}' field for an input with a
/// '${inputType}' type`)`, run for each entry of upstream's `[...].forEach`.
fn check_typed_input(input_type: &str, expected_type: &str) {
    let block = tcb(
        &format!(r#"<input type="{input_type}" [formField]="f"/>"#),
        &[field_mock()],
    );
    assert_contains(&block, &format!("var _t1 = null! as {expected_type};"));
    assert_contains(&block, "_t1 = ((this).f)().value();");
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

/// `should generate a 'string' field for an input with a 'radio' type`
#[test]
fn should_generate_a_string_field_for_an_input_with_a_radio_type() {
    check_typed_input("radio", "string");
}

/// `should generate a 'boolean' field for an input with a 'checkbox' type`
#[test]
fn should_generate_a_boolean_field_for_an_input_with_a_checkbox_type() {
    check_typed_input("checkbox", "boolean");
}

/// `should generate a 'string | number | null' field for an input with a 'number' type`
#[test]
fn should_generate_a_string_number_null_field_for_an_input_with_a_number_type() {
    check_typed_input("number", "string | number | null");
}

/// `should generate a 'string | number | null' field for an input with a 'range' type`
#[test]
fn should_generate_a_string_number_null_field_for_an_input_with_a_range_type() {
    check_typed_input("range", "string | number | null");
}

/// `should generate a 'string | number | null' field for an input with a 'datetime-local' type`
#[test]
fn should_generate_a_string_number_null_field_for_an_input_with_a_datetime_local_type() {
    check_typed_input("datetime-local", "string | number | null");
}

/// `should generate a 'string | number | Date | null' field for an input with a 'date' type`
#[test]
fn should_generate_a_string_number_date_null_field_for_an_input_with_a_date_type() {
    check_typed_input("date", "string | number | Date | null");
}

/// `should generate a 'string | number | Date | null' field for an input with a 'month' type`
#[test]
fn should_generate_a_string_number_date_null_field_for_an_input_with_a_month_type() {
    check_typed_input("month", "string | number | Date | null");
}

/// `should generate a 'string | number | Date | null' field for an input with a 'time' type`
#[test]
fn should_generate_a_string_number_date_null_field_for_an_input_with_a_time_type() {
    check_typed_input("time", "string | number | Date | null");
}

/// `should generate a 'string | number | Date | null' field for an input with a 'week' type`
#[test]
fn should_generate_a_string_number_date_null_field_for_an_input_with_a_week_type() {
    check_typed_input("week", "string | number | Date | null");
}

/// `should generate a 'string' field for an input with a 'unknown' type`
#[test]
fn should_generate_a_string_field_for_an_input_with_a_unknown_type() {
    check_typed_input("unknown", "string");
}

/// `should generate a structural union for an input with a 'text' type`
#[test]
fn should_generate_a_structural_union_for_an_input_with_a_text_type() {
    let block = tcb(r#"<input type="text" [formField]="f"/>"#, &[field_mock()]);
    assert_contains(
        &block,
        "var _t1 = null! as { (): string; set: (v: string) => void; } | { (): number | null; set: (v: number | null) => void; };",
    );
    assert_contains(&block, "_t1 = ((this).f)().value;");
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

#[test]
fn should_generate_expressions_to_check_the_field_and_value_bindings_of_a_radio_input() {
    let block = tcb(
        r#"<input type="radio" [formField]="f" [value]="expr"/>"#,
        &[field_mock()],
    );
    assert_contains(&block, "var _t1 = null! as string;");
    assert_contains(&block, "_t1 = ((this).f)().value();");
    assert_contains(&block, "var _t2 = null! as string;");
    assert_contains(&block, "_t2 = ((this).expr);");
    assert_contains(&block, "var _t3 = null! as i0.FormField;");
    assert_contains(&block, "_t3.field = (((this).f));");
}

#[test]
fn should_generate_a_string_field_for_a_textarea() {
    let block = tcb(r#"<textarea [formField]="f"></textarea>"#, &[field_mock()]);
    assert_contains(&block, "var _t1 = null! as string;");
    assert_contains(&block, "_t1 = ((this).f)().value();");
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

#[test]
fn should_generate_a_structural_union_for_a_select() {
    let block = tcb(r#"<select [formField]="f"></select>"#, &[field_mock()]);
    assert_contains(
        &block,
        "var _t1 = null! as (() => string) | (() => number | null);",
    );
    assert_contains(&block, "_t1 = ((this).f)().value;");
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

#[test]
fn should_generate_a_custom_value_control() {
    let block = tcb(
        r#"<custom-control [formField]="f"/>"#,
        &[
            field_mock(),
            custom_control(&["value"], &[("valueChange", "valueChange")]),
        ],
    );

    assert_contains(&block, "var _t1 = null! as i0.CustomControl;");
    assert_contains(
        &block,
        "_t1.value[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = i1.ɵunwrapWritableSignal((((((this).f)()).value)));",
    );
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

#[test]
fn should_generate_a_custom_checkbox_control() {
    let block = tcb(
        r#"<custom-control [formField]="f"/>"#,
        &[
            field_mock(),
            custom_control(&["checked"], &[("checkedChange", "checkedChange")]),
        ],
    );

    assert_contains(&block, "var _t1 = null! as i0.CustomControl;");
    assert_contains(
        &block,
        "_t1.checked[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = i1.ɵunwrapWritableSignal((((((this).f)()).value)));",
    );
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

#[test]
fn should_add_implicit_bindings_to_other_field_related_inputs_on_a_custom_control() {
    let block = tcb(
        r#"<custom-control [formField]="f"/>"#,
        &[
            field_mock(),
            custom_control(
                &["value", "required", "disabled", "name"],
                &[("valueChange", "valueChange")],
            ),
        ],
    );

    assert_contains(&block, "var _t1 = null! as i0.CustomControl;");
    assert_contains(
        &block,
        "_t1.value[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = i1.ɵunwrapWritableSignal((((((this).f)()).value)));",
    );
    assert_contains(
        &block,
        "_t1.required[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = ((((this).f)()).required());",
    );
    assert_contains(
        &block,
        "_t1.disabled[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = ((((this).f)()).disabled());",
    );
    assert_contains(
        &block,
        "_t1.name[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = ((((this).f)()).name());",
    );
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

#[test]
fn should_produce_safe_reads_for_the_fields_that_are_optional() {
    let block = tcb(
        r#"<custom-control [formField]="f"/>"#,
        &[
            field_mock(),
            custom_control(&["value", "max"], &[("valueChange", "valueChange")]),
        ],
    );

    assert_contains(&block, "var _t1 = null! as i0.CustomControl;");
    assert_contains(
        &block,
        "_t1.value[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = i1.ɵunwrapWritableSignal((((((this).f)()).value)));",
    );
    assert_contains(
        &block,
        "_t1.max[i1.ɵINPUT_SIGNAL_BRAND_WRITE_TYPE] = ((((((this).f)()).max))?.());",
    );
    assert_contains(&block, "var _t2 = null! as i0.FormField;");
    assert_contains(&block, "_t2.field = (((this).f));");
}

#[test]
#[ignore = "uses setup() with a custom ReferenceEmitter and TemplateTypeChecker diagnostics, which need a ts.Program"]
fn should_not_report_diagnostics_for_aliased_directive_references_via_propertyaccessexpression() {
    // Upstream emits references to `OriginalDir` as `ns.AliasedDir` through a mock
    // ReferenceEmitter (with `OriginalDir` shadowed in the source) and expects
    // `getDiagnosticsForComponent(TestCmp)` for `<div dir [input]="'value'"></div>` to be empty.
}
