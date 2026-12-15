use crate::{SdfjAxis, SdfjBorder};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

/// A pattern picking one material per cell: an entry of
/// [`SdfjRuntimeState::patterns`](crate::SdfjRuntimeState::patterns). `kind`
/// holds the call.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SdfjPattern {
    /// Slabs across an axis that cycle through the materials.
    Bands {
        materials: Vec<u32>,

        axis: SdfjAxis,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        period: f64,

        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        warp: f64,

        #[cfg_attr(feature = "serde", serde(default))]
        seed: i32,
    },

    /// Courses of bricks that each take a random pick, with a border between
    /// them.
    Bricks {
        materials: Vec<u32>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        length: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        height: f64,

        #[cfg_attr(feature = "serde", serde(default = "crate::y_axis"))]
        axis: SdfjAxis,

        seed: i32,

        #[cfg_attr(feature = "serde", serde(default = "no_border"))]
        border: SdfjBorder,
    },

    /// Irregular cells that each take a random pick, with a border between
    /// them.
    Cells {
        materials: Vec<u32>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        size: f64,

        seed: i32,

        #[cfg_attr(feature = "serde", serde(default = "no_border"))]
        border: SdfjBorder,
    },

    /// Cubes that alternate the materials.
    Checker {
        materials: Vec<u32>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        size: f64,
    },

    /// Equal spans along an axis that take the materials in order.
    Gradient {
        materials: Vec<u32>,

        axis: SdfjAxis,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        from: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to: f64,

        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        warp: f64,

        #[cfg_attr(feature = "serde", serde(default))]
        seed: i32,
    },

    /// Rings around an axis that each take a random pick.
    Grain {
        materials: Vec<u32>,

        axis: SdfjAxis,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        period: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        warp: f64,

        seed: i32,
    },

    /// Fractal noise split into value ranges that take the materials in order.
    Noise {
        materials: Vec<u32>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        scale: f64,

        #[cfg_attr(feature = "serde", serde(default = "crate::four_octaves"))]
        octaves: NonZeroU32,

        seed: i32,
    },

    /// A base material with random accents.
    Speckle {
        base: u32,

        accents: Vec<u32>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        size: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        density: f64,

        seed: i32,
    },
}

#[cfg(feature = "serde")]
fn no_border() -> SdfjBorder {
    SdfjBorder::None {}
}
