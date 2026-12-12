//! Phase: Generate Temporary Variables (port of upstream `phases/temporary_variables.ts`).
//!
//! Find all assignments and usages of temporary variables, which are linked to each other with
//! cross references. Generate names for each cross-reference, and add a `DeclareVarStmt` to
//! initialize them at the beginning of the update block.
//!
//! TODO: Sometimes, it will be possible to reuse names across different subexpressions. For
//! example, in the double keyed read `a?.[f()]?.[f()]`, the two function calls have non-
//! overlapping scopes. Implement an algorithm for reuse.

use std::collections::HashMap;

use crate::compilation::ComponentCompilationJob;
use crate::ir::{IrOp, OpArena, UpdateOp, VisitorContextFlag, XrefId};
use crate::output::{OutputExpr, OutputStmt};

pub fn phase_generate_temporary_variables(job: &mut ComponentCompilationJob) {
    for unit in job.units_mut() {
        let create_statements = generate_temporaries(&mut unit.create);
        unit.create.prepend(create_statements);
        let update_statements = generate_temporaries(&mut unit.update);
        unit.update.prepend(update_statements);
        unit.for_each_function_mut(|func| {
            let statements: Vec<UpdateOp> = generate_temporaries(&mut func.ops);
            func.ops.prepend(statements);
        });
    }
}

/// Names the temporaries of each op of a list, returning the declarations of the names (upstream
/// `generateTemporaries`).
fn generate_temporaries<T: IrOp>(ops: &mut OpArena<T>) -> Vec<T> {
    let mut generated_statements = Vec::new();

    // For each op, search for any variables that are assigned or read. For each variable, generate
    // a name and produce a `DeclareVarStmt` to the beginning of the block.
    for (op_count, id) in ops.ids().into_iter().enumerate() {
        let op = ops.get_mut(id).unwrap();

        // Identify the final time each temp var is read (by the position of the read in the
        // visiting order, since upstream compares the read expressions by identity).
        let mut final_reads: HashMap<XrefId, usize> = HashMap::new();
        let mut read_index = 0;
        op.visit_expressions(
            &mut |expr, flags| {
                if flags.contains(VisitorContextFlag::IN_CHILD_OPERATION) {
                    return;
                }
                if let OutputExpr::ReadTemporary { xref, .. } = expr {
                    final_reads.insert(*xref, read_index);
                    read_index += 1;
                }
            },
            VisitorContextFlag::NONE,
        );

        // Name the temp vars, accounting for the fact that a name can be reused after it has been
        // read for the final time.
        let mut count: isize = 0;
        let mut assigned: Vec<XrefId> = Vec::new();
        let mut defs: Vec<(XrefId, String)> = Vec::new();
        let mut read_index = 0;
        op.transform_expressions(
            &mut |expr, flags| {
                if flags.contains(VisitorContextFlag::IN_CHILD_OPERATION) {
                    return expr;
                }
                match expr {
                    OutputExpr::AssignTemporary { expr, xref, .. } => {
                        if !assigned.contains(&xref) {
                            assigned.push(xref);
                            // TODO: Exactly replicate the naming scheme used by
                            // `TemplateDefinitionBuilder`. It seems to rely on an expression index
                            // instead of an op index.
                            defs.push((xref, format!("tmp_{}_{}", op_count, count)));
                            count += 1;
                        }
                        OutputExpr::AssignTemporary {
                            expr,
                            xref,
                            name: Some(assign_name(&defs, xref)),
                        }
                    }
                    OutputExpr::ReadTemporary { xref, .. } => {
                        if final_reads.get(&xref) == Some(&read_index) {
                            count -= 1;
                        }
                        read_index += 1;
                        OutputExpr::ReadTemporary {
                            xref,
                            name: Some(assign_name(&defs, xref)),
                        }
                    }
                    other => other,
                }
            },
            VisitorContextFlag::NONE,
        );

        // Add declarations for the temp vars.
        let mut declared: Vec<&String> = Vec::new();
        for (_, name) in &defs {
            if !declared.contains(&name) {
                declared.push(name);
            }
        }
        generated_statements.extend(
            declared
                .into_iter()
                .map(|name| T::from_statement(OutputStmt::declare_let(name.clone()))),
        );
        if op.is_listener_like() || op.nested_ops().is_some() {
            let nested = op.nested_ops_mut().unwrap();
            let statements: Vec<UpdateOp> = generate_temporaries(nested);
            nested.prepend(statements);
        }
    }

    generated_statements
}

/// Upstream `assignName`: the name assigned to a temporary.
fn assign_name(names: &[(XrefId, String)], xref: XrefId) -> String {
    match names.iter().find(|(x, _)| *x == xref) {
        Some((_, name)) => name.clone(),
        None => panic!("Found xref with unassigned name: {}", xref),
    }
}
