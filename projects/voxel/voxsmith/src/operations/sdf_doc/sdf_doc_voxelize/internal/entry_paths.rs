use crate::operations::sdf_doc::{SdfPlace, shape2d_references, shape3d_references};
use branded_id::U32Id;
use sdfcore::{
    BSdfMaterial, BSdfShape2d, BSdfShape3d, SdfEntryId, SdfMaterial, SdfPattern, SdfState, SdfStep,
    SdfStepMaterial,
};
use std::collections::HashMap;

/// The path of part names and step name of the first step that reaches each
/// entry. An error about an entry starts with the entry's path.
#[derive(Clone, Debug, Default)]
pub struct EntryPaths {
    paths: HashMap<SdfEntryId, String>,
}

impl EntryPaths {
    /// The paths of the entries of `state`, whose places are `places`.
    pub fn new(state: &SdfState, places: &[SdfPlace]) -> Self {
        let mut paths = Self::default();

        for place in places {
            let node = &state.hierarchy_nodes[place.node_id.to_usize_id()];

            for object_id in node.placed_object_ids() {
                for &step_id in &state.objects[object_id.to_usize_id()].step_ids {
                    let step = &state.steps[step_id.to_usize_id()];
                    let path = format!("{}/{}", place.path.join("/"), step.name());

                    let (shape_ids, material) = match step {
                        SdfStep::Add {
                            shape_id, material, ..
                        }
                        | SdfStep::Paint {
                            shape_id, material, ..
                        } => (vec![*shape_id], Some(*material)),

                        SdfStep::Carve { shape_id, .. } => (vec![*shape_id], None),

                        SdfStep::Coat {
                            material, within, ..
                        } => (within.shape_id().into_iter().collect(), Some(*material)),

                        SdfStep::Set { material, .. } => (Vec::new(), Some(*material)),
                    };

                    for shape_id in shape_ids {
                        paths.reach3d(state, shape_id, &path);
                    }

                    match material {
                        Some(SdfStepMaterial::Material(material_id)) => {
                            paths.reach_material(state, material_id, &path);
                        }

                        Some(SdfStepMaterial::Pattern(pattern_id)) => {
                            paths.reach(SdfEntryId::Pattern(pattern_id), &path);

                            let pattern = &state.patterns[pattern_id.to_usize_id()];

                            for material_id in pattern_material_ids(pattern) {
                                paths.reach_material(state, material_id, &path);
                            }
                        }

                        None => {}
                    }

                    paths.reach(SdfEntryId::Step(step_id), &path);
                }
            }
        }

        paths
    }

    /// Where an error about the entry at `entry_id` points: the path of the
    /// first step that reaches it, or its place in its table when no step
    /// does.
    pub fn of(&self, entry_id: SdfEntryId) -> String {
        match self.paths.get(&entry_id) {
            Some(path) => path.clone(),
            None => entry_id.to_string(),
        }
    }

    /// Whether a step of a placed part reaches the entry at `entry_id`.
    pub fn reaches(&self, entry_id: SdfEntryId) -> bool {
        self.paths.contains_key(&entry_id)
    }

    /// Records `path` for the entry at `entry_id` unless an earlier step
    /// reached it. Returns whether the entry was new.
    fn reach(&mut self, entry_id: SdfEntryId, path: &str) -> bool {
        if self.paths.contains_key(&entry_id) {
            return false;
        }

        self.paths.insert(entry_id, path.to_string());
        true
    }

    /// Records `path` for the material at `material_id` and, for a shade, its
    /// `shades` call and base material, unless an earlier step reached them.
    fn reach_material(&mut self, state: &SdfState, material_id: U32Id<BSdfMaterial>, path: &str) {
        if !self.reach(SdfEntryId::Material(material_id), path) {
            return;
        }

        if let SdfMaterial::Shade { shades_id, .. } = &state.materials[material_id.to_usize_id()] {
            self.reach(SdfEntryId::Shades(*shades_id), path);

            let base_id = state.shades[shades_id.to_usize_id()].base_id;
            self.reach_material(state, base_id, path);
        }
    }

    /// Records `path` for the 3D shape at `shape3d_id` and the shapes it
    /// references, unless an earlier step reached them.
    fn reach3d(&mut self, state: &SdfState, shape3d_id: U32Id<BSdfShape3d>, path: &str) {
        if !self.reach(SdfEntryId::Shape3d(shape3d_id), path) {
            return;
        }

        let (shape_ids, profile_id) = shape3d_references(&state.shapes3d[shape3d_id.to_usize_id()]);

        for shape_id in shape_ids {
            self.reach3d(state, shape_id, path);
        }

        if let Some(profile_id) = profile_id {
            self.reach2d(state, profile_id, path);
        }
    }

    /// Records `path` for the 2D shape at `shape2d_id` and the shapes it
    /// references, unless an earlier step reached them.
    fn reach2d(&mut self, state: &SdfState, shape2d_id: U32Id<BSdfShape2d>, path: &str) {
        if !self.reach(SdfEntryId::Shape2d(shape2d_id), path) {
            return;
        }

        for shape_id in shape2d_references(&state.shapes2d[shape2d_id.to_usize_id()]) {
            self.reach2d(state, shape_id, path);
        }
    }
}

/// The materials `pattern` picks among.
fn pattern_material_ids(pattern: &SdfPattern) -> Vec<U32Id<BSdfMaterial>> {
    match pattern {
        SdfPattern::Bands { material_ids, .. }
        | SdfPattern::Checker { material_ids, .. }
        | SdfPattern::Gradient { material_ids, .. }
        | SdfPattern::Grain { material_ids, .. }
        | SdfPattern::Noise { material_ids, .. } => material_ids.clone(),

        SdfPattern::Bricks {
            material_ids,
            border,
            ..
        }
        | SdfPattern::Cells {
            material_ids,
            border,
            ..
        } => material_ids
            .iter()
            .copied()
            .chain(border.material_id())
            .collect(),

        SdfPattern::Speckle {
            base_id,
            accent_ids,
            ..
        } => [*base_id]
            .into_iter()
            .chain(accent_ids.iter().copied())
            .collect(),
    }
}
