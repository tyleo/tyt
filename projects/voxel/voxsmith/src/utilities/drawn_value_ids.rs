use branded_id::U32Id;
use voxcore::{BVoxProperty, BVoxValuePoolValue, VoxPalette};

/// The value id each material of `palette` draws for `property_id`, in
/// material order.
pub fn drawn_value_ids(
    palette: &VoxPalette,
    property_id: U32Id<BVoxProperty>,
) -> Vec<U32Id<BVoxValuePoolValue>> {
    palette
        .iter_materials()
        .map(|material_id| {
            palette
                .value_id(material_id, property_id)
                .expect("a live material holds a value for every property")
        })
        .collect()
}
