use crate::{Dependencies, Profile, ProfileSet, Result, commands::ProfileList};
use clap::Subcommand;

/// The commands on one command's profiles.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum ProfileVerb {
    #[command(name = "list")]
    ProfileList(ProfileList),
}

impl ProfileVerb {
    /// Runs the command on `profiles`.
    pub(crate) fn execute<P: Profile>(
        self,
        profiles: &ProfileSet<P>,
        dependencies: impl Dependencies,
    ) -> Result<()> {
        match self {
            ProfileVerb::ProfileList(list) => list.execute(profiles, dependencies),
        }
    }
}
