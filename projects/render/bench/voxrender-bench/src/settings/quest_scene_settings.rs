use crate::settings::{DrawSettings, EyesSettings};

/// Which bench scene the Quest app shows and how it draws.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestSceneSettings {
    /// The start of the bench scene's name.
    pub scene: String,

    /// The meters a second the view walks out from the scene's view and back.
    pub walk: Option<f64>,

    /// Whether the app logs each pipeline's driver statistics.
    pub statistics: bool,

    /// Whether a moving scene's placements move.
    pub motion: bool,

    /// The seconds into a moving scene's motion where its placements stand.
    pub seconds: Option<f64>,

    /// Whether the movers' shadows follow them each frame.
    pub mover_shadows: bool,

    /// How the view draws.
    pub draw: DrawSettings<f64>,

    /// How the app draws the headset's eyes.
    pub eyes: EyesSettings,
}
