#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The format version of a document: the one version a reader takes. It reads
/// and writes as [`NUMBER`](Self::NUMBER).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u32", into = "u32"))]
pub struct SdfjVersion;

impl SdfjVersion {
    /// The number a document's `version` holds.
    pub const NUMBER: u32 = 1;
}

impl From<SdfjVersion> for u32 {
    fn from(_: SdfjVersion) -> Self {
        SdfjVersion::NUMBER
    }
}

impl TryFrom<u32> for SdfjVersion {
    type Error = String;

    /// Errors on any number but [`NUMBER`](Self::NUMBER).
    fn try_from(number: u32) -> Result<Self, String> {
        if number == SdfjVersion::NUMBER {
            Ok(SdfjVersion)
        } else {
            Err(format!("version {number} is not {}", SdfjVersion::NUMBER))
        }
    }
}
