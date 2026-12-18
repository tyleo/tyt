use crate::{
    BRenderMaterial, MaterialTable, PosedValues, RenderMaterial, RenderScene, Result, VoxelFlatten,
    flatten_scene, posed_placements,
};
use branded_id::U32Id;
use std::collections::HashSet;
use voxcore::{
    BVoxMaterial, BVoxObject, BVoxPalette, BVoxVoxel, VoxClipPose, VoxExt, VoxMain, VoxObject,
};

/// The scene of a document's objects, kept from pose to pose. A pose moves
/// the placements and resolves again only the voxels some pose has driven.
/// The scene then draws as
/// [`RenderScene::from_posed_vox_main`] draws for the pose, at a small part
/// of its cost. Its materials keep every value a pose has resolved, so their
/// ids and listing differ from a fresh flatten's.
pub struct PosedScene<'a, T> {
    main: &'a VoxMain<T>,

    object_ids: Vec<U32Id<BVoxObject>>,

    scene_scale: f64,

    scene: RenderScene,

    materials: MaterialTable,

    /// The driven palette, material, and property triples whose voxels the
    /// scene has looked up.
    found: HashSet<(U32Id<BVoxPalette>, U32Id<BVoxMaterial>, String)>,

    /// Each object's voxels some pose has driven, in groups.
    driven: Vec<(U32Id<BVoxObject>, Vec<DrivenGroup>)>,
}

/// Voxels of one object that hold the same materials in the layers a flatten
/// reads, so every pose resolves them to one material.
struct DrivenGroup {
    /// The materials the voxels hold, as [`VoxelFlatten::sources`] lists
    /// them.
    sources: Vec<U32Id<BVoxMaterial>>,

    voxels: Vec<U32Id<BVoxVoxel>>,

    /// The material every voxel of the group holds in the scene, or `None`
    /// while some voxel of the group may hold another.
    material_id: Option<U32Id<BRenderMaterial>>,
}

impl<'a, T: VoxExt> PosedScene<'a, T> {
    /// The objects `object_ids` of `main` at rest, at `scene_scale` times
    /// their size. Errors as [`RenderScene::from_vox_main`] does.
    pub fn new(
        main: &'a VoxMain<T>,
        object_ids: &[U32Id<BVoxObject>],
        scene_scale: f64,
    ) -> Result<Self> {
        let mut materials = MaterialTable::default();
        let scene = flatten_scene(
            main,
            object_ids,
            scene_scale,
            &VoxClipPose::default(),
            &mut materials,
        )?;

        Ok(PosedScene {
            main,
            object_ids: object_ids.to_vec(),
            scene_scale,
            scene,
            materials,
            found: HashSet::new(),
            driven: object_ids
                .iter()
                .map(|&object_id| (object_id, Vec::new()))
                .collect(),
        })
    }

    /// The scene in its last pose.
    pub fn scene(&self) -> &RenderScene {
        &self.scene
    }

    /// The scene, for lights, views, and a sky, which every pose keeps.
    pub fn scene_mut(&mut self) -> &mut RenderScene {
        &mut self.scene
    }

    /// Poses the scene by `pose`. Errors as
    /// [`RenderScene::from_posed_vox_main`] does on what `pose` drives and
    /// shows. An error can leave the scene partly posed.
    pub fn pose(&mut self, pose: &VoxClipPose) -> Result<()> {
        let values = PosedValues::new(self.main, pose)?;
        let placements = posed_placements(self.main, &self.object_ids, self.scene_scale, pose)?;

        let unfound = values.keys().any(|(palette_id, material_id, property)| {
            !self
                .found
                .contains(&(palette_id, material_id, property.to_owned()))
        });

        if unfound {
            for (object_id, groups) in &mut self.driven {
                let object = flattened(self.main, *object_id);
                let flatten = VoxelFlatten::new(self.main, object, &values)?;

                if !flatten.drives_any() {
                    continue;
                }

                let known: HashSet<U32Id<BVoxVoxel>> = groups
                    .iter()
                    .flat_map(|group| group.voxels.iter().copied())
                    .collect();

                let found = object
                    .iter_live()
                    .filter(|&voxel_id| flatten.is_driven(voxel_id) && !known.contains(&voxel_id));

                for voxel_id in found {
                    let sources = flatten.sources(voxel_id);

                    match groups.iter_mut().find(|group| group.sources == sources) {
                        Some(group) => {
                            group.voxels.push(voxel_id);
                            group.material_id = None;
                        }

                        None => groups.push(DrivenGroup {
                            sources,
                            voxels: vec![voxel_id],
                            material_id: None,
                        }),
                    }
                }
            }

            self.found
                .extend(values.keys().map(|(palette_id, material_id, property)| {
                    (palette_id, material_id, property.to_owned())
                }));
        }

        for (object_id, groups) in &mut self.driven {
            if groups.is_empty() {
                continue;
            }

            let flatten = VoxelFlatten::new(self.main, flattened(self.main, *object_id), &values)?;

            for group in groups {
                let mut first = [(group.voxels[0], RenderMaterial::default())];

                flatten.fill(&mut first)?;

                let [(_, material)] = first;
                let material_id = self.materials.id(&mut self.scene, material)?;

                if group.material_id == Some(material_id) {
                    continue;
                }

                group.material_id = None;

                for &voxel_id in &group.voxels {
                    self.scene
                        .set_voxel_material(*object_id, voxel_id, Some(material_id))?;
                }

                group.material_id = Some(material_id);
            }
        }

        self.scene.set_placements(&placements)
    }
}

/// The object `object_id` of `main`, which a posed scene flattened.
fn flattened<T: VoxExt>(main: &VoxMain<T>, object_id: U32Id<BVoxObject>) -> &VoxObject {
    main.object(object_id)
        .expect("the scene flattened each of its objects")
}
