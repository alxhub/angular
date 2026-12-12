//! Phase: Order Ops
//!
//! Reorders update operations per element into Angular's canonical instruction order:
//! `styleMap` -> `classMap` -> `styleProp` -> `classProp` -> `attribute` -> `property`.

use crate::compilation::ComponentCompilationJob;
use crate::ir::{OpArena, OpId, UpdateOp, XrefId};
use crate::output::OutputExpr;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum OpOrderBucket {
    StyleMap = 0,
    ClassMap = 1,
    StyleProp = 2,
    ClassProp = 3,
    InterpolatedAttribute = 4,
    InterpolatedProperty = 5,
    NonInterpolatedProperty = 6,
    NonInterpolatedAttribute = 7,
    Control = 8,
}

fn classify_op(op: &UpdateOp) -> Option<OpOrderBucket> {
    match op {
        UpdateOp::StyleMap { .. } => Some(OpOrderBucket::StyleMap),
        UpdateOp::ClassMap { .. } => Some(OpOrderBucket::ClassMap),
        UpdateOp::StyleProp { .. } => Some(OpOrderBucket::StyleProp),
        UpdateOp::ClassProp { .. } => Some(OpOrderBucket::ClassProp),
        UpdateOp::Attribute { expression, .. } => {
            if matches!(expression, OutputExpr::Interpolation { .. }) {
                Some(OpOrderBucket::InterpolatedAttribute)
            } else {
                Some(OpOrderBucket::NonInterpolatedAttribute)
            }
        }
        UpdateOp::Property { expression, .. } | UpdateOp::DomProperty { expression, .. } => {
            if matches!(expression, OutputExpr::Interpolation { .. }) {
                Some(OpOrderBucket::InterpolatedProperty)
            } else {
                Some(OpOrderBucket::NonInterpolatedProperty)
            }
        }
        UpdateOp::TwoWayProperty { .. } => Some(OpOrderBucket::NonInterpolatedProperty),
        UpdateOp::Control { .. } => Some(OpOrderBucket::Control),
        _ => None,
    }
}

pub fn phase_order_ops(job: &mut ComponentCompilationJob) {
    if job.kind == crate::compilation::CompilationJobKind::Host {
        order_host_ops(job);
        return;
    }
    for unit in job.units_mut() {
        order_unit_update_ops(&mut unit.update);
    }
}

/// Host jobs: upstream `CREATE_ORDERING` puts legacy animation host listeners
/// (`@trigger.phase`) before the other listeners, and `UPDATE_HOST_ORDERING` orders updates as
/// interpolated DOM properties, DOM properties, attributes, the last style map, the last class
/// map, style properties, then class properties.
fn order_host_ops(job: &mut ComponentCompilationJob) {
    use crate::ir::CreateOp;

    let create_ids = job.root.create.ids();
    let is_legacy_listener = |op: &CreateOp| {
        matches!(
            op,
            CreateOp::Listener {
                is_legacy_animation_listener: true,
                ..
            }
        )
    };
    let mut legacy = Vec::new();
    let mut others = Vec::new();
    for id in create_ids {
        let Some(op) = job.root.create.get(id).cloned() else {
            continue;
        };
        job.root.create.remove(id);
        if is_legacy_listener(&op) {
            legacy.push(op);
        } else {
            others.push(op);
        }
    }
    for op in legacy.into_iter().chain(others) {
        job.root.create.push_back(op);
    }

    let update_ids = job.root.update.ids();
    let mut buckets: [Vec<UpdateOp>; 7] = Default::default();
    let mut unhandled = Vec::new();
    for id in update_ids {
        let Some(op) = job.root.update.get(id).cloned() else {
            continue;
        };
        job.root.update.remove(id);
        let bucket = match &op {
            UpdateOp::DomProperty { expression, .. } => {
                if matches!(expression, OutputExpr::Interpolation { .. }) {
                    0
                } else {
                    1
                }
            }
            UpdateOp::Attribute { .. } => 2,
            UpdateOp::StyleMap { .. } => 3,
            UpdateOp::ClassMap { .. } => 4,
            UpdateOp::StyleProp { .. } => 5,
            UpdateOp::ClassProp { .. } => 6,
            _ => {
                unhandled.push(op);
                continue;
            }
        };
        buckets[bucket].push(op);
    }
    // `keepLast` for style and class maps.
    for map_bucket in [3, 4] {
        if let Some(last) = buckets[map_bucket].pop() {
            buckets[map_bucket] = vec![last];
        }
    }
    for op in buckets.into_iter().flatten().chain(unhandled) {
        job.root.update.push_back(op);
    }
}

fn order_unit_update_ops(arena: &mut OpArena<UpdateOp>) {
    let ids = arena.ids();
    let mut chunks: Vec<Vec<OpId>> = Vec::new();
    let mut current_chunk: Vec<OpId> = Vec::new();
    let mut current_target: Option<XrefId> = None;

    for id in ids {
        let Some(op) = arena.get(id) else {
            continue;
        };

        let target = op.target();
        let bucket = classify_op(op);

        if bucket.is_none() {
            if !current_chunk.is_empty() {
                chunks.push(std::mem::take(&mut current_chunk));
                current_target = None;
            }
            continue;
        }

        if let Some(t) = target {
            if current_target != Some(t) && current_target.is_some() {
                chunks.push(std::mem::take(&mut current_chunk));
            }
            current_target = Some(t);
        }

        current_chunk.push(id);
    }

    if !current_chunk.is_empty() {
        chunks.push(current_chunk);
    }

    for chunk in chunks {
        if chunk.len() <= 1 {
            continue;
        }

        let mut ops: Vec<UpdateOp> = chunk
            .iter()
            .filter_map(|&id| arena.get(id).cloned())
            .collect();

        // Separate into buckets
        let mut style_maps: Vec<UpdateOp> = Vec::new();
        let mut class_maps: Vec<UpdateOp> = Vec::new();
        let mut style_props: Vec<UpdateOp> = Vec::new();
        let mut class_props: Vec<UpdateOp> = Vec::new();
        let mut interp_attrs: Vec<UpdateOp> = Vec::new();
        let mut interp_props: Vec<UpdateOp> = Vec::new();
        let mut non_interp_props: Vec<UpdateOp> = Vec::new();
        let mut non_interp_attrs: Vec<UpdateOp> = Vec::new();
        let mut controls: Vec<UpdateOp> = Vec::new();

        for op in ops.drain(..) {
            match classify_op(&op) {
                Some(OpOrderBucket::StyleMap) => style_maps.push(op),
                Some(OpOrderBucket::ClassMap) => class_maps.push(op),
                Some(OpOrderBucket::StyleProp) => style_props.push(op),
                Some(OpOrderBucket::ClassProp) => class_props.push(op),
                Some(OpOrderBucket::InterpolatedAttribute) => interp_attrs.push(op),
                Some(OpOrderBucket::InterpolatedProperty) => interp_props.push(op),
                Some(OpOrderBucket::NonInterpolatedProperty) => non_interp_props.push(op),
                Some(OpOrderBucket::NonInterpolatedAttribute) => non_interp_attrs.push(op),
                Some(OpOrderBucket::Control) => controls.push(op),
                None => {}
            }
        }

        // Keep last for StyleMap and ClassMap
        if style_maps.len() > 1 {
            let last = style_maps.pop().unwrap();
            style_maps.clear();
            style_maps.push(last);
        }
        if class_maps.len() > 1 {
            let last = class_maps.pop().unwrap();
            class_maps.clear();
            class_maps.push(last);
        }

        let mut reordered: Vec<UpdateOp> = Vec::new();
        reordered.extend(style_maps);
        reordered.extend(class_maps);
        reordered.extend(style_props);
        reordered.extend(class_props);
        reordered.extend(interp_attrs);
        reordered.extend(interp_props);
        reordered.extend(non_interp_props);
        reordered.extend(non_interp_attrs);
        reordered.extend(controls);

        // Replace operations in the arena in the reordered sequence
        for (i, &id) in chunk.iter().enumerate() {
            if i < reordered.len() {
                arena.replace(id, reordered[i].clone());
            } else {
                arena.remove(id);
            }
        }
    }
}
