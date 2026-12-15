use crate::{
    SdfjClip, SdfjFont, SdfjHierarchyNode, SdfjMaterial, SdfjNames, SdfjObject, SdfjPattern,
    SdfjShades, SdfjShape2d, SdfjShape3d, SdfjStep,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The tables of an SDF Json document. Each table holds one kind of value a
/// model can share, and entries reference each other by index. A key the JSON
/// omits reads as empty.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(default, rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SdfjRuntimeState {
    /// The 3D shapes.
    pub shapes3d: Vec<SdfjShape3d>,

    /// The 2D shapes.
    pub shapes2d: Vec<SdfjShape2d>,

    /// The fonts.
    pub fonts: Vec<SdfjFont>,

    /// The materials.
    pub materials: Vec<SdfjMaterial>,

    /// The `shades` calls.
    pub shades: Vec<SdfjShades>,

    /// The patterns.
    pub patterns: Vec<SdfjPattern>,

    /// The steps.
    pub steps: Vec<SdfjStep>,

    /// The parts' objects.
    pub objects: Vec<SdfjObject>,

    /// The parts' nodes.
    pub nodes: Vec<SdfjHierarchyNode>,

    /// Indices into [`nodes`](Self::nodes): the nodes at the top of the
    /// hierarchy.
    pub root_nodes: Vec<u32>,

    /// The clips.
    pub animations: Vec<SdfjClip>,

    /// The names a model reads the entries by when the document serves as a
    /// library.
    pub names: SdfjNames,
}
