use crate::{Dependencies, Result, commands::ProfileList};
use clap::Subcommand;
use ty_preferences::{Profile, ProfileSet};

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
