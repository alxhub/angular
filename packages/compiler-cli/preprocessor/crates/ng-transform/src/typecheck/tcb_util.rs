//! Helpers deciding whether type check blocks must be inlined into the component file (the TS
//! pipeline's `src/tcb_util.ts`).

use std::collections::HashMap;

use ng_analyze::ClassMetadata;
use ng_template_parser::render3::view::t2_api::BoundTarget;
use ng_typecheck::api::TcbDirectiveMetadata;

use crate::typecheck::tcb::TcbTargetInput;

/// Determines whether a declaration metadata requires inline handling due to not being exported
/// or having non-exported generic type parameter bounds (`requiresInlineDeclaration`).
pub fn requires_inline_declaration(is_exported: bool, has_non_exported_bounds: bool) -> bool {
    !is_exported || has_non_exported_bounds
}

/// [`requires_inline_declaration`] of a class (`requiresInlineDeclaration(classMeta)`).
pub fn class_requires_inline_declaration(class: &ClassMetadata) -> bool {
    requires_inline_declaration(class.is_exported, class.has_non_exported_bounds)
}

/// Determines whether a component target requires an inline Type Check Block (TCB)
/// (`requiresInlineTypeCheckBlock`).
///
/// https://github.com/angular/angular/blob/18d899e31f3ef657e302dfe24aa305c9bf10e0af/packages/compiler-cli/src/ngtsc/typecheck/src/tcb_util.ts#L102-L127
pub fn requires_inline_type_check_block<'a>(
    target: &TcbTargetInput<'_>,
    bound_target: &dyn BoundTarget<'a, TcbDirectiveMetadata>,
    local_classes: &HashMap<String, &ClassMetadata>,
) -> bool {
    if class_requires_inline_declaration(target.class_meta) {
        return true;
    }

    if let Some(pipe_registry) = &target.pipe_registry {
        for pipe_name in bound_target.get_used_pipes() {
            let Some(pipe_meta) = pipe_registry.get(&pipe_name) else {
                continue;
            };
            if requires_inline_declaration(pipe_meta.is_exported, pipe_meta.has_non_exported_bounds)
                || pipe_meta.import_path.is_none()
            {
                return true;
            }
        }
    }

    for dir in bound_target.get_used_directives() {
        let dir_class = local_classes.get(&dir.name);
        if dir_class.is_none() && dir.r#ref.is_local && dir.r#ref.module_name.is_none() {
            return true;
        }
        if dir_class.is_some_and(|class| class_requires_inline_declaration(class)) {
            return true;
        }
    }

    false
}
