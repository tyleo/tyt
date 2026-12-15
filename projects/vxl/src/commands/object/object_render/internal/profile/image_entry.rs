use crate::{
    NamedCliValue,
    commands::{ImageKind, SrgbColor, deserialize_non_empty},
};
use serde::{Deserialize, Deserializer, de::Error as DeError};

/// A profile's image, keyed by the name that suffixes its file.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct ImageEntry {
    /// Mirrors `--image-kind`. Defaults to `view`.
    pub(crate) kind: Option<NamedCliValue<ImageKind>>,

    /// Mirrors `--image-view`, the view a `view` image draws. Defaults to the
    /// image's name.
    pub(crate) view: Option<String>,

    /// Mirrors `--image-views` per entry, the views a `sheet` tiles in order.
    #[serde(deserialize_with = "deserialize_sheet_views")]
    pub(crate) views: Vec<String>,

    /// Mirrors `--image-border-width`, in pixels. Defaults to `8`.
    pub(crate) border_width: Option<u32>,

    /// Mirrors `--image-border-color`. Defaults to `#808080`.
    pub(crate) border_color: Option<SrgbColor>,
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
