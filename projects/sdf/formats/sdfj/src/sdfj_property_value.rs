use crate::SdfjValue;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A material property's value, written with its kind:
/// `{ "kind": "float", "value": 0.8 }`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        content = "value",
        rename_all = "kebab-case",
        deny_unknown_fields
    )
)]
pub enum SdfjPropertyValue {
    /// A boolean.
    Bool(bool),

    /// A number.
    Float(#[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))] f64),

    /// A list of numbers.
    FloatArray(#[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))] Vec<f64>),

    /// A whole number.
    Int(i64),

    /// A list of whole numbers.
    IntArray(Vec<i64>),

    /// Any JSON value.
    Json(SdfjValue),

    /// A string.
    Text(String),
}
