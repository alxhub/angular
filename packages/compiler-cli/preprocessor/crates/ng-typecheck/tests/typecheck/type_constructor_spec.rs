//! Port of `packages/compiler-cli/src/ngtsc/typecheck/test/type_constructor_spec.ts`.
//!
//! The first spec renders an empty `TypeCheckFile`, the compiler-cli environment the `tcb()`
//! helper ports in `testing.rs`. The others drive compiler-cli's
//! `TypeCheckContextImpl.addInlineTypeCtor`, which splices a static `ngTypeCtor` method into a
//! class of the user's file and re-parses the program to read it back. ngp writes inline type
//! constructors into a copy of the user's file instead (see `add_inline_type_ctor`), so these
//! specs run against that emission: the harness differs, the expectations are upstream's.

mod ngtsc_typechecking {
    use crate::testing::*;

    #[test]
    fn should_not_produce_an_empty_source_file_when_there_is_nothing_to_typecheck() {
        let file = TypeCheckFile::new(all_enabled_config());
        let sf = file.render();
        assert_contains(&sf, "export const IS_A_MODULE = true;");
    }

    mod ctors {
        use std::collections::HashSet;

        use ng_template_parser::property_mapping::{ClassPropertyMapping, MappedValue};
        use ng_typecheck::api::{TcbInputMapping, TypeCtorMetadata};

        use crate::testing::*;

        /// `ClassPropertyMapping.fromMappedObject<InputMapping>({value: 'value'})`.
        fn value_input() -> ClassPropertyMapping<TcbInputMapping> {
            ClassPropertyMapping::from_mapped_object([(
                "value".to_string(),
                MappedValue::BindingPropertyName("value".to_string()),
            )])
        }

        #[test]
        fn compiles_a_basic_type_constructor() {
            // Upstream's `/main.ts`: `class TestClass<T extends string> { value: T; }`, then a call
            // of `TestClass.ngTypeCtor({value: 'test'})`. It only checks that `ctx.finalize()`
            // succeeds.
            add_inline_type_ctor(
                "TestClass",
                &[("T", Some("string"))],
                &TypeCtorMetadata {
                    fn_name: "ngTypeCtor".to_string(),
                    body: true,
                    fields_inputs: value_input(),
                    coerced_input_fields: HashSet::new(),
                },
            );
        }

        #[test]
        fn should_not_consider_query_fields() {
            // Upstream's `/main.ts`: `class TestClass { value: any; }`.
            let type_ctor = add_inline_type_ctor(
                "TestClass",
                &[],
                &TypeCtorMetadata {
                    fn_name: "ngTypeCtor".to_string(),
                    body: true,
                    fields_inputs: value_input(),
                    coerced_input_fields: HashSet::new(),
                },
            );
            assert!(!type_ctor.contains("queryField"));
        }
    }

    mod input_type_coercion {
        use std::collections::HashSet;

        use ng_template_parser::property_mapping::{ClassPropertyMapping, MappedValue};
        use ng_typecheck::api::{TcbInputMapping, TypeCtorMetadata};

        use crate::testing::*;

        #[test]
        fn should_coerce_input_types() {
            let mapping = |name: &str, transform_type: Option<&str>| {
                (
                    name.to_string(),
                    MappedValue::Mapping(TcbInputMapping {
                        class_property_name: name.to_string(),
                        binding_property_name: name.to_string(),
                        required: false,
                        is_signal: false,
                        transform_type: transform_type.map(str::to_string),
                    }),
                )
            };
            // Upstream's `/main.ts`: `class TestClass { value: any; }`.
            let type_ctor = add_inline_type_ctor(
                "TestClass",
                &[],
                &TypeCtorMetadata {
                    fn_name: "ngTypeCtor".to_string(),
                    body: true,
                    fields_inputs: ClassPropertyMapping::from_mapped_object([
                        mapping("foo", None),
                        mapping("bar", None),
                        mapping("baz", Some("boolean | string")),
                    ]),
                    coerced_input_fields: HashSet::from(["bar".to_string(), "baz".to_string()]),
                },
            );
            // `typeCtor.getText().replace(/[ \r\n]+/g, ' ')`.
            let whitespace = regex::Regex::new(r"[ \r\n]+").expect("valid regex");
            let ctor_text = whitespace.replace_all(&type_ctor, " ");
            assert_contains(
                &ctor_text,
                "init: Pick<TestClass, \"foo\"> & { bar: typeof TestClass.ngAcceptInputType_bar; baz: boolean | string; }",
            );
        }
    }
}
