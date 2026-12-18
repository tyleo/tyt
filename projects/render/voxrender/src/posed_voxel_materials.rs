use crate::{Error, PosedValues, RenderMaterial, Result, VoxelFlatten};
use branded_id::U32Id;
use voxcore::{BVoxObject, BVoxVoxel, VoxClipPose, VoxExt, VoxMain};

/// The materials of the live voxels `voxel_ids` of object `object_id` of
/// `main` under `pose`, in order: the values
/// [`RenderScene::from_posed_vox_main`](crate::RenderScene::from_posed_vox_main)
/// gives the voxels. A scene checks their ranges when it retains them.
/// Errors when `object_id` is not one of `main`'s, when a voxel holds no
/// material, and as `from_posed_vox_main` does on the object's palette and
/// on what `pose` drives.
pub fn posed_voxel_materials<T: VoxExt>(
    main: &VoxMain<T>,
    object_id: U32Id<BVoxObject>,
    voxel_ids: &[U32Id<BVoxVoxel>],
    pose: &VoxClipPose,
) -> Result<Vec<RenderMaterial>> {
    let Some(object) = main.object(object_id) else {
        return Err(Error::UnknownVoxObject { object_id });
    };

    if let Some(&voxel_id) = voxel_ids
        .iter()
        .find(|&&voxel_id| !object.is_live(voxel_id))
    {
        return Err(Error::DeadVoxel { voxel_id });
    }

    let values = PosedValues::new(main, pose)?;

    let mut voxels: Vec<(U32Id<BVoxVoxel>, RenderMaterial)> = voxel_ids
        .iter()
        .map(|&voxel_id| (voxel_id, RenderMaterial::default()))
        .collect();

    VoxelFlatten::new(main, object, &values)?.fill(&mut voxels)?;

    Ok(voxels.into_iter().map(|(_, material)| material).collect())
}
