//! Phase: Specialize Style Bindings (upstream `style_binding_specialization.ts`).
//!
//! Transforms special-case bindings with 'style' or 'class' in their names. Must run before the
//! main binding specialization pass.
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/template/pipeline/src/phases/style_binding_specialization.ts

use crate::compilation::ComponentCompilationJob;
use crate::ir::{BindingKind, UpdateOp};
use crate::output::OutputExpr;

pub fn phase_specialize_style_bindings(job: &mut ComponentCompilationJob) {
    let mut error: Option<String> = None;
    'units: for unit in job.units_mut() {
        for id in unit.update.ids() {
            let Some(UpdateOp::Binding(op)) = unit.update.get(id) else {
                continue;
            };

            let replacement = match op.binding_kind {
                BindingKind::ClassName => {
                    if matches!(op.expression, OutputExpr::Interpolation { .. }) {
                        error = Some("Unexpected interpolation in ClassName binding".to_string());
                        break 'units;
                    }
                    UpdateOp::ClassProp {
                        target: op.target,
                        class_name: op.name.clone(),
                        expression: op.expression.clone(),
                        source_span: op.source_span.clone(),
                    }
                }
                BindingKind::StyleProperty => UpdateOp::StyleProp {
                    target: op.target,
                    prop: op.name.clone(),
                    expression: op.expression.clone(),
                    unit: op.unit.clone(),
                    source_span: op.source_span.clone(),
                },
                BindingKind::Property | BindingKind::Template if op.name == "style" => {
                    UpdateOp::StyleMap {
                        target: op.target,
                        expression: op.expression.clone(),
                        source_span: op.source_span.clone(),
                    }
                }
                BindingKind::Property | BindingKind::Template if op.name == "class" => {
                    UpdateOp::ClassMap {
                        target: op.target,
                        expression: op.expression.clone(),
                        source_span: op.source_span.clone(),
                    }
                }
                _ => continue,
            };
            unit.update.replace(id, replacement);
        }
    }
    if let Some(err) = error {
        job.errors.push(err);
    }
}
