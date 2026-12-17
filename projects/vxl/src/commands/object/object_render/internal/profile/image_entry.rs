use crate::commands::{
    DEFAULT_BORDER_COLOR, DEFAULT_BORDER_WIDTH, ImageKind, SrgbColor, deserialize_non_empty,
};
use serde::{Deserialize, Deserializer, de::Error as DeError};

/// A profile's image, keyed by the name that suffixes its file. Its `kind`
/// mirrors `--image-kind`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ImageEntry {
    /// Several views tiled row by row with a border between them.
    #[serde(rename_all = "camelCase")]
    Sheet {
        /// Mirrors `--image-views` per entry.
        #[serde(deserialize_with = "deserialize_sheet_views")]
        views: Vec<String>,

        /// Mirrors `--image-border-width`, in pixels.
        #[serde(default = "default_border_width")]
        border_width: u32,

        /// Mirrors `--image-border-color`.
        #[serde(default = "default_border_color")]
        border_color: SrgbColor,
    },

    /// One view.
    View {
        /// Mirrors `--image-view`. Without it, the image draws the view of its
        /// name.
        view: Option<String>,
    },
}

impl ImageEntry {
    /// An image of `kind` holding the defaults.
    pub(crate) fn defaults(kind: ImageKind) -> ImageEntry {
        match kind {
            ImageKind::Sheet => ImageEntry::Sheet {
                views: Vec::new(),
                border_width: default_border_width(),
                border_color: default_border_color(),
            },

            ImageKind::View => ImageEntry::View { view: None },
        }
    }

    /// The image's kind.
    pub(crate) fn kind(&self) -> ImageKind {
        match self {
            ImageEntry::Sheet { .. } => ImageKind::Sheet,
            ImageEntry::View { .. } => ImageKind::View,
        }
    }
}

/// A sheet's views, a non-empty list naming no view twice.
fn deserialize_sheet_views<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<String>, D::Error> {
    let views: Vec<String> = deserialize_non_empty(deserializer)?;

    for (position, view) in (0..).zip(&views) {
        if views[..position].contains(view) {
            return Err(D::Error::custom(format!(
                "the sheet lists the view `{view}` twice"
            )));
        }
    }

    Ok(views)
}

/// The border width of a sheet that sets none.
fn default_border_width() -> u32 {
    DEFAULT_BORDER_WIDTH
}

/// The border color of a sheet that sets none.
fn default_border_color() -> SrgbColor {
    SrgbColor(DEFAULT_BORDER_COLOR)
}
