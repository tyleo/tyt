use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
    path::PathBuf,
};
use ty_preferences::ProfileError;
use voxrender::Error as RenderError;
use voxrender_wgpu::Error as RendererError;

/// Why a gallery, a stand, or a command line failed.
#[derive(Debug)]
pub enum Error {
    /// The renderer failed.
    Renderer(RendererError),

    /// The reference could not set up a scene's rays.
    Render(RenderError),

    /// No bench scene's name starts with the text.
    NoScene(String),

    /// A directory gave no gallery of models.
    Models { directory: PathBuf, error: String },

    /// A view cannot look from `eye` at `look_at`: the points coincide, or
    /// one lies straight above the other.
    Look { eye: [f64; 3], look_at: [f64; 3] },

    /// The scene has no view to draw.
    NoView,

    /// A gallery cannot move its view to `pin`, which walks or spins.
    PlacedWalk { pin: String },

    /// No stand is named `text`, and `text` holds no stand pin. `names`
    /// lists the stands.
    Stand { text: String, names: Vec<String> },

    /// A gallery cannot step through `places` stands at `seconds`.
    PlaceSeconds { places: usize, seconds: Option<f64> },

    /// A line's profiles failed to merge.
    Profile(ProfileError),

    /// `--profile` lists the profile twice.
    ProfileTwice(String),

    /// The value the profile `profile` sets at `key` does not fit the command,
    /// for `reason`.
    Misfit {
        profile: String,
        key: &'static str,
        reason: String,
    },

    /// A line and its profiles set none of `options`, which the line needs
    /// one of.
    Unset { options: Vec<&'static str> },

    /// A sky's file or its images failed to load.
    Sky(IOError),

    /// A line sets two shadings for the scene's light at `light`.
    ShadedTwice { light: usize },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Renderer(error) => write!(f, "{error}"),

            Error::Render(error) => write!(f, "the reference failed: {error}"),

            Error::NoScene(name) => write!(f, "no bench scene's name starts with {name:?}"),

            Error::Models { directory, error } => write!(
                f,
                "the models under {} gave no gallery: {error}",
                directory.display()
            ),

            Error::Look { eye, look_at } => write!(
                f,
                "a view cannot look from {eye:?} at {look_at:?}: the points coincide or one lies \
                 straight above the other"
            ),

            Error::NoView => write!(f, "the scene has no view"),

            Error::PlacedWalk { pin } => {
                write!(f, "a view cannot move to {pin:?}, which walks or spins")
            }

            Error::Stand { text, names } => write!(
                f,
                "no stand is named {text:?}, and it holds no stand pin. The stands are {}",
                names.join(", ")
            ),

            Error::PlaceSeconds {
                places,
                seconds: None,
            } => write!(
                f,
                "a gallery cannot step through {places} stands with no seconds"
            ),

            Error::PlaceSeconds {
                places,
                seconds: Some(seconds),
            } => write!(
                f,
                "a gallery cannot step every {seconds} s through {places} stand(s), fewer than two"
            ),

            Error::Profile(error) => write!(f, "{error}"),

            Error::ProfileTwice(name) => write!(f, "--profile lists `{name}` twice"),

            Error::Misfit {
                profile,
                key,
                reason,
            } => write!(f, "the profile `{profile}` sets `{key}` {reason}"),

            Error::ShadedTwice { light } => {
                write!(
                    f,
                    "the line sets two shadings for the scene's light {light}"
                )
            }

            Error::Unset { options } => {
                let options: Vec<_> = options.iter().map(|option| format!("`{option}`")).collect();

                write!(
                    f,
                    "the line and its profiles set no {}",
                    options.join(" or ")
                )
            }

            Error::Sky(error) => write!(f, "{error}"),
        }
    }
}

impl StdError for Error {}
