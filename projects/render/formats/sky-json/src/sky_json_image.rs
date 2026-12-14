#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// An image of 8-bit sRGB pixels with straight alpha: a PNG beside the
/// document.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonImage {
    /// The PNG's path, relative to the document's directory.
    pub path: String,
}
