use serde::{Deserialize, Serialize};

/// How a profile's point and spot lights shade. Mirrors `--lamp-shading`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BenchLampShading {
    /// Diffuse light baked at each face corner.
    Baked,

    /// Light shaded at each pixel.
    PerPixel,
}
