use clap::Args;

/// Where a view looks from in place of the scene's first view.
#[derive(Args, Clone, Debug)]
pub struct LookArgs {
    /// The point the view looks from, in the scene's meters.
    #[arg(
        value_name = "meters",
        long,
        num_args = 3,
        allow_negative_numbers = true,
        requires = "look_at"
    )]
    pub eye: Option<Vec<f64>>,

    /// The point the view looks at, with +Y up.
    #[arg(
        value_name = "meters",
        long,
        num_args = 3,
        allow_negative_numbers = true,
        requires = "eye"
    )]
    pub look_at: Option<Vec<f64>>,
}
