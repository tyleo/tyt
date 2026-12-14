use crate::SdfValue;

/// A material property's value. The variant sets the kind a custom property
/// takes.
#[derive(Clone, Debug, PartialEq)]
pub enum SdfPropertyValue {
    /// A boolean.
    Bool(bool),

    /// A number.
    Float(f64),

    /// A whole number.
    Int(i64),

    /// A `json` value.
    Json(SdfValue),

    /// A string.
    String(String),

    /// Two numbers.
    Vec2Float([f64; 2]),

    /// Two whole numbers.
    Vec2Int([i64; 2]),

    /// Three numbers.
    Vec3Float([f64; 3]),

    /// Three whole numbers.
    Vec3Int([i64; 3]),

    /// Four numbers.
    Vec4Float([f64; 4]),

    /// Four whole numbers.
    Vec4Int([i64; 4]),
}
