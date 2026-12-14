use crate::SdfMap;

/// One palette track value, in the form its property takes. Unlike
/// [`SdfValue`](crate::SdfValue), a number keeps its spelling, so an `int`
/// property can reject `1.0`.
#[derive(Clone, Debug, PartialEq)]
pub enum SdfPaletteTrackValue {
    /// An ordered list of values.
    Array(Vec<SdfPaletteTrackValue>),

    /// A boolean.
    Bool(bool),

    /// A number spelled with a fraction or an exponent, or past the `i64`
    /// range.
    Float(f64),

    /// A number spelled as an integer.
    Int(i64),

    /// A null value.
    Null,

    /// An ordered set of key/value pairs.
    Object(SdfMap),

    /// A string.
    Text(String),
}
