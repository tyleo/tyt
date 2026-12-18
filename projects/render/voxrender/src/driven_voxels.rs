use crate::{Error, PosedValues, Result, VoxelFlatten};
use branded_id::U32Id;
use voxcore::{BVoxObject, BVoxVoxel, VoxClipPose, VoxExt, VoxMain};

/// The live voxels of object `object_id` of `main` that read a value `pose`
/// drives, in raster order. A voxel reads a driven value when the pose drives
/// a property for the voxel's material in that property's layer. Errors when
/// `object_id` is not one of `main`'s, when voxcore refuses the object's
/// effective palette, and when `pose` drives a palette, material, or property
/// `main` lacks.
pub fn driven_voxels<T: VoxExt>(
    main: &VoxMain<T>,
    object_id: U32Id<BVoxObject>,
    pose: &VoxClipPose,
) -> Result<Vec<U32Id<BVoxVoxel>>> {
    let Some(object) = main.object(object_id) else {
        return Err(Error::UnknownVoxObject { object_id });
    };

    let values = PosedValues::new(main, pose)?;
    let flatten = VoxelFlatten::new(main, object, &values)?;

    if !flatten.drives_any() {
        return Ok(Vec::new());
    }

    Ok(object
        .iter_live()
        .filter(|&voxel_id| flatten.is_driven(voxel_id))
        .collect())
}
