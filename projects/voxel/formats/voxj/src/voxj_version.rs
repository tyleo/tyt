#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A Voxel Json format version this crate understands. A document of any other
/// version fails to parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Deserialize, Serialize),
    serde(try_from = "u32", into = "u32")
)]
pub enum VoxjVersion {
    /// Version 1.
    V1,
}

impl TryFrom<u32> for VoxjVersion {
    type Error = String;

    fn try_from(version: u32) -> Result<Self, Self::Error> {
        match version {
            1 => Ok(VoxjVersion::V1),
            _ => Err(format!("unrecognized version {version}, expected 1")),
        }
    }
}

impl From<VoxjVersion> for u32 {
    fn from(version: VoxjVersion) -> Self {
        match version {
            VoxjVersion::V1 => 1,
        }
    }
}
