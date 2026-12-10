use crate::SdfValue;

/// A material property's value. The variant sets the kind a custom property
/// takes.
#[derive(Clone, Debug, PartialEq)]
pub enum SdfPropertyValue {
    /// A boolean.
    Bool(bool),

    /// A number.
    Float(f64),

    /// A list of numbers.
    FloatArray(Vec<f64>),

    /// An `int` of one number.
    Int(i64),

    /// An `int` of a list of numbers.
    IntArray(Vec<i64>),

    /// A `json` value.
    Json(SdfValue),

    /// A string.
    Text(String),
}
