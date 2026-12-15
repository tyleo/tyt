use crate::cli::{QuestGallery, QuestScene};
use clap::Subcommand;

/// What the Quest app runs.
#[derive(Clone, Debug, Subcommand)]
pub enum QuestCommand {
    /// Shows the models in the app's files, one at a time, as the shaded box
    /// raster draws them.
    #[command(name = "gallery")]
    Gallery(Box<QuestGallery>),

    /// Shows a bench scene's first view as the shaded box raster draws it.
    #[command(name = "scene")]
    Scene(QuestScene),
}
