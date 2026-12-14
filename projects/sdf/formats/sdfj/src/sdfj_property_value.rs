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

    /// A whole number.
    Int(i64),

    /// Any JSON value.
    Json(SdfjValue),

    /// A string.
    String(String),

    /// Two numbers.
    #[cfg_attr(feature = "serde", serde(rename = "vec-2-float"))]
    Vec2Float(#[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))] [f64; 2]),

    /// Two whole numbers.
    #[cfg_attr(feature = "serde", serde(rename = "vec-2-int"))]
    Vec2Int([i64; 2]),

    /// Three numbers.
    #[cfg_attr(feature = "serde", serde(rename = "vec-3-float"))]
    Vec3Float(#[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))] [f64; 3]),

    /// Three whole numbers.
    #[cfg_attr(feature = "serde", serde(rename = "vec-3-int"))]
    Vec3Int([i64; 3]),

    /// Four numbers.
    #[cfg_attr(feature = "serde", serde(rename = "vec-4-float"))]
    Vec4Float(#[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))] [f64; 4]),

    /// Four whole numbers.
    #[cfg_attr(feature = "serde", serde(rename = "vec-4-int"))]
    Vec4Int([i64; 4]),
}
