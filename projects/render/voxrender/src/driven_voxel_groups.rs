use crate::{Error, PosedValues, Result, VoxelFlatten};
use branded_id::U32Id;
use std::collections::HashMap;
use voxcore::{BVoxObject, BVoxVoxel, VoxClipPose, VoxExt, VoxMain};

/// The [driven voxels](crate::driven_voxels) of object `object_id` of `main`
/// under `pose`, split into groups whose voxels resolve to equal materials
/// under every pose. A group's voxels hold the same material in the layer of
/// each property a flatten reads. The groups come in the raster order of
/// their first voxels, each in raster order. Errors as `driven_voxels` does.
pub fn driven_voxel_groups<T: VoxExt>(
    main: &VoxMain<T>,
    object_id: U32Id<BVoxObject>,
    pose: &VoxClipPose,
) -> Result<Vec<Vec<U32Id<BVoxVoxel>>>> {
    let Some(object) = main.object(object_id) else {
        return Err(Error::UnknownVoxObject { object_id });
    };

    let values = PosedValues::new(main, pose)?;
    let flatten = VoxelFlatten::new(main, object, &values)?;

    if !flatten.drives_any() {
        return Ok(Vec::new());
    }

    let mut groups: Vec<Vec<U32Id<BVoxVoxel>>> = Vec::new();
    let mut group_of = HashMap::new();

    for voxel_id in object
        .iter_live()
        .filter(|&voxel_id| flatten.is_driven(voxel_id))
    {
        let group = *group_of
            .entry(flatten.sources(voxel_id))
            .or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });

        groups[group].push(voxel_id);
    }

    Ok(groups)
}
