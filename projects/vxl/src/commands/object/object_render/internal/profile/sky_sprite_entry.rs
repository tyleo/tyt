use crate::{PositiveF64, commands::SkySpritePlacementEntry};
use serde::Deserialize;
use std::num::NonZeroU32;
use voxsmith::operations::object::SkySpriteRecord;

/// A sprite of a profile's sky: a square of the sky's image.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkySpriteEntry {
    /// The column of the square's top left pixel.
    pub(crate) x: u32,

    /// The row of the square's top left pixel.
    pub(crate) y: u32,

    /// The square's side in pixels.
    pub(crate) side: NonZeroU32,

    /// The angle across the sprite in degrees.
    pub(crate) width: PositiveF64,

    /// Where the sprite sits.
    pub(crate) placement: SkySpritePlacementEntry,
}

impl SkySpriteEntry {
    /// The sprite in voxsmith's shape.
    pub(crate) fn into_record(self) -> SkySpriteRecord {
        SkySpriteRecord {
            x: self.x,
            y: self.y,
            side: self.side.get(),
            width: self.width.0,
            placement: self.placement.to_placement(),
        }
    }
}
