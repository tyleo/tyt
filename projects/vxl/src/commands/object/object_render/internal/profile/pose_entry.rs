use crate::commands::{FilmstripFrames, PlayFps, StillSeconds};
use serde::Deserialize;

/// A profile's pose of the model for the whole run. Its `kind` mirrors the
/// pose flag of its name.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum PoseEntry {
    /// Mirrors `--filmstrip`.
    Filmstrip {
        /// The clip the frames spread over.
        clip: String,

        /// The frame count.
        frames: FilmstripFrames,
    },

    /// Mirrors `--play`.
    Play {
        /// The clip that plays.
        clip: String,

        /// The frames per second.
        fps: PlayFps,
    },

    /// Mirrors `--still`.
    Still {
        /// The clip that poses the model.
        clip: String,

        /// The time into the clip.
        seconds: StillSeconds,
    },
}
