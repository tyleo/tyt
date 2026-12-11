use crate::{Error, Result};
use branded_id::U32Id;
use std::collections::HashMap;
use ty_math::TyVector3U32;
use voxcore::{BVoxMaterial, BVoxPalette, VoxObject};

/// Builds an object from a Qubicle matrix grid of `size` holding
/// `voxel_count` voxels: a dense grid sized by the matrix, referencing the
/// shared palette on one layer, each solid voxel sampling its color material.
/// `solid_color` gives the color at a grid coordinate, or `None` for an empty
/// cell. Errors on an oversized grid or on voxels that do not fill the grid.
pub fn grid_object(
    size: [u32; 3],
    voxel_count: usize,
    palette_id: U32Id<BVoxPalette>,
    material_ids: &HashMap<[u8; 3], U32Id<BVoxMaterial>>,
    solid_color: impl Fn(u32, u32, u32) -> Option<[u8; 3]>,
) -> Result<VoxObject> {
    let [size_x, size_y, size_z] = size;
    let bounds = TyVector3U32::new(size_x, size_y, size_z);
    let mut object = VoxObject::new(String::new(), bounds).map_err(|_| {
        Error::invalid(format!(
            "matrix grid {size_x}x{size_y}x{size_z} exceeds the dense limit of {} cells",
            VoxObject::MAX_GRID_CELLS
        ))
    })?;

    let cell_count = VoxObject::volume_of(bounds);
    if voxel_count as u64 != cell_count {
        return Err(Error::invalid(format!(
            "matrix grid {size_x}x{size_y}x{size_z} has {cell_count} cells but holds {voxel_count} voxels"
        )));
    }

    object
        .retain_layer(palette_id)
        .expect("a new object has no live voxels");

    for x in 0..size_x {
        for y in 0..size_y {
            for z in 0..size_z {
                let Some(color) = solid_color(x, y, z) else {
                    continue;
                };
                let material_id = material_ids
                    .get(&color)
                    .copied()
                    .expect("every solid color is in the palette");
                let voxel_id = object
                    .voxel_id(TyVector3U32::new(x, y, z))
                    .expect("a coordinate inside the matrix is inside the grid");
                object
                    .retain_voxel(voxel_id, &[material_id])
                    .expect("one sample for the one layer");
            }
        }
    }

    Ok(object)
}
