use crate::operations::object::{RenderReflections, SkyBackgroundRecord, SkySpriteRecord};

/// A render run's sky: a cube's six faces or an equirectangular image, and
/// the sprites drawn over it.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyRecord {
    /// The cube or the equirectangular image.
    pub background: SkyBackgroundRecord,

    /// How much light the sky's pixels carry into reflections.
    pub strength: f64,

    /// What the reflections read.
    pub reflections: RenderReflections,

    /// The sprites, drawn in order over the background.
    pub sprites: Vec<SkySpriteRecord>,
}
