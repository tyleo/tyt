use crate::commands::{FieldOfView, FitOrFixedEntry, ProjectionKind};
use serde::Deserialize;

/// A profile view's projection. Its `kind` mirrors `--view-projection`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ProjectionEntry {
    /// Rays fan out from the view's position by its field of view.
    Perspective {
        /// Mirrors `--view-fov`, the vertical field of view in degrees.
        #[serde(default = "default_fov")]
        fov: FieldOfView,
    },

    /// Rays run parallel across the view's scale.
    Orthographic {
        /// Mirrors `--view-scale`, the world units across the shorter image
        /// side.
        #[serde(default)]
        scale: FitOrFixedEntry,
    },
}

impl ProjectionEntry {
    /// A projection of `kind` holding the defaults.
    pub(crate) fn defaults(kind: ProjectionKind) -> ProjectionEntry {
        match kind {
            ProjectionKind::Perspective => ProjectionEntry::Perspective { fov: default_fov() },

            ProjectionKind::Orthographic => ProjectionEntry::Orthographic {
                scale: FitOrFixedEntry::default(),
            },
        }
    }

    /// The projection's kind.
    pub(crate) fn kind(&self) -> ProjectionKind {
        match self {
            ProjectionEntry::Perspective { .. } => ProjectionKind::Perspective,
            ProjectionEntry::Orthographic { .. } => ProjectionKind::Orthographic,
        }
    }
}

/// The field of view of a perspective projection that sets none.
fn default_fov() -> FieldOfView {
    FieldOfView(35.0)
}
