use crate::material_provenance;
use goxl::GoxlMaterial;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A `MATE` material preserved in the `goxl` ext, in stored order. A layer's
/// material is named by index into this list. Materials have no native voxcore
/// home, so they ride here verbatim.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct GoxlExtMaterial {
    /// Material name.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "String::is_empty")
    )]
    pub name: String,

    /// `[r, g, b, a]` linear base color. Goxel's default when the JSON omits
    /// it.
    #[cfg_attr(
        feature = "serde",
        serde(rename = "base-color", default = "base_color")
    )]
    pub base_color: [f32; 4],

    /// Metallic factor. Goxel's default when the JSON omits it.
    #[cfg_attr(feature = "serde", serde(default = "metallic"))]
    pub metallic: f32,

    /// Roughness factor. Goxel's default when the JSON omits it.
    #[cfg_attr(feature = "serde", serde(default = "roughness"))]
    pub roughness: f32,

    /// `[r, g, b]` emission color. Goxel's default when the JSON omits it.
    #[cfg_attr(feature = "serde", serde(default = "emission"))]
    pub emission: [f32; 3],

    /// Any further material-dictionary keys, preserved verbatim as raw bytes.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub extra: Vec<(String, Vec<u8>)>,
}

impl Default for GoxlExtMaterial {
    fn default() -> Self {
        material_provenance(&GoxlMaterial::default())
    }
}

#[cfg(feature = "serde")]
fn base_color() -> [f32; 4] {
    GoxlMaterial::default().base_color
}

#[cfg(feature = "serde")]
fn metallic() -> f32 {
    GoxlMaterial::default().metallic
}

#[cfg(feature = "serde")]
fn roughness() -> f32 {
    GoxlMaterial::default().roughness
}

#[cfg(feature = "serde")]
fn emission() -> [f32; 3] {
    GoxlMaterial::default().emission
}
