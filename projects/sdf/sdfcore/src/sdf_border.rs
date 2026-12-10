use crate::BSdfMaterial;
use branded_id::U32Id;

/// What a `bricks` or `cells` pattern fills between its pieces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SdfBorder {
    /// No seam.
    None,

    /// A seam `width` wide of one material.
    Seam {
        material_id: U32Id<BSdfMaterial>,

        width: f64,
    },
}

impl SdfBorder {
    /// The seam's material, or `None` for no seam.
    pub fn material_id(self) -> Option<U32Id<BSdfMaterial>> {
        match self {
            SdfBorder::None => None,
            SdfBorder::Seam { material_id, .. } => Some(material_id),
        }
    }
}
