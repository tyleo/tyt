use clap::Args;

/// The profiles a line takes.
#[derive(Args, Clone, Debug)]
pub struct ProfileArgs {
    /// Applies a profile with the profiles it builds on, over the app's
    /// default profile for the subcommand. A flag replaces the setting it
    /// collides with. Repeatable: a setting two profiles set errors unless
    /// one builds on the other.
    #[arg(value_name = "name", long = "profile")]
    pub profiles: Vec<String>,
}
