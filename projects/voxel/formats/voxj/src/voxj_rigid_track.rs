use crate::VoxjInterpolation;
#[cfg(feature = "serde")]
use crate::{serialize_finite_numbers, serialize_finite_vectors};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A track that drives one part of a node's transform. `path` says which part.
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
pub enum VoxjRigidTrack {
    /// Drives the node's `position`.
    Position {
        /// Index into
        /// [`VoxjRuntimeState::nodes`](crate::VoxjRuntimeState::nodes).
        node: usize,

        /// How the track moves between keys.
        interpolation: VoxjInterpolation,

        /// Key times in seconds.
        #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_finite_numbers"))]
        times: Vec<f64>,

        /// `[x, y, z]` positions.
        #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_finite_vectors"))]
        values: Vec<[f64; 3]>,
    },

    /// Drives the node's `rotation`.
    Rotation {
        /// Index into
        /// [`VoxjRuntimeState::nodes`](crate::VoxjRuntimeState::nodes).
        node: usize,

        /// How the track moves between keys.
        interpolation: VoxjInterpolation,

        /// Key times in seconds.
        #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_finite_numbers"))]
        times: Vec<f64>,

        /// `[x, y, z, w]` quaternions.
        #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_finite_vectors"))]
        values: Vec<[f64; 4]>,
    },

    /// Drives the node's `scale`.
    Scale {
        /// Index into
        /// [`VoxjRuntimeState::nodes`](crate::VoxjRuntimeState::nodes).
        node: usize,

        /// How the track moves between keys.
        interpolation: VoxjInterpolation,

        /// Key times in seconds.
        #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_finite_numbers"))]
        times: Vec<f64>,

        /// Per-axis `[x, y, z]` scales.
        #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_finite_vectors"))]
        values: Vec<[f64; 3]>,
    },
}
