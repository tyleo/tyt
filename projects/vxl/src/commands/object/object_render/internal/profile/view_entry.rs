use crate::commands::{PoseTransformEntry, ProjectionEntry, deserialize_non_empty};
use serde::Deserialize;

/// A profile's view, keyed by the name that suffixes its file.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ViewEntry {
    /// Mirrors `--view-frame`, `--view-position`, and a rotation flag, or
    /// `--view-orbit` for the whole element.
    pub(crate) transform: Option<PoseTransformEntry>,

    /// Mirrors `--view-projection`, `--view-fov`, and `--view-scale`. Defaults
    /// to a perspective projection.
    pub(crate) projection: Option<ProjectionEntry>,

    /// Mirrors `--view-select`, hierarchy-path globs. Defaults to the
    /// rendered objects.
    #[serde(deserialize_with = "deserialize_non_empty")]
    pub(crate) select: Vec<String>,
}
