use crate::settings::{QuestGallerySettings, QuestSceneSettings};

/// What the Quest app runs.
#[derive(Clone, Debug)]
pub enum QuestSettings {
    /// Shows the models in the app's files, one at a time.
    Gallery(Box<QuestGallerySettings>),

    /// Shows a bench scene's first view.
    Scene(QuestSceneSettings),
}
