use crate::{SdfjInterpolation, SdfjRotationTrackValue};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A track that drives one field of a part's placement. `path` says which.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "path",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SdfjRigidTrack {
    /// Drives the node's `offset`.
    Offset {
        /// Index into
        /// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes).
        node: u32,

        /// How the track moves between keys. Linear when the JSON omits it.
        #[cfg_attr(feature = "serde", serde(default = "crate::linear_interpolation"))]
        interpolation: SdfjInterpolation,

        /// Key times in seconds.
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        times: Vec<f64>,

        /// `[x, y, z]` offsets in meters. A cubic key's tangents count meters
        /// per second.
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        values: Vec<[f64; 3]>,
    },

    /// Drives the node's `rotation`.
    Rotation {
        /// Index into
        /// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes).
        node: u32,

        /// How the track moves between keys. Linear when the JSON omits it.
        #[cfg_attr(feature = "serde", serde(default = "crate::linear_interpolation"))]
        interpolation: SdfjInterpolation,

        /// Key times in seconds.
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        times: Vec<f64>,

        /// The keys' rotations, with a cubic key's tangents around each.
        values: Vec<SdfjRotationTrackValue>,
    },
}
