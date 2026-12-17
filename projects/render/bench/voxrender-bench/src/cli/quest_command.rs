use crate::{
    Result,
    cli::{QuestGallery, QuestScene},
    settings::QuestSettings,
};
use clap::Subcommand;
use voxrender_bench_config::BenchConfig;

/// What the Quest app runs.
#[derive(Clone, Debug, Subcommand)]
pub enum QuestCommand {
    /// Shows the models in the app's files, one at a time, as the shaded box
    /// raster draws them.
    #[command(name = "gallery")]
    Gallery(Box<QuestGallery>),

    /// Shows a bench scene's first view as the shaded box raster draws it.
    #[command(name = "scene")]
    Scene(Box<QuestScene>),
}

impl QuestCommand {
    /// The command's settings under `config`'s profiles.
    pub fn settings(&self, config: &BenchConfig) -> Result<QuestSettings> {
        match self {
            QuestCommand::Gallery(gallery) => {
                (gallery.settings(config)).map(|gallery| QuestSettings::Gallery(Box::new(gallery)))
            }

            QuestCommand::Scene(scene) => scene.settings(config).map(QuestSettings::Scene),
        }
    }
}
