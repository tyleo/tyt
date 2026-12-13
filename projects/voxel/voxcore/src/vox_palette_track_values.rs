use crate::VoxValue;

/// A [`VoxPaletteTrack`](crate::VoxPaletteTrack)'s values, of the kind its
/// property's value pool holds.
#[derive(Clone, Debug, PartialEq)]
pub enum VoxPaletteTrackValues {
    /// Values for a `bool` property.
    Bool(Vec<bool>),

    /// Values for a `float` property.
    Float(Vec<f64>),

    /// Values for an `int` property.
    Int(Vec<i64>),

    /// Values for a `json` property.
    Json(Vec<VoxValue>),

    /// Values for a `string` property.
    String(Vec<String>),

    /// Values for a `vec-2-float` property.
    Vec2Float(Vec<[f64; 2]>),

    /// Values for a `vec-2-int` property.
    Vec2Int(Vec<[i64; 2]>),

    /// Values for a `vec-3-float` property.
    Vec3Float(Vec<[f64; 3]>),

    /// Values for a `vec-3-int` property.
    Vec3Int(Vec<[i64; 3]>),

    /// Values for a `vec-4-float` property.
    Vec4Float(Vec<[f64; 4]>),

    /// Values for a `vec-4-int` property.
    Vec4Int(Vec<[i64; 4]>),
}
