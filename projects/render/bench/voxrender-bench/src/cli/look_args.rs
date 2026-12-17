use crate::{Result, cli::StackedProfile};
use clap::{ArgAction, Args};

/// Where a view looks from in place of the scene's first view.
#[derive(Args, Clone, Debug)]
pub struct LookArgs {
    /// The point the view looks from, in the scene's meters.
    #[arg(
        value_name = "meters",
        long,
        num_args = 3,
        action = ArgAction::Set,
        allow_negative_numbers = true,
        requires = "look_at"
    )]
    pub eye: Option<Vec<f64>>,

    /// The point the view looks at, with +Y up.
    #[arg(
        value_name = "meters",
        long,
        num_args = 3,
        action = ArgAction::Set,
        allow_negative_numbers = true,
        requires = "eye"
    )]
    pub look_at: Option<Vec<f64>>,
}

impl LookArgs {
    /// The point the view looks from and the point it looks at, where the
    /// flags set them.
    pub fn points(&self) -> Option<[[f64; 3]; 2]> {
        let point = |values: &[f64]| {
            values
                .try_into()
                .expect("clap's num_args guarantees three coordinates")
        };

        Some([point(self.eye.as_deref()?), point(self.look_at.as_deref()?)])
    }

    /// The points the flags or else `stacked` set. Errors on a profile's
    /// point without the other.
    pub(crate) fn look(&self, stacked: &StackedProfile) -> Result<Option<[[f64; 3]; 2]>> {
        if let Some(points) = self.points() {
            return Ok(Some(points));
        }

        match (stacked.profile.eye, stacked.profile.look_at) {
            (Some(eye), Some(look_at)) => Ok(Some([eye, look_at])),
            (None, None) => Ok(None),
            (Some(_), None) => Err(stacked.misfit("eye", "without `lookAt`")),
            (None, Some(_)) => Err(stacked.misfit("lookAt", "without `eye`")),
        }
    }
}
