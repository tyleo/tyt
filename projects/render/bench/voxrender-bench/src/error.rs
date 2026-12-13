use crate::StaleBake;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
    path::{Path, PathBuf},
};
use voxrender::Error as RenderError;
use voxrender_bench_config::Error as ConfigError;
use wgpu::{BufferAsyncError, MapRangeError, PollError};

/// Why a view, a gallery, or a check failed.
#[derive(Debug)]
pub enum Error {
    /// The reference could not set up a scene's rays.
    Render(RenderError),

    /// No bench scene's name starts with the text.
    NoScene(String),

    /// A model's document gave no scene.
    Model { path: PathBuf, error: String },

    /// A directory gave no gallery of models.
    Models { directory: PathBuf, error: String },

    /// A model's baked file did not read or did not write.
    Bake { path: PathBuf, error: String },

    /// A saved pipeline cache's file did not read or did not write.
    Pipelines { path: PathBuf, error: String },

    /// A model's baked file gives a load no view.
    StaleBake { path: PathBuf, stale: StaleBake },

    /// A view cannot look from `eye` at `look_at`: the points coincide, or
    /// one lies straight above the other.
    Look { eye: [f64; 3], look_at: [f64; 3] },

    /// The scene has no view to draw.
    NoView,

    /// The scene has no directional light.
    NoSun,

    /// A submit to wait on did not reach the GPU.
    Submit,

    /// Waiting on the GPU failed.
    Poll(PollError),

    /// A mirror ray's BLAS did not become ready for compaction.
    Compact,

    /// A readback would not map.
    Map(BufferAsyncError),

    /// A mapped readback range was not available.
    MapRange(MapRangeError),

    /// A tile holds more materials than its cells' entries index.
    TileMaterials { materials: usize },

    /// A material that passes light has an id over what a shadow ray's
    /// tile holds for a cell.
    PassingMaterial { id: u32 },

    /// The scene keeps its surfaces between materials that pass light, and
    /// the device cannot blend the two colors a fragment of one writes.
    Glass,

    /// An object and every object whose boxes share space with its boxes
    /// would take `bytes` bytes of one page, which holds `most`.
    Page { bytes: u64, most: u64 },

    /// A history's boxes cannot draw at `part` of a target's width and
    /// height, which is not over 0 and at most 1.
    HistoryPart { part: f64 },

    /// A view's boxes cannot draw at `part` of its target's width and
    /// height. The part is over the one the view was built with, or under
    /// 1 for a view with no history.
    DrawnPart { part: f64 },

    /// A view cannot draw coarser copies where a cell spans under `detail`
    /// pixels. The detail is not a number of 0 or more, or is over 0 for a
    /// gallery whose models keep no coarser copy.
    MergedDetail { detail: f64 },

    /// A budget cannot aim at `aim` milliseconds, which is not a number
    /// over 0.
    BudgetAim { aim: f64 },

    /// A budget's rungs cannot draw at `parts`, which are not over 0, at
    /// most 1, and each at most the one before it.
    BudgetParts { parts: [f64; 3] },

    /// A budget's rungs cannot hold `details`, which are not numbers of 0
    /// or more, each at least the one before it.
    BudgetDetails { details: [f64; 3] },

    /// A watch of late frames cannot tell at `late` frames of `window`,
    /// which is not at least 1 and at most the window.
    LateFrames { late: usize, window: usize },

    /// A view cannot cover a turn of `turn` degrees, which is not a number
    /// of 0 or more.
    TurnSlack { turn: f64 },

    /// A stand pin cannot read from `text`.
    Pin { text: String },

    /// A gallery cannot move its view to `pin`, which walks or spins.
    PlacedWalk { pin: String },

    /// No stand is named `text`, and `text` holds no stand pin. `names`
    /// lists the stands.
    Stand { text: String, names: Vec<String> },

    /// A gallery cannot step through `places` stands at `seconds`.
    PlaceSeconds { places: usize, seconds: Option<f64> },

    /// The bench config failed.
    Config(ConfigError),

    /// A line and its profiles set none of `options`, which the line needs
    /// one of.
    Unset { options: Vec<&'static str> },
}

impl Error {
    /// The [`Error::Model`] of the model at `path`, as `error` says.
    pub(crate) fn model(path: &Path, error: impl Display) -> Self {
        Error::Model {
            path: path.to_owned(),
            error: error.to_string(),
        }
    }

    /// The [`Error::Bake`] of the baked file at `path`, as `error` says.
    pub(crate) fn bake(path: &Path, error: IOError) -> Self {
        Error::Bake {
            path: path.to_owned(),
            error: error.to_string(),
        }
    }

    /// The [`Error::Pipelines`] of the file at `path`, as `error` says.
    pub(crate) fn pipelines(path: &Path, error: IOError) -> Self {
        Error::Pipelines {
            path: path.to_owned(),
            error: error.to_string(),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Render(error) => write!(f, "the reference failed: {error}"),
            Error::NoScene(name) => write!(f, "no bench scene's name starts with {name:?}"),
            Error::Model { path, error } => {
                write!(f, "the model at {} gave no scene: {error}", path.display())
            }
            Error::Models { directory, error } => write!(
                f,
                "the models under {} gave no gallery: {error}",
                directory.display()
            ),
            Error::Bake { path, error } => {
                write!(f, "the baked file at {} failed: {error}", path.display())
            }
            Error::Pipelines { path, error } => {
                write!(
                    f,
                    "the pipeline cache at {} failed: {error}",
                    path.display()
                )
            }
            Error::StaleBake { path, stale } => {
                write!(f, "the baked file at {} is stale: {stale}", path.display())
            }
            Error::Look { eye, look_at } => write!(
                f,
                "a view cannot look from {eye:?} at {look_at:?}: the points coincide or one lies \
                 straight above the other"
            ),
            Error::NoView => write!(f, "the scene has no view"),
            Error::NoSun => write!(f, "the scene has no directional light"),
            Error::Submit => write!(f, "a submit did not reach the GPU"),
            Error::Poll(error) => write!(f, "waiting on the GPU failed: {error}"),
            Error::Compact => write!(f, "a BLAS did not become ready for compaction"),
            Error::Map(error) => write!(f, "a readback would not map: {error}"),
            Error::MapRange(error) => write!(f, "a readback range was unavailable: {error}"),
            Error::TileMaterials { materials } => {
                write!(f, "a tile holds {materials} materials, over 256")
            }
            Error::PassingMaterial { id } => {
                write!(f, "material {id} passes light and its id is over 65534")
            }
            Error::Glass => write!(
                f,
                "the scene keeps glass, and the device cannot blend two colors a fragment"
            ),
            Error::Page { bytes, most } => write!(
                f,
                "an object and those that share its space take {bytes} bytes of one page, over the \
                 {most} it holds"
            ),
            Error::HistoryPart { part } => write!(
                f,
                "a history's boxes cannot draw at {part} of a target's width and height, which is \
                 not over 0 and at most 1"
            ),
            Error::DrawnPart { part } => write!(
                f,
                "a view's boxes cannot draw at {part} of its target's width and height, which is \
                 over the part the view was built with, or under 1 with no history"
            ),
            Error::MergedDetail { detail } => write!(
                f,
                "a view cannot draw coarser copies where a cell spans under {detail} pixels, which \
                 is not a number of 0 or more, or is over 0 where no model keeps a coarser copy"
            ),
            Error::BudgetAim { aim } => write!(
                f,
                "a budget cannot aim at {aim} milliseconds, which is not a number over 0"
            ),
            Error::BudgetParts { parts } => write!(
                f,
                "a budget's rungs cannot draw at the parts {parts:?}, which are not over 0, at \
                 most 1, and each at most the one before it"
            ),
            Error::BudgetDetails { details } => write!(
                f,
                "a budget's rungs cannot hold the details {details:?}, which are not numbers of 0 \
                 or more, each at least the one before it"
            ),
            Error::LateFrames { late, window } => write!(
                f,
                "a watch of late frames cannot tell at {late} of {window}, which is not at least 1 \
                 and at most the window"
            ),
            Error::TurnSlack { turn } => write!(
                f,
                "a view cannot cover a turn of {turn} degrees, which is not a number of 0 or more"
            ),
            Error::Pin { text } => write!(f, "{text:?} is not a stand pin"),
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

            Error::Config(error) => write!(f, "{error}"),

            Error::Unset { options } => {
                let options: Vec<_> = options.iter().map(|option| format!("`{option}`")).collect();

                write!(
                    f,
                    "the line and its profiles set no {}",
                    options.join(" or ")
                )
            }
        }
    }
}

impl StdError for Error {}
