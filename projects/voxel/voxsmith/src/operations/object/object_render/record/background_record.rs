use crate::operations::object::{SkyBackgroundRecord, SkyRecord};
use ty_math::TySrgbaU8;

/// What a render run shows where its rays leave the scene.
#[derive(Clone, Debug, PartialEq)]
pub enum BackgroundRecord {
    /// A color fills the pixels no ray hits, at its alpha. The reflections
    /// keep the hemisphere light.
    Color(TySrgbaU8),

    /// A sky fills the pixels no ray hits. The reflections read it.
    Sky(SkyRecord),
}

impl BackgroundRecord {
    /// The one color behind the scene, alpha included, or `None` for a sky
    /// of an image or with sprites.
    pub fn color(&self) -> Option<TySrgbaU8> {
        match self {
            BackgroundRecord::Color(color) => Some(*color),

            BackgroundRecord::Sky(SkyRecord {
                background: SkyBackgroundRecord::Color(color),
                sprites,
                ..
            }) if sprites.is_empty() => Some(*color),

            BackgroundRecord::Sky(_) => None,
        }
    }
}
