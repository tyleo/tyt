use crate::SdfjMap;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The names a document gives its entries:
/// [`SdfjRuntimeState::names`](crate::SdfjRuntimeState::names). A map the JSON
/// omits reads as empty.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(default, rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjNames {
    /// Indices into
    /// [`SdfjRuntimeState::shapes3d`](crate::SdfjRuntimeState::shapes3d).
    pub shapes3d: SdfjMap<u32>,

    /// Indices into
    /// [`SdfjRuntimeState::shapes2d`](crate::SdfjRuntimeState::shapes2d).
    pub shapes2d: SdfjMap<u32>,

    /// Indices into
    /// [`SdfjRuntimeState::materials`](crate::SdfjRuntimeState::materials).
    pub materials: SdfjMap<u32>,

    /// Indices into
    /// [`SdfjRuntimeState::patterns`](crate::SdfjRuntimeState::patterns).
    pub patterns: SdfjMap<u32>,

    /// Indices into
    /// [`SdfjRuntimeState::steps`](crate::SdfjRuntimeState::steps).
    pub steps: SdfjMap<u32>,

    /// Indices into
    /// [`SdfjRuntimeState::nodes`](crate::SdfjRuntimeState::nodes): the node
    /// each part writes.
    pub parts: SdfjMap<u32>,

    /// Indices into
    /// [`SdfjRuntimeState::animations`](crate::SdfjRuntimeState::animations).
    pub clips: SdfjMap<u32>,
}
