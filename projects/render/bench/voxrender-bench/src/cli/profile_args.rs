use crate::cli::PROFILE;
use clap::Args;

/// The profiles a line takes.
#[derive(Args, Clone, Debug)]
pub struct ProfileArgs {
    /// A profile whose values the line takes, over those of the profiles
    /// before it. The line's own options go over every profile's.
    #[arg(value_name = "name", id = PROFILE, long = "profile")]
    pub profiles: Vec<String>,
}
