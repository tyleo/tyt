use crate::StaleBake;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
    path::{Path, PathBuf},
};
use ty_math::TyVector3F64;
use voxrender::{Error as RenderError, RenderShadow};
use wgpu::{BufferAsyncError, MapRangeError, PollError};

/// Why a view, a load, a check, or a wait on the GPU failed.
#[derive(Debug)]
pub enum Error {
    /// `voxrender` refused a scene, a view, or a ray.
    Render(RenderError),

    /// A model's document gave no scene.
    Model { path: PathBuf, error: String },

    /// A model's baked file did not read or did not write.
    Bake { path: PathBuf, error: String },

    /// A saved pipeline cache's file did not read or did not write.
    Pipelines { path: PathBuf, error: String },

    /// A model's baked file gives a load no view.
    StaleBake { path: PathBuf, stale: StaleBake },

    /// The scene has no directional light.
    NoSun,

    /// The scene holds more than one directional light, and a view shades
    /// one.
    SecondSun,

    /// The scene's light at `light` casts `shadow`, which a view does not
    /// draw.
    UndrawnShadow { light: usize, shadow: RenderShadow },

    /// The tile in the world box from `low` to `high` takes `lights` point
    /// and spot lights, more than the `most` a view's tile can.
    CrowdedTile {
        lights: usize,
        most: usize,
        low: TyVector3F64,
        high: TyVector3F64,
    },

    /// The scene's point or spot light at `light` reaches a material that
    /// passes light.
    LitGlass { light: usize },

    /// The scene holds a point or spot light and placements that move.
    MovingLamps,

    /// The scene's light at `light` lies out of a placement's grid
    /// [range](voxrender::GRID_RANGE_BITS).
    LampRange { light: usize },

    /// The view's options set a shading for the scene's light at `light`,
    /// which is no point or spot light.
    ShadedNonLamp { light: usize },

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

    /// A view cannot move a placement of a scene that keeps coarser copies.
    MovingCopies,

    /// A view cannot move a placement of a scene that holds a material
    /// that passes light.
    MovingGlass,

    /// A view cannot move a placement of a scene that blooms.
    MovingBloom,

    /// A view cannot move a placement of a scene whose faces cast mirror
    /// rays.
    MovingMirrors,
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
            Error::Render(error) => write!(f, "the render contract failed: {error}"),
            Error::Model { path, error } => {
                write!(f, "the model at {} gave no scene: {error}", path.display())
            }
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
            Error::NoSun => write!(f, "the scene has no directional light"),
            Error::SecondSun => write!(
                f,
                "the scene holds more than one directional light, and a view shades one"
            ),
            Error::UndrawnShadow { light, shadow } => {
                let shadow = match shadow {
                    RenderShadow::None => "no shadow",
                    RenderShadow::PerPixel => "a per-pixel shadow",
                    RenderShadow::PerFace => "a per-face shadow",
                    RenderShadow::PerCorner => "a per-corner shadow",
                };

                write!(
                    f,
                    "the scene's light {light} casts {shadow}, and a view draws a shadow per \
                     corner or not at all"
                )
            }

            Error::CrowdedTile {
                lights,
                most,
                low,
                high,
            } => write!(
                f,
                "the tile from ({:.2}, {:.2}, {:.2}) to ({:.2}, {:.2}, {:.2}) meters takes \
                 {lights} point and spot lights, over the {most} a tile can",
                low.x, low.y, low.z, high.x, high.y, high.z
            ),

            Error::LitGlass { light } => write!(
                f,
                "the scene's light {light} reaches a material that passes light, which a view \
                 lights by its sun alone"
            ),

            Error::MovingLamps => write!(
                f,
                "the scene holds point or spot lights and placements that move, which a view \
                 does not draw together"
            ),

            Error::LampRange { light } => write!(
                f,
                "the scene's light {light} lies out of a placement's grid range"
            ),

            Error::ShadedNonLamp { light } => write!(
                f,
                "the view's options set a shading for the scene's light {light}, which is no \
                 point or spot light"
            ),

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
            Error::MovingCopies => {
                write!(
                    f,
                    "a view cannot move a placement of a scene that keeps coarser copies"
                )
            }

            Error::MovingGlass => write!(
                f,
                "a view cannot move a placement of a scene that holds a material that passes light"
            ),

            Error::MovingBloom => {
                write!(f, "a view cannot move a placement of a scene that blooms")
            }

            Error::MovingMirrors => write!(
                f,
                "a view cannot move a placement of a scene whose faces cast mirror rays"
            ),
        }
    }
}

impl StdError for Error {}
