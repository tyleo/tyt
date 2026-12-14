use crate::SdfjMap;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The names a document gives its entries:
/// [`SdfjRuntimeState::names`](crate::SdfjRuntimeState::names).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjNames {
    /// Indices into
    /// [`SdfjRuntimeState::shapes3d`](crate::SdfjRuntimeState::shapes3d).
    pub shapes3d: SdfjMap<usize>,

    /// Indices into
    /// [`SdfjRuntimeState::shapes2d`](crate::SdfjRuntimeState::shapes2d).
    pub shapes2d: SdfjMap<usize>,

    /// Indices into
    /// [`SdfjRuntimeState::materials`](crate::SdfjRuntimeState::materials).
    pub materials: SdfjMap<usize>,

    /// Indices into
    /// [`SdfjRuntimeState::patterns`](crate::SdfjRuntimeState::patterns).
    pub patterns: SdfjMap<usize>,

    /// Indices into
    /// [`SdfjRuntimeState::steps`](crate::SdfjRuntimeState::steps).
    pub steps: SdfjMap<usize>,

    /// Indices into
    /// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes): the node
    /// each part writes.
    pub parts: SdfjMap<usize>,

    /// Indices into
    /// [`SdfjRuntimeState::animations`](crate::SdfjRuntimeState::animations).
    pub clips: SdfjMap<usize>,
}
