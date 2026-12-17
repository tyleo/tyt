use crate::settings::{DrawSettings, SkySettings};
use std::path::PathBuf;

/// The view the desktop app draws and how it draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct DesktopViewSettings {
    /// The start of a bench scene's name, or the path of a Voxel Json model.
    pub scene: String,

    /// The PNG to write.
    pub output: PathBuf,

    /// The width and height of the image.
    pub size: [u32; 2],

    /// The most bytes of a scene's tiles one page holds, or `None` for what one
    /// storage binding holds.
    pub page_bytes: Option<u64>,

    /// The seconds into a moving bench scene's motion.
    pub seconds: f64,

    /// The point the view looks from and the point it looks at, in place of the
    /// scene's first view.
    pub look: Option<[[f64; 3]; 2]>,

    /// The sky over the scene.
    pub sky: SkySettings,

    /// How the view draws.
    pub draw: DrawSettings<f64>,
}
