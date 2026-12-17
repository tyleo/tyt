use serde::{Deserialize, Serialize};

/// What a profile's shiny surfaces reflect. Mirrors `--reflections`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BenchReflections {
    /// The scene's hemisphere lights.
    Hemisphere,

    /// The sky.
    Sky,
}
