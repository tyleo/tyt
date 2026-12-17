use crate::{
    GalleryPlaces,
    settings::{BudgetKnob, BudgetSettings, DrawSettings, EyesSettings, SkySettings},
};

/// What the Quest app's gallery shows and how it draws.
#[derive(Clone, Debug)]
pub struct QuestGallerySettings {
    /// Text from the path of the model the gallery opens with.
    pub model: Option<String>,

    /// Whether the gallery shows the models under `tests` in place of those
    /// under `models`.
    pub tests: bool,

    /// Whether each model with a clip plays its first clip.
    pub play_clips: bool,

    /// The seconds the gallery shows each model before it steps to the next.
    pub tour: Option<f64>,

    /// Whether the app logs each pipeline's driver statistics.
    pub statistics: bool,

    /// The stands the view moves through once a model lands.
    pub places: GalleryPlaces,

    /// How the views draw, with the detail and the part the budget can move.
    pub draw: DrawSettings<BudgetKnob>,

    /// The sky over the models.
    pub sky: SkySettings,

    /// How the app draws the headset's eyes.
    pub eyes: EyesSettings,

    /// How the budget holds its time on the GPU.
    pub budget: BudgetSettings,
}
