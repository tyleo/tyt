use branded_id::U32Id;
use voxcore::{BVoxProperty, VoxExt, VoxMain, VoxPalette, VoxValuePool};

/// The value pool `palette`'s property `property_id` draws from.
pub fn property_value_pool<'a, T: VoxExt>(
    main: &'a VoxMain<T>,
    palette: &VoxPalette,
    property_id: U32Id<BVoxProperty>,
) -> &'a VoxValuePool {
    let value_pool_id = palette
        .property(property_id)
        .expect("the property is one of the palette's")
        .value_pool_id;

    main.value_pool(value_pool_id)
        .expect("a property draws from a live value pool")
}
