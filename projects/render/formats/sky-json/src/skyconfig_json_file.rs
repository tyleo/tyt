use crate::SkyconfigJsonMain;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The root of a Sky Config Json document: the recipe a sky bakes from.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyconfigJsonFile {
    /// Format version.
    pub version: u32,

    /// The document body.
    pub main: SkyconfigJsonMain,
}

impl SkyconfigJsonFile {
    /// The only document version this crate understands.
    pub const VERSION: u32 = 1;
}
