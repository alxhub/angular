//! Phase: Generate Pure Literal Structures (port of upstream `phases/pure_literal_structures.ts`).
//!
//! Lifts object literals (`LiteralMap`) and array literals (`LiteralArray`) in update expressions
//! into pure functions (`ɵɵpureFunctionN`), so that they are only re-created when one of their
//! non-constant entries changes. Each non-constant entry becomes a parameter (`a0`, `a1`, ...) of
//! the pure function (upstream `PureFunctionParameterExpr`).

use crate::compilation::ComponentCompilationJob;
use crate::ir::{IrOp, VisitorContextFlag};
use crate::output::{FnParam, OutputExpr, OutputLiteralMapEntry};

pub fn phase_generate_pure_literal_structures(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        unit.update.for_each_mut(|_, op| {
            op.transform_expressions(
                &mut |expr, flags| {
                    if flags.contains(VisitorContextFlag::IN_CHILD_OPERATION) {
                        return expr;
                    }
                    match expr {
                        OutputExpr::LiteralArray(entries) => transform_literal_array(entries),
                        OutputExpr::LiteralMap(entries) => transform_literal_map(entries),
                        other => other,
                    }
                },
                VisitorContextFlag::NONE,
            );
        });
    }
}

/// The parameters of a pure function's body and the arguments passed for them.
#[derive(Default)]
struct PureFunctionArgs {
    params: Vec<FnParam>,
    non_constant_args: Vec<OutputExpr>,
}

impl PureFunctionArgs {
    /// Replaces a non-constant entry with the next parameter of the pure function.
    fn parameter(&mut self, arg: OutputExpr) -> OutputExpr {
        let name = format!("a{}", self.non_constant_args.len());
        self.params.push(FnParam::with_type(name.clone(), "any"));
        self.non_constant_args.push(arg);
        OutputExpr::variable(name)
    }

    fn into_pure_function(self, body: OutputExpr) -> OutputExpr {
        let arrow_fn = OutputExpr::arrow_function(self.params, body, Some("any".into()));
        OutputExpr::pure_function_with_fn(arrow_fn, self.non_constant_args)
    }
}

fn transform_literal_array(entries: Vec<OutputExpr>) -> OutputExpr {
    let mut args = PureFunctionArgs::default();
    let mut derived_entries = Vec::with_capacity(entries.len());
    for entry in entries {
        if let OutputExpr::Spread(inner) = entry {
            if is_constant(&inner) {
                derived_entries.push(OutputExpr::Spread(inner));
            } else {
                derived_entries.push(OutputExpr::Spread(Box::new(args.parameter(*inner))));
            }
            continue;
        }
        if is_constant(&entry) {
            derived_entries.push(entry);
        } else {
            derived_entries.push(args.parameter(entry));
        }
    }
    args.into_pure_function(OutputExpr::array(derived_entries))
}

fn transform_literal_map(entries: Vec<OutputLiteralMapEntry>) -> OutputExpr {
    let mut args = PureFunctionArgs::default();
    let mut derived_entries = Vec::with_capacity(entries.len());
    for entry in entries {
        match entry {
            OutputLiteralMapEntry::Spread(value) => {
                if is_constant(&value) {
                    derived_entries.push(OutputLiteralMapEntry::Spread(value));
                } else {
                    derived_entries.push(OutputLiteralMapEntry::Spread(args.parameter(value)));
                }
            }
            OutputLiteralMapEntry::Property {
                key,
                quoted,
                value,
                leading_comments,
            } => {
                let value = if is_constant(&value) {
                    value
                } else {
                    args.parameter(value)
                };
                derived_entries.push(OutputLiteralMapEntry::Property {
                    key,
                    quoted,
                    value,
                    leading_comments,
                });
            }
        }
    }
    args.into_pure_function(OutputExpr::LiteralMap(derived_entries))
}

/// Whether an entry is constant (upstream `Expression.isConstant()`). Literal arrays and maps
/// nested in a literal have already been turned into pure functions, which are not constant.
fn is_constant(expr: &OutputExpr) -> bool {
    match expr.unwrap_span() {
        OutputExpr::Literal(_) => true,
        OutputExpr::UnaryOperator(u)
            if matches!(
                u.op,
                crate::output::UnaryOperator::Void | crate::output::UnaryOperator::Typeof
            ) =>
        {
            is_constant(&u.expr)
        }
        OutputExpr::Parenthesized(inner) | OutputExpr::Spread(inner) => is_constant(inner),
        OutputExpr::LiteralArray(entries) => entries.iter().all(is_constant),
        OutputExpr::LiteralMap(entries) => entries.iter().all(|entry| match entry {
            OutputLiteralMapEntry::Property { value, .. } => is_constant(value),
            OutputLiteralMapEntry::Spread(expr) => is_constant(expr),
        }),
        _ => false,
    }
}
