use crate::{SdfjSide, SdfjStepMaterial, SdfjStepOnto, SdfjStepWithin};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One step of a part's list: an entry of
/// [`SdfjRuntimeState::steps`](crate::SdfjRuntimeState::steps). `kind` holds
/// the call.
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
pub enum SdfjStep {
    /// Fills the shape's cells.
    Add {
        name: String,

        shape: u32,

        material: SdfjStepMaterial,
    },

    /// Empties the shape's cells.
    Carve { name: String, shape: u32 },

    /// Recolors the live cells whose point `depth` meters toward a listed side
    /// lies outside the part's earlier shapes. The point's copies shifted
    /// `depth / tan(slope)` meters across the side lie outside too.
    Coat {
        name: String,

        material: SdfjStepMaterial,

        #[cfg_attr(feature = "serde", serde(default = "all_sides"))]
        sides: Vec<SdfjSide>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        depth: f64,

        #[cfg_attr(
            feature = "serde",
            serde(default = "right_angle", serialize_with = "crate::finite")
        )]
        slope: f64,

        #[cfg_attr(feature = "serde", serde(default = "anywhere"))]
        within: SdfjStepWithin,

        #[cfg_attr(feature = "serde", serde(default = "every_live_cell"))]
        onto: SdfjStepOnto,
    },

    /// Recolors the live cells inside the shape.
    Paint {
        name: String,

        shape: u32,

        material: SdfjStepMaterial,

        #[cfg_attr(feature = "serde", serde(default = "every_live_cell"))]
        onto: SdfjStepOnto,
    },

    /// Fills a cube `size` wide around each point.
    Set {
        name: String,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        points: Vec<[f64; 3]>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        size: f64,

        material: SdfjStepMaterial,
    },
}

#[cfg(feature = "serde")]
fn all_sides() -> Vec<SdfjSide> {
    vec![
        SdfjSide::NegativeX,
        SdfjSide::NegativeY,
        SdfjSide::NegativeZ,
        SdfjSide::PositiveX,
        SdfjSide::PositiveY,
        SdfjSide::PositiveZ,
    ]
}

#[cfg(feature = "serde")]
fn anywhere() -> SdfjStepWithin {
    SdfjStepWithin::Anywhere {}
}

#[cfg(feature = "serde")]
fn every_live_cell() -> SdfjStepOnto {
    SdfjStepOnto::All {}
}

#[cfg(feature = "serde")]
fn right_angle() -> f64 {
    90.0
}
