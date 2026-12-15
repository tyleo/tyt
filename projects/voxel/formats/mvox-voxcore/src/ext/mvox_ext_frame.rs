use mvox::MVoxRotation;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One transform-node keyframe preserved in the `mvox` ext. The voxcore
/// transform projects only the first frame, and as a quaternion that cannot be
/// inverted back to the packed rotation byte exactly, so the exact frame data
/// is kept here.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct MVoxExtFrame {
    /// `_r`: the packed signed-permutation rotation byte. The identity when the
    /// JSON omits it.
    #[cfg_attr(feature = "serde", serde(default = "identity_rotation"))]
    pub rotation: u8,

    /// `_t`: the `[x, y, z]` integer translation. `[0, 0, 0]` when the JSON
    /// omits it.
    #[cfg_attr(feature = "serde", serde(default))]
    pub translation: [i32; 3],

    /// `_f`: the frame index this keyframe applies to, counting from `0`.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "frame-index",
            default,
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub frame_index: Option<u32>,

    /// Any further frame-attribute keys, preserved verbatim.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub extra: Vec<(String, String)>,
}

impl Default for MVoxExtFrame {
    fn default() -> Self {
        Self {
            rotation: MVoxRotation::IDENTITY.0,
            translation: [0, 0, 0],
            frame_index: None,
            extra: Vec::new(),
        }
    }
}

#[cfg(feature = "serde")]
fn identity_rotation() -> u8 {
    MVoxRotation::IDENTITY.0
}
