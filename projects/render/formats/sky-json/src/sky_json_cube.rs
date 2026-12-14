#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A cube's six faces, each an index into
/// [`SkyJsonRuntimeState::images`](crate::SkyJsonRuntimeState::images). The
/// faces are square, opaque, and one power-of-two width.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyJsonCube {
    /// The face toward +X.
    pub pos_x: usize,

    /// The face toward -X.
    pub neg_x: usize,

    /// The face toward +Y, overhead.
    pub pos_y: usize,

    /// The face toward -Y, underfoot.
    pub neg_y: usize,

    /// The face toward +Z.
    pub pos_z: usize,

    /// The face toward -Z, forward.
    pub neg_z: usize,
}

impl SkyJsonCube {
    /// The faces' images in +X, -X, +Y, -Y, +Z, -Z order.
    pub fn faces(&self) -> [usize; 6] {
        [
            self.pos_x, self.neg_x, self.pos_y, self.neg_y, self.pos_z, self.neg_z,
        ]
    }
}
