use crate::{
    Error, MaterialTable, PosedValues, RenderMaterial, RenderObject, RenderScene, Result,
    VoxelFlatten, posed_placements,
};
use branded_id::U32Id;
use voxcore::{BVoxObject, BVoxVoxel, VoxClipPose, VoxExt, VoxMain};

/// The scene of the objects `object_ids` of `main` posed by `pose`, at
/// `scene_scale` times their size, its materials listed in `materials`.
/// Errors as [`RenderScene::from_posed_vox_main`] does.
pub fn flatten_scene<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    scene_scale: f64,
    pose: &VoxClipPose,
    materials: &mut MaterialTable,
) -> Result<RenderScene> {
    if !(scene_scale.is_finite() && scene_scale > 0.0) {
        return Err(Error::SceneScale { scene_scale });
    }

    let values = PosedValues::new(main, pose)?;
    let mut scene = RenderScene::default();

    for &object_id in object_ids {
        let Some(object) = main.object(object_id) else {
            return Err(Error::UnknownVoxObject { object_id });
        };

        let mut voxels: Vec<(U32Id<BVoxVoxel>, RenderMaterial)> = object
            .iter_live()
            .map(|voxel_id| (voxel_id, RenderMaterial::default()))
            .collect();

        VoxelFlatten::new(main, object, &values)?.fill(&mut voxels)?;

        let mut render_object = RenderObject::new(object.name().to_owned(), object.bounds())?;

        for (voxel_id, material) in voxels {
            let material_id = materials.id(&mut scene, material)?;

            render_object
                .set_voxel_material(voxel_id, Some(material_id))
                .expect("the render grid shares the object's bounds");
        }

        scene.retain_object(object_id, render_object)?;
    }

    scene.set_placements(&posed_placements(main, object_ids, scene_scale, pose)?)?;

    Ok(scene)
}
