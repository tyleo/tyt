use sky_json::validation::Error as ValidationError;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

/// An error generating a sky.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The recipe breaks a format rule.
    Invalid(ValidationError),

    /// The recipe has no sky by this name.
    NoSky {
        /// The name asked for.
        sky: String,

        /// The recipe's sky names.
        names: Vec<String>,
    },

    /// An image the recipe references failed to read.
    Image {
        /// The image's path in the recipe.
        path: String,

        /// What went wrong.
        message: String,
    },

    /// A panorama is not twice as wide as it is tall.
    PanoramaShape {
        /// The image's path in the recipe.
        path: String,

        /// The width in pixels.
        width: u32,

        /// The height in pixels.
        height: u32,
    },

    /// A sprite's image is not square or holds no pixels.
    SpriteShape {
        /// The image's path in the recipe.
        path: String,

        /// The width in pixels.
        width: u32,

        /// The height in pixels.
        height: u32,
    },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Invalid(error) => write!(f, "the recipe is invalid: {error}"),

            Error::NoSky { sky, names } if names.is_empty() => {
                write!(f, "the recipe names no sky `{sky}`, and no sky at all")
            }

            Error::NoSky { sky, names } => write!(
                f,
                "the recipe names no sky `{sky}`, only `{}`",
                names.join("`, `")
            ),

            Error::Image { path, message } => {
                write!(f, "the image `{path}` failed to read: {message}")
            }

            Error::PanoramaShape {
                path,
                width,
                height,
            } => write!(
                f,
                "the panorama `{path}` is {width} by {height}, not twice as wide as it is tall"
            ),

            Error::SpriteShape {
                path,
                width,
                height,
            } => write!(
                f,
                "the sprite `{path}` is {width} by {height}, not a square of pixels"
            ),
        }
    }
}

impl StdError for Error {}
