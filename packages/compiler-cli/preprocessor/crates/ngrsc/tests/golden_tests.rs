use std::collections::{HashMap, HashSet};
use std::fs;

mod support;
use support::tokens::*;

fn read_test_file(rel: &str) -> std::io::Result<String> {
    fs::read_to_string(rel)
        .or_else(|_| fs::read_to_string(format!("../../{rel}")))
        .or_else(|_| fs::read_to_string(format!("packages/compiler-cli/preprocessor/{rel}")))
        .or_else(|_| {
            fs::read_to_string(format!(
                "packages/compiler-cli/preprocessor/crates/ngrsc/{rel}"
            ))
        })
}

#[test]
fn test_basic_component_golden_parity() {
    let source_md =
        read_test_file("test/golden/basic_component/source.md").expect("Failed to read source.md");

    let golden_md =
        read_test_file("test/golden/basic_component/golden.md").expect("Failed to read golden.md");

    // Extract app.component.ts from source.md
    let source_marker = "# /app.component.ts\n```ts\n";
    let source_start =
        source_md.find(source_marker).expect("marker in source.md") + source_marker.len();
    let source_end = source_md[source_start..]
        .find("\n```")
        .expect("end code block")
        + source_start;
    let source_code = &source_md[source_start..source_end];

    // Extract out/app.component.ts from golden.md
    let golden_marker = "# /out/app.component.ts\n```ts\n";
    let golden_start =
        golden_md.find(golden_marker).expect("marker in golden.md") + golden_marker.len();
    let golden_end = golden_md[golden_start..]
        .find("\n```")
        .expect("end code block")
        + golden_start;
    let expected_code = &golden_md[golden_start..golden_end];

    let transformed = ng_transform::transform_component_file(source_code, "app.component.ts")
        .expect("transform_component_file should succeed");

    assert_output_eq(
        &transformed,
        expected_code,
        "Transformed code must match golden output byte-for-byte!",
    );
}

#[test]
fn test_component_inputs_outputs_golden_parity() {
    let source_md = read_test_file("test/golden/component_inputs_outputs/source.md")
        .expect("Failed to read source.md");

    let golden_md = read_test_file("test/golden/component_inputs_outputs/golden.md")
        .expect("Failed to read golden.md");

    // Test app.component.ts
    {
        let source_marker = "# /app.component.ts\n```ts\n";
        let source_start =
            source_md.find(source_marker).expect("marker in source.md") + source_marker.len();
        let source_end = source_md[source_start..]
            .find("\n```")
            .expect("end code block")
            + source_start;
        let source_code = &source_md[source_start..source_end];

        let golden_marker = "# /out/app.component.ts\n```ts\n";
        let golden_start =
            golden_md.find(golden_marker).expect("marker in golden.md") + golden_marker.len();
        let golden_end = golden_md[golden_start..]
            .find("\n```")
            .expect("end code block")
            + golden_start;
        let expected_code = &golden_md[golden_start..golden_end];

        let transformed = ng_transform::transform_component_file(source_code, "app.component.ts")
            .expect("transform_component_file should succeed for app.component.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed app.component.ts must match golden output byte-for-byte!",
        );
    }

    // Test greeting.component.ts
    {
        let source_marker = "# /greeting.component.ts\n```ts\n";
        let source_start =
            source_md.find(source_marker).expect("marker in source.md") + source_marker.len();
        let source_end = source_md[source_start..]
            .find("\n```")
            .expect("end code block")
            + source_start;
        let source_code = &source_md[source_start..source_end];

        let golden_marker = "# /out/greeting.component.ts\n```ts\n";
        let golden_start =
            golden_md.find(golden_marker).expect("marker in golden.md") + golden_marker.len();
        let golden_end = golden_md[golden_start..]
            .find("\n```")
            .expect("end code block")
            + golden_start;
        let expected_code = &golden_md[golden_start..golden_end];

        let transformed =
            ng_transform::transform_component_file(source_code, "greeting.component.ts")
                .expect("transform_component_file should succeed for greeting.component.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed greeting.component.ts must match golden output byte-for-byte!",
        );
    }
}

fn extract_file_from_md<'a>(md: &'a str, filename: &str) -> &'a str {
    // The code fence may name any language (`ts`, `typescript`, ...).
    let marker = format!("# {}\n```", filename);
    let fence = md
        .find(&marker)
        .unwrap_or_else(|| panic!("marker {} not found in md", marker));
    let start = md[fence..]
        .find('\n')
        .and_then(|first| {
            md[fence + first + 1..]
                .find('\n')
                .map(|second| fence + first + 1 + second + 1)
        })
        .expect("code fence line");
    let end = md[start..].find("\n```").expect("end code block not found") + start;
    &md[start..end]
}

fn extract_transform_options(source_md: &str) -> ng_transform::TransformOptions {
    let legacy_optional_chaining = source_md.contains("\"legacyOptionalChaining\": true");
    let mut external_resources = std::collections::HashMap::new();

    let mut pos = 0;
    while let Some(hash_pos) = source_md[pos..].find("# /") {
        let abs_hash = pos + hash_pos;
        let line_end = source_md[abs_hash..]
            .find('\n')
            .map(|p| abs_hash + p)
            .unwrap_or(source_md.len());
        let file_path = source_md[abs_hash + 3..line_end].trim().to_string();
        pos = line_end;

        if let Some(open_fence) = source_md[pos..].find("```") {
            let abs_open = pos + open_fence;
            let fence_line_end = source_md[abs_open..]
                .find('\n')
                .map(|p| abs_open + p + 1)
                .unwrap_or(source_md.len());
            if let Some(close_fence) = source_md[fence_line_end..].find("```") {
                let abs_close = fence_line_end + close_fence;
                let raw_content = &source_md[fence_line_end..abs_close];
                let content = if let Some(stripped) = raw_content.strip_suffix("\r\n") {
                    stripped.to_string()
                } else if let Some(stripped) = raw_content.strip_suffix('\n') {
                    stripped.to_string()
                } else {
                    raw_content.to_string()
                };
                external_resources.insert(file_path.clone(), content.clone());
                external_resources.insert(format!("./{}", file_path), content);
                pos = abs_close + 3;
            } else {
                pos = fence_line_end;
            }
        }
    }

    let external_runtime_styles = source_md.contains("\"externalRuntimeStyles\": true");

    let i18n_use_external_ids = if source_md.contains("\"i18nUseExternalIds\": false") {
        Some(false)
    } else if source_md.contains("\"i18nUseExternalIds\": true") {
        Some(true)
    } else {
        None
    };

    let enable_i18n_legacy_message_id_format =
        source_md.contains("\"enableI18nLegacyMessageIdFormat\": true");

    let i18n_normalize_line_endings_in_icus =
        source_md.contains("\"i18nNormalizeLineEndingsInICUs\": true");

    let enable_template_source_locations =
        source_md.contains("\"enableTemplateSourceLocations\": true");

    let i18n_preserve_significant_whitespace =
        if source_md.contains("\"i18nPreserveWhitespaceForLegacyExtraction\": false") {
            Some(false)
        } else if source_md.contains("\"i18nPreserveWhitespaceForLegacyExtraction\": true") {
            Some(true)
        } else {
            None
        };

    ng_transform::TransformOptions {
        enable_template_source_locations,
        legacy_optional_chaining,
        external_runtime_styles,
        external_resources,
        i18n_use_external_ids,
        enable_i18n_legacy_message_id_format,
        i18n_normalize_line_endings_in_icus,
        i18n_preserve_significant_whitespace,
        ..Default::default()
    }
}

fn run_control_flow_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_control_flow/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_basic_if_golden_parity() {
    run_control_flow_golden_test("basic_if", "basic_if.ts");
}

#[test]
fn test_basic_if_else_golden_parity() {
    run_control_flow_golden_test("basic_if_else", "basic_if_else.ts");
}

#[test]
fn test_basic_if_else_if_golden_parity() {
    run_control_flow_golden_test("basic_if_else_if", "basic_if_else_if.ts");
}

#[test]
fn test_basic_for_golden_parity() {
    run_control_flow_golden_test("basic_for", "basic_for.ts");
}

#[test]
fn test_basic_switch_golden_parity() {
    run_control_flow_golden_test("basic_switch", "basic_switch.ts");
}

#[test]
fn test_conditional_same_component_names_golden_parity() {
    run_control_flow_golden_test(
        "conditional_same_component_names",
        "conditional_same_component_names.ts",
    );
}

#[test]
fn test_else_if_multiple_with_alias_golden_parity() {
    run_control_flow_golden_test(
        "else_if_multiple_with_alias",
        "else_if_multiple_with_alias.ts",
    );
}

#[test]
fn test_else_if_nested_with_alias_golden_parity() {
    run_control_flow_golden_test("else_if_nested_with_alias", "else_if_nested_with_alias.ts");
}

#[test]
fn test_else_if_with_alias_golden_parity() {
    run_control_flow_golden_test("else_if_with_alias", "else_if_with_alias.ts");
}

#[test]
fn test_else_if_with_same_alias_golden_parity() {
    run_control_flow_golden_test("else_if_with_same_alias", "else_if_with_same_alias.ts");
}

#[test]
fn test_empty_switch_golden_parity() {
    run_control_flow_golden_test("empty_switch", "empty_switch.ts");
}

#[test]
fn test_for_aliased_template_variables_golden_parity() {
    run_control_flow_golden_test(
        "for_aliased_template_variables",
        "for_aliased_template_variables.ts",
    );
}

#[test]
fn test_for_both_aliased_and_original_variables_golden_parity() {
    run_control_flow_golden_test(
        "for_both_aliased_and_original_variables",
        "for_both_aliased_and_original_variables.ts",
    );
}

#[test]
fn test_for_data_slots_golden_parity() {
    run_control_flow_golden_test("for_data_slots", "for_data_slots.ts");
}

#[test]
fn test_for_element_root_node_golden_parity() {
    run_control_flow_golden_test("for_element_root_node", "for_element_root_node.ts");
}

#[test]
fn test_for_element_root_node_at_end_golden_parity() {
    run_control_flow_golden_test(
        "for_element_root_node_at_end",
        "for_element_root_node_at_end.ts",
    );
}

#[test]
fn test_for_impure_track_reuse_golden_parity() {
    run_control_flow_golden_test("for_impure_track_reuse", "for_impure_track_reuse.ts");
}

#[test]
fn test_for_pure_track_reuse_golden_parity() {
    run_control_flow_golden_test("for_pure_track_reuse", "for_pure_track_reuse.ts");
}

#[test]
fn test_for_template_root_node_golden_parity() {
    run_control_flow_golden_test("for_template_root_node", "for_template_root_node.ts");
}

#[test]
fn test_for_template_track_method_nested_golden_parity() {
    run_control_flow_golden_test(
        "for_template_track_method_nested",
        "for_template_track_method_nested.ts",
    );
}

#[test]
fn test_for_template_track_method_only_index_golden_parity() {
    run_control_flow_golden_test(
        "for_template_track_method_only_index",
        "for_template_track_method_only_index.ts",
    );
}

#[test]
fn test_for_template_track_method_root_golden_parity() {
    run_control_flow_golden_test(
        "for_template_track_method_root",
        "for_template_track_method_root.ts",
    );
}

#[test]
fn test_for_template_variables_golden_parity() {
    run_control_flow_golden_test("for_template_variables", "for_template_variables.ts");
}

#[test]
fn test_for_template_variables_listener_golden_parity() {
    run_control_flow_golden_test(
        "for_template_variables_listener",
        "for_template_variables_listener.ts",
    );
}

#[test]
fn test_for_template_variables_scope_golden_parity() {
    run_control_flow_golden_test(
        "for_template_variables_scope",
        "for_template_variables_scope.ts",
    );
}

#[test]
fn test_for_track_by_field_golden_parity() {
    run_control_flow_golden_test("for_track_by_field", "for_track_by_field.ts");
}

#[test]
fn test_for_track_by_index_golden_parity() {
    run_control_flow_golden_test("for_track_by_index", "for_track_by_index.ts");
}

#[test]
fn test_for_track_by_temporary_variables_golden_parity() {
    run_control_flow_golden_test(
        "for_track_by_temporary_variables",
        "for_track_by_temporary_variables.ts",
    );
}

#[test]
fn test_for_track_by_temporary_variables_use_null_golden_parity() {
    run_control_flow_golden_test(
        "for_track_by_temporary_variables_use_null",
        "for_track_by_temporary_variables_use_null.ts",
    );
}

#[test]
fn test_for_track_literals_golden_parity() {
    run_control_flow_golden_test("for_track_literals", "for_track_literals.ts");
}

#[test]
fn test_for_variables_expression_golden_parity() {
    run_control_flow_golden_test("for_variables_expression", "for_variables_expression.ts");
}

#[test]
fn test_for_with_empty_golden_parity() {
    run_control_flow_golden_test("for_with_empty", "for_with_empty.ts");
}

#[test]
fn test_for_with_pipe_golden_parity() {
    run_control_flow_golden_test("for_with_pipe", "for_with_pipe.ts");
}

#[test]
fn test_if_element_root_node_golden_parity() {
    run_control_flow_golden_test("if_element_root_node", "if_element_root_node.ts");
}

#[test]
fn test_if_element_root_node_at_end_golden_parity() {
    run_control_flow_golden_test(
        "if_element_root_node_at_end",
        "if_element_root_node_at_end.ts",
    );
}

#[test]
fn test_if_nested_alias_golden_parity() {
    run_control_flow_golden_test("if_nested_alias", "if_nested_alias.ts");
}

#[test]
fn test_if_nested_alias_listeners_golden_parity() {
    run_control_flow_golden_test("if_nested_alias_listeners", "if_nested_alias_listeners.ts");
}

#[test]
fn test_if_template_root_node_golden_parity() {
    run_control_flow_golden_test("if_template_root_node", "if_template_root_node.ts");
}

#[test]
fn test_if_with_alias_golden_parity() {
    run_control_flow_golden_test("if_with_alias", "if_with_alias.ts");
}

#[test]
fn test_if_with_pipe_golden_parity() {
    run_control_flow_golden_test("if_with_pipe", "if_with_pipe.ts");
}

#[test]
fn test_nested_for_golden_parity() {
    run_control_flow_golden_test("nested_for", "nested_for.ts");
}

#[test]
fn test_nested_for_computed_template_variables_golden_parity() {
    run_control_flow_golden_test(
        "nested_for_computed_template_variables",
        "nested_for_computed_template_variables.ts",
    );
}

#[test]
fn test_nested_for_listener_computed_template_variables_golden_parity() {
    run_control_flow_golden_test(
        "nested_for_listener_computed_template_variables",
        "nested_for_listener_computed_template_variables.ts",
    );
}

#[test]
fn test_nested_for_template_variables_golden_parity() {
    run_control_flow_golden_test(
        "nested_for_template_variables",
        "nested_for_template_variables.ts",
    );
}

#[test]
fn test_nested_for_tracking_function_golden_parity() {
    run_control_flow_golden_test(
        "nested_for_tracking_function",
        "nested_for_tracking_function.ts",
    );
}

#[test]
fn test_nested_if_golden_parity() {
    run_control_flow_golden_test("nested_if", "nested_if.ts");
}

#[test]
fn test_nested_switch_golden_parity() {
    run_control_flow_golden_test("nested_switch", "nested_switch.ts");
}

#[test]
fn test_switch_element_root_node_golden_parity() {
    run_control_flow_golden_test("switch_element_root_node", "switch_element_root_node.ts");
}

#[test]
fn test_switch_element_root_node_at_end_golden_parity() {
    run_control_flow_golden_test(
        "switch_element_root_node_at_end",
        "switch_element_root_node_at_end.ts",
    );
}

#[test]
fn test_switch_multiple_cases_golden_parity() {
    run_control_flow_golden_test("switch_multiple_cases", "switch_multiple_cases.ts");
}

#[test]
fn test_switch_template_root_node_golden_parity() {
    run_control_flow_golden_test("switch_template_root_node", "switch_template_root_node.ts");
}

#[test]
fn test_switch_with_pipe_golden_parity() {
    run_control_flow_golden_test("switch_with_pipe", "switch_with_pipe.ts");
}

#[test]
fn test_switch_without_default_golden_parity() {
    run_control_flow_golden_test("switch_without_default", "switch_without_default.ts");
}

#[test]
fn test_basic_pipe_golden_parity() {
    let source_md =
        read_test_file("test/golden/basic_pipe/source.md").expect("Failed to read source.md");

    let golden_md =
        read_test_file("test/golden/basic_pipe/golden.md").expect("Failed to read golden.md");

    // Test upcase.pipe.ts
    {
        let source_code = extract_file_from_md(&source_md, "/upcase.pipe.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/upcase.pipe.ts");

        let transformed = ng_transform::transform_component_file(source_code, "upcase.pipe.ts")
            .expect("transform_component_file should succeed for upcase.pipe.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed upcase.pipe.ts must match golden output byte-for-byte!",
        );
    }

    // Test generic.pipe.ts
    {
        let source_code = extract_file_from_md(&source_md, "/generic.pipe.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/generic.pipe.ts");

        let transformed = ng_transform::transform_component_file(source_code, "generic.pipe.ts")
            .expect("transform_component_file should succeed for generic.pipe.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed generic.pipe.ts must match golden output byte-for-byte!",
        );
    }
}

#[test]
fn test_pipe_invocation_golden_parity() {
    let source_md = read_test_file("tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/pipes/pipe_invocation/source.md")
    .expect("Failed to read source.md");

    let golden_md = read_test_file("tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/pipes/pipe_invocation/golden.opt.md")
    .expect("Failed to read golden.opt.md");

    let source_code = extract_file_from_md(&source_md, "/pipe_invocation.ts");
    let expected_code = extract_file_from_md(&golden_md, "/out/pipe_invocation.ts");

    let transformed = ng_transform::transform_component_file_with_options(
        source_code,
        "pipe_invocation.ts",
        ng_transform::TransformOptions::default(),
    )
    .expect("transform_component_file should succeed for pipe_invocation.ts");

    assert_tokens_match(&transformed, expected_code, "pipe_invocation");
}

#[test]
fn test_projection_golden_parity() {
    let source_md = read_test_file(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates/projection/source.md",
    )
    .expect("Failed to read source.md");

    let golden_md = read_test_file(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates/projection/golden.opt.md",
    )
    .expect("Failed to read golden.opt.md");

    let source_code = extract_file_from_md(&source_md, "/projection.ts");
    let expected_code = extract_file_from_md(&golden_md, "/out/projection.ts");

    let transformed = ng_transform::transform_component_file_with_options(
        source_code,
        "projection.ts",
        ng_transform::TransformOptions::default(),
    )
    .expect("transform_component_file should succeed for projection.ts");

    assert_tokens_match(&transformed, expected_code, "projection");
}

#[test]
fn test_style_binding_golden_parity() {
    let source_md = read_test_file("tests/fixtures/ngtsc_compliance/r3_view_compiler_styling/style_bindings/style_binding/source.md")
    .expect("Failed to read source.md");

    let golden_md = read_test_file("tests/fixtures/ngtsc_compliance/r3_view_compiler_styling/style_bindings/style_binding/golden.opt.md")
    .expect("Failed to read golden.opt.md");

    let source_code = extract_file_from_md(&source_md, "/style_binding.ts");
    let expected_code = extract_file_from_md(&golden_md, "/out/style_binding.ts");

    let transformed = ng_transform::transform_component_file_with_options(
        source_code,
        "style_binding.ts",
        ng_transform::TransformOptions::default(),
    )
    .expect("transform_component_file should succeed for style_binding.ts");

    assert_tokens_match(&transformed, expected_code, "style_binding");
}

#[test]
fn test_basic_deferred_golden_parity() {
    let source_md = read_test_file(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_deferred/basic_deferred/source.md",
    )
    .expect("Failed to read source.md");

    let golden_md = read_test_file(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_deferred/basic_deferred/golden.opt.md",
    )
    .expect("Failed to read golden.opt.md");

    let source_code = extract_file_from_md(&source_md, "/basic_deferred.ts");
    let expected_code = extract_file_from_md(&golden_md, "/out/basic_deferred.ts");

    let transformed = ng_transform::transform_component_file_with_options(
        source_code,
        "basic_deferred.ts",
        ng_transform::TransformOptions::default(),
    )
    .expect("transform_component_file should succeed for basic_deferred.ts");

    assert_tokens_match(&transformed, expected_code, "basic_deferred");
}

#[test]
fn test_deferred_secondary_blocks_golden_parity() {
    let source_md = read_test_file("tests/fixtures/ngtsc_compliance/r3_view_compiler_deferred/deferred_secondary_blocks/source.md")
    .expect("Failed to read source.md");

    let golden_md = read_test_file("tests/fixtures/ngtsc_compliance/r3_view_compiler_deferred/deferred_secondary_blocks/golden.opt.md")
    .expect("Failed to read golden.opt.md");

    let source_code = extract_file_from_md(&source_md, "/deferred_secondary_blocks.ts");
    let expected_code = extract_file_from_md(&golden_md, "/out/deferred_secondary_blocks.ts");

    let transformed = ng_transform::transform_component_file_with_options(
        source_code,
        "deferred_secondary_blocks.ts",
        ng_transform::TransformOptions::default(),
    )
    .expect("transform_component_file should succeed for deferred_secondary_blocks.ts");

    assert_tokens_match(&transformed, expected_code, "deferred_secondary_blocks");
}

#[test]
fn test_basic_directive_golden_parity() {
    let source_md =
        read_test_file("test/golden/basic_directive/source.md").expect("Failed to read source.md");

    let golden_md =
        read_test_file("test/golden/basic_directive/golden.md").expect("Failed to read golden.md");

    // Test generic.directive.ts
    {
        let source_code = extract_file_from_md(&source_md, "/generic.directive.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/generic.directive.ts");

        let transformed =
            ng_transform::transform_component_file(source_code, "generic.directive.ts")
                .expect("transform_component_file should succeed for generic.directive.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed generic.directive.ts must match golden output byte-for-byte!",
        );
    }

    // Test highlight.directive.ts
    {
        let source_code = extract_file_from_md(&source_md, "/highlight.directive.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/highlight.directive.ts");

        let transformed =
            ng_transform::transform_component_file(source_code, "highlight.directive.ts")
                .expect("transform_component_file should succeed for highlight.directive.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed highlight.directive.ts must match golden output byte-for-byte!",
        );
    }
}

#[test]
fn test_basic_injectable_golden_parity() {
    let source_md =
        read_test_file("test/golden/basic_injectable/source.md").expect("Failed to read source.md");

    let golden_md =
        read_test_file("test/golden/basic_injectable/golden.md").expect("Failed to read golden.md");

    // Test service.ts
    {
        let source_code = extract_file_from_md(&source_md, "/service.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/service.ts");

        let transformed = ng_transform::transform_component_file(source_code, "service.ts")
            .expect("transform_component_file should succeed for service.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed service.ts must match golden output byte-for-byte!",
        );
    }

    // Test generic.injectable.ts
    {
        let source_code = extract_file_from_md(&source_md, "/generic.injectable.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/generic.injectable.ts");

        let transformed =
            ng_transform::transform_component_file(source_code, "generic.injectable.ts")
                .expect("transform_component_file should succeed for generic.injectable.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed generic.injectable.ts must match golden output byte-for-byte!",
        );
    }
}

#[test]
fn test_basic_service_golden_parity() {
    let source_md =
        read_test_file("test/golden/basic_service/source.md").expect("Failed to read source.md");

    let golden_md =
        read_test_file("test/golden/basic_service/golden.md").expect("Failed to read golden.md");

    // Test service.ts
    {
        let source_code = extract_file_from_md(&source_md, "/service.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/service.ts");

        let transformed = ng_transform::transform_component_file(source_code, "service.ts")
            .expect("transform_component_file should succeed for service.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed service.ts must match golden output byte-for-byte!",
        );
    }

    // Test generic.service.ts
    {
        let source_code = extract_file_from_md(&source_md, "/generic.service.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/generic.service.ts");

        let transformed = ng_transform::transform_component_file(source_code, "generic.service.ts")
            .expect("transform_component_file should succeed for generic.service.ts");

        assert_output_eq(
            &transformed,
            expected_code,
            "Transformed generic.service.ts must match golden output byte-for-byte!",
        );
    }
}

#[test]
fn test_injectable_with_deps_golden_parity() {
    let source_md = read_test_file("test/golden/injectable_with_deps/source.md")
        .expect("Failed to read source.md");

    let golden_md = read_test_file("test/golden/injectable_with_deps/golden.md")
        .expect("Failed to read golden.md");

    // Test logger.service.ts
    {
        let source_code = extract_file_from_md(&source_md, "/logger.service.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/logger.service.ts");

        let transformed = ng_transform::transform_component_file(source_code, "logger.service.ts")
            .expect("transform_component_file should succeed for logger.service.ts");

        assert_tokens_match(&transformed, expected_code, "logger.service.ts");
    }

    // Test data.service.ts
    {
        let source_code = extract_file_from_md(&source_md, "/data.service.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/data.service.ts");

        let transformed = ng_transform::transform_component_file(source_code, "data.service.ts")
            .expect("transform_component_file should succeed for data.service.ts");

        assert_tokens_match(&transformed, expected_code, "data.service.ts");
    }

    // Test url_handling_strategy.ts
    {
        let source_code = extract_file_from_md(&source_md, "/url_handling_strategy.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/url_handling_strategy.ts");

        let transformed =
            ng_transform::transform_component_file(source_code, "url_handling_strategy.ts")
                .expect("transform_component_file should succeed for url_handling_strategy.ts");

        assert_tokens_match(&transformed, expected_code, "url_handling_strategy.ts");
    }

    // Test custom_factory.service.ts
    {
        let source_code = extract_file_from_md(&source_md, "/custom_factory.service.ts");
        let expected_code = extract_file_from_md(&golden_md, "/out/custom_factory.service.ts");

        let transformed =
            ng_transform::transform_component_file(source_code, "custom_factory.service.ts")
                .expect("transform_component_file should succeed for custom_factory.service.ts");

        assert_tokens_match(&transformed, expected_code, "custom_factory.service.ts");
    }
}

#[test]
fn test_directive_host_bindings_golden_parity() {
    let source_md = read_test_file("test/golden/directive_host_bindings/source.md")
        .expect("Failed to read source.md");

    let golden_md = read_test_file("test/golden/directive_host_bindings/golden.md")
        .expect("Failed to read golden.md");

    let source_code = extract_file_from_md(&source_md, "/tooltip.directive.ts");
    let expected_code = extract_file_from_md(&golden_md, "/out/tooltip.directive.ts");

    let transformed = ng_transform::transform_component_file(source_code, "tooltip.directive.ts")
        .expect("transform_component_file should succeed for tooltip.directive.ts");

    assert_output_eq(
        &transformed,
        expected_code,
        "Transformed tooltip.directive.ts must match golden output byte-for-byte!",
    );
}

#[test]
fn test_directive_host_directives_golden_parity() {
    let source_md = read_test_file("test/golden/directive_host_directives/source.md")
        .expect("Failed to read source.md");

    let golden_md = read_test_file("test/golden/directive_host_directives/golden.md")
        .expect("Failed to read golden.md");

    let source_code = extract_file_from_md(&source_md, "/test.ts");
    let expected_code = extract_file_from_md(&golden_md, "/out/test.ts");

    let transformed = ng_transform::transform_component_file(source_code, "test.ts")
        .expect("transform_component_file should succeed for test.ts");

    assert_tokens_match(&transformed, expected_code, "directive_host_directives");
}

fn run_let_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_let/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_let_simple_let() {
    run_let_golden_test("simple_let", "simple_let.ts");
}

#[test]
fn test_let_multiple_let() {
    run_let_golden_test("multiple_let", "multiple_let.ts");
}

#[test]
fn test_let_shadowed_let() {
    run_let_golden_test("shadowed_let", "shadowed_let.ts");
}

#[test]
fn test_let_for_loop() {
    run_let_golden_test("let_for_loop", "let_for_loop.ts");
}

#[test]
fn test_let_in_child_view() {
    run_let_golden_test("let_in_child_view", "let_in_child_view.ts");
}

#[test]
fn test_let_in_child_view_listener() {
    run_let_golden_test(
        "let_in_child_view_listener",
        "let_in_child_view_listener.ts",
    );
}

#[test]
fn test_let_in_listener() {
    run_let_golden_test("let_in_listener", "let_in_listener.ts");
}

#[test]
fn test_let_local_forward_refs() {
    run_let_golden_test("let_local_forward_refs", "let_local_forward_refs.ts");
}

#[test]
fn test_let_local_refs() {
    run_let_golden_test("let_local_refs", "let_local_refs.ts");
}

#[test]
fn test_let_multiple_optimization() {
    run_let_golden_test("let_multiple_optimization", "let_multiple_optimization.ts");
}

#[test]
fn test_let_optimization_child_view() {
    run_let_golden_test(
        "let_optimization_child_view",
        "let_optimization_child_view.ts",
    );
}

#[test]
fn test_let_optimization_listener() {
    run_let_golden_test("let_optimization_listener", "let_optimization_listener.ts");
}

#[test]
fn test_let_partial_optimization() {
    run_let_golden_test("let_partial_optimization", "let_partial_optimization.ts");
}

#[test]
fn test_let_shared_with_child_view() {
    run_let_golden_test(
        "let_shared_with_child_view",
        "let_shared_with_child_view.ts",
    );
}

#[test]
fn test_let_single_optimization() {
    run_let_golden_test("let_single_optimization", "let_single_optimization.ts");
}

#[test]
fn test_let_with_pipe() {
    run_let_golden_test("let_with_pipe", "let_with_pipe.ts");
}

#[test]
fn test_let_with_pipe_optimization() {
    run_let_golden_test(
        "let_with_pipe_optimization",
        "let_with_pipe_optimization.ts",
    );
}

#[test]
fn test_let_invalid_forward_ref() {
    run_let_golden_test("let_invalid_forward_ref", "let_invalid_forward_ref.ts");
}

#[test]
fn test_let_let_in_i18n() {
    run_let_golden_test("let_in_i18n", "let_in_i18n.ts");
}

#[test]
fn test_let_let_in_i18n_and_child_view() {
    run_let_golden_test(
        "let_in_i18n_and_child_view",
        "let_in_i18n_and_child_view.ts",
    );
}

#[test]
fn test_let_let_in_child_view_inside_i18n() {
    run_let_golden_test(
        "let_in_child_view_inside_i18n",
        "let_in_child_view_inside_i18n.ts",
    );
}

#[test]
fn test_let_let_preceded_by_i18n() {
    run_let_golden_test("let_preceded_by_i18n", "let_preceded_by_i18n.ts");
}

fn run_styling_golden_test(sub_suite: &str, dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_styling/{}/{}",
        sub_suite, dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

// 1. style_bindings
#[test]
fn test_styling_style_binding() {
    run_styling_golden_test("style_bindings", "style_binding", "style_binding.ts");
}

#[test]
fn test_styling_duplicate_style_bindings() {
    run_styling_golden_test(
        "style_bindings",
        "duplicate_style_bindings",
        "duplicate_style_bindings.ts",
    );
}

#[test]
fn test_styling_style_binding_suffixed() {
    run_styling_golden_test(
        "style_bindings",
        "style_binding_suffixed",
        "style_binding_suffixed.ts",
    );
}

#[test]
fn test_styling_style_ordering() {
    run_styling_golden_test("style_bindings", "style_ordering", "style_ordering.ts");
}

#[test]
fn test_styling_style_bindings_css_custom_properties() {
    run_styling_golden_test(
        "style_bindings",
        "css_custom_properties",
        "css_custom_properties.ts",
    );
}

#[test]
fn test_styling_binding_slots_interpolations() {
    run_styling_golden_test(
        "style_bindings",
        "binding_slots_interpolations",
        "binding_slots_interpolations.ts",
    );
}

#[test]
fn test_styling_empty_style_bindings() {
    run_styling_golden_test(
        "style_bindings",
        "empty_style_bindings",
        "empty_style_bindings.ts",
    );
}

#[test]
fn test_styling_style_binding_slots() {
    run_styling_golden_test("style_bindings", "binding_slots", "binding_slots.ts");
}

#[test]
fn test_styling_colon_style() {
    run_styling_golden_test("style_bindings", "colon_style", "colon_style.ts");
}

// 2. class_bindings
#[test]
fn test_styling_class_binding() {
    run_styling_golden_test("class_bindings", "class_binding", "class_binding.ts");
}

#[test]
fn test_styling_class_binding_special_chars() {
    run_styling_golden_test(
        "class_bindings",
        "class_binding_special_chars",
        "class_binding_special_chars.ts",
    );
}

#[test]
fn test_styling_class_ordering() {
    run_styling_golden_test("class_bindings", "class_ordering", "class_ordering.ts");
}

#[test]
fn test_styling_host_class_binding_special_chars() {
    run_styling_golden_test(
        "class_bindings",
        "host_class_binding_special_chars",
        "host_class_binding_special_chars.ts",
    );
}

#[test]
fn test_styling_empty_class_bindings() {
    run_styling_golden_test(
        "class_bindings",
        "empty_class_bindings",
        "empty_class_bindings.ts",
    );
}

#[test]
fn test_styling_static_bindings() {
    run_styling_golden_test("class_bindings", "static_bindings", "static_bindings.ts");
}

#[test]
fn test_styling_class_binding_on_structural() {
    run_styling_golden_test(
        "class_bindings",
        "class_binding_on_structural",
        "class_binding_on_structural.ts",
    );
}

#[test]
fn test_styling_shared_name_with_consts() {
    run_styling_golden_test(
        "class_bindings",
        "shared_name_with_consts",
        "shared_name_with_consts.ts",
    );
}

// 3. interpolations
#[test]
fn test_styling_interp_style_binding_suffixed() {
    run_styling_golden_test(
        "interpolations",
        "style_binding_suffixed",
        "style_binding_suffixed.ts",
    );
}

#[test]
fn test_styling_interp_style_properties() {
    run_styling_golden_test("interpolations", "style_properties", "style_properties.ts");
}

#[test]
fn test_styling_interp_style_binding_sanitizer() {
    run_styling_golden_test(
        "interpolations",
        "style_binding_sanitizer",
        "style_binding_sanitizer.ts",
    );
}

#[test]
fn test_styling_interp_style_binding_important() {
    run_styling_golden_test(
        "interpolations",
        "style_binding_important",
        "style_binding_important.ts",
    );
}

#[test]
fn test_styling_interp_class_interpolations() {
    run_styling_golden_test(
        "interpolations",
        "class_interpolations",
        "class_interpolations.ts",
    );
}

// 4. host_bindings
#[test]
fn test_styling_host_multiple_dynamic() {
    run_styling_golden_test("host_bindings", "multiple_dynamic", "multiple_dynamic.ts");
}

#[test]
fn test_styling_host_important() {
    run_styling_golden_test("host_bindings", "important", "important.ts");
}

#[test]
fn test_styling_host_multiple_directives() {
    run_styling_golden_test(
        "host_bindings",
        "multiple_directives",
        "multiple_directives.ts",
    );
}

#[test]
fn test_styling_host_css_custom_properties() {
    run_styling_golden_test(
        "host_bindings",
        "css_custom_properties",
        "css_custom_properties.ts",
    );
}

#[test]
fn test_styling_host_static_and_dynamic() {
    run_styling_golden_test(
        "host_bindings",
        "static_and_dynamic",
        "static_and_dynamic.ts",
    );
}

#[test]
fn test_styling_host_style_interpolation() {
    run_styling_golden_test(
        "host_bindings",
        "style_interpolation",
        "style_interpolation.ts",
    );
}

#[test]
fn test_styling_host_class_interpolation() {
    run_styling_golden_test(
        "host_bindings",
        "class_interpolation",
        "class_interpolation.ts",
    );
}

// 5. chaining
#[test]
fn test_styling_chaining_style_bindings() {
    run_styling_golden_test("chaining", "style_bindings", "style_bindings.ts");
}

#[test]
fn test_styling_chaining_break_different_instructions() {
    run_styling_golden_test(
        "chaining",
        "break_different_instructions",
        "break_different_instructions.ts",
    );
}

#[test]
fn test_styling_chaining_class_bindings() {
    run_styling_golden_test("chaining", "class_bindings", "class_bindings.ts");
}

#[test]
fn test_styling_chaining_host_bindings() {
    run_styling_golden_test("chaining", "host_bindings", "host_bindings.ts");
}

#[test]
fn test_styling_chaining_break_different_interpolation_instructions() {
    run_styling_golden_test(
        "chaining",
        "break_different_interpolation_instructions",
        "break_different_interpolation_instructions.ts",
    );
}

#[test]
fn test_styling_chaining_interpolations_equal_arity() {
    run_styling_golden_test(
        "chaining",
        "interpolations_equal_arity",
        "interpolations_equal_arity.ts",
    );
}

#[test]
fn test_styling_chaining_interpolations_different_arity() {
    run_styling_golden_test(
        "chaining",
        "interpolations_different_arity",
        "interpolations_different_arity.ts",
    );
}

#[test]
fn test_styling_chaining_mixed_bindings() {
    run_styling_golden_test("chaining", "mixed_bindings", "mixed_bindings.ts");
}

// 6. binding_slots
#[test]
fn test_styling_slots_host_binding_slots() {
    run_styling_golden_test(
        "binding_slots",
        "host_binding_slots",
        "host_binding_slots.ts",
    );
}

#[test]
fn test_styling_slots_directive_host_binding_slots() {
    run_styling_golden_test(
        "binding_slots",
        "directive_host_binding_slots",
        "directive_host_binding_slots.ts",
    );
}

#[test]
fn test_styling_slots_component_host_binding_slots() {
    run_styling_golden_test(
        "binding_slots",
        "component_host_binding_slots",
        "component_host_binding_slots.ts",
    );
}

// 7. mixed_style_and_class
#[test]
fn test_styling_mixed_multiple_elements() {
    run_styling_golden_test(
        "mixed_style_and_class",
        "multiple_elements",
        "multiple_elements.ts",
    );
}

#[test]
fn test_styling_mixed_pipe_bindings_slots() {
    run_styling_golden_test(
        "mixed_style_and_class",
        "pipe_bindings_slots",
        "pipe_bindings_slots.ts",
    );
}

#[test]
fn test_styling_mixed_pipe_bindings() {
    run_styling_golden_test("mixed_style_and_class", "pipe_bindings", "pipe_bindings.ts");
}

#[test]
fn test_styling_mixed_mixed() {
    run_styling_golden_test("mixed_style_and_class", "mixed", "mixed.ts");
}

// 8. component_styles
#[test]
fn test_styling_component_styles_encapsulation_default() {
    run_styling_golden_test(
        "component_styles",
        "encapsulation_default",
        "encapsulation_default.ts",
    );
}

#[test]
fn test_styling_component_styles_encapsulation_emulated() {
    run_styling_golden_test(
        "component_styles",
        "encapsulation_emulated",
        "encapsulation_emulated.ts",
    );
}

#[test]
fn test_styling_component_styles_encapsulation_none() {
    run_styling_golden_test(
        "component_styles",
        "encapsulation_none",
        "encapsulation_none.ts",
    );
}

#[test]
fn test_styling_component_styles_encapsulation_shadow_dom() {
    run_styling_golden_test(
        "component_styles",
        "encapsulation_shadow_dom",
        "encapsulation_shadow_dom.ts",
    );
}

#[test]
fn test_styling_component_styles_external_runtime_files() {
    run_styling_golden_test(
        "component_styles",
        "external_runtime_files",
        "external_runtime_files.ts",
    );
}

// 9. component_animations
#[test]
fn test_styling_component_animations_animation_host_bindings() {
    run_styling_golden_test(
        "component_animations",
        "animation_host_bindings",
        "animation_host_bindings.ts",
    );
}

#[test]
fn test_styling_component_animations_animation_listeners() {
    run_styling_golden_test(
        "component_animations",
        "animation_listeners",
        "animation_listeners.ts",
    );
}

#[test]
fn test_styling_component_animations_animation_property_bindings() {
    run_styling_golden_test(
        "component_animations",
        "animation_property_bindings",
        "animation_property_bindings.ts",
    );
}

#[test]
fn test_styling_component_animations_metadata() {
    run_styling_golden_test("component_animations", "metadata", "metadata.ts");
}

#[test]
fn test_styling_component_animations_metadata_empty() {
    run_styling_golden_test(
        "component_animations",
        "metadata_empty",
        "metadata_empty.ts",
    );
}

// 10. invalid
#[test]
fn test_styling_invalid_individual_class_binding() {
    let base_path =
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_styling/invalid/individual_class_binding";
    let _ = &base_path;
    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");
    if golden_md.trim().is_empty() {
        return;
    }
    run_styling_golden_test(
        "invalid",
        "individual_class_binding",
        "individual_class_binding.ts",
    );
}

fn run_bindings_golden_test(sub_suite: &str, dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_bindings/{}/{}",
        sub_suite, dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

fn run_bindings_single_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_bindings/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

// ============================================================================
// r3_view_compiler_bindings: order_bindings
// ============================================================================

#[test]
fn test_bindings_order_bindings() {
    run_bindings_single_golden_test("order_bindings", "order_bindings.ts");
}

// ============================================================================
// r3_view_compiler_bindings: control_bindings
// ============================================================================

#[test]
fn test_bindings_control_bindings() {
    run_bindings_golden_test(
        "control_bindings",
        "control_bindings",
        "control_bindings.ts",
    );
}

#[test]
fn test_bindings_control_radio_bindings() {
    run_bindings_golden_test("control_bindings", "radio_bindings", "radio_bindings.ts");
}

// ============================================================================
// r3_view_compiler_bindings: non_bindable_behavior
// ============================================================================

#[test]
fn test_bindings_non_bindable_no_child_elements() {
    run_bindings_golden_test(
        "non_bindable_behavior",
        "no_child_elements",
        "no_child_elements.ts",
    );
}

#[test]
fn test_bindings_non_bindable_local_ref_on_host() {
    run_bindings_golden_test(
        "non_bindable_behavior",
        "local_ref_on_host",
        "local_ref_on_host.ts",
    );
}

#[test]
fn test_bindings_non_bindable_property_bindings_and_listeners() {
    run_bindings_golden_test(
        "non_bindable_behavior",
        "property_bindings_and_listeners",
        "property_bindings_and_listeners.ts",
    );
}

#[test]
fn test_bindings_non_bindable_local_ref_on_nested() {
    run_bindings_golden_test(
        "non_bindable_behavior",
        "local_ref_on_nested",
        "local_ref_on_nested.ts",
    );
}

// ============================================================================
// r3_view_compiler_bindings: text_bindings
// ============================================================================

#[test]
fn test_bindings_text_interpolation() {
    run_bindings_golden_test("text_bindings", "interpolation", "interpolation.ts");
}

// ============================================================================
// r3_view_compiler_bindings: attribute_bindings
// ============================================================================

#[test]
fn test_bindings_attribute_chain_multiple_bindings() {
    run_bindings_golden_test(
        "attribute_bindings",
        "chain_multiple_bindings",
        "chain_multiple_bindings.ts",
    );
}

#[test]
fn test_bindings_attribute_chain_multiple_bindings_for_multiple_elements() {
    run_bindings_golden_test(
        "attribute_bindings",
        "chain_multiple_bindings_for_multiple_elements",
        "chain_multiple_bindings_for_multiple_elements.ts",
    );
}

#[test]
fn test_bindings_attribute_chain_multiple_bindings_mixed() {
    run_bindings_golden_test(
        "attribute_bindings",
        "chain_multiple_bindings_mixed",
        "chain_multiple_bindings_mixed.ts",
    );
}

#[test]
fn test_bindings_attribute_chain_multiple_bindings_with_child_elements() {
    run_bindings_golden_test(
        "attribute_bindings",
        "chain_multiple_bindings_with_child_elements",
        "chain_multiple_bindings_with_child_elements.ts",
    );
}

#[test]
fn test_bindings_attribute_chain_multiple_single_interpolation() {
    run_bindings_golden_test(
        "attribute_bindings",
        "chain_multiple_single_interpolation",
        "chain_multiple_single_interpolation.ts",
    );
}

#[test]
fn test_bindings_attribute_chain_bindings_with_interpolations() {
    run_bindings_golden_test(
        "attribute_bindings",
        "chain_bindings_with_interpolations",
        "chain_bindings_with_interpolations.ts",
    );
}

#[test]
fn test_bindings_attribute_duplicate_bindings() {
    run_bindings_golden_test(
        "attribute_bindings",
        "duplicate_bindings",
        "duplicate_bindings.ts",
    );
}

#[test]
fn test_bindings_attribute_exclude_bindings_from_consts() {
    run_bindings_golden_test(
        "attribute_bindings",
        "exclude_bindings_from_consts",
        "exclude_bindings_from_consts.ts",
    );
}

#[test]
fn test_bindings_attribute_interpolated_attributes() {
    run_bindings_golden_test(
        "attribute_bindings",
        "interpolated_attributes",
        "interpolated_attributes.ts",
    );
}

// ============================================================================
// r3_view_compiler_bindings: property_bindings
// ============================================================================

#[test]
fn test_bindings_property_aria_dom_properties() {
    run_bindings_golden_test(
        "property_bindings",
        "aria_dom_properties",
        "aria_dom_properties.ts",
    );
}

#[test]
fn test_bindings_property_aria_properties() {
    run_bindings_golden_test("property_bindings", "aria_properties", "aria_properties.ts");
}

#[test]
fn test_bindings_property_bind() {
    run_bindings_golden_test("property_bindings", "bind", "bind.ts");
}

#[test]
fn test_bindings_property_chain_bindings_with_interpolations() {
    run_bindings_golden_test(
        "property_bindings",
        "chain_bindings_with_interpolations",
        "chain_bindings_with_interpolations.ts",
    );
}

#[test]
fn test_bindings_property_chain_multiple_bindings() {
    run_bindings_golden_test(
        "property_bindings",
        "chain_multiple_bindings",
        "chain_multiple_bindings.ts",
    );
}

#[test]
fn test_bindings_property_chain_multiple_bindings_for_multiple_elements() {
    run_bindings_golden_test(
        "property_bindings",
        "chain_multiple_bindings_for_multiple_elements",
        "chain_multiple_bindings_for_multiple_elements.ts",
    );
}

#[test]
fn test_bindings_property_chain_multiple_bindings_mixed() {
    run_bindings_golden_test(
        "property_bindings",
        "chain_multiple_bindings_mixed",
        "chain_multiple_bindings_mixed.ts",
    );
}

#[test]
fn test_bindings_property_chain_multiple_bindings_with_child_elements() {
    run_bindings_golden_test(
        "property_bindings",
        "chain_multiple_bindings_with_child_elements",
        "chain_multiple_bindings_with_child_elements.ts",
    );
}

#[test]
fn test_bindings_property_chain_ngtemplate_bindings() {
    run_bindings_golden_test(
        "property_bindings",
        "chain_ngtemplate_bindings",
        "chain_ngtemplate_bindings.ts",
    );
}

#[test]
fn test_bindings_property_chain_synthetic_bindings() {
    run_bindings_golden_test(
        "property_bindings",
        "chain_synthetic_bindings",
        "chain_synthetic_bindings.ts",
    );
}

#[test]
fn test_bindings_property_interpolated_properties() {
    run_bindings_golden_test(
        "property_bindings",
        "interpolated_properties",
        "interpolated_properties.ts",
    );
}

#[test]
fn test_bindings_property_interpolation() {
    run_bindings_golden_test("property_bindings", "interpolation", "interpolation.ts");
}

#[test]
fn test_bindings_property_mixed_one_way_two_way_property_order() {
    run_bindings_golden_test(
        "property_bindings",
        "mixed_one_way_two_way_property_order",
        "mixed_one_way_two_way_property_order.ts",
    );
}

#[test]
fn test_bindings_property_sanitization() {
    run_bindings_golden_test("property_bindings", "sanitization", "sanitization.ts");
}

#[test]
fn test_bindings_property_special_property_remapping_dom_property() {
    run_bindings_golden_test(
        "property_bindings",
        "special_property_remapping_dom_property",
        "special_property_remapping_dom_property.ts",
    );
}

#[test]
fn test_bindings_property_special_property_remapping_property() {
    run_bindings_golden_test(
        "property_bindings",
        "special_property_remapping_property",
        "special_property_remapping_property.ts",
    );
}

#[test]
fn test_bindings_property_synthetic_bindings_and_listeners_on_structural() {
    run_bindings_golden_test(
        "property_bindings",
        "synthetic_bindings_and_listeners_on_structural",
        "synthetic_bindings_and_listeners_on_structural.ts",
    );
}

#[test]
fn test_bindings_property_temporary_variables() {
    run_bindings_golden_test(
        "property_bindings",
        "temporary_variables",
        "temporary_variables.ts",
    );
}

#[test]
fn test_bindings_property_temporary_variables_use_null() {
    run_bindings_golden_test(
        "property_bindings",
        "temporary_variables_use_null",
        "temporary_variables_use_null.ts",
    );
}

// ============================================================================
// r3_view_compiler_bindings: host_bindings
// ============================================================================

#[test]
fn test_bindings_host_aria_bindings() {
    run_bindings_golden_test("host_bindings", "aria_bindings", "aria_bindings.ts");
}

#[test]
fn test_bindings_host_chain_attribute_bindings_all() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_attribute_bindings_all",
        "chain_attribute_bindings_all.ts",
    );
}

#[test]
fn test_bindings_host_chain_attribute_bindings_mixed() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_attribute_bindings_mixed",
        "chain_attribute_bindings_mixed.ts",
    );
}

#[test]
fn test_bindings_host_chain_multiple_attribute_bindings() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_multiple_attribute_bindings",
        "chain_multiple_attribute_bindings.ts",
    );
}

#[test]
fn test_bindings_host_chain_multiple_listeners() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_multiple_listeners",
        "chain_multiple_listeners.ts",
    );
}

#[test]
fn test_bindings_host_chain_multiple_property_bindings() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_multiple_property_bindings",
        "chain_multiple_property_bindings.ts",
    );
}

#[test]
fn test_bindings_host_chain_property_bindings_all() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_property_bindings_all",
        "chain_property_bindings_all.ts",
    );
}

#[test]
fn test_bindings_host_chain_property_bindings_mixed() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_property_bindings_mixed",
        "chain_property_bindings_mixed.ts",
    );
}

#[test]
fn test_bindings_host_chain_synthetic_listeners() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_synthetic_listeners",
        "chain_synthetic_listeners.ts",
    );
}

#[test]
fn test_bindings_host_chain_synthetic_listeners_mixed() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_synthetic_listeners_mixed",
        "chain_synthetic_listeners_mixed.ts",
    );
}

#[test]
fn test_bindings_host_chain_synthetic_properties() {
    run_bindings_golden_test(
        "host_bindings",
        "chain_synthetic_properties",
        "chain_synthetic_properties.ts",
    );
}

#[test]
fn test_bindings_host_deceptive_attrs() {
    run_bindings_golden_test("host_bindings", "deceptive_attrs", "deceptive_attrs.ts");
}

#[test]
fn test_bindings_host_host_attribute_bindings() {
    run_bindings_golden_test(
        "host_bindings",
        "host_attribute_bindings",
        "host_attribute_bindings.ts",
    );
}

#[test]
fn test_bindings_host_host_attributes() {
    run_bindings_golden_test("host_bindings", "host_attributes", "host_attributes.ts");
}

#[test]
fn test_bindings_host_host_attributes_with_classes_and_styles() {
    run_bindings_golden_test(
        "host_bindings",
        "host_attributes_with_classes_and_styles",
        "host_attributes_with_classes_and_styles.ts",
    );
}

#[test]
fn test_bindings_host_host_bindings() {
    run_bindings_golden_test("host_bindings", "host_bindings", "host_bindings.ts");
}

#[test]
fn test_bindings_host_host_bindings_primitive_names() {
    run_bindings_golden_test(
        "host_bindings",
        "host_bindings_primitive_names",
        "host_bindings_primitive_names.ts",
    );
}

#[test]
fn test_bindings_host_host_bindings_quoted_names() {
    run_bindings_golden_test(
        "host_bindings",
        "host_bindings_quoted_names",
        "host_bindings_quoted_names.ts",
    );
}

#[test]
fn test_bindings_host_host_bindings_with_pure_functions() {
    run_bindings_golden_test(
        "host_bindings",
        "host_bindings_with_pure_functions",
        "host_bindings_with_pure_functions.ts",
    );
}

#[test]
fn test_bindings_host_host_bindings_with_temporaries() {
    run_bindings_golden_test(
        "host_bindings",
        "host_bindings_with_temporaries",
        "host_bindings_with_temporaries.ts",
    );
}

#[test]
fn test_bindings_host_host_bindings_with_temporaries_use_null() {
    run_bindings_golden_test(
        "host_bindings",
        "host_bindings_with_temporaries_use_null",
        "host_bindings_with_temporaries_use_null.ts",
    );
}

#[test]
fn test_bindings_host_host_class_bindings_with_temporaries() {
    run_bindings_golden_test(
        "host_bindings",
        "host_class_bindings_with_temporaries",
        "host_class_bindings_with_temporaries.ts",
    );
}

#[test]
fn test_bindings_host_host_dollar_any() {
    run_bindings_golden_test("host_bindings", "host_dollar_any", "host_dollar_any.ts");
}

#[test]
fn test_bindings_host_host_listeners() {
    run_bindings_golden_test("host_bindings", "host_listeners", "host_listeners.ts");
}

#[test]
fn test_bindings_host_host_style_bindings_with_temporaries() {
    run_bindings_golden_test(
        "host_bindings",
        "host_style_bindings_with_temporaries",
        "host_style_bindings_with_temporaries.ts",
    );
}

#[test]
fn test_bindings_host_host_with_ts_expression_node() {
    run_bindings_golden_test(
        "host_bindings",
        "host_with_ts_expression_node",
        "host_with_ts_expression_node.ts",
    );
}

#[test]
fn test_bindings_host_sanitization() {
    run_bindings_golden_test("host_bindings", "sanitization", "sanitization.ts");
}

#[test]
fn test_bindings_host_security_sensitive_constant_attributes() {
    run_bindings_golden_test(
        "host_bindings",
        "security_sensitive_constant_attributes",
        "security_sensitive_constant_attributes.ts",
    );
}

#[test]
fn test_bindings_host_security_sensitive_style_bindings() {
    run_bindings_golden_test(
        "host_bindings",
        "security_sensitive_style_bindings",
        "security_sensitive_style_bindings.ts",
    );
}

fn run_r3_view_compiler_golden_test(sub_path: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler/{}",
        sub_path
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, sub_path);
}

#[test]
fn test_r3_view_compiler_safe_access_deep() {
    run_r3_view_compiler_golden_test("safe_access/safe_access_deep", "safe_access_deep.ts");
}

#[test]
fn test_r3_view_compiler_safe_access_deep_use_null() {
    run_r3_view_compiler_golden_test(
        "safe_access/safe_access_deep_use_null",
        "safe_access_deep_use_null.ts",
    );
}

#[test]
fn test_r3_view_compiler_safe_access_non_null() {
    run_r3_view_compiler_golden_test(
        "safe_access/safe_access_non_null",
        "safe_access_non_null.ts",
    );
}

#[test]
fn test_r3_view_compiler_safe_access_non_null_use_null() {
    run_r3_view_compiler_golden_test(
        "safe_access/safe_access_non_null_use_null",
        "safe_access_non_null_use_null.ts",
    );
}

#[test]
fn test_r3_view_compiler_safe_access_temporaries() {
    run_r3_view_compiler_golden_test(
        "safe_access/safe_access_temporaries",
        "safe_access_temporaries.ts",
    );
}

#[test]
fn test_r3_view_compiler_safe_access_temporaries_use_null() {
    run_r3_view_compiler_golden_test(
        "safe_access/safe_access_temporaries_use_null",
        "safe_access_temporaries_use_null.ts",
    );
}

#[test]
fn test_r3_view_compiler_safe_call() {
    run_r3_view_compiler_golden_test("safe_access/safe_call", "safe_call.ts");
}

#[test]
fn test_r3_view_compiler_safe_call_use_null() {
    run_r3_view_compiler_golden_test("safe_access/safe_call_use_null", "safe_call_use_null.ts");
}

#[test]
fn test_r3_view_compiler_safe_keyed_read() {
    run_r3_view_compiler_golden_test("safe_access/safe_keyed_read", "safe_keyed_read.ts");
}

#[test]
fn test_r3_view_compiler_safe_keyed_read_use_null() {
    run_r3_view_compiler_golden_test(
        "safe_access/safe_keyed_read_use_null",
        "safe_keyed_read_use_null.ts",
    );
}

#[test]
fn test_r3_view_compiler_safe_method_call() {
    run_r3_view_compiler_golden_test("safe_access/safe_method_call", "safe_method_call.ts");
}

#[test]
fn test_r3_view_compiler_safe_method_call_use_null() {
    run_r3_view_compiler_golden_test(
        "safe_access/safe_method_call_use_null",
        "safe_method_call_use_null.ts",
    );
}

#[test]
fn test_r3_view_compiler_hello_world() {
    run_r3_view_compiler_golden_test("hello_world/test", "test.ts");
}

#[test]
fn test_r3_view_compiler_interpolations() {
    run_r3_view_compiler_golden_test("interpolations/test", "test.ts");
}

#[test]
fn test_r3_view_compiler_todo_example() {
    run_r3_view_compiler_golden_test("todo_example", "todo_example.ts");
}

#[test]
fn test_r3_view_compiler_any_basic_any_cast() {
    run_r3_view_compiler_golden_test("any/basic_any_cast", "basic_any_cast.ts");
}

#[test]
fn test_r3_view_compiler_any_this_any_access() {
    run_r3_view_compiler_golden_test("any/this_any_access", "this_any_access.ts");
}

#[test]
fn test_r3_view_compiler_nullish_coalescing_interpolation() {
    run_r3_view_compiler_golden_test(
        "nullish_coalescing/nullish_coalescing_interpolation",
        "nullish_coalescing_interpolation.ts",
    );
}

#[test]
fn test_r3_view_compiler_nullish_coalescing_property() {
    run_r3_view_compiler_golden_test(
        "nullish_coalescing/nullish_coalescing_property",
        "nullish_coalescing_property.ts",
    );
}

#[test]
fn test_r3_view_compiler_nullish_coalescing_parens() {
    run_r3_view_compiler_golden_test(
        "nullish_coalescing/nullish_coalescing_parens",
        "nullish_coalescing_parens.ts",
    );
}

#[test]
fn test_r3_view_compiler_nullish_coalescing_parens_use_null() {
    run_r3_view_compiler_golden_test(
        "nullish_coalescing/nullish_coalescing_parens_use_null",
        "nullish_coalescing_parens_use_null.ts",
    );
}

#[test]
fn test_r3_view_compiler_nullish_coalescing_host() {
    run_r3_view_compiler_golden_test(
        "nullish_coalescing/nullish_coalescing_host",
        "nullish_coalescing_host.ts",
    );
}

#[test]
fn test_r3_view_compiler_operators() {
    run_r3_view_compiler_golden_test("operators", "operators.ts");
}

#[test]
fn test_r3_view_compiler_operators_use_null() {
    run_r3_view_compiler_golden_test("operators_use_null", "operators_use_null.ts");
}

#[test]
fn test_r3_view_compiler_animations_animate_enter_with_binding() {
    run_r3_view_compiler_golden_test(
        "animations/animate_enter_with_binding",
        "animate_enter_with_binding.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_enter_with_event_host_bindings() {
    run_r3_view_compiler_golden_test(
        "animations/animate_enter_with_event_host_bindings",
        "animate_enter_with_event_host_bindings.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_enter_with_event_listener() {
    run_r3_view_compiler_golden_test(
        "animations/animate_enter_with_event_listener",
        "animate_enter_with_event_listener.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_enter_with_string() {
    run_r3_view_compiler_golden_test(
        "animations/animate_enter_with_string",
        "animate_enter_with_string.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_enter_with_string_host_bindings() {
    run_r3_view_compiler_golden_test(
        "animations/animate_enter_with_string_host_bindings",
        "animate_enter_with_string_host_bindings.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_enter_with_structural_directive() {
    run_r3_view_compiler_golden_test(
        "animations/animate_enter_with_structural_directive",
        "animate_enter_with_structural_directive.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_leave_with_binding() {
    run_r3_view_compiler_golden_test(
        "animations/animate_leave_with_binding",
        "animate_leave_with_binding.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_leave_with_event_host_bindings() {
    run_r3_view_compiler_golden_test(
        "animations/animate_leave_with_event_host_bindings",
        "animate_leave_with_event_host_bindings.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_leave_with_event_listener() {
    run_r3_view_compiler_golden_test(
        "animations/animate_leave_with_event_listener",
        "animate_leave_with_event_listener.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_leave_with_string() {
    run_r3_view_compiler_golden_test(
        "animations/animate_leave_with_string",
        "animate_leave_with_string.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_leave_with_string_host_bindings() {
    run_r3_view_compiler_golden_test(
        "animations/animate_leave_with_string_host_bindings",
        "animate_leave_with_string_host_bindings.ts",
    );
}

#[test]
fn test_r3_view_compiler_animations_animate_prefix_with_event_listener() {
    run_r3_view_compiler_golden_test(
        "animations/animate_prefix_with_event_listener",
        "animate_prefix_with_event_listener.ts",
    );
}

#[test]
fn test_r3_view_compiler_legacy_animations_static_animation_attribute() {
    run_r3_view_compiler_golden_test(
        "legacy_animations/static_animation_attribute",
        "static_animation_attribute.ts",
    );
}

#[test]
fn test_r3_view_compiler_legacy_animations_duplicate_animation_listeners() {
    run_r3_view_compiler_golden_test(
        "legacy_animations/duplicate_animation_listeners",
        "duplicate_animation_listeners.ts",
    );
}

fn run_arrow_functions_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_arrow_functions/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .or_else(|_| read_test_file(&format!("{}/golden.md", base_path)))
        .or_else(|_| fs::read_to_string(format!("{}/golden.md", base_path)))
        .expect("Failed to read golden.opt.md or golden.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

fn run_value_composition_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/value_composition/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .or_else(|_| read_test_file(&format!("{}/golden.md", base_path)))
        .or_else(|_| fs::read_to_string(format!("{}/golden.md", base_path)))
        .expect("Failed to read golden.opt.md or golden.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_arrow_function_top_level_context() {
    run_arrow_functions_golden_test(
        "arrow_function_top_level_context",
        "arrow_function_top_level_context.ts",
    );
}

#[test]
fn test_arrow_function_no_context() {
    run_arrow_functions_golden_test("arrow_function_no_context", "arrow_function_no_context.ts");
}

#[test]
fn test_arrow_function_this_access() {
    run_arrow_functions_golden_test(
        "arrow_function_this_access",
        "arrow_function_this_access.ts",
    );
}

#[test]
fn test_arrow_function_let_nested() {
    run_arrow_functions_golden_test("arrow_function_let_nested", "arrow_function_let_nested.ts");
}

#[test]
fn test_arrow_function_nested_listeners() {
    run_arrow_functions_golden_test(
        "arrow_function_nested_listeners",
        "arrow_function_nested_listeners.ts",
    );
}

#[test]
fn test_arrow_function_defined_let() {
    run_arrow_functions_golden_test(
        "arrow_function_defined_let",
        "arrow_function_defined_let.ts",
    );
}

#[test]
fn test_arrow_function_host_binding() {
    run_arrow_functions_golden_test(
        "arrow_function_host_binding",
        "arrow_function_host_binding.ts",
    );
}

#[test]
fn test_arrow_function_host_listener() {
    run_arrow_functions_golden_test(
        "arrow_function_host_listener",
        "arrow_function_host_listener.ts",
    );
}

#[test]
fn test_arrow_function_pure_return_values() {
    run_arrow_functions_golden_test(
        "arrow_function_pure_return_values",
        "arrow_function_pure_return_values.ts",
    );
}

#[test]
fn test_arrow_function_inside_pure_value() {
    run_arrow_functions_golden_test(
        "arrow_function_inside_pure_value",
        "arrow_function_inside_pure_value.ts",
    );
}

#[test]
fn test_arrow_function_dollar_event() {
    run_arrow_functions_golden_test(
        "arrow_function_dollar_event",
        "arrow_function_dollar_event.ts",
    );
}

#[test]
fn test_arrow_function_loop_variables() {
    run_arrow_functions_golden_test(
        "arrow_function_loop_variables",
        "arrow_function_loop_variables.ts",
    );
}

#[test]
fn test_arrow_function_pipe() {
    run_arrow_functions_golden_test("arrow_function_pipe", "arrow_function_pipe.ts");
}

#[test]
fn test_arrow_function_safe_access() {
    run_arrow_functions_golden_test(
        "arrow_function_safe_access",
        "arrow_function_safe_access.ts",
    );
}

#[test]
fn test_arrow_function_safe_access_use_null() {
    run_arrow_functions_golden_test(
        "arrow_function_safe_access_use_null",
        "arrow_function_safe_access_use_null.ts",
    );
}

#[test]
fn test_arrow_function_safe_access_nested_views() {
    run_arrow_functions_golden_test(
        "arrow_function_safe_access_nested_views",
        "arrow_function_safe_access_nested_views.ts",
    );
}

#[test]
fn test_arrow_function_safe_access_nested_views_use_null() {
    run_arrow_functions_golden_test(
        "arrow_function_safe_access_nested_views_use_null",
        "arrow_function_safe_access_nested_views_use_null.ts",
    );
}

#[test]
fn test_arrow_function_returning_arrow_function_no_context() {
    run_arrow_functions_golden_test(
        "arrow_function_returning_arrow_function_no_context",
        "arrow_function_returning_arrow_function_no_context.ts",
    );
}

#[test]
fn test_arrow_function_returning_arrow_function_top_level_context() {
    run_arrow_functions_golden_test(
        "arrow_function_returning_arrow_function_top_level_context",
        "arrow_function_returning_arrow_function_top_level_context.ts",
    );
}

#[test]
fn test_arrow_function_returning_arrow_function_nested_context() {
    run_arrow_functions_golden_test(
        "arrow_function_returning_arrow_function_nested_context",
        "arrow_function_returning_arrow_function_nested_context.ts",
    );
}

// Value composition tests
#[test]
fn test_value_composition_array_literal_spread() {
    run_value_composition_golden_test("array_literal_spread", "array_literal_spread.ts");
}

#[test]
fn test_value_composition_array_literals() {
    run_value_composition_golden_test("array_literals", "array_literals.ts");
}

#[test]
fn test_value_composition_array_literals_many() {
    run_value_composition_golden_test("array_literals_many", "array_literals_many.ts");
}

#[test]
fn test_value_composition_call_rest() {
    run_value_composition_golden_test("call_rest", "call_rest.ts");
}

#[test]
fn test_value_composition_complex_selectors() {
    run_value_composition_golden_test("complex_selectors", "complex_selectors.ts");
}

#[test]
fn test_value_composition_directives() {
    run_value_composition_golden_test("directives", "directives.ts");
}

#[test]
fn test_value_composition_dollar_escape() {
    run_value_composition_golden_test("dollar_escape", "dollar_escape.ts");
}

#[test]
fn test_value_composition_id_selector() {
    run_value_composition_golden_test("id_selector", "id_selector.ts");
}

#[test]
fn test_value_composition_literal_nested_expression() {
    run_value_composition_golden_test("literal_nested_expression", "literal_nested_expression.ts");
}

#[test]
fn test_value_composition_no_selector() {
    run_value_composition_golden_test("no_selector", "no_selector.ts");
}

#[test]
fn test_value_composition_number_separator() {
    run_value_composition_golden_test("number_separator", "number_separator.ts");
}

#[test]
fn test_value_composition_object_literal_spread() {
    run_value_composition_golden_test("object_literal_spread", "object_literal_spread.ts");
}

#[test]
fn test_value_composition_object_literals() {
    run_value_composition_golden_test("object_literals", "object_literals.ts");
}

#[test]
fn test_value_composition_regular_expression_with_global_flag() {
    run_value_composition_golden_test(
        "regular_expression_with_global_flag",
        "regular_expression_with_global_flag.ts",
    );
}

#[test]
fn test_value_composition_regular_expression_with_sticky_flag() {
    run_value_composition_golden_test(
        "regular_expression_with_sticky_flag",
        "regular_expression_with_sticky_flag.ts",
    );
}

#[test]
fn test_value_composition_regular_expression_without_global_flag() {
    run_value_composition_golden_test(
        "regular_expression_without_global_flag",
        "regular_expression_without_global_flag.ts",
    );
}

#[test]
fn test_value_composition_structural_directives() {
    run_value_composition_golden_test("structural_directives", "structural_directives.ts");
}

#[test]
fn test_value_composition_tagged_template_literals() {
    run_value_composition_golden_test("tagged_template_literals", "tagged_template_literals.ts");
}

#[test]
fn test_value_composition_template_literals() {
    run_value_composition_golden_test("template_literals", "template_literals.ts");
}

#[test]
fn test_value_composition_view_tokens_di() {
    run_value_composition_golden_test("view_tokens_di", "view_tokens_di.ts");
}

fn run_listener_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_listener/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_listener_component_listener() {
    run_listener_golden_test("component_listener", "component_listener.ts");
}

#[test]
fn test_listener_cross_element_chained_listeners() {
    run_listener_golden_test(
        "cross_element_chained_listeners",
        "cross_element_chained_listeners.ts",
    );
}

#[test]
fn test_listener_element_listener() {
    run_listener_golden_test("element_listener", "element_listener.ts");
}

#[test]
fn test_listener_embedded_view_listener_context() {
    run_listener_golden_test(
        "embedded_view_listener_context",
        "embedded_view_listener_context.ts",
    );
}

#[test]
fn test_listener_event_arg_host_listener_implicit_meaning() {
    run_listener_golden_test(
        "event_arg_host_listener_implicit_meaning",
        "event_arg_host_listener_implicit_meaning.ts",
    );
}

#[test]
fn test_listener_event_arg_listener_implicit_meaning() {
    run_listener_golden_test(
        "event_arg_listener_implicit_meaning",
        "event_arg_listener_implicit_meaning.ts",
    );
}

#[test]
fn test_listener_event_explicit_access() {
    run_listener_golden_test("event_explicit_access", "event_explicit_access.ts");
}

#[test]
fn test_listener_event_host_explicit_access() {
    run_listener_golden_test(
        "event_host_explicit_access",
        "event_host_explicit_access.ts",
    );
}

#[test]
fn test_listener_event_in_property_binding() {
    run_listener_golden_test("event_in_property_binding", "event_in_property_binding.ts");
}

#[test]
fn test_listener_has_event_arg_host_listener() {
    run_listener_golden_test(
        "has_event_arg_host_listener",
        "has_event_arg_host_listener.ts",
    );
}

#[test]
fn test_listener_host_listener_property() {
    run_listener_golden_test("host_listener_property", "host_listener_property.ts");
}

#[test]
fn test_listener_implicit_receiver_keyed_write_inside_template() {
    run_listener_golden_test(
        "implicit_receiver_keyed_write_inside_template",
        "implicit_receiver_keyed_write_inside_template.ts",
    );
}

#[test]
fn test_listener_listener_unused_let() {
    run_listener_golden_test("listener_unused_let", "listener_unused_let.ts");
}

#[test]
fn test_listener_local_ref_before_listener() {
    run_listener_golden_test("local_ref_before_listener", "local_ref_before_listener.ts");
}

#[test]
fn test_listener_mixed_one_way_two_way_listener_order() {
    run_listener_golden_test(
        "mixed_one_way_two_way_listener_order",
        "mixed_one_way_two_way_listener_order.ts",
    );
}

#[test]
fn test_listener_multiple_statements() {
    run_listener_golden_test("multiple_statements", "multiple_statements.ts");
}

#[test]
fn test_listener_nested_two_way() {
    run_listener_golden_test("nested_two_way", "nested_two_way.ts");
}

#[test]
fn test_listener_no_event_arg_host_listener() {
    run_listener_golden_test(
        "no_event_arg_host_listener",
        "no_event_arg_host_listener.ts",
    );
}

#[test]
fn test_listener_no_event_arg_listener() {
    run_listener_golden_test("no_event_arg_listener", "no_event_arg_listener.ts");
}

#[test]
fn test_listener_same_element_chained_listeners() {
    run_listener_golden_test(
        "same_element_chained_listeners",
        "same_element_chained_listeners.ts",
    );
}

#[test]
fn test_listener_shared_snapshot_listeners() {
    run_listener_golden_test("shared_snapshot_listeners", "shared_snapshot_listeners.ts");
}

#[test]
fn test_listener_simple_two_way() {
    run_listener_golden_test("simple_two_way", "simple_two_way.ts");
}

#[test]
fn test_listener_template_chained_listeners() {
    run_listener_golden_test(
        "template_chained_listeners",
        "template_chained_listeners.ts",
    );
}

#[test]
fn test_listener_two_way_binding_to_signal_loop_variable() {
    run_listener_golden_test(
        "two_way_binding_to_signal_loop_variable",
        "two_way_binding_to_signal_loop_variable.ts",
    );
}

#[test]
fn test_listener_two_way_to_any() {
    run_listener_golden_test("two_way_to_any", "two_way_to_any.ts");
}

fn run_r3_view_compiler_template_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_template/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_template_attr_binding_on_structural_inside_ng_template() {
    run_r3_view_compiler_template_golden_test(
        "attr_binding_on_structural_inside_ng_template",
        "attr_binding_on_structural_inside_ng_template.ts",
    );
}

#[test]
fn test_template_create_many_elements() {
    run_r3_view_compiler_template_golden_test("create_many_elements", "create_many_elements.ts");
}

#[test]
fn test_template_implicit_receiver() {
    run_r3_view_compiler_template_golden_test("implicit_receiver", "implicit_receiver.ts");
}

#[test]
fn test_template_nested_template_context() {
    run_r3_view_compiler_template_golden_test(
        "nested_template_context",
        "nested_template_context.ts",
    );
}

#[test]
fn test_template_nested_template_context_many_bindings() {
    run_r3_view_compiler_template_golden_test(
        "nested_template_context_many_bindings",
        "nested_template_context_many_bindings.ts",
    );
}

#[test]
fn test_template_nested_ternary_operation() {
    run_r3_view_compiler_template_golden_test(
        "nested_ternary_operation",
        "nested_ternary_operation.ts",
    );
}

#[test]
fn test_template_nested_ternary_operation_use_null() {
    run_r3_view_compiler_template_golden_test(
        "nested_ternary_operation_use_null",
        "nested_ternary_operation_use_null.ts",
    );
}

#[test]
fn test_template_ng_for_context_in_attr_binding() {
    run_r3_view_compiler_template_golden_test(
        "ng_for_context_in_attr_binding",
        "ng_for_context_in_attr_binding.ts",
    );
}

#[test]
fn test_template_ng_for_context_variables() {
    run_r3_view_compiler_template_golden_test(
        "ng_for_context_variables",
        "ng_for_context_variables.ts",
    );
}

#[test]
fn test_template_ng_for_parent_context_variables() {
    run_r3_view_compiler_template_golden_test(
        "ng_for_parent_context_variables",
        "ng_for_parent_context_variables.ts",
    );
}

#[test]
fn test_template_ng_template() {
    run_r3_view_compiler_template_golden_test("ng_template", "ng_template.ts");
}

#[test]
fn test_template_ng_template_bindings() {
    run_r3_view_compiler_template_golden_test("ng_template_bindings", "ng_template_bindings.ts");
}

#[test]
fn test_template_ng_template_implicit() {
    run_r3_view_compiler_template_golden_test("ng_template_implicit", "ng_template_implicit.ts");
}

#[test]
fn test_template_ng_template_interpolated_prop() {
    run_r3_view_compiler_template_golden_test(
        "ng_template_interpolated_prop",
        "ng_template_interpolated_prop.ts",
    );
}

#[test]
fn test_template_ng_template_interpolated_prop_with_structural_directive() {
    run_r3_view_compiler_template_golden_test(
        "ng_template_interpolated_prop_with_structural_directive",
        "ng_template_interpolated_prop_with_structural_directive.ts",
    );
}

#[test]
fn test_template_ng_template_local_ref() {
    run_r3_view_compiler_template_golden_test("ng_template_local_ref", "ng_template_local_ref.ts");
}

#[test]
fn test_template_ng_template_output() {
    run_r3_view_compiler_template_golden_test("ng_template_output", "ng_template_output.ts");
}

#[test]
fn test_template_self_closing_structural_directives() {
    run_r3_view_compiler_template_golden_test(
        "self_closing_structural_directives",
        "self_closing_structural_directives.ts",
    );
}

#[test]
fn test_template_self_closing_tags() {
    run_r3_view_compiler_template_golden_test("self_closing_tags", "self_closing_tags.ts");
}

#[test]
fn test_template_self_closing_tags_nested() {
    run_r3_view_compiler_template_golden_test(
        "self_closing_tags_nested",
        "self_closing_tags_nested.ts",
    );
}

#[test]
fn test_template_shorthand_property_declaration() {
    run_r3_view_compiler_template_golden_test(
        "shorthand_property_declaration",
        "shorthand_property_declaration.ts",
    );
}

#[test]
fn test_template_template_binding_pipe() {
    run_r3_view_compiler_template_golden_test("template_binding_pipe", "template_binding_pipe.ts");
}

#[test]
fn test_template_template_context_skip() {
    run_r3_view_compiler_template_golden_test("template_context_skip", "template_context_skip.ts");
}

#[test]
fn test_template_template_with_structural_directive() {
    run_r3_view_compiler_template_golden_test(
        "template_with_structural_directive",
        "template_with_structural_directive.ts",
    );
}

#[test]
fn test_template_unique_listener_function_names() {
    run_r3_view_compiler_template_golden_test(
        "unique_listener_function_names",
        "unique_listener_function_names.ts",
    );
}

#[test]
fn test_template_unique_template_function_names() {
    run_r3_view_compiler_template_golden_test(
        "unique_template_function_names",
        "unique_template_function_names.ts",
    );
}

#[test]
fn test_template_unique_template_function_names_ng_content() {
    run_r3_view_compiler_template_golden_test(
        "unique_template_function_names_ng_content",
        "unique_template_function_names_ng_content.ts",
    );
}

fn run_elements_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/elements/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_elements_empty_ng_container() {
    run_elements_golden_test("empty_ng-container", "empty_ng-container.ts");
}

#[test]
fn test_elements_ng_container() {
    run_elements_golden_test("ng-container", "ng-container.ts");
}

#[test]
fn test_elements_class_style_bindings() {
    run_elements_golden_test("class_style_bindings", "class_style_bindings.ts");
}

#[test]
fn test_elements_deduplicate_attributes() {
    run_elements_golden_test("deduplicate_attributes", "deduplicate_attributes.ts");
}

#[test]
fn test_elements_dom() {
    run_elements_golden_test("dom", "dom.ts");
}

#[test]
fn test_elements_host_binding_pure_functions() {
    run_elements_golden_test(
        "host_binding_pure_functions",
        "host_binding_pure_functions.ts",
    );
}

#[test]
fn test_elements_iframe_attrs() {
    run_elements_golden_test("iframe_attrs", "iframe_attrs.ts");
}

#[test]
fn test_elements_mathml() {
    run_elements_golden_test("mathml", "mathml.ts");
}

#[test]
fn test_elements_namespace() {
    run_elements_golden_test("namespace", "namespace.ts");
}

#[test]
fn test_elements_namespace_attr() {
    run_elements_golden_test("namespace_attr", "namespace_attr.ts");
}

#[test]
fn test_elements_properties() {
    run_elements_golden_test("properties", "properties.ts");
}

#[test]
fn test_elements_property_pure_functions() {
    run_elements_golden_test("property_pure_functions", "property_pure_functions.ts");
}

#[test]
fn test_elements_security_sensitive_constant_attributes() {
    run_elements_golden_test(
        "security_sensitive_constant_attributes",
        "security_sensitive_constant_attributes.ts",
    );
}

#[test]
fn test_elements_svg() {
    run_elements_golden_test("svg", "svg.ts");
}

#[test]
fn test_elements_svg_embedded_view() {
    run_elements_golden_test("svg_embedded_view", "svg_embedded_view.ts");
}

fn run_content_projection_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/content_projection/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .or_else(|_| read_test_file(&format!("{}/golden.md", base_path)))
        .or_else(|_| fs::read_to_string(format!("{}/golden.md", base_path)))
        .expect("Failed to read golden.opt.md or golden.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_content_projection_root_template() {
    run_content_projection_golden_test("root_template", "root_template.ts");
}

#[test]
fn test_content_projection_root_and_nested() {
    run_content_projection_golden_test("root_and_nested", "root_and_nested.ts");
}

#[test]
fn test_content_projection_multiple_wildcards() {
    run_content_projection_golden_test("multiple_wildcards", "multiple_wildcards.ts");
}

#[test]
fn test_content_projection_project_as_ng_content() {
    run_content_projection_golden_test("project_as_ng_content", "project_as_ng_content.ts");
}

#[test]
fn test_content_projection_ng_content_fallback() {
    run_content_projection_golden_test("ng_content_fallback", "ng_content_fallback.ts");
}

#[test]
fn test_content_projection_nested_template() {
    run_content_projection_golden_test("nested_template", "nested_template.ts");
}

#[test]
fn test_content_projection_ng_project_as_attribute() {
    run_content_projection_golden_test("ng_project_as_attribute", "ng_project_as_attribute.ts");
}

#[test]
fn test_content_projection_ng_content_with_structural_dir() {
    run_content_projection_golden_test(
        "ng_content_with_structural_dir",
        "ng_content_with_structural_dir.ts",
    );
}

#[test]
fn test_content_projection_ng_project_as_selector() {
    run_content_projection_golden_test("ng_project_as_selector", "ng_project_as_selector.ts");
}

#[test]
fn test_content_projection_ng_project_as_compound_selector() {
    run_content_projection_golden_test(
        "ng_project_as_compound_selector",
        "ng_project_as_compound_selector.ts",
    );
}

fn run_template_variables_golden_test(dir_name: &str, file_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/template_variables/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .or_else(|_| read_test_file(&format!("{}/golden.md", base_path)))
        .or_else(|_| fs::read_to_string(format!("{}/golden.md", base_path)))
        .expect("Failed to read golden.opt.md or golden.md");

    let source_file_path = format!("/{}", file_name);
    let out_file_path = format!("/out/{}", file_name);

    let source_code = extract_file_from_md(&source_md, &source_file_path);
    let expected_code = extract_file_from_md(&golden_md, &out_file_path);

    let options = extract_transform_options(&source_md);
    let transformed =
        ng_transform::transform_component_file_with_options(source_code, file_name, options)
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

    assert_tokens_match(&transformed, expected_code, dir_name);
}

#[test]
fn test_template_variables_for_of() {
    run_template_variables_golden_test("for_of", "for_of.ts");
}

#[test]
fn test_template_variables_let_variable_and_reference() {
    run_template_variables_golden_test(
        "let_variable_and_reference",
        "let_variable_and_reference.ts",
    );
}

#[test]
fn test_template_variables_parent_template_variable() {
    run_template_variables_golden_test("parent_template_variable", "parent_template_variable.ts");
}

#[test]
fn test_template_variables_svg_embedded_view() {
    run_template_variables_golden_test("svg_embedded_view", "svg_embedded_view.ts");
}

fn run_r3_view_compiler_deferred_golden_test(dir_name: &str) {
    let base_path = format!(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_deferred/{}",
        dir_name
    );
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_md = read_test_file(&format!("{}/golden.opt.md", base_path))
        .expect("Failed to read golden.opt.md");

    let options = extract_transform_options(&source_md);

    for line in golden_md.lines() {
        if line.starts_with("# /out/") && !line.ends_with(".ngtypecheck.ts") {
            let out_file_marker = line.trim_start_matches("# ").trim();
            let file_name = out_file_marker.trim_start_matches("/out/");
            let source_file_path = format!("/{}", file_name);

            let source_code = extract_file_from_md(&source_md, &source_file_path);
            let expected_code = extract_file_from_md(&golden_md, out_file_marker);

            let transformed = ng_transform::transform_component_file_with_options(
                source_code,
                file_name,
                options.clone(),
            )
            .unwrap_or_else(|e| panic!("transform_component_file failed for {}: {}", file_name, e));

            assert_tokens_match(
                &transformed,
                expected_code,
                &format!("{}/{}", dir_name, file_name),
            );
        }
    }
}

#[test]
fn test_deferred_with_external_deps() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_external_deps");
}

#[test]
fn test_deferred_defer_default_deps() {
    run_r3_view_compiler_deferred_golden_test("defer_default_deps");
}

#[test]
fn test_deferred_defer_deps() {
    run_r3_view_compiler_deferred_golden_test("defer_deps");
}

#[test]
fn test_deferred_defer_hydrate_order() {
    run_r3_view_compiler_deferred_golden_test("defer_hydrate_order");
}

#[test]
fn test_deferred_defer_multiple_hydrate_single_activator() {
    run_r3_view_compiler_deferred_golden_test("defer_multiple_hydrate_single_activator");
}

#[test]
fn test_deferred_defer_nested_hydrate() {
    run_r3_view_compiler_deferred_golden_test("defer_nested_hydrate");
}

#[test]
fn test_deferred_defer_with_hydrate_triggers() {
    run_r3_view_compiler_deferred_golden_test("defer_with_hydrate_triggers");
}

#[test]
fn test_deferred_hydrate_on_viewport_with_options() {
    run_r3_view_compiler_deferred_golden_test("deferred_hydrate_on_viewport_with_options");
}

#[test]
fn test_deferred_interaction_parent_view_trigger() {
    run_r3_view_compiler_deferred_golden_test("deferred_interaction_parent_view_trigger");
}

#[test]
fn test_deferred_interaction_placeholder_trigger() {
    run_r3_view_compiler_deferred_golden_test("deferred_interaction_placeholder_trigger");
}

#[test]
fn test_deferred_interaction_same_view_trigger() {
    run_r3_view_compiler_deferred_golden_test("deferred_interaction_same_view_trigger");
}

#[test]
fn test_deferred_on_idle_with_timeout() {
    run_r3_view_compiler_deferred_golden_test("deferred_on_idle_with_timeout");
}

#[test]
fn test_deferred_on_viewport_with_options() {
    run_r3_view_compiler_deferred_golden_test("deferred_on_viewport_with_options");
}

#[test]
fn test_deferred_prefetch_on_viewport_with_options() {
    run_r3_view_compiler_deferred_golden_test("deferred_prefetch_on_viewport_with_options");
}

#[test]
fn test_deferred_when_with_pipe() {
    run_r3_view_compiler_deferred_golden_test("deferred_when_with_pipe");
}

#[test]
fn test_deferred_with_duplicate_external_dep() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_duplicate_external_dep");
}

#[test]
fn test_deferred_with_implicit_triggers() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_implicit_triggers");
}

#[test]
fn test_deferred_with_loading_params() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_loading_params");
}

#[test]
fn test_deferred_with_local_deps() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_local_deps");
}

#[test]
fn test_deferred_with_placeholder_params() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_placeholder_params");
}

#[test]
fn test_deferred_with_prefetch_triggers() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_prefetch_triggers");
}

#[test]
fn test_deferred_with_triggers() {
    run_r3_view_compiler_deferred_golden_test("deferred_with_triggers");
}

#[test]
fn test_deferred_without_deps_followed_by_one_with() {
    run_r3_view_compiler_deferred_golden_test("deferred_without_deps_followed_by_one_with");
}

#[test]
fn test_deferred_lazy_with_blocks() {
    run_r3_view_compiler_deferred_golden_test("lazy_with_blocks");
}

fn run_golden_suite_test(base_suite_path: &str, dir_name: &str) {
    let base_path = format!("{}/{}", base_suite_path, dir_name);
    let _ = &base_path;

    let source_md =
        read_test_file(&format!("{}/source.md", base_path)).expect("Failed to read source.md");

    let golden_opt_md = read_test_file(&format!("{}/golden.opt.md", base_path));
    // A case pinned only by `golden.md` is compiled the way that golden was: in local mode.
    let local = golden_opt_md.is_err();
    let golden_md = golden_opt_md
        .or_else(|_| read_test_file(&format!("{}/golden.md", base_path)))
        .or_else(|_| fs::read_to_string(format!("{}/golden.md", base_path)))
        .expect("Failed to read golden.opt.md or golden.md");

    let options = extract_transform_options(&source_md);

    for line in golden_md.lines() {
        if line.starts_with("# /out/") && !line.ends_with(".ngtypecheck.ts") {
            let out_file_marker = line.trim_start_matches("# ").trim();
            let file_name = out_file_marker.trim_start_matches("/out/");
            let source_file_path = format!("/{}", file_name);

            let source_code = extract_file_from_md(&source_md, &source_file_path);
            let expected_code = extract_file_from_md(&golden_md, out_file_marker);

            let transform = if local {
                ng_transform::transform_component_file_local_with_options
            } else {
                ng_transform::transform_component_file_with_options
            };
            let transformed =
                transform(source_code, file_name, options.clone()).unwrap_or_else(|e| {
                    panic!("transform_component_file failed for {}: {}", file_name, e)
                });

            assert_tokens_match(
                &transformed,
                expected_code,
                &format!("{}/{}", dir_name, file_name),
            );
        }
    }
}

#[test]
fn test_dom_only_instruction_set() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_dom_only",
        "dom_only_instruction_set",
    );
}

#[test]
fn test_lifecycle_hooks() {
    run_golden_suite_test("tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/lifecycle_hooks", "lifecycle_hooks");
}

#[test]
fn test_lifecycle_hooks_local_reference() {
    run_golden_suite_test("tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/lifecycle_hooks", "local_reference");
}

#[test]
fn test_lifecycle_hooks_local_reference_and_context_variables() {
    run_golden_suite_test("tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/lifecycle_hooks", "local_reference_and_context_variables");
}

#[test]
fn test_lifecycle_hooks_local_reference_nested() {
    run_golden_suite_test("tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/lifecycle_hooks", "local_reference_nested");
}

#[test]
fn test_r3_view_compiler_input_outputs_component() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_input_outputs",
        "component",
    );
}

#[test]
fn test_r3_view_compiler_input_outputs_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_input_outputs",
        "directive",
    );
}

#[test]
fn test_r3_view_compiler_input_outputs_input_transform() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_input_outputs",
        "input_transform",
    );
}

#[test]
fn test_model_inputs_model_component_definition() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/model_inputs",
        "model_component_definition",
    );
}

#[test]
fn test_model_inputs_model_directive_definition() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/model_inputs",
        "model_directive_definition",
    );
}

#[test]
fn test_model_inputs_mixed_model_types() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/model_inputs",
        "mixed_model_types",
    );
}

#[test]
fn test_output_function_output_in_component() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/output_function",
        "output_in_component",
    );
}

#[test]
fn test_output_function_output_in_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/output_function",
        "output_in_directive",
    );
}

#[test]
fn test_output_function_mixed_variants() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/output_function",
        "mixed_variants",
    );
}

#[test]
fn test_signal_inputs_input_component_definition() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_inputs",
        "input_component_definition",
    );
}

#[test]
fn test_signal_inputs_input_directive_definition() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_inputs",
        "input_directive_definition",
    );
}

#[test]
fn test_signal_inputs_mixed_input_types() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_inputs",
        "mixed_input_types",
    );
}

#[test]
fn test_signal_inputs_transform_not_captured() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_inputs",
        "transform_not_captured",
    );
}

#[test]
fn test_signal_inputs_complex_transform_functions() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_inputs",
        "complex_transform_functions",
    );
}

#[test]
fn test_signal_queries_query_in_component() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_queries",
        "query_in_component",
    );
}

#[test]
fn test_signal_queries_query_in_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_queries",
        "query_in_directive",
    );
}

#[test]
fn test_signal_queries_mixed_query_variants() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/signal_queries",
        "mixed_query_variants",
    );
}

#[test]
fn test_queries_content_query_for_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "content_query_for_directive",
    );
}

#[test]
fn test_queries_content_query_for_local_ref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "content_query_for_local_ref",
    );
}

#[test]
fn test_queries_content_query_forward_ref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "content_query_forward_ref",
    );
}

#[test]
fn test_queries_content_query_read_token() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "content_query_read_token",
    );
}

#[test]
fn test_queries_query_with_emit_distinct_changes_only() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "query_with_emit_distinct_changes_only",
    );
}

#[test]
fn test_queries_static_content_query() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "static_content_query",
    );
}

#[test]
fn test_queries_static_view_query() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "static_view_query",
    );
}

#[test]
fn test_queries_view_query_for_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "view_query_for_directive",
    );
}

#[test]
fn test_queries_view_query_for_local_ref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "view_query_for_local_ref",
    );
}

#[test]
fn test_queries_view_query_forward_ref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "view_query_forward_ref",
    );
}

#[test]
fn test_queries_view_query_read_token() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/queries",
        "view_query_read_token",
    );
}

#[test]
fn test_r3_view_compiler_providers_providers_feature_no_providers() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_providers",
        "providers_feature_no_providers",
    );
}

#[test]
fn test_r3_view_compiler_providers_providers_feature_providers_and_view_providers() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_providers",
        "providers_feature_providers_and_view_providers",
    );
}

#[test]
fn test_r3_view_compiler_providers_providers_feature_providers_only() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_providers",
        "providers_feature_providers_only",
    );
}

#[test]
fn test_r3_view_compiler_providers_providers_feature_view_providers_only() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_providers",
        "providers_feature_view_providers_only",
    );
}

// -----------------------------------------------------------------------------
// DI Suite
// -----------------------------------------------------------------------------

#[test]
fn test_r3_view_compiler_di_di_ctor_overload() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "ctor_overload",
    );
}

#[test]
fn test_r3_view_compiler_di_di_component_factory() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "component_factory",
    );
}

#[test]
fn test_r3_view_compiler_di_di_injectable_factory() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "injectable_factory",
    );
}

#[test]
fn test_r3_view_compiler_di_di_pipe_and_injectable() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "pipe_and_injectable",
    );
}

#[test]
fn test_r3_view_compiler_di_di_providedin_forwardref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "providedin_forwardref",
    );
}

#[test]
fn test_r3_view_compiler_di_di_useclass_forwardref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "useclass_forwardref",
    );
}

#[test]
fn test_r3_view_compiler_di_di_useclass_with_deps() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "useclass_with_deps",
    );
}

#[test]
fn test_r3_view_compiler_di_di_useclass_without_deps() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "useclass_without_deps",
    );
}

#[test]
fn test_r3_view_compiler_di_di_usefactory_with_deps() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "usefactory_with_deps",
    );
}

#[test]
fn test_r3_view_compiler_di_di_usefactory_without_deps() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_di/di",
        "usefactory_without_deps",
    );
}

#[test]
fn test_injected_annotations() {
    run_golden_suite_test("test/golden", "injected_annotations");
}

#[test]
fn test_di_dynamic_attributes() {
    run_golden_suite_test("test/golden", "di_dynamic_attributes");
}

#[test]
fn test_di_nullable_union() {
    run_golden_suite_test("test/golden", "di_nullable_union");
}

#[test]
fn test_di_namespace_core_token() {
    run_golden_suite_test("test/golden", "di_namespace_core_token");
}

// -----------------------------------------------------------------------------
// Service Decorator Suite
// -----------------------------------------------------------------------------

#[test]
fn test_service_decorator_basic_service() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/service_decorator",
        "basic_service",
    );
}

#[test]
fn test_service_decorator_explicitly_provided_service() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/service_decorator",
        "explicitly_provided_service",
    );
}

#[test]
fn test_service_decorator_generic_service() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/service_decorator",
        "generic_service",
    );
}

#[test]
fn test_service_decorator_not_provided_service() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/service_decorator",
        "not_provided_service",
    );
}

#[test]
fn test_service_decorator_service_with_factory() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/service_decorator",
        "service_with_factory",
    );
}

#[test]
fn test_basic_service() {
    run_golden_suite_test("test/golden", "basic_service");
}

#[test]
fn test_service_factory() {
    run_golden_suite_test("test/golden", "service_factory");
}

#[test]
fn test_service_not_provided() {
    run_golden_suite_test("test/golden", "service_not_provided");
}

// -----------------------------------------------------------------------------
// Host Directives Suite
// -----------------------------------------------------------------------------

#[test]
fn test_r3_view_compiler_directives_host_directives_basic_host_directives() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/host_directives",
        "basic_host_directives",
    );
}

#[test]
fn test_r3_view_compiler_directives_host_directives_chained_host_directives() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/host_directives",
        "chained_host_directives",
    );
}

#[test]
fn test_r3_view_compiler_directives_host_directives_forward_ref_host_directives() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/host_directives",
        "forward_ref_host_directives",
    );
}

#[test]
fn test_r3_view_compiler_directives_host_directives_host_directives_with_host_aliases() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/host_directives",
        "host_directives_with_host_aliases",
    );
}

#[test]
fn test_r3_view_compiler_directives_host_directives_host_directives_with_inputs_outputs() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/host_directives",
        "host_directives_with_inputs_outputs",
    );
}

#[test]
fn test_host_directives_forward_ref() {
    run_golden_suite_test("test/golden", "host_directives_forward_ref");
}

// -----------------------------------------------------------------------------
// Directive Matching Suite
// -----------------------------------------------------------------------------

#[test]
fn test_r3_view_compiler_directives_matching_structural_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "structural_directive",
    );
}

#[test]
fn test_r3_view_compiler_directives_matching_ng_container_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "ng_container_directive",
    );
}

#[test]
fn test_r3_view_compiler_directives_matching_ng_template_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "ng_template_directive",
    );
}

#[test]
fn test_r3_view_compiler_directives_matching_ng_template_binding_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "ng_template_binding_directive",
    );
}

#[test]
fn test_r3_view_compiler_directives_matching_property_binding_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "property_binding_directive",
    );
}

#[test]
fn test_r3_view_compiler_directives_matching_output_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "output_directive",
    );
}

#[test]
fn test_r3_view_compiler_directives_matching_i18n_attribute_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "i18n_attribute_directive",
    );
}

#[test]
fn test_r3_view_compiler_directives_matching_i18n_prefix_attribute_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_directives/matching",
        "i18n_prefix_attribute_directive",
    );
}

#[test]
fn test_ng_modules_all_options() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "all_options",
    );
}

#[test]
fn test_ng_modules_basic_full() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "basic_full",
    );
}

#[test]
fn test_ng_modules_declarations() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "declarations",
    );
}

#[test]
fn test_ng_modules_empty_fields() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "empty_fields",
    );
}

#[test]
fn test_ng_modules_imports_exports() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "imports_exports",
    );
}

#[test]
fn test_ng_modules_inheritance() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "inheritance",
    );
}

#[test]
fn test_ng_modules_no_aot() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "no_aot",
    );
}

#[test]
fn test_ng_modules_providers() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "providers",
    );
}

#[test]
fn test_ng_modules_variable_providers() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/ng_modules",
        "variable_providers",
    );
}

#[test]
fn test_class_metadata_class_decorators() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/class_metadata",
        "class_decorators",
    );
}

#[test]
fn test_class_metadata_parameter_decorators() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/class_metadata",
        "parameter_decorators",
    );
}

#[test]
fn test_class_metadata_property_decorators() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/class_metadata",
        "property_decorators",
    );
}

#[test]
fn test_standalone_component() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "component",
    );
}

#[test]
fn test_standalone_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "directive",
    );
}

#[test]
fn test_standalone_foreign_component() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "foreign_component",
    );
}

#[test]
fn test_standalone_forward_ref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "forward_ref",
    );
}

#[test]
fn test_standalone_imports() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "imports",
    );
}

#[test]
fn test_standalone_module_optimization() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "module_optimization",
    );
}

#[test]
fn test_standalone_pipe() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "pipe",
    );
}

#[test]
fn test_standalone_recursive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/standalone",
        "recursive",
    );
}

// -----------------------------------------------------------------------------
// Components and Directives (Remaining)
// -----------------------------------------------------------------------------

#[test]
fn test_components_and_directives_abstract_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "abstract_directive",
    );
}

#[test]
fn test_components_and_directives_array_literals_null_vs_empty() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "array_literals_null_vs_empty",
    );
}

#[test]
fn test_components_and_directives_constant_array_literals() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "constant_array_literals",
    );
}

#[test]
fn test_components_and_directives_constant_object_literals() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "constant_object_literals",
    );
}

#[test]
fn test_components_and_directives_custom_decorator_es5() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "custom_decorator_es5",
    );
}

#[test]
fn test_components_and_directives_debug_info() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "debug_info",
    );
}

#[test]
fn test_components_and_directives_export_as() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "export_as",
    );
}

#[test]
fn test_components_and_directives_external_library_d() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "external_library.d",
    );
}

#[test]
fn test_components_and_directives_forward_referenced_directive() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "forward_referenced_directive",
    );
}

#[test]
fn test_components_and_directives_forward_referenced_pipe() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "forward_referenced_pipe",
    );
}

#[test]
fn test_components_and_directives_host_animate_enter() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "host_animate_enter",
    );
}

#[test]
fn test_components_and_directives_nested_component_definition() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "nested_component_definition",
    );
}

#[test]
fn test_components_and_directives_ng_template_empty_binding() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "ng_template_empty_binding",
    );
}

#[test]
fn test_components_and_directives_pipes_pipes() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/pipes",
        "pipes",
    );
}

#[test]
fn test_components_and_directives_pipes_nameless_pipe() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/pipes",
        "nameless_pipe",
    );
}

#[test]
fn test_components_and_directives_pipes_pipe_di_change_detector_ref() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives/pipes",
        "pipe_di_change_detector_ref",
    );
}

#[test]
fn test_components_and_directives_non_literal_template() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "non_literal_template",
    );
}

#[test]
fn test_components_and_directives_non_literal_template_with_concatenation() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "non_literal_template_with_concatenation",
    );
}

#[test]
fn test_components_and_directives_non_literal_template_with_substitution() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "non_literal_template_with_substitution",
    );
}

#[test]
fn test_components_and_directives_object_literals_null_vs_empty() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "object_literals_null_vs_empty",
    );
}

#[test]
fn test_components_and_directives_object_literals_null_vs_function() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "object_literals_null_vs_function",
    );
}

// ============================================================================
// Source Mapping Tests (25 non-i18n suites)
// ============================================================================

#[test]
fn test_source_mapping_external_escaped_chars() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/external_templates",
        "escaped_chars",
    );
}

#[test]
fn test_source_mapping_external_template() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/external_templates",
        "external_template",
    );
}

#[test]
fn test_source_mapping_external_extra_root_dir() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/external_templates",
        "extra_root_dir",
    );
}

#[test]
fn test_source_mapping_inline_escape_sequences() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "escape_sequences",
    );
}

#[test]
fn test_source_mapping_inline_input_binding_class() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "input_binding_class",
    );
}

#[test]
fn test_source_mapping_inline_input_binding_complex() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "input_binding_complex",
    );
}

#[test]
fn test_source_mapping_inline_input_binding_longhand() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "input_binding_longhand",
    );
}

#[test]
fn test_source_mapping_inline_input_binding_simple() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "input_binding_simple",
    );
}

#[test]
fn test_source_mapping_inline_interpolation_basic() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "interpolation_basic",
    );
}

#[test]
fn test_source_mapping_inline_interpolation_complex() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "interpolation_complex",
    );
}

#[test]
fn test_source_mapping_inline_interpolation_properties() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "interpolation_properties",
    );
}

#[test]
fn test_source_mapping_inline_interpolation_with_pipe() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "interpolation_with_pipe",
    );
}

#[test]
fn test_source_mapping_inline_ng_for_simple() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "ng_for_simple",
    );
}

#[test]
fn test_source_mapping_inline_ng_for_templated() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "ng_for_templated",
    );
}

#[test]
fn test_source_mapping_inline_ng_if_simple() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "ng_if_simple",
    );
}

#[test]
fn test_source_mapping_inline_ng_if_templated() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "ng_if_templated",
    );
}

#[test]
fn test_source_mapping_inline_output_binding_complex() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "output_binding_complex",
    );
}

#[test]
fn test_source_mapping_inline_output_binding_longhand() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "output_binding_longhand",
    );
}

#[test]
fn test_source_mapping_inline_output_binding_simple() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "output_binding_simple",
    );
}

#[test]
fn test_source_mapping_inline_projection() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "projection",
    );
}

#[test]
fn test_source_mapping_inline_simple_element() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "simple_element",
    );
}

#[test]
fn test_source_mapping_inline_two_way_binding_longhand() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "two_way_binding_longhand",
    );
}

#[test]
fn test_source_mapping_inline_two_way_binding_simple() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "two_way_binding_simple",
    );
}

#[test]
fn test_source_mapping_inline_update_mode() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "update_mode",
    );
}

#[test]
fn test_source_mapping_inline_void_element() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "void_element",
    );
}

#[test]
fn test_source_mapping_inline_i18n_message_simple() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "i18n_message_simple",
    );
}

#[test]
fn test_source_mapping_inline_i18n_message_placeholder() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "i18n_message_placeholder",
    );
}

#[test]
fn test_source_mapping_inline_i18n_message_placeholder_entities() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "i18n_message_placeholder_entities",
    );
}

#[test]
fn test_source_mapping_inline_i18n_message_element_whitespace() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "i18n_message_element_whitespace",
    );
}

#[test]
fn test_source_mapping_inline_i18n_message_interpolation_whitespace() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "i18n_message_interpolation_whitespace",
    );
}

#[test]
fn test_source_mapping_inline_i18n_message_container_tag() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/source_mapping/inline_templates",
        "i18n_message_container_tag",
    );
}

fn run_i18n_golden_test(category: &str, dir_name: &str) {
    run_golden_suite_test(
        &format!(
            "tests/fixtures/ngtsc_compliance/r3_view_compiler_i18n/{}",
            category
        ),
        dir_name,
    );
}

#[test]
fn test_i18n_nested_nodes_plain_text_messages() {
    run_i18n_golden_test("nested_nodes", "plain_text_messages");
}

#[test]
fn test_i18n_element_attributes_static_attributes() {
    run_i18n_golden_test("element_attributes", "static_attributes");
}

#[test]
fn test_i18n_element_attributes_empty_attributes() {
    run_i18n_golden_test("element_attributes", "empty_attributes");
}

#[test]
fn test_i18n_nested_nodes_comments_in_translated_text() {
    run_i18n_golden_test("nested_nodes", "comments_in_translated_text");
}

#[test]
fn test_i18n_nested_nodes_empty_content() {
    run_i18n_golden_test("nested_nodes", "empty_content");
}

#[test]
fn test_i18n_nested_nodes_escape_quotes() {
    run_i18n_golden_test("nested_nodes", "escape_quotes");
}

// Wave 8B-2: element_attributes
#[test]
fn test_i18n_element_attributes_bound_attributes() {
    run_i18n_golden_test("element_attributes", "bound_attributes");
}

#[test]
fn test_i18n_element_attributes_i18n_root_node() {
    run_i18n_golden_test("element_attributes", "i18n_root_node");
}

#[test]
fn test_i18n_element_attributes_interpolation_basic() {
    run_i18n_golden_test("element_attributes", "interpolation_basic");
}

#[test]
fn test_i18n_element_attributes_interpolation_complex_expressions() {
    run_i18n_golden_test("element_attributes", "interpolation_complex_expressions");
}

#[test]
fn test_i18n_element_attributes_interpolation_complex_expressions_use_null() {
    run_i18n_golden_test(
        "element_attributes",
        "interpolation_complex_expressions_use_null",
    );
}

#[test]
fn test_i18n_element_attributes_interpolation_nested_context() {
    run_i18n_golden_test("element_attributes", "interpolation_nested_context");
}

#[test]
fn test_i18n_element_attributes_invalid_i18n_meta() {
    run_i18n_golden_test("element_attributes", "invalid_i18n_meta");
}

#[test]
fn test_i18n_element_attributes_meaning_description() {
    run_i18n_golden_test("element_attributes", "meaning_description");
}

#[test]
fn test_i18n_element_attributes_ng_template_basic() {
    run_i18n_golden_test("element_attributes", "ng-template_basic");
}

#[test]
fn test_i18n_element_attributes_ng_template_interpolation() {
    run_i18n_golden_test("element_attributes", "ng-template_interpolation");
}

#[test]
fn test_i18n_element_attributes_ng_template_interpolation_structural() {
    run_i18n_golden_test("element_attributes", "ng-template_interpolation_structural");
}

#[test]
fn test_i18n_element_attributes_ng_template_structural() {
    run_i18n_golden_test("element_attributes", "ng-template_structural");
}

#[test]
fn test_i18n_element_attributes_static_attributes_structural() {
    run_i18n_golden_test("element_attributes", "static_attributes_structural");
}

// Wave 8B-2: self-closing_i18n_instructions
#[test]
fn test_i18n_self_closing_text_only_content() {
    run_i18n_golden_test("self-closing_i18n_instructions", "text_only_content");
}

#[test]
fn test_i18n_self_closing_icu_only() {
    run_i18n_golden_test("self-closing_i18n_instructions", "icu_only");
}

#[test]
fn test_i18n_self_closing_styles() {
    run_i18n_golden_test("self-closing_i18n_instructions", "styles");
}

#[test]
fn test_i18n_self_closing_ng_container_ng_template() {
    run_i18n_golden_test("self-closing_i18n_instructions", "ng-container_ng-template");
}

// Wave 8B-2: whitespace_preserving_mode
#[test]
fn test_i18n_whitespace_preserving_preserve_inner_content() {
    run_i18n_golden_test("whitespace_preserving_mode", "preserve_inner_content");
}

// Wave 8B-2: blocks
#[test]
fn test_i18n_blocks_conditional() {
    run_i18n_golden_test("blocks", "conditional");
}

#[test]
fn test_i18n_blocks_defer() {
    run_i18n_golden_test("blocks", "defer");
}

#[test]
fn test_i18n_blocks_for() {
    run_i18n_golden_test("blocks", "for");
}

#[test]
fn test_i18n_blocks_switch() {
    run_i18n_golden_test("blocks", "switch");
}

#[test]
fn test_components_and_directives_no_selector() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/components_and_directives",
        "no_selector",
    );
}

#[test]
fn test_i18n_es5_support_test() {
    run_i18n_golden_test("es5_support", "test");
}

#[test]
fn test_i18n_icu_and_i18n() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_i18n",
        "icu_and_i18n",
    );
}

#[test]
fn test_i18n_multiple_pipes() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_i18n",
        "multiple_pipes",
    );
}

#[test]
fn test_i18n_repeated_placeholder() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_i18n",
        "repeated_placeholder",
    );
}

#[test]
fn test_i18n_icu_logic_attribute_interpolation() {
    run_i18n_golden_test("icu_logic", "attribute_interpolation");
}

#[test]
fn test_i18n_icu_logic_bare_icu() {
    run_i18n_golden_test("icu_logic", "bare_icu");
}

#[test]
fn test_i18n_icu_logic_different_contexts() {
    run_i18n_golden_test("icu_logic", "different_contexts");
}

#[test]
fn test_i18n_icu_logic_escape_quotes() {
    run_i18n_golden_test("icu_logic", "escape_quotes");
}

#[test]
fn test_i18n_icu_logic_expressions() {
    run_i18n_golden_test("icu_logic", "expressions");
}

#[test]
fn test_i18n_icu_logic_html_content() {
    run_i18n_golden_test("icu_logic", "html_content");
}

#[test]
fn test_i18n_icu_logic_icu_only() {
    run_i18n_golden_test("icu_logic", "icu_only");
}

#[test]
fn test_i18n_icu_logic_icu_with_interpolations() {
    run_i18n_golden_test("icu_logic", "icu_with_interpolations");
}

#[test]
fn test_i18n_icu_logic_keyword_spaces() {
    run_i18n_golden_test("icu_logic", "keyword_spaces");
}

#[test]
fn test_i18n_icu_logic_metadata() {
    run_i18n_golden_test("icu_logic", "metadata");
}

#[test]
fn test_i18n_icu_logic_multiple_icus() {
    run_i18n_golden_test("icu_logic", "multiple_icus");
}

#[test]
fn test_i18n_icu_logic_named_interpolations() {
    run_i18n_golden_test("icu_logic", "named_interpolations");
}

#[test]
fn test_i18n_icu_logic_nested_icu_in_other_block() {
    run_i18n_golden_test("icu_logic", "nested_icu_in_other_block");
}

#[test]
fn test_i18n_icu_logic_nested_icus() {
    run_i18n_golden_test("icu_logic", "nested_icus");
}

#[test]
fn test_i18n_icu_logic_root_icu_with_elements() {
    run_i18n_golden_test("icu_logic", "root_icu_with_elements");
}

#[test]
fn test_i18n_icu_logic_shared_placeholder() {
    run_i18n_golden_test("icu_logic", "shared_placeholder");
}

#[test]
fn test_i18n_icu_logic_single_icu() {
    run_i18n_golden_test("icu_logic", "single_icu");
}

#[test]
fn test_i18n_line_ending_normalization_external_template_legacy_non_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "external_template_legacy_non_normalized",
    );
}

#[test]
fn test_i18n_line_ending_normalization_external_template_legacy_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "external_template_legacy_normalized",
    );
}

#[test]
fn test_i18n_line_ending_normalization_external_template_non_legacy_non_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "external_template_non_legacy_non_normalized",
    );
}

#[test]
fn test_i18n_line_ending_normalization_external_template_non_legacy_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "external_template_non_legacy_normalized",
    );
}

#[test]
fn test_i18n_line_ending_normalization_inline_template_legacy_non_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "inline_template_legacy_non_normalized",
    );
}

#[test]
fn test_i18n_line_ending_normalization_inline_template_legacy_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "inline_template_legacy_normalized",
    );
}

#[test]
fn test_i18n_line_ending_normalization_inline_template_non_legacy_non_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "inline_template_non_legacy_non_normalized",
    );
}

#[test]
fn test_i18n_line_ending_normalization_inline_template_non_legacy_normalized() {
    run_i18n_golden_test(
        "line_ending_normalization",
        "inline_template_non_legacy_normalized",
    );
}

#[test]
fn test_i18n_localize_legacy_message_ids_legacy_disabled() {
    run_i18n_golden_test("localize_legacy_message_ids", "legacy_disabled");
}

#[test]
fn test_i18n_localize_legacy_message_ids_legacy_enabled() {
    run_i18n_golden_test("localize_legacy_message_ids", "legacy_enabled");
}

#[test]
fn test_i18n_namespaces_foreign_object() {
    run_i18n_golden_test("namespaces", "foreign_object");
}

#[test]
fn test_i18n_namespaces_namespaced_div() {
    run_i18n_golden_test("namespaces", "namespaced_div");
}

#[test]
fn test_i18n_nested_nodes_backtick_quotes() {
    run_i18n_golden_test("nested_nodes", "backtick_quotes");
}

#[test]
fn test_i18n_nested_nodes_bindings_in_content() {
    run_i18n_golden_test("nested_nodes", "bindings_in_content");
}

#[test]
fn test_i18n_nested_nodes_directives() {
    run_i18n_golden_test("nested_nodes", "directives");
}

#[test]
fn test_i18n_nested_nodes_event_listeners() {
    run_i18n_golden_test("nested_nodes", "event_listeners");
}

#[test]
fn test_i18n_nested_nodes_i18n_after_binding() {
    run_i18n_golden_test("nested_nodes", "i18n_after_binding");
}

#[test]
fn test_i18n_nested_nodes_interpolation_complex_expressions() {
    run_i18n_golden_test("nested_nodes", "interpolation_complex_expressions");
}

#[test]
fn test_i18n_nested_nodes_last_elem_inside_i18n_block() {
    run_i18n_golden_test("nested_nodes", "last_elem_inside_i18n_block");
}

#[test]
fn test_i18n_nested_nodes_named_interpolations() {
    run_i18n_golden_test("nested_nodes", "named_interpolations");
}

#[test]
fn test_i18n_nested_nodes_nested_elements() {
    run_i18n_golden_test("nested_nodes", "nested_elements");
}

#[test]
fn test_i18n_nested_nodes_nested_elements_with_i18n_attributes() {
    run_i18n_golden_test("nested_nodes", "nested_elements_with_i18n_attributes");
}

#[test]
fn test_i18n_nested_nodes_nested_ng_content() {
    run_i18n_golden_test("nested_nodes", "nested_ng-content");
}

#[test]
fn test_i18n_nested_nodes_nested_templates() {
    run_i18n_golden_test("nested_nodes", "nested_templates");
}

#[test]
fn test_i18n_nested_nodes_nested_templates_context() {
    run_i18n_golden_test("nested_nodes", "nested_templates_context");
}

#[test]
fn test_i18n_nested_nodes_ng_content_with_i18n_children() {
    run_i18n_golden_test("nested_nodes", "ng_content_with_i18n_children");
}

#[test]
fn test_i18n_nested_nodes_self_closing() {
    run_i18n_golden_test("nested_nodes", "self_closing");
}

#[test]
fn test_i18n_ng_container_ng_template_bare_icus() {
    run_i18n_golden_test("ng-container_ng-template", "bare_icus");
}

#[test]
fn test_i18n_ng_container_ng_template_child_elements() {
    run_i18n_golden_test("ng-container_ng-template", "child_elements");
}

#[test]
fn test_i18n_ng_container_ng_template_duplicate_content() {
    run_i18n_golden_test("ng-container_ng-template", "duplicate_content");
}

#[test]
fn test_i18n_ng_container_ng_template_icus() {
    run_i18n_golden_test("ng-container_ng-template", "icus");
}

#[test]
fn test_i18n_ng_container_ng_template_nested_ng_container_const() {
    run_i18n_golden_test("ng-container_ng-template", "nested_ng-container_const");
}

#[test]
fn test_i18n_ng_container_ng_template_nested_templates() {
    run_i18n_golden_test("ng-container_ng-template", "nested_templates");
}

#[test]
fn test_i18n_ng_container_ng_template_ng_container_with_non_text_content() {
    run_i18n_golden_test(
        "ng-container_ng-template",
        "ng-container_with_non_text_content",
    );
}

#[test]
fn test_i18n_ng_container_ng_template_self_closing_ng_container() {
    run_i18n_golden_test("ng-container_ng-template", "self_closing_ng-container");
}

#[test]
fn test_i18n_ng_container_ng_template_self_closing_tags() {
    run_i18n_golden_test("ng-container_ng-template", "self_closing_tags");
}

#[test]
fn test_i18n_ng_container_ng_template_sibling_i18n_blocks() {
    run_i18n_golden_test("ng-container_ng-template", "sibling_i18n_blocks");
}

#[test]
fn test_i18n_ng_container_ng_template_single_ng_container() {
    run_i18n_golden_test("ng-container_ng-template", "single_ng-container");
}

#[test]
fn test_i18n_ng_container_ng_template_single_ng_template() {
    run_i18n_golden_test("ng-container_ng-template", "single_ng-template");
}

#[test]
fn test_i18n_ng_container_ng_template_structural_directives() {
    run_i18n_golden_test("ng-container_ng-template", "structural_directives");
}

#[test]
fn test_i18n_ng_container_ng_template_structural_directives_same_placeholder() {
    run_i18n_golden_test(
        "ng-container_ng-template",
        "structural_directives_same_placeholder",
    );
}

// Compliance cases added upstream (rebaseline on angular/angular main 78b6c53d48).

#[test]
fn test_class_metadata_parameter_unverified_type() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_compiler_compliance/class_metadata",
        "parameter_unverified_type",
    );
}

#[test]
fn test_value_composition_inline_object_literal_access() {
    run_value_composition_golden_test(
        "inline_object_literal_access",
        "inline_object_literal_access.ts",
    );
}

#[test]
fn test_if_namespaced_root_node_golden_parity() {
    run_control_flow_golden_test("if_namespaced_root_node", "if_namespaced_root_node.ts");
}

#[test]
fn test_deferred_defer_extends_clause() {
    run_r3_view_compiler_deferred_golden_test("defer_extends_clause");
}

#[test]
fn test_i18n_many_i18n_attributes() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_i18n",
        "many_i18n_attributes",
    );
}

#[test]
fn test_i18n_many_i18n_elements() {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_i18n",
        "many_i18n_elements",
    );
}

fn run_boundaries_golden_test(dir_name: &str) {
    run_golden_suite_test(
        "tests/fixtures/ngtsc_compliance/r3_view_compiler_boundaries",
        dir_name,
    );
}

#[test]
fn test_boundaries_basic() {
    run_boundaries_golden_test("basic");
}

#[test]
fn test_boundaries_error_declaration() {
    run_boundaries_golden_test("error_declaration");
}

#[test]
fn test_boundaries_multiple_error_blocks() {
    run_boundaries_golden_test("multiple_error_blocks");
}

#[test]
fn test_boundaries_nested() {
    run_boundaries_golden_test("nested");
}

#[test]
fn test_boundaries_retry_alias() {
    run_boundaries_golden_test("retry_alias");
}

#[test]
fn test_boundaries_retry_implicit() {
    run_boundaries_golden_test("retry_implicit");
}

#[test]
fn test_boundaries_when_condition() {
    run_boundaries_golden_test("when_condition");
}

/// Which of the tool's two pipeline modes a tool golden captures.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ToolMode {
    /// The pipeline's local (single-file) mode, captured in `golden.md`.
    Local,
    /// The pipeline's optimized (semantic) mode, captured in `golden.opt.md`.
    Optimized,
}

/// The golden markdown format's files, in order: a port of `parseMarkdownContent`
/// (`test/golden_markdown.ts`), which matches `/^# (.+)\n\s*```\w*\n([\s\S]*?)```/gm` and keeps
/// each file's content with trailing whitespace trimmed. Blank lines may separate a heading
/// from its fence.
fn parse_markdown_content(md: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    let mut pos = 0;
    while pos < md.len() {
        // `^` under the `m` flag: only at the start of the input or of a line.
        if pos > 0 && md.as_bytes()[pos - 1] != b'\n' {
            pos += md[pos..].find('\n').map_or(md.len() - pos, |n| n + 1);
            continue;
        }
        let Some((path, content, end)) = match_markdown_file(md, pos) else {
            pos += md[pos..].find('\n').map_or(md.len() - pos, |n| n + 1);
            continue;
        };
        files.push((path, content));
        pos = end;
    }
    files
}

/// Matches one `# <path>` heading and its fenced block at `start`, returning the path, the
/// trimmed content and the offset just past the closing fence.
fn match_markdown_file(md: &str, start: usize) -> Option<(String, String, usize)> {
    let rest = md[start..].strip_prefix("# ")?;
    let line_end = rest.find('\n')?;
    let path = &rest[..line_end];
    if path.is_empty() {
        return None;
    }
    let after_heading = &rest[line_end + 1..];
    let fence = after_heading.trim_start();
    let fence = fence.strip_prefix("```")?;
    let lang_len = fence
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(fence.len());
    let body = fence[lang_len..].strip_prefix('\n')?;
    let close = body.find("```")?;
    let end = md.len() - body.len() + close + 3;
    Some((
        path.trim().to_string(),
        body[..close].trim_end().to_string(),
        end,
    ))
}

/// The pipeline options `test/golden_cases.ts`'s `pipelineOptionsFor` gives `case` in `mode`:
/// whether the pipeline runs optimized. `duplicate_import_already_present` only reproduces under
/// optimization, so its `golden.md` holds optimized output.
fn tool_pipeline_optimizes(case: &str, mode: ToolMode) -> bool {
    mode == ToolMode::Optimized || case == "duplicate_import_already_present"
}

/// Resolves a `node_modules` directory containing built `@angular/{core,common}` `.d.ts` packages,
/// mirroring `resolveFixtureNodeModules` in `test/utils.ts`.
fn resolve_fixture_node_modules() -> Option<String> {
    static RESOLVED: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    RESOLVED
        .get_or_init(|| {
            if let Ok(override_path) = std::env::var("NGP_NODE_MODULES") {
                if !override_path.is_empty() {
                    return Some(override_path);
                }
            }

            let resolve_pkg = |pkg: &str| -> Option<std::path::PathBuf> {
                for var in ["RUNFILES_DIR", "TEST_SRCDIR"] {
                    if let Ok(runfiles) = std::env::var(var) {
                        for prefix in ["_main", "angular"] {
                            let candidate = std::path::Path::new(&runfiles)
                                .join(prefix)
                                .join("packages")
                                .join(pkg)
                                .join("npm_package");
                            if candidate.is_dir() {
                                return Some(candidate);
                            }
                        }
                    }
                }
                let cwd = std::env::current_dir().ok()?;
                for ancestor in cwd.ancestors() {
                    for bin in ["dist/bin", "bazel-bin"] {
                        let candidate = ancestor
                            .join(bin)
                            .join("packages")
                            .join(pkg)
                            .join("npm_package");
                        if candidate.is_dir() {
                            return Some(candidate);
                        }
                    }
                }
                None
            };

            if let Some(core_path) = resolve_pkg("core") {
                let tmp_root = std::env::var("TEST_TMPDIR")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|_| std::env::temp_dir());
                let synthetic = tmp_root.join(format!(
                    "ngp_rust_synthetic_node_modules_{}",
                    std::process::id()
                ));
                let angular_dir = synthetic.join("@angular");
                if fs::create_dir_all(&angular_dir).is_ok() {
                    #[cfg(unix)]
                    let _ = std::os::unix::fs::symlink(&core_path, angular_dir.join("core"));
                    if let Some(common_path) = resolve_pkg("common") {
                        #[cfg(unix)]
                        let _ =
                            std::os::unix::fs::symlink(&common_path, angular_dir.join("common"));
                    }
                    return Some(synthetic.to_string_lossy().into_owned());
                }
            }

            let cwd = std::env::current_dir().ok()?;
            cwd.ancestors()
                .find(|dir| {
                    let core = dir.join("node_modules").join("@angular").join("core");
                    core.join("index.d.ts").is_file()
                        || core.join("types").join("core.d.ts").is_file()
                })
                .map(|dir| dir.join("node_modules").to_string_lossy().into_owned())
        })
        .clone()
}

/// The pipeline options `tests/utils.ts`'s `runPipeline` derives from the case's
/// `tsconfig.json` (`angularCompilerOptions`, `compilerOptions` and `bazelOptions`) and passes
/// the `HybridCompiler`, layered over `options`.
fn apply_tool_tsconfig_options(
    case: &str,
    sources: &[(String, String)],
    mut options: ng_transform::TransformOptions,
) -> ng_transform::TransformOptions {
    let tsconfig = sources
        .iter()
        .find(|(path, _)| path.ends_with("tsconfig.json"))
        .unwrap_or_else(|| panic!("{case}: tsconfig.json must be provided in source files"));
    // `runPipeline` ignores a tsconfig that does not parse.
    let parsed: serde_json::Value = serde_json::from_str(&tsconfig.1).unwrap_or_default();
    let section = |name: &str| parsed.get(name).cloned().unwrap_or_default();
    let ng = section("angularCompilerOptions");
    let compiler = section("compilerOptions");
    let bazel = parsed
        .get("bazelOptions")
        .or_else(|| parsed.get("bazelOpts"))
        .cloned()
        .unwrap_or_default();
    let flag = |v: &serde_json::Value, key: &str| v.get(key).and_then(serde_json::Value::as_bool);

    options.is_closure_compiler_enabled = flag(&ng, "annotateForClosureCompiler") == Some(true)
        || flag(&bazel, "annotateForClosureCompiler") == Some(true)
        || flag(&bazel, "tsickle") == Some(true);
    options.emit_declaration_only = flag(&compiler, "emitDeclarationOnly") == Some(true)
        && flag(&ng, "_experimentalAllowEmitDeclarationOnly") == Some(true);
    options.only_publish_public_typings_for_ng_modules =
        flag(&ng, "onlyPublishPublicTypingsForNgModules") == Some(true);
    options.forbid_orphan_components = flag(&ng, "forbidOrphanComponents") == Some(true);
    options.support_jit_mode = flag(&ng, "supportJitMode");
    options.support_test_bed = flag(&ng, "supportTestBed");
    options.preserve_whitespaces = flag(&ng, "preserveWhitespaces");
    options.enable_i18n_legacy_message_id_format =
        flag(&ng, "enableI18nLegacyMessageIdFormat").unwrap_or(false);
    options.i18n_use_external_ids = flag(&ng, "i18nUseExternalIds");
    options.i18n_normalize_line_endings_in_icus =
        flag(&ng, "i18nNormalizeLineEndingsInICUs").unwrap_or(false);
    options.i18n_preserve_significant_whitespace =
        flag(&ng, "i18nPreserveWhitespaceForLegacyExtraction");
    options.legacy_optional_chaining = flag(&ng, "legacyOptionalChaining").unwrap_or(false);
    options.only_explicit_defer_dependency_imports =
        flag(&ng, "onlyExplicitDeferDependencyImports").unwrap_or(false);
    options.enable_template_source_locations =
        flag(&ng, "enableTemplateSourceLocations").unwrap_or(false);
    options.external_runtime_styles = flag(&ng, "externalRuntimeStyles").unwrap_or(false);
    options.enable_hmr = flag(&ng, "_enableHmr").unwrap_or(false);
    // `runPipeline` hands the `HybridCompiler` `compilerOptions.rootDirs`, which it resolves
    // against its `rootDir`, the tsconfig's directory.
    let tsconfig_dir = std::path::Path::new(&tsconfig.0)
        .parent()
        .unwrap_or(std::path::Path::new("/"));
    options.root_dirs = compiler
        .get("rootDirs")
        .and_then(serde_json::Value::as_array)
        .map(|dirs| {
            dirs.iter()
                .filter_map(|dir| dir.as_str())
                .map(|dir| tsconfig_dir.join(dir).to_string_lossy().into_owned())
                .collect()
        });
    // Resolve `@angular/{core,common}` from Bazel-built `npm_package`s (in runfiles or
    // `dist/bin/packages/*/npm_package`) or a built `node_modules`, mirroring
    // `resolveFixtureNodeModules` in `test/utils.ts`.
    options.node_modules_path_override = resolve_fixture_node_modules();
    // `pipelineOptionsFor`: `selectorless` needs the selectorless template parser.
    options.enable_selectorless = case == "selectorless";
    // `buildTypeCheckingConfig({strictTemplates: true, ...angularCompilerOptions})`: an unset
    // `strictTemplates` already means strict.
    options.type_checking =
        ng_transform::typecheck::tcb::TypeCheckingOptions::from_angular_compiler_options(&ng);
    // `verifyCompilerOptions({...tsconfigOptions, emitDeclarationOnly:
    // compilerOptions.emitDeclarationOnly})`.
    let mut verified = ng.as_object().cloned().unwrap_or_default();
    match compiler.get("emitDeclarationOnly") {
        Some(value) => verified.insert("emitDeclarationOnly".to_string(), value.clone()),
        None => verified.remove("emitDeclarationOnly"),
    };
    options.option_diagnostics = Some(ng_transform::compiler_options::verify_compiler_options(
        &serde_json::Value::Object(verified),
    ));
    options
}

/// The content `runPipeline` writes to `/out/<file>.ngtypecheck.ts`: the type-checking code,
/// followed by a comment listing the generator's diagnostics.
fn ngtypecheck_file_content(tcb: &ng_transform::TcbFileOutput) -> String {
    let mut content = tcb.code.clone();
    if !tcb.diagnostics.is_empty() {
        content.push_str("\n/* Diagnostics:\n");
        for diag in &tcb.diagnostics {
            content.push_str(&format!(
                " - ({}, {}) {}\n",
                diag.start, diag.end, diag.message
            ));
        }
        content.push_str("*/\n");
    }
    content
}

/// Every golden case directory under `test/golden` (a directory holding `source.md`), as a
/// path relative to `test/golden`, as `collectGoldenCases` walks the tree.
fn collect_golden_cases() -> Vec<String> {
    fn walk(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let mut dirs: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for sub in dirs {
            if sub.join("source.md").is_file() {
                out.push(
                    sub.strip_prefix(root)
                        .expect("under the root")
                        .to_string_lossy()
                        .into_owned(),
                );
            } else {
                walk(root, &sub, out);
            }
        }
    }
    let root = [
        "../../test/golden",
        "test/golden",
        "packages/compiler-cli/preprocessor/test/golden",
    ]
    .iter()
    .map(std::path::Path::new)
    .find(|p| p.is_dir())
    .expect("test/golden");
    let mut cases = Vec::new();
    walk(root, root, &mut cases);
    if let Some(comp_root) = [
        "tests/fixtures/ngtsc_compliance",
        "packages/compiler-cli/preprocessor/crates/ngrsc/tests/fixtures/ngtsc_compliance",
    ]
    .iter()
    .map(std::path::Path::new)
    .find(|p| p.is_dir())
    {
        let mut comp_cases = Vec::new();
        walk(comp_root, comp_root, &mut comp_cases);
        cases.extend(
            comp_cases
                .into_iter()
                .map(|c| format!("ngtsc_compliance/{c}")),
        );
    }
    cases
}

/// Why a golden's `.ngtypecheck.ts` cannot be compared the way the other outputs are, and the
/// comparison it gets instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NgtypecheckKnownFailure {
    /// The type check block is inlined into a copy of the component file, and Prettier reflowed
    /// the Angular template embedded in its `@Component({template: ...})` literal when it
    /// formatted the golden (it re-indents the HTML and self-closes void elements). The file is
    /// compared token for token with the contents of template literals left out.
    TemplateLiteralReflowed,
    /// An interpolation's text decodes an HTML entity to a non-ASCII character (`'&nbsp;'`).
    /// The expression parser measures the offsets of what follows it from the start of the
    /// decoded text: upstream in UTF-16 code units of that text, the parser here in its UTF-8
    /// bytes. Those offsets are not offsets into the template's file, so converting them against
    /// the file (as every other span is converted) cannot recover upstream's, and the span
    /// comments after the entity differ by the character's extra bytes. The file is compared
    /// token for token, without its comments.
    EntityDecodedExpressionOffsets,
}

/// Golden cases whose `.ngtypecheck.ts` outputs cannot be compared the way the other outputs
/// are, each with the reason and the comparison used instead. A listed case that passes the
/// regular comparison fails the test, so the list stays exact.
const NGTYPECHECK_KNOWN_FAILURES: &[(&str, NgtypecheckKnownFailure)] = &[
    (
        "ngtsc_compliance/r3_compiler_compliance/components_and_directives/content_projection/nested_template",
        NgtypecheckKnownFailure::TemplateLiteralReflowed,
    ),
    (
        "ngtsc_compliance/r3_compiler_compliance/components_and_directives/content_projection/root_and_nested",
        NgtypecheckKnownFailure::TemplateLiteralReflowed,
    ),
    (
        "ngtsc_compliance/r3_view_compiler_bindings/property_bindings/aria_properties",
        NgtypecheckKnownFailure::TemplateLiteralReflowed,
    ),
    (
        "ngtsc_compliance/r3_view_compiler_styling/component_animations/animation_listeners",
        NgtypecheckKnownFailure::TemplateLiteralReflowed,
    ),
    (
        "entities_decoding",
        NgtypecheckKnownFailure::EntityDecodedExpressionOffsets,
    ),
];

/// Compares a type-checking file under a [`NgtypecheckKnownFailure`]'s comparison.
fn assert_ngtypecheck_matches_known(
    actual: &str,
    expected: &str,
    kind: NgtypecheckKnownFailure,
    test_name: &str,
) {
    match kind {
        NgtypecheckKnownFailure::TemplateLiteralReflowed => {
            assert_reparses(actual, test_name);
            let blank = |tokens: Vec<Token>| -> Vec<Token> {
                tokens
                    .into_iter()
                    .map(|t| match t {
                        Token::TemplateStr(_) => Token::TemplateStr(String::new()),
                        t => t,
                    })
                    .collect()
            };
            if blank(tokenize(actual)) == blank(tokenize(expected)) {
                return;
            }
            let reprinted = |code: &str| reprint_tokens(code).map(blank);
            assert!(
                reprinted(actual).is_some() && reprinted(actual) == reprinted(expected),
                "{test_name}: tokens differ outside template literals"
            );
        }
        NgtypecheckKnownFailure::EntityDecodedExpressionOffsets => {
            assert_tokens_match(actual, expected, test_name);
        }
    }
}

/// Asserts a type-checking file carries the golden's block comments exactly. The token
/// comparison skips comments, but a type check block's comments are data: the span comments
/// (`/*start,end*/`) map each expression back to its template offsets (UTF-16 code units, as
/// TypeScript counts them) and the trailing `/* Diagnostics: ... */` list records where each
/// diagnostic was reported. Prettier keeps a comment's text as written but may move a comment
/// past its neighbours when it reflows the golden (out of an arrow function's parameter list, for
/// one), so the comments compare as a multiset: every comment, with its exact text, as many times
/// as the golden has it.
fn assert_tcb_comments_match(actual: &str, expected: &str, test_name: &str) {
    let count = |comments: Vec<String>| {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for comment in comments {
            *counts.entry(comment).or_default() += 1;
        }
        counts
    };
    let actual_counts = count(block_comments(actual));
    let expected_counts = count(block_comments(expected));
    let missing = |from: &HashMap<String, usize>, of: &HashMap<String, usize>| {
        let mut missing: Vec<String> = from
            .iter()
            .filter(|(comment, n)| of.get(*comment).copied().unwrap_or(0) < **n)
            .map(|(comment, _)| format!("/*{comment}*/"))
            .collect();
        missing.sort();
        missing
    };
    let unexpected = missing(&actual_counts, &expected_counts);
    let absent = missing(&expected_counts, &actual_counts);
    assert!(
        unexpected.is_empty() && absent.is_empty(),
        "Comment mismatch in {test_name}:\nonly in actual:   {unexpected:?}\nonly in expected: {absent:?}"
    );
}

/// Compares the type-checking files (`/out/<file>.ngtypecheck.ts`) of the optimized golden of
/// `case` (`test/golden/<case>`) with the Rust pipeline's, the way the other outputs compare:
/// every expected file is produced and matches token for token, and no file the golden lacks is
/// produced for a compiled file. Returns the number of type-checking files compared, or the
/// first mismatch.
fn check_ngtypecheck_golden(
    case: &str,
    known: Option<NgtypecheckKnownFailure>,
) -> Result<usize, String> {
    let base_path = if case.starts_with("ngtsc_compliance/") {
        format!("tests/fixtures/{}", case)
    } else {
        format!("test/golden/{}", case)
    };
    let read = |name: &str| read_test_file(&format!("{}/{}", base_path, name)).ok();
    let source_md = read("source.md").ok_or_else(|| format!("{case}: no source.md"))?;
    let case_name = case.rsplit('/').next().unwrap_or(case);
    // `pipelineOptionsFor(testCase, 'optimize')`; `duplicate_import_already_present` keeps its
    // optimized output in `golden.md`.
    let golden_md = if case_name == "duplicate_import_already_present" {
        read("golden.md")
    } else {
        read("golden.opt.md")
    };
    let Some(golden_md) = golden_md else {
        return Ok(0);
    };
    let sources = parse_markdown_content(&source_md);
    if !sources
        .iter()
        .any(|(path, _)| path.ends_with("tsconfig.json"))
    {
        return Ok(0);
    }
    let options =
        apply_tool_tsconfig_options(case_name, &sources, extract_transform_options(&source_md));
    let golden = parse_markdown_content(&golden_md);
    let expected: HashMap<&str, &str> = golden
        .iter()
        .filter_map(|(path, content)| Some((path.strip_prefix("/out/")?, content.as_str())))
        .collect();

    let mut compared = 0;
    let mut files: Vec<&str> = expected
        .keys()
        .filter_map(|f| {
            f.strip_suffix(".ngtypecheck.ts")
                .map(|_| *f)
                .or_else(|| f.ends_with(".ts").then_some(*f))
        })
        .collect();
    files.sort();
    let mut seen = HashSet::new();
    for out_file in files {
        let file_name = match out_file.strip_suffix(".ngtypecheck.ts") {
            Some(stem) => format!("{stem}.ts"),
            None => out_file.to_string(),
        };
        if !seen.insert(file_name.clone()) {
            continue;
        }
        let source_path = format!("/{}", file_name);
        let Some((_, source_code)) = sources.iter().find(|(path, _)| *path == source_path) else {
            return Err(format!("{case}: no source file {source_path}"));
        };
        let transformed = std::panic::catch_unwind(|| {
            ng_transform::transform_component_file_with_diagnostics(
                source_code,
                &file_name,
                options.clone(),
                false,
            )
        })
        .map_err(|e| {
            let message = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            format!("{case}/{file_name}: transform panicked: {message}")
        })?
        .map_err(|e| format!("{case}/{file_name}: transform failed: {e}"))?;
        let tcb_name = format!("{}.ngtypecheck.ts", file_name.trim_end_matches(".ts"));
        match (expected.get(tcb_name.as_str()), &transformed.tcb) {
            (Some(expected), Some(tcb)) => {
                let actual = ngtypecheck_file_content(tcb);
                if let Ok(dir) = std::env::var("NGTYPECHECK_DUMP") {
                    let stem = format!(
                        "{}/{}",
                        dir,
                        format!("{case}/{tcb_name}").replace('/', "__")
                    );
                    let _ = fs::write(format!("{stem}.actual.ts"), &actual);
                    let _ = fs::write(format!("{stem}.expected.ts"), expected);
                }
                std::panic::catch_unwind(|| {
                    let test_name = format!("{case}/{tcb_name}");
                    match known {
                        None => assert_tokens_match(&actual, expected, &test_name),
                        Some(kind) => {
                            assert_ngtypecheck_matches_known(&actual, expected, kind, &test_name)
                        }
                    }
                    if known != Some(NgtypecheckKnownFailure::EntityDecodedExpressionOffsets) {
                        assert_tcb_comments_match(&actual, expected, &test_name);
                    }
                })
                .map_err(|e| {
                    let message = e
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                        .unwrap_or_default();
                    format!("{message}\n--- actual ---\n{actual}")
                })?;
                compared += 1;
            }
            (Some(_), None) => return Err(format!("{case}: missing file /out/{tcb_name}")),
            (None, Some(_)) => return Err(format!("{case}: unexpected file /out/{tcb_name}")),
            (None, None) => {}
        }
    }
    Ok(compared)
}

/// Every `.ngtypecheck.ts` output of the goldens, compared by [`check_ngtypecheck_golden`].
#[test]
fn test_ngtypecheck_goldens() {
    let filter = std::env::var("NGTYPECHECK_FILTER").ok();
    let mut compared = 0;
    let mut matched_cases = 0;
    let mut known_compared = 0;
    let mut failures: Vec<(String, String)> = Vec::new();
    let mut stale: Vec<String> = Vec::new();
    for case in collect_golden_cases() {
        if filter.as_ref().is_some_and(|f| !case.contains(f.as_str())) {
            continue;
        }
        let known = NGTYPECHECK_KNOWN_FAILURES
            .iter()
            .find(|(c, _)| *c == case)
            .map(|(_, kind)| *kind);
        match check_ngtypecheck_golden(&case, None) {
            Ok(n) => {
                compared += n;
                if n > 0 {
                    matched_cases += 1;
                }
                if known.is_some() {
                    stale.push(case);
                }
            }
            Err(e) => match known {
                None => failures.push((case, e)),
                // The listed case still has to match under its own comparison.
                Some(kind) => {
                    if let Err(e) = check_ngtypecheck_golden(&case, Some(kind)) {
                        failures.push((case, e));
                    } else {
                        known_compared += 1;
                    }
                }
            },
        }
    }
    eprintln!(
        "ngtypecheck goldens: {compared} files matched in {matched_cases} cases, {} failing cases, {known_compared} of {} known failures matched under their comparison",
        failures.len(),
        NGTYPECHECK_KNOWN_FAILURES.len()
    );
    if std::env::var("NGTYPECHECK_LIST").is_ok() {
        for (case, _) in &failures {
            eprintln!("FAIL {case}");
        }
    }
    assert!(
        stale.is_empty(),
        "known ngtypecheck failures that now match: {stale:?}"
    );
    if let Some((case, error)) = failures.first() {
        panic!(
            "{} ngtypecheck golden cases fail; first: {case}\n{error}",
            failures.len()
        );
    }
}

/// Runs every compiled output file of the tool golden `test/golden/<case>` in `mode` and
/// asserts it matches the golden token for token.
fn run_tool_golden_test(case: &str, mode: ToolMode) {
    let base_path = if case.starts_with("ngtsc_compliance/") {
        format!("tests/fixtures/{}", case)
    } else {
        format!("test/golden/{}", case)
    };
    let read = |name: &str| {
        read_test_file(&format!("{}/{}", base_path, name))
            .unwrap_or_else(|_| panic!("Failed to read {}/{}", base_path, name))
    };
    let source_md = read("source.md");
    let golden_md = read(match mode {
        ToolMode::Local => "golden.md",
        ToolMode::Optimized => "golden.opt.md",
    });
    let sources = parse_markdown_content(&source_md);
    let options =
        apply_tool_tsconfig_options(case, &sources, extract_transform_options(&source_md));
    let local_compilation = !tool_pipeline_optimizes(case, mode);

    let mut compared = 0;
    let mut actual_diagnostics = Vec::new();
    for (out_path, expected_code) in parse_markdown_content(&golden_md) {
        let Some(file_name) = out_path.strip_prefix("/out/") else {
            continue;
        };
        if file_name.ends_with(".ngtypecheck.ts") {
            continue;
        }
        let source_path = format!("/{}", file_name);
        let source_code = sources
            .iter()
            .find(|(path, _)| *path == source_path)
            .map(|(_, content)| content.as_str())
            .unwrap_or_else(|| panic!("{}: no source file {}", case, source_path));
        let transformed = ng_transform::transform_component_file_with_diagnostics(
            source_code,
            file_name,
            options.clone(),
            local_compilation,
        )
        .unwrap_or_else(|e| panic!("transform failed for {}/{}: {}", case, file_name, e));
        assert_tokens_match(
            &transformed.code,
            &expected_code,
            &format!("{} ({:?})/{}", case, mode, file_name),
        );
        actual_diagnostics.extend(transformed.diagnostics);
        compared += 1;
    }
    assert!(
        compared > 0,
        "{} ({:?}) compared no output files",
        case,
        mode
    );
    let option_diagnostics = ng_transform::transform::option_diagnostics(&options);
    assert_diagnostics_match(
        case,
        mode,
        &golden_md,
        actual_diagnostics,
        option_diagnostics,
    );
}

/// One diagnostic as `.ngdiag.json` serializes it (`serializeDiagnostics`).
#[derive(Debug, PartialEq)]
struct SerializedDiagnostic {
    file_path: Option<String>,
    category: String,
    code: u64,
    message_text: String,
    span: Option<(u64, u64)>,
    /// `(filePath, span, messageText)` of each related information entry.
    related_information: Vec<(String, (u64, u64), String)>,
}

impl SerializedDiagnostic {
    /// A diagnostic as the golden's `.ngdiag.json` records it.
    fn parse(d: &serde_json::Value) -> Self {
        let span = |span: &serde_json::Value| {
            (
                span["start"].as_u64().unwrap_or_default(),
                span["end"].as_u64().unwrap_or_default(),
            )
        };
        SerializedDiagnostic {
            file_path: d["filePath"].as_str().map(str::to_string),
            category: d["category"].as_str().unwrap_or_default().to_string(),
            code: d["code"].as_u64().unwrap_or_default(),
            message_text: d["messageText"].as_str().unwrap_or_default().to_string(),
            span: d["span"].is_object().then(|| span(&d["span"])),
            related_information: d["relatedInformation"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|rel| {
                    (
                        rel["filePath"].as_str().unwrap_or_default().to_string(),
                        span(&rel["span"]),
                        rel["messageText"].as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect(),
        }
    }

    /// A diagnostic the Rust compiler reported (`formatSerializedDiagnostic`).
    fn from_diagnostic(d: ng_analyze::NgDiagnostic) -> Self {
        SerializedDiagnostic {
            file_path: d.file_path,
            category: if d.category == 1 { "error" } else { "warning" }.to_string(),
            code: u64::from(d.code),
            // `flattenNgDiagnosticMessage`: the chained messages follow, each on its own line.
            message_text: std::iter::once(d.message_text.as_str())
                .chain(d.next.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join("\n  "),
            span: d.span.map(|s| (u64::from(s.start), u64::from(s.end))),
            related_information: d
                .related_information
                .into_iter()
                .map(|rel| {
                    (
                        rel.file_path,
                        (u64::from(rel.span.start), u64::from(rel.span.end)),
                        rel.message_text,
                    )
                })
                .collect(),
        }
    }
}

/// Asserts the diagnostics the Rust compiler reported for the case's files equal the ones the
/// TS pipeline recorded in the golden's `.ngdiag.json` (none when the golden has no such file),
/// sorted as `serializeDiagnostics` sorts them, including the type-checking stage's out-of-band
/// and DOM schema diagnostics (the TS pipeline never runs `tsc` over the type check blocks, so
/// it records no diagnostics mapped back from them), and likewise its compiler option
/// diagnostics (`optionDiagnostics`).
fn assert_diagnostics_match(
    case: &str,
    mode: ToolMode,
    golden_md: &str,
    actual: Vec<ng_analyze::NgDiagnostic>,
    actual_option_diagnostics: Vec<ng_analyze::NgDiagnostic>,
) {
    let expected_json: Option<serde_json::Value> = parse_markdown_content(golden_md)
        .into_iter()
        .find(|(path, _)| path.ends_with(".ngdiag.json"))
        .map(|(_, json)| {
            serde_json::from_str(&json)
                .unwrap_or_else(|e| panic!("{case}: invalid .ngdiag.json: {e}"))
        });
    let expected_list = |key: &str| -> Vec<SerializedDiagnostic> {
        expected_json
            .as_ref()
            .and_then(|parsed| parsed[key].as_array())
            .into_iter()
            .flatten()
            .map(SerializedDiagnostic::parse)
            .collect()
    };
    let expected = expected_list("diagnostics");
    let actual_option_diagnostics: Vec<SerializedDiagnostic> = actual_option_diagnostics
        .into_iter()
        .map(SerializedDiagnostic::from_diagnostic)
        .collect();
    assert_eq!(
        actual_option_diagnostics,
        expected_list("optionDiagnostics"),
        "{case} ({mode:?}): option diagnostics differ from the golden's .ngdiag.json"
    );
    let mut actual: Vec<SerializedDiagnostic> = actual
        .into_iter()
        .map(SerializedDiagnostic::from_diagnostic)
        .collect();
    // `serializeDiagnostics`: by file path, then span start (stable).
    actual.sort_by(|a, b| {
        a.file_path.cmp(&b.file_path).then(
            a.span
                .map_or(-1, |s| s.0 as i64)
                .cmp(&b.span.map_or(-1, |s| s.0 as i64)),
        )
    });
    assert_eq!(
        actual, expected,
        "{case} ({mode:?}): diagnostics differ from the golden's .ngdiag.json"
    );
}

/// Declares one test per tool golden, checking each listed mode.
macro_rules! tool_golden_tests {
    ($($test:ident: $case:literal => [$($mode:ident),+ $(,)?];)*) => {
        $(
            #[test]
            fn $test() {
                $(run_tool_golden_test($case, ToolMode::$mode);)+
            }
        )*
    };
}

tool_golden_tests! {
    test_tool_binding_ir_namespaces: "binding_ir_namespaces" => [Local, Optimized];
    test_tool_binding_ir_i18n_attr_sanitizers: "binding_ir_i18n_attr_sanitizers" => [Local, Optimized];
    test_tool_binding_ir_attribute_extraction: "binding_ir_attribute_extraction" => [Local, Optimized];
    test_tool_binding_ir_defer_hydrate_never: "binding_ir_defer_hydrate_never" => [Local, Optimized];
    test_tool_defer_trigger_order_and_control_vars: "defer_trigger_order_and_control_vars" => [Local, Optimized];
    test_tool_variables_let_and_refs: "variables_let_and_refs" => [Local, Optimized];
    test_tool_extended_diagnostics_options: "extended_diagnostics_options" => [Local, Optimized];
    test_tool_extended_diagnostics_categories: "extended_diagnostics_categories" => [Local, Optimized];
    test_tool_variables_expression_coverage: "variables_expression_coverage" => [Local, Optimized];
    test_tool_variables_for_context_nested: "variables_for_context_nested" => [Local, Optimized];
    test_tool_variables_illegal_track_refs: "variables_illegal_track_refs" => [Local, Optimized];
    test_tool_variables_optimization: "variables_optimization" => [Local, Optimized];
    test_tool_variables_ref_in_branches: "variables_ref_in_branches" => [Local, Optimized];
    test_tool_variables_shadowed_context: "variables_shadowed_context" => [Local, Optimized];
    test_tool_variables_temporaries: "variables_temporaries" => [Local, Optimized];
    test_tool_variables_variadic_pipe_in_literal: "variables_variadic_pipe_in_literal" => [Local, Optimized];
    test_tool_change_detection_strategies: "change_detection_strategies" => [Local, Optimized];
    test_tool_control_directive_feature: "control_directive_feature" => [Local, Optimized];
    test_tool_injectable_attributes: "injectable_attributes" => [Local];
    test_tool_template_source_locations: "template_source_locations" => [Local];
    test_tool_template_source_locations_elements: "template_source_locations_elements" => [Local, Optimized];
    test_tool_dom_only_containers: "dom_only_containers" => [Local, Optimized];
    test_tool_host_binding_pipeline: "host_binding_pipeline" => [Local, Optimized];
    test_tool_host_binding_pipeline_legacy: "host_binding_pipeline_legacy" => [Local, Optimized];
    test_tool_directive_host_evaluation: "directive_host_evaluation" => [Local, Optimized];
    test_tool_constant_pool_multi_component: "constant_pool_multi_component" => [Local, Optimized];
    test_tool_listener_restore_view: "listener_restore_view" => [Local, Optimized];
    test_tool_chain_expression: "chain-expression" => [Local];
    test_tool_closure_compiler_bazel_options: "closure_compiler_bazel_options" => [Local];
    test_tool_closure_compiler_static_nocollapse: "closure_compiler_static_nocollapse" => [Local];
    test_tool_compliance_content_projection: "compliance_content_projection" => [Local];
    test_tool_compliance_directives: "compliance_directives" => [Local];
    test_tool_compliance_pipes: "compliance_pipes" => [Local, Optimized];
    test_tool_component_default_selector: "component_default_selector" => [Local, Optimized];
    test_tool_component_external_runtime_styles: "component_external_runtime_styles" => [Local];
    test_tool_component_foreign_imports: "component_foreign_imports" => [Local];
    test_tool_component_host_bindings: "component_host_bindings" => [Local, Optimized];
    test_tool_component_imports_element_access: "component_imports_element_access" => [Local, Optimized];
    test_tool_component_io_arrays: "component_io_arrays" => [Local, Optimized];
    test_tool_component_localize: "component_localize" => [Local, Optimized];
    test_tool_component_preserve_whitespaces: "component_preserve_whitespaces" => [Local];
    test_tool_component_same_file_undecorated_token: "component_same_file_undecorated_token" => [Local];
    test_tool_component_template_url: "component_template_url" => [Local];
    test_tool_component_with_ngif: "component_with_ngif" => [Local];
    test_tool_constant_fold_inline_templates: "constant-fold-inline-templates" => [Local];
    test_tool_control_flow_for_projection: "control_flow_for_projection" => [Local];
    test_tool_cross_file_transforms: "cross_file_transforms" => [Local, Optimized];
    test_tool_ctor_param_type_only_reexport: "ctor_param_type_only_reexport" => [Local, Optimized];
    test_tool_custom_decorator_above_component: "custom_decorator_above_component" => [Local];
    test_tool_decorator_validation_diagnostics: "decorator_validation_diagnostics" => [Local, Optimized];
    test_tool_defer_block: "defer_block" => [Local, Optimized];
    test_tool_defer_blocks_tcb: "defer_blocks_tcb" => [Local, Optimized];
    test_tool_defer_dedupe_shared_dep: "defer_dedupe_shared_dep" => [Local, Optimized];
    test_tool_defer_pipe_only_dom_only: "defer_pipe_only_dom_only" => [Local, Optimized];
    test_tool_di_dynamic_attributes: "di_dynamic_attributes" => [Local, Optimized];
    test_tool_di_namespace_core_token: "di_namespace_core_token" => [Local, Optimized];
    test_tool_di_nullable_union: "di_nullable_union" => [Local];
    test_tool_directive_host_advanced: "directive_host_advanced" => [Local];
    test_tool_directive_host_bindings_disabled: "directive_host_bindings_disabled" => [Local, Optimized];
    test_tool_directive_in_component_file: "directive_in_component_file" => [Local, Optimized];
    test_tool_directive_providers: "directive_providers" => [Local];
    test_tool_dom_schema_checker: "dom_schema_checker" => [Local, Optimized];
    test_tool_dts_deep_reexport_chain: "dts_deep_reexport_chain" => [Local, Optimized];
    test_tool_dts_default_export_directive: "dts_default_export_directive" => [Local, Optimized];
    test_tool_dts_entry_point_alias_last_export_wins: "dts_entry_point_alias_last_export_wins" => [Local, Optimized];
    test_tool_dts_entry_point_alias_preference: "dts_entry_point_alias_preference" => [Local, Optimized];
    test_tool_dts_entry_point_namespace_reexport: "dts_entry_point_namespace_reexport" => [Local, Optimized];
    test_tool_dts_entry_point_renamed_export: "dts_entry_point_renamed_export" => [Local, Optimized];
    test_tool_dts_inputs_outputs: "dts_inputs_outputs" => [Local, Optimized];
    test_tool_dts_inputs_restricted: "dts_inputs_restricted" => [Local, Optimized];
    test_tool_dts_ngmodule: "dts_ngmodule" => [Local, Optimized];
    test_tool_dts_ngmodule_reexport_scope: "dts_ngmodule_reexport_scope" => [Local, Optimized];
    test_tool_dts_ngmodule_reexports: "dts_ngmodule_reexports" => [Local, Optimized];
    test_tool_dts_pipes: "dts_pipes" => [Local, Optimized];
    test_tool_dts_readonly_tuple_spread: "dts_readonly_tuple_spread" => [Local, Optimized];
    test_tool_dts_reexport_chain_double_rename: "dts_reexport_chain_double_rename" => [Local, Optimized];
    test_tool_dts_reexport_chain_rename: "dts_reexport_chain_rename" => [Local, Optimized];
    test_tool_dts_reexport_name_collision: "dts_reexport_name_collision" => [Local, Optimized];
    test_tool_dts_reexport_star_cycle: "dts_reexport_star_cycle" => [Local, Optimized];
    test_tool_dts_standalone: "dts_standalone" => [Local, Optimized];
    test_tool_dts_structural: "dts_structural" => [Local, Optimized];
    test_tool_dts_syntax_error_tolerance: "dts_syntax_error_tolerance" => [Local];
    test_tool_dts_template_guards: "dts_template_guards" => [Local, Optimized];
    test_tool_dts_transforms: "dts_transforms" => [Local, Optimized];
    test_tool_dts_type_only_reexport: "dts_type_only_reexport" => [Local, Optimized];
    test_tool_dts_type_only_star_shadow: "dts_type_only_star_shadow" => [Local, Optimized];
    test_tool_dts_undeclared_mixin_inputs: "dts_undeclared_mixin_inputs" => [Local, Optimized];
    test_tool_duplicate_classes: "duplicate_classes" => [Local, Optimized];
    test_tool_empty_template_filtering: "empty_template_filtering" => [Local];
    test_tool_eval_const_imports: "eval_const_imports" => [Local, Optimized];
    test_tool_eval_const_imports_barrel: "eval_const_imports_barrel" => [Local, Optimized];
    test_tool_eval_destructured_declarations: "eval_destructured_declarations" => [Local, Optimized];
    test_tool_eval_module_providers_call_spread: "eval_module_providers_call_spread" => [Optimized];
    test_tool_eval_module_providers_member_spread: "eval_module_providers_member_spread" => [Local, Optimized];
    test_tool_eval_named_array_spread: "eval_named_array_spread" => [Local];
    test_tool_eval_template_interpolation: "eval_template_interpolation" => [Optimized];
    test_tool_eval_unresolvable_fallback: "eval_unresolvable_fallback" => [Local, Optimized];
    test_tool_explicit_extension_imports: "explicit_extension_imports" => [Local];
    test_tool_export_as: "export_as" => [Local];
    test_tool_fileoverview_comment: "fileoverview_comment" => [Local];
    test_tool_forward_ref_closure_local: "forward_ref_closure_local" => [Local, Optimized];
    test_tool_forward_ref_import_provenance: "forward_ref_import_provenance" => [Local];
    test_tool_forward_ref_imports_tcb: "forward_ref_imports_tcb" => [Local, Optimized];
    test_tool_has_ng_field_directive: "has_ng_field_directive" => [Local, Optimized];
    test_tool_host_binding_accessors_and_constants: "host_binding_accessors_and_constants" => [Local, Optimized];
    test_tool_host_binding_static_member: "host_binding_static_member" => [Local, Optimized];
    test_tool_host_directives_dts_tcb: "host_directives_dts_tcb" => [Local, Optimized];
    test_tool_host_directives_forward_ref: "host_directives_forward_ref" => [Local];
    test_tool_host_directives_tcb: "host_directives_tcb" => [Local, Optimized];
    test_tool_host_listener_dynamic_event_key_filter_tcb: "host_listener_dynamic_event_key_filter_tcb" => [Local, Optimized];
    test_tool_host_listener_imported_event_name: "host_listener_imported_event_name" => [Local, Optimized];
    test_tool_host_listener_no_arguments: "host_listener_no_arguments" => [Local, Optimized];
    test_tool_host_listener_template_literal_tcb: "host_listener_template_literal_tcb" => [Local, Optimized];
    test_tool_host_property_literals: "host_property_literals" => [Local];
    test_tool_imported_selector_constant: "imported_selector_constant" => [Local, Optimized];
    test_tool_inheritance_aliased_import: "inheritance_aliased_import" => [Local, Optimized];
    test_tool_injected_annotations: "injected_annotations" => [Local];
    test_tool_inline_non_exported: "inline_non_exported" => [Local, Optimized];
    test_tool_legacy_optional_chaining: "legacy-optional-chaining" => [Local, Optimized];
    test_tool_legacy_optional_chaining_temporaries: "legacy_optional_chaining_temporaries" => [Local];
    test_tool_local_mode_forces_full_instructions: "local_mode_forces_full_instructions" => [Local, Optimized];
    test_tool_mixed_imports_tcb: "mixed_imports_tcb" => [Local, Optimized];
    test_tool_model_inheritance: "model_inheritance" => [Local];
    test_tool_multiple_components: "multiple_components" => [Local];
    test_tool_native_optional_chaining: "native-optional-chaining" => [Local, Optimized];
    test_tool_nested_component_i18n: "nested_component_i18n" => [Local];
    test_tool_ng_content_selectors_diagnostics: "ng_content_selectors_diagnostics" => [Local, Optimized];
    test_tool_ng_module: "ng_module" => [Local, Optimized];
    test_tool_ngmodule_dts_imports_providers: "ngmodule_dts_imports_providers" => [Local, Optimized];
    test_tool_ngmodule_duplicate_declaration: "ngmodule_duplicate_declaration" => [Optimized];
    test_tool_ngmodule_export_import_path: "ngmodule_export_import_path" => [Local, Optimized];
    test_tool_ngmodule_exports_injector: "ngmodule_exports_injector" => [Local, Optimized];
    test_tool_ngmodule_forward_ref_explicit: "ngmodule_forward_ref_explicit" => [Local, Optimized];
    test_tool_ngmodule_imports_standalone: "ngmodule_imports_standalone" => [Local, Optimized];
    test_tool_ngmodule_local_export_alias: "ngmodule_local_export_alias" => [Local, Optimized];
    test_tool_ngmodule_reached_through_imports: "ngmodule_reached_through_imports" => [Optimized];
    test_tool_ngmodule_schemas: "ngmodule_schemas" => [Local, Optimized];
    test_tool_ngmodule_scope_paths_barrel_cycle: "ngmodule_scope_paths_barrel_cycle" => [Optimized];
    test_tool_optimized_unresolved_imports: "optimized_unresolved_imports" => [Local, Optimized];
    test_tool_ownerless_non_standalone_component: "ownerless_non_standalone_component" => [Local, Optimized];
    test_tool_pipe_in_component_file: "pipe_in_component_file" => [Local, Optimized];
    test_tool_prefix_import_unexported_declaration: "prefix_import_unexported_declaration" => [Local, Optimized];
    test_tool_prefix_imports: "prefix_imports" => [Local, Optimized];
    test_tool_protected_member_decorator_metadata: "protected_member_decorator_metadata" => [Local];
    test_tool_queries: "queries" => [Local];
    test_tool_query_predicates: "query_predicates" => [Local];
    test_tool_recursive_component_inherited_fields_tcb: "recursive_component_inherited_fields_tcb" => [Local, Optimized];
    test_tool_relative_import_unexported_declaration: "relative_import_unexported_declaration" => [Local, Optimized];
    test_tool_repro_ng0302_pipe_async_not_found: "repro_ng0302_pipe_async_not_found" => [Local, Optimized];
    test_tool_repro_qualified_di_token: "repro_qualified_di_token" => [Local];
    test_tool_root_dirs: "root_dirs" => [Local, Optimized];
    test_tool_service_factory: "service_factory" => [Local];
    test_tool_service_not_provided: "service_not_provided" => [Local];
    test_tool_tcb_inline_directive_generic_bounds: "tcb-inline-directive-generic-bounds" => [Local, Optimized];
    test_tool_tcb_inline_external_directive_import: "tcb-inline-external-directive-import" => [Local, Optimized];
    test_tool_tcb_inline_unexported_used_declaration: "tcb-inline-unexported-used-declaration" => [Local, Optimized];
    test_tool_tcb_inline_unexported_used_directive: "tcb-inline-unexported-used-directive" => [Local, Optimized];
    test_tool_tdz_forward_ref_closure: "tdz_forward_ref_closure" => [Local, Optimized];
    test_tool_ts_template_guards: "ts_template_guards" => [Local, Optimized];
    test_tool_tsconfig_program_expansion: "tsconfig_program_expansion" => [Local, Optimized];
    test_tool_undefined_literal: "undefined-literal" => [Local];
    test_tool_unexported_directive_in_component_file: "unexported_directive_in_component_file" => [Local, Optimized];
    test_tool_unresolvable_selector: "unresolvable_selector" => [Local, Optimized];
    test_tool_wildcard_export_private_shadow: "wildcard_export_private_shadow" => [Local, Optimized];
    test_tool_nullish_coalescing_precedence: "nullish_coalescing_precedence" => [Local, Optimized];
    test_tool_binary_operator_parentheses: "binary_operator_parentheses" => [Local, Optimized];
    test_tool_expression_literals: "expression_literals" => [Local, Optimized];
    test_tool_object_literal_keyword_keys: "object_literal_keyword_keys" => [Local, Optimized];
    test_tool_template_listener_global_targets: "template_listener_global_targets" => [Local, Optimized];
    test_tool_control_directive_properties: "control_directive_properties" => [Local, Optimized];
    test_tool_microsyntax_template_bindings: "microsyntax_template_bindings" => [Local, Optimized];
    test_tool_utf16_semantics: "utf16_semantics" => [Local];
    test_tool_utf16_decorator_spans: "utf16_decorator_spans" => [Local, Optimized];
    test_tool_utf16_tcb_spans_external: "utf16_tcb_spans_external" => [Local, Optimized];
    test_tool_utf16_tcb_spans_inline: "utf16_tcb_spans_inline" => [Local, Optimized];
    test_tool_multiline_param_decorator_arg: "multiline_param_decorator_arg" => [Local, Optimized];
    test_tool_defer_eager_typescript_reference: "defer_eager_typescript_reference" => [Local, Optimized];
    test_tool_component_styles_evaluation: "component_styles_evaluation" => [Local, Optimized];
    test_tool_string_literal_escaping: "string_literal_escaping" => [Local, Optimized];
    test_tool_signal_debug_name_literals: "signal_debug_name_literals" => [Local];
    test_tool_user_code_preserved: "user_code_preserved" => [Local, Optimized];
    test_tool_entities_decoding: "entities_decoding" => [Local, Optimized];
    test_tool_ngsp_entity: "ngsp_entity" => [Local, Optimized];
    test_tool_unclosed_interpolation: "unclosed_interpolation" => [Local, Optimized];
    test_tool_control_flow_connected_comments: "control_flow_connected_comments" => [Local, Optimized];
    test_tool_control_flow_block_parameters: "control_flow_block_parameters" => [Local, Optimized];
    test_tool_control_flow_switch_groups: "control_flow_switch_groups" => [Local, Optimized];
    test_tool_component_resource_inlining: "component_resource_inlining" => [Local];
    test_tool_template_preparse_elements: "template_preparse_elements" => [Local, Optimized];
    test_tool_template_implicit_close: "template_implicit_close" => [Local, Optimized];
    test_tool_non_bindable_blocks: "non_bindable_blocks" => [Local, Optimized];
    test_tool_basic_component: "basic_component" => [Local];
    test_tool_basic_directive: "basic_directive" => [Local];
    test_tool_basic_injectable: "basic_injectable" => [Local];
    test_tool_basic_pipe: "basic_pipe" => [Local];
    test_tool_basic_service: "basic_service" => [Local];
    test_tool_component_enum_aliased_imports: "component_enum_aliased_imports" => [Local, Optimized];
    test_tool_component_inputs_outputs: "component_inputs_outputs" => [Local, Optimized];
    test_tool_component_type_only_inject_deps: "component_type_only_inject_deps" => [Local];
    test_tool_defer_let_declarations: "defer_let_declarations" => [Local, Optimized];
    test_tool_defer_reexport_alias: "defer_reexport_alias" => [Local, Optimized];
    test_tool_defer_reexport_alias_prefixed: "defer_reexport_alias_prefixed" => [Local, Optimized];
    test_tool_directive_host_bindings: "directive_host_bindings" => [Local, Optimized];
    test_tool_directive_host_directives: "directive_host_directives" => [Local];
    test_tool_host_binding_sanitizers: "host_binding_sanitizers" => [Local, Optimized];
    test_tool_injectable_with_deps: "injectable_with_deps" => [Local];
    test_tool_ng_module_id_expression: "ng_module_id_expression" => [Local, Optimized];
    test_tool_query_predicate_evaluation: "query_predicate_evaluation" => [Local, Optimized];
    test_tool_styles_support: "styles_support" => [Local];
    test_tool_untouched_non_angular_files: "untouched_non_angular_files" => [Local, Optimized];
    test_tool_aliased_reexports: "aliased_reexports" => [Local, Optimized];
    test_tool_chunk_static_cycle_helper: "chunk_static_cycle_helper" => [Local, Optimized];
    // Optimized: remote scoping breaks cycles in the order a chunk's files are compiled, which
    // compiling each file on its own cannot reproduce; `cli_e2e_tests` covers it end to end.
    test_tool_chunk_transitive_static_cycle: "chunk_transitive_static_cycle" => [Local];
    test_tool_compile_non_exported_classes: "compile_non_exported_classes" => [Local, Optimized];
    test_tool_compliance_lifecycle_hooks: "compliance_lifecycle_hooks" => [Local];
    test_tool_compliance_queries: "compliance_queries" => [Local];
    test_tool_component_imports_ngmodule: "component_imports_ngmodule" => [Local];
    test_tool_defer_ngmodule_transitive_deps: "defer_ngmodule_transitive_deps" => [Local, Optimized];
    test_tool_dts_ngmodule_cycle: "dts_ngmodule_cycle" => [Local];
    test_tool_duplicate_import_already_present: "duplicate_import_already_present" => [Local];
    test_tool_duplicate_transit_dependencies: "duplicate_transit_dependencies" => [Local, Optimized];
    test_tool_dynamic_ngmodule_imports_ts_fallback: "dynamic_ngmodule_imports_ts_fallback" => [Local, Optimized];
    test_tool_eval_imports_object_literal: "eval_imports_object_literal" => [Local, Optimized];
    test_tool_eval_known_fn_array_slice_spread: "eval_known_fn_array_slice_spread" => [Local];
    test_tool_eval_module_with_providers: "eval_module_with_providers" => [Local, Optimized];
    test_tool_eval_ngmodule_spread: "eval_ngmodule_spread" => [Local, Optimized];
    test_tool_file_local_imports: "file_local_imports" => [Local];
    test_tool_host_directive_scope: "host_directive_scope" => [Local, Optimized];
    test_tool_module_with_providers: "module_with_providers" => [Local, Optimized];
    test_tool_ngmodule_dts_imports_spread: "ngmodule_dts_imports_spread" => [Local, Optimized];
    test_tool_ngmodule_external_dts_import_elision: "ngmodule_external_dts_import_elision" => [Local, Optimized];
    test_tool_ngmodule_forward_ref_closure_local: "ngmodule_forward_ref_closure_local" => [Local, Optimized];
    test_tool_ngmodule_imports_elision: "ngmodule_imports_elision" => [Local];
    test_tool_ngmodule_imports_non_array: "ngmodule_imports_non_array" => [Local];
    test_tool_ngmodule_imports_spread: "ngmodule_imports_spread" => [Local];
    test_tool_ngmodule_inj_imports_provider_filtering: "ngmodule_inj_imports_provider_filtering" => [Optimized];
    test_tool_ngmodule_inj_imports_provider_local_array: "ngmodule_inj_imports_provider_local_array" => [Optimized];
    test_tool_ngmodule_injector_imports_duplicates: "ngmodule_injector_imports_duplicates" => [Local, Optimized];
    test_tool_ngmodule_injector_imports_exports_mwp: "ngmodule_injector_imports_exports_mwp" => [Local, Optimized];
    test_tool_ngmodule_injector_imports_nested_arrays: "ngmodule_injector_imports_nested_arrays" => [Local, Optimized];
    test_tool_ngmodule_injector_imports_nested_type_syntax: "ngmodule_injector_imports_nested_type_syntax" => [Local, Optimized];
    test_tool_ngmodule_injector_imports_verbatim: "ngmodule_injector_imports_verbatim" => [Local, Optimized];
    test_tool_ngmodule_reexports: "ngmodule_reexports" => [Local, Optimized];
    // Optimized: remote scoping breaks cycles in the order a chunk's files are compiled, which
    // compiling each file on its own cannot reproduce; `cli_e2e_tests` covers it end to end.
    test_tool_ngmodule_remote_scoping_cycle: "ngmodule_remote_scoping_cycle" => [Local];
    test_tool_ngmodule_remote_scoping_defer: "ngmodule_remote_scoping_defer" => [Local, Optimized];
    test_tool_ngmodule_remote_scoping_forward_ref: "ngmodule_remote_scoping_forward_ref" => [Local, Optimized];
    test_tool_ngmodule_remote_scoping_host_directive: "ngmodule_remote_scoping_host_directive" => [Local, Optimized];
    test_tool_pipe_name_collision_ngmodule: "pipe_name_collision_ngmodule" => [Local, Optimized];
    test_tool_pipe_shadowing_local_vs_imported: "pipe_shadowing_local_vs_imported" => [Local, Optimized];
    test_tool_prefix_import_aliased_declaring_file: "prefix_import_aliased_declaring_file" => [Local, Optimized];
    test_tool_prefix_import_default_export: "prefix_import_default_export" => [Local, Optimized];
    test_tool_raw_imports: "raw_imports" => [Local];
    test_tool_relative_import_aliased_declaring_file: "relative_import_aliased_declaring_file" => [Local, Optimized];
    test_tool_repro_actions_subject_no_provider: "repro_actions_subject_no_provider" => [Local, Optimized];
    test_tool_trans_file_schema: "trans-file-schema" => [Local];
    test_tool_transitive_reexport_nested_package_propagation: "transitive_reexport_nested_package_propagation" => [Local, Optimized];
    test_tool_transitive_reexport_package_propagation: "transitive_reexport_package_propagation" => [Local, Optimized];
    test_tool_unresolvable_mwp_import: "unresolvable_mwp_import" => [Local, Optimized];
    test_tool_emit_declaration_only_ngmodule: "emit_declaration_only_ngmodule" => [Local, Optimized];
    test_tool_emit_declaration_only_ngmodule_public_typings: "emit_declaration_only_ngmodule_public_typings" => [Local, Optimized];
    test_tool_ngmodule_only_public_typings: "ngmodule_only_public_typings" => [Optimized];
    test_tool_workspace_angular_json: "workspace_angular_json" => [Optimized];
    test_tool_forward_ref_generic: "forward_ref_generic" => [Local];
    test_tool_generic_viewchild_strip_type_args: "generic_viewchild_strip_type_args" => [Local, Optimized];
    test_tool_prefix_import_generic_type_params: "prefix_import_generic_type_params" => [Local, Optimized];
    test_tool_strict_context_generics_disabled: "strict_context_generics_disabled" => [Local, Optimized];
    test_tool_strict_unknown_elements: "strict_unknown_elements" => [Optimized];
    test_tool_strict_unclaimed_event_names: "strict_unclaimed_event_names" => [Optimized];
    test_tool_tcb_inline_generic_bounds: "tcb-inline-generic-bounds" => [Local, Optimized];
    test_tool_component_complex_imports: "component_complex_imports" => [Local, Optimized];
    test_tool_component_with_imports: "component_with_imports" => [Local, Optimized];
    test_tool_file_overview_or_desc: "file_overview_or_desc" => [Local];
    test_tool_leading_file_level_comments: "leading_file_level_comments" => [Local, Optimized];
    test_tool_tcb_generic_type_params_qualified_defaults: "tcb_generic_type_params_qualified_defaults" => [Local, Optimized];
    test_tool_preserve_whitespaces_project_default: "preserve_whitespaces_project_default" => [Local, Optimized];
    test_tool_signals: "signals" => [Local];
    test_tool_component_animations: "component_animations" => [Local, Optimized];
    test_tool_component_template_and_template_url: "component_template_and_template_url" => [Local];
    test_tool_template_declaration_diagnostics: "template_declaration_diagnostics" => [Local, Optimized];
    test_tool_host_binding_diagnostics: "host_binding_diagnostics" => [Local, Optimized];
    test_tool_foreign_imports_diagnostics: "foreign_imports_diagnostics" => [Local, Optimized];
    test_tool_component_styles_emulated_scoping: "component_styles_emulated_scoping" => [Local, Optimized];
    test_tool_component_styles_css_variables_encapsulation: "component_styles_css_variables_encapsulation" => [Local, Optimized];
    test_tool_aliased_decorators: "aliased_decorators" => [Local];
    test_tool_closure_compiler: "closure_compiler" => [Local];
    test_tool_closure_bazel_project_layout: "closure_bazel_project_layout" => [Local, Optimized];
    test_tool_component_inheritance_local_ctor: "component_inheritance_local_ctor" => [Local];
    test_tool_component_jit_skip: "component_jit_skip" => [Local, Optimized];
    test_tool_decorated_base_with_ctor_overloads: "decorated_base_with_ctor_overloads" => [Local];
    test_tool_di_property_decorators: "di_property_decorators" => [Local];
    test_tool_directive_metadata: "directive_metadata" => [Local, Optimized];
    test_tool_forbid_orphan_components: "forbid_orphan_components" => [Local, Optimized];
    test_tool_inheritance_basic: "inheritance_basic" => [Local];
    test_tool_injectable_type_only_deps: "injectable_type_only_deps" => [Local];
    test_tool_inputs_coerced_restricted: "inputs_coerced_restricted" => [Local, Optimized];
    test_tool_jit_signal_transforms: "jit_signal_transforms" => [Local];
    test_tool_jit_ctor_parameters: "jit_ctor_parameters" => [Local, Optimized];
    test_tool_namespace_alias_collisions: "namespace_alias_collisions" => [Local, Optimized];
    test_tool_i18n_preserve_whitespace_legacy: "i18n_preserve_whitespace_legacy" => [Local];
    test_tool_multiple_decorators: "multiple_decorators" => [Local];
    test_tool_param_decorator_diagnostics: "param_decorator_diagnostics" => [Local, Optimized];
    test_tool_qualified_type_only_ctor_params: "qualified_type_only_ctor_params" => [Local, Optimized];
    test_tool_set_class_debug_info: "set_class_debug_info" => [Local];
    test_tool_set_class_metadata: "set_class_metadata" => [Local];
    test_tool_signal_debug_names: "signal_debug_names" => [Local];
    test_tool_support_test_bed_disabled: "support_test_bed_disabled" => [Local, Optimized];
    test_tool_unimported_type_param_metadata: "unimported_type_param_metadata" => [Local, Optimized];
    test_tool_advanced_signals: "advanced_signals" => [Local];
    test_tool_type_parameters: "type_parameters" => [Local, Optimized];
    test_tool_tcb_generic_type_params_cross_dir: "tcb_generic_type_params_cross_dir" => [Local, Optimized];
    test_tool_tcb_generic_type_params_qualified: "tcb_generic_type_params_qualified" => [Local, Optimized];
    test_tool_foreign_component_template_diagnostics: "foreign_component_template_diagnostics" => [Local, Optimized];
    test_tool_defer_control_flow_and_nested: "defer_control_flow_and_nested" => [Local, Optimized];
    test_tool_defer_default_imports: "defer_default_imports" => [Local];
    test_tool_defer_deferred_imports: "defer_deferred_imports" => [Local, Optimized];
    test_tool_defer_deferred_imports_same_name: "defer_deferred_imports_same_name" => [Local, Optimized];
    test_tool_defer_named_blocks_dedupe_imports: "defer_named_blocks_dedupe_imports" => [Local];
    test_tool_defer_named_blocks_eager_fallback: "defer_named_blocks_eager_fallback" => [Local];
    test_tool_defer_named_blocks_object_imports: "defer_named_blocks_object_imports" => [Local];
    test_tool_defer_only_explicit_imports: "defer_only_explicit_imports" => [Local, Optimized];
    test_tool_defer_sibling_eager_import: "defer_sibling_eager_import" => [Local];
    test_tool_defer_type_only_references: "defer_type_only_references" => [Local, Optimized];
    test_tool_same_class_name_two_modules: "same_class_name_two_modules" => [Local, Optimized];
    test_tool_forward_ref_unwrap_expression: "forward_ref_unwrap_expression" => [Local, Optimized];
    test_tool_recursive_standalone_components: "recursive_standalone_components" => [Local];
    test_tool_oob_diagnostic_codes: "oob_diagnostic_codes" => [Optimized];
    test_tool_oob_pipe_diagnostics_dedup: "oob_pipe_diagnostics_dedup" => [Optimized];
    test_tool_hmr_initializer: "hmr_initializer" => [Local, Optimized];
    test_tool_dts_mixin_intersection_base_inputs: "dts_mixin_intersection_base_inputs" => [Optimized];
    test_tool_host_listener_imported_args: "host_listener_imported_args" => [Local, Optimized];
    test_tool_inherited_io_imported_names: "inherited_io_imported_names" => [Optimized];
    test_tool_host_imported_object_dynamic_entries: "host_imported_object_dynamic_entries" => [Optimized];
}
