use crate::operations::sdf_doc::SdfMaterialProperties;
use branded_id::{IdSlice, U32Id};
use sdfcore::BSdfMaterial;
use std::collections::HashMap;
use voxcore::{BVoxMaterial, BVoxPalette};

/// The palette that a document's palette tracks drive.
pub struct PaletteTargets<'a> {
    /// The palette's id.
    pub palette_id: U32Id<BVoxPalette>,

    /// The palette material of each model material a voxel holds.
    pub material_ids: &'a HashMap<U32Id<BSdfMaterial>, U32Id<BVoxMaterial>>,

    /// The properties of each model material.
    pub materials: &'a IdSlice<BSdfMaterial, SdfMaterialProperties>,
}
