use crate::CliValue;

/// What an image draws.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageKind {
    /// Several views tiled into one image.
    Sheet,

    /// One view.
    View,
}

impl CliValue for ImageKind {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            ImageKind::Sheet,
            "sheet",
            "Several views tiled row by row with a border between them",
        ),
        (ImageKind::View, "view", "One view"),
    ];
}
