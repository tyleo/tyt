use crate::{
    Error, Result,
    operations::sdf_doc::{
        EntryPaths, SdfMaterialProperties, SdfPlace, check_clip, check_pattern, check_shape2d,
        check_shape3d, check_step, shape3d_references,
    },
};
use branded_id::{IdSlice, IdVec, IteratorExt, U32Id};
use sdfcore::{BSdfMaterial, BSdfShape3d, BSdfStep, SdfEntryId, SdfShape3d, SdfState, SdfStep};
use std::collections::HashSet;

/// Runs the sdfj format's validation of the entries' arguments, the clips'
/// tracks, and the names over `state`, whose places are `places` and whose
/// materials hold `materials`. An error starts with the path of the first step
/// in `paths` that reaches the failing entry, or with the failing clip.
pub fn check_document(
    state: &SdfState,
    places: &[SdfPlace],
    paths: &EntryPaths,
    materials: &IdSlice<BSdfMaterial, SdfMaterialProperties>,
) -> Result<()> {
    let at = |path: String| move |message: String| Error::invalid(format!("{path}: {message}"));

    for (shape2d_id, shape) in state.shapes2d.iter().enumerate_ids() {
        check_shape2d(shape).map_err(at(paths.of(SdfEntryId::Shape2d(shape2d_id))))?;
    }

    let mut has_box: IdVec<BSdfShape3d, bool> = IdVec::with_capacity(state.shapes3d.len());

    for (shape3d_id, shape) in state.shapes3d.iter().enumerate_ids() {
        check_shape3d(shape, &has_box).map_err(at(paths.of(SdfEntryId::Shape3d(shape3d_id))))?;
        has_box.push(shape_has_box(shape, &has_box));
    }

    for (pattern_id, pattern) in state.patterns.iter().enumerate_ids() {
        check_pattern(pattern).map_err(at(paths.of(SdfEntryId::Pattern(pattern_id))))?;
    }

    for (step_id, step) in state.steps.iter().enumerate_ids() {
        check_step(step).map_err(at(paths.of(SdfEntryId::Step(step_id))))?;
    }

    for clip in &state.clips {
        check_clip(state, places, paths, materials, clip)
            .map_err(at(format!("clip {:?}", clip.name)))?;
    }

    check_names(
        "the root parts",
        "part",
        state
            .root_hierarchy_node_ids
            .iter()
            .map(|node_id| state.hierarchy_nodes[node_id.to_usize_id()].name.as_str()),
    )?;

    let mut checked_node_ids = HashSet::new();

    for place in places {
        if !checked_node_ids.insert(place.node_id) {
            continue;
        }

        let node = &state.hierarchy_nodes[place.node_id.to_usize_id()];
        let path = place.path.join("/");

        check_names(
            &path,
            "part",
            node.child_node_ids()
                .iter()
                .map(|node_id| state.hierarchy_nodes[node_id.to_usize_id()].name.as_str()),
        )?;

        for object_id in node.placed_object_ids() {
            let step_ids = &state.objects[object_id.to_usize_id()].step_ids;

            check_names(
                &path,
                "step",
                step_ids
                    .iter()
                    .map(|step_id| state.steps[step_id.to_usize_id()].name()),
            )?;

            check_onto(state, &path, step_ids)?;
        }
    }

    Ok(())
}

/// Whether `shape` has a box. `has_box` reads whether each earlier shape has
/// one.
fn shape_has_box(shape: &SdfShape3d, has_box: &IdVec<BSdfShape3d, bool>) -> bool {
    let (shape_ids, _) = shape3d_references(shape);
    let mut boxed = shape_ids
        .iter()
        .map(|shape_id| has_box[shape_id.to_usize_id()]);

    match shape {
        SdfShape3d::HalfSpace { .. } => false,

        SdfShape3d::Intersect { .. } | SdfShape3d::SmoothIntersect { .. } => {
            boxed.any(|boxed| boxed)
        }

        SdfShape3d::SmoothSubtract { .. } | SdfShape3d::Subtract { .. } => {
            boxed.next().expect("a subtract has a base")
        }

        _ => boxed.all(|boxed| boxed),
    }
}

/// Errors unless the `onto` of each step in the list `step_ids` at `path` lists
/// `add` steps earlier in the list.
fn check_onto(state: &SdfState, path: &str, step_ids: &[U32Id<BSdfStep>]) -> Result<()> {
    for (index, step_id) in step_ids.iter().enumerate() {
        let step = &state.steps[step_id.to_usize_id()];

        let (call, onto) = match step {
            SdfStep::Coat { onto, .. } => ("coat", onto),
            SdfStep::Paint { onto, .. } => ("paint", onto),
            SdfStep::Add { .. } | SdfStep::Carve { .. } | SdfStep::Set { .. } => continue,
        };

        for onto_id in onto.step_ids().into_iter().flatten() {
            let onto = &state.steps[onto_id.to_usize_id()];

            if !matches!(onto, SdfStep::Add { .. }) || !step_ids[..index].contains(onto_id) {
                return Err(Error::invalid(format!(
                    "{path}/{}: {call} onto must list add steps earlier in the list, not {:?}",
                    step.name(),
                    onto.name()
                )));
            }
        }
    }

    Ok(())
}

/// Errors unless every name of `kind` in the list `names` at `path` holds a
/// character and differs from the others.
fn check_names<'a>(path: &str, kind: &str, names: impl Iterator<Item = &'a str>) -> Result<()> {
    let mut seen = HashSet::new();

    for name in names {
        if name.is_empty() {
            return Err(Error::invalid(format!(
                "{path}: {kind} name must hold a character, not \"\""
            )));
        }

        if !seen.insert(name) {
            return Err(Error::invalid(format!(
                "{path}: {kind} name must be unique in its list, not {name:?} twice"
            )));
        }
    }

    Ok(())
}
