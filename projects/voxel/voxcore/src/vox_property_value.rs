use crate::VoxValue;

/// One value of a property, of the kind its value pool holds.
#[derive(Clone, Debug, PartialEq)]
pub enum VoxPropertyValue {
    /// A `bool` value.
    Bool(bool),

    /// A `float` value.
    Float(f64),

    /// An `int` value.
    Int(i64),

    /// A `json` value.
    Json(VoxValue),

    /// A `string` value.
    String(String),

    /// A `vec-2-float` value.
    Vec2Float([f64; 2]),

    /// A `vec-2-int` value.
    Vec2Int([i64; 2]),

    /// A `vec-3-float` value.
    Vec3Float([f64; 3]),

    /// A `vec-3-int` value.
    Vec3Int([i64; 3]),

    /// A `vec-4-float` value.
    Vec4Float([f64; 4]),

    /// A `vec-4-int` value.
    Vec4Int([i64; 4]),
}
