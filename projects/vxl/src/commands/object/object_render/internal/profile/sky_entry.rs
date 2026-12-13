use crate::{
    ReadFile, Result,
    commands::{NonNegativeF64, SkySpriteEntry},
};
use image::{ImageFormat, Rgba};
use serde::Deserialize;
use std::{
    fmt::Display,
    io::{Error as IOError, ErrorKind},
    path::PathBuf,
};
use ty_math::TySrgbaU8;
use voxsmith::operations::object::SkyRecord;

/// A profile's sky. No flag mirrors it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkyEntry {
    /// The sky's PNG, relative to the directory of the `.vxlconfig` holding
    /// the profile.
    pub(crate) image: PathBuf,

    /// How much light the sky's pixels carry into reflections. Defaults to
    /// `1`.
    pub(crate) strength: Option<NonNegativeF64>,

    /// The sprites, drawn in order over the cube.
    #[serde(default)]
    pub(crate) sprites: Vec<SkySpriteEntry>,
}

impl SkyEntry {
    /// The sky in voxsmith's shape, its image read through `files`. Errors
    /// if the image fails to read or is not a PNG.
    pub(crate) fn into_record(self, files: &impl ReadFile) -> Result<SkyRecord> {
        let failed = |kind: ErrorKind, error: &dyn Display| {
            IOError::new(
                kind,
                format!(
                    "the sky's image `{}` failed to load: {error}",
                    self.image.display()
                ),
            )
        };

        let bytes = ReadFile::read_file(files, &self.image)
            .map_err(|error| failed(error.kind(), &error))?;

        let decoded = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
            .map_err(|error| failed(ErrorKind::InvalidData, &error))?
            .into_rgba8();

        Ok(SkyRecord {
            width: decoded.width(),
            height: decoded.height(),
            pixels: decoded
                .pixels()
                .map(|&Rgba([red, green, blue, alpha])| TySrgbaU8::new(red, green, blue, alpha))
                .collect(),
            strength: self.strength.map_or(1.0, |strength| strength.0),
            sprites: (self.sprites.into_iter())
                .map(SkySpriteEntry::into_record)
                .collect(),
        })
    }
}
