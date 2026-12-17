use crate::{
    GalleryPlaces,
    settings::{DrawSettings, SkySettings},
};
use std::path::PathBuf;

/// What the desktop app's gallery shows and how it draws.
#[derive(Clone, Debug)]
pub struct DesktopGallerySettings {
    /// The directory that holds the models.
    pub directory: PathBuf,

    /// Text from the path of the model the gallery opens with.
    pub model: Option<String>,

    /// The width and height the window opens at, in the display's points.
    pub size: [u32; 2],

    /// The seconds the window stays open, or `None` until someone closes it.
    pub seconds: Option<f64>,

    /// Whether each model with a clip plays its first clip.
    pub play_clips: bool,

    /// The stands the view moves through once a model lands.
    pub places: GalleryPlaces,

    /// How the views draw.
    pub draw: DrawSettings<f64>,

    /// The sky over the models.
    pub sky: SkySettings,
}
