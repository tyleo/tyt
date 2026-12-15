use crate::{FALLBACK_CONTENT_VERSION, VMaxExtWorkArea};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vmax::VMaxCamera;

/// Per-object Voxel Max state the ext keeps for rebuilding the contents file.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct VMaxExtObjectState {
    /// Object content UUID.
    pub uuid: String,

    /// Codable version, the one a synthesized state takes when the JSON omits
    /// it.
    #[cfg_attr(feature = "serde", serde(default = "fallback_content_version"))]
    pub v: i64,

    /// Per-object camera. Absent, the write frames the object's content.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub cam: Option<VMaxCamera>,

    /// The live content center in the internal grid where `cam` was captured.
    /// Export moves the camera target with this center when changing grids.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub camera_reference_center: Option<[f64; 3]>,

    /// The work area when it hides voxels. Absent, the work area is the edit
    /// grid.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub work_area: Option<VMaxExtWorkArea>,
}

impl Default for VMaxExtObjectState {
    fn default() -> Self {
        Self {
            uuid: String::new(),
            v: FALLBACK_CONTENT_VERSION,
            cam: None,
            camera_reference_center: None,
            work_area: None,
        }
    }
}

#[cfg(feature = "serde")]
fn fallback_content_version() -> i64 {
    FALLBACK_CONTENT_VERSION
}
