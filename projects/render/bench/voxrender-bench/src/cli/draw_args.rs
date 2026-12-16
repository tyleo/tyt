use crate::{
    Error, Result,
    cli::{LampArgs, parse_detail, parse_part},
};
use clap::{ArgAction, Args};
use std::result::Result as StdResult;

/// How each app's views draw. The line's profiles give the defaults.
#[derive(Args, Clone, Debug)]
pub struct DrawArgs {
    /// The fewest pixels a voxel spans before a coarser copy of its object
    /// draws in its place. At 0, every voxel draws and no object keeps a
    /// coarser copy.
    #[arg(value_name = "pixels", long, value_parser = parse_detail)]
    pub detail: Option<f64>,

    /// Whether each view keeps a history, which mixes each frame's pixels
    /// with what the frames before showed of the same points and stills
    /// the shimmer of far voxels.
    #[arg(
        value_name = "history",
        long,
        required = false,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub history: bool,

    /// The part of the target's width and height each frame draws at
    /// under a history. The history fills the rest of the pixels, which
    /// costs a moving view some of its sharpness.
    #[arg(value_name = "part", long, value_parser = parse_part)]
    pub history_scale: Option<f64>,

    /// The degrees each eye's field of view can turn before the view's
    /// boxes need a new sort. A sort leaves out the boxes no eye sees
    /// within that turn, and 180 leaves out none.
    #[arg(value_name = "degrees", long, required = false, value_parser = degrees)]
    pub turn_slack: f64,

    /// The most point and spot lights shaded per pixel that reach one tile
    /// of 16 by 16 by 16 voxels. Each one a tile takes costs its pixels a
    /// light's shading. A scene that puts more on a tile fails to load.
    #[arg(value_name = "count", long, required = false)]
    pub tile_lights: usize,

    #[command(flatten)]
    pub lamps: LampArgs,
}

impl DrawArgs {
    /// The detail of a subcommand with no budget. Errors if the line and
    /// its profiles set none.
    pub fn detail(&self) -> Result<f64> {
        self.detail.ok_or(Error::Unset {
            options: vec!["--detail"],
        })
    }

    /// The part each frame draws at under a history, where the views of a
    /// subcommand with no budget keep one. Errors if they keep one and the
    /// line and its profiles set no part.
    pub fn history(&self) -> Result<Option<f64>> {
        if !self.history {
            return Ok(None);
        }

        (self.history_scale).map(Some).ok_or(Error::Unset {
            options: vec!["--history-scale"],
        })
    }
}

/// The degrees of 0 or more that `text` holds.
fn degrees(text: &str) -> StdResult<f64, String> {
    text.parse()
        .ok()
        .filter(|&degrees: &f64| degrees.is_finite() && degrees >= 0.0)
        .ok_or_else(|| format!("{text:?} is not a number of degrees of 0 or more"))
}
