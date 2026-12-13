use crate::{BVoxMaterial, BVoxPalette, BVoxProperty, VoxPropertyValue};
use branded_id::U32Id;

/// A palette track's value at a sampled time.
#[derive(Clone, Debug, PartialEq)]
pub struct VoxMaterialValue {
    /// The palette holding the material.
    pub palette_id: U32Id<BVoxPalette>,

    /// The material the track drives.
    pub material_id: U32Id<BVoxMaterial>,

    /// The property the track drives.
    pub property_id: U32Id<BVoxProperty>,

    /// The value the material shows for the property.
    pub value: VoxPropertyValue,
}
