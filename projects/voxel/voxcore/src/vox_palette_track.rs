use crate::{BVoxMaterial, BVoxPalette, BVoxProperty, VoxInterpolation, VoxPaletteTrackValues};
use branded_id::U32Id;

/// A track that drives one property of one material.
#[derive(Clone, Debug, PartialEq)]
pub struct VoxPaletteTrack {
    /// The palette holding the material.
    pub palette_id: U32Id<BVoxPalette>,

    /// The material it drives.
    pub material_id: U32Id<BVoxMaterial>,

    /// The property it drives.
    pub property_id: U32Id<BVoxProperty>,

    /// How it moves between keys.
    pub interpolation: VoxInterpolation,

    /// Key times in seconds.
    pub times: Vec<f64>,

    /// The keys' values.
    pub values: VoxPaletteTrackValues,
}
