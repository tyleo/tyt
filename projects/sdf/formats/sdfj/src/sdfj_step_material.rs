#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What a step writes into its cells: the `material` of an
/// [`SdfjStep`](crate::SdfjStep).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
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
pub enum SdfjStepMaterial {
    /// One material in every cell: an index into
    /// [`SdfjRuntimeState::materials`](crate::SdfjRuntimeState::materials).
    Material { material: usize },

    /// A pattern picking a material per cell: an index into
    /// [`SdfjRuntimeState::patterns`](crate::SdfjRuntimeState::patterns).
    Pattern { pattern: usize },
}
