#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A cube's six faces, square PNGs of one width.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SkyJsonCube {
    /// The +X face.
    pub pos_x: PathBuf,

    /// The -X face.
    pub neg_x: PathBuf,

    /// The +Y face.
    pub pos_y: PathBuf,

    /// The -Y face.
    pub neg_y: PathBuf,

    /// The +Z face.
    pub pos_z: PathBuf,

    /// The -Z face.
    pub neg_z: PathBuf,
}

impl SkyJsonCube {
    /// The faces in +X, -X, +Y, -Y, +Z, -Z order.
    pub fn faces(&self) -> [&Path; 6] {
        [
            &self.pos_x,
            &self.neg_x,
            &self.pos_y,
            &self.neg_y,
            &self.pos_z,
            &self.neg_z,
        ]
    }

    /// The faces in +X, -X, +Y, -Y, +Z, -Z order, to change.
    pub fn faces_mut(&mut self) -> [&mut PathBuf; 6] {
        [
            &mut self.pos_x,
            &mut self.neg_x,
            &mut self.pos_y,
            &mut self.neg_y,
            &mut self.pos_z,
            &mut self.neg_z,
        ]
    }
}
