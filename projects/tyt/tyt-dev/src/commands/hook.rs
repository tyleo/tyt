use crate::{Dependencies, Result, commands::GitHook, lfs_hook, pre_commit};
use clap::Parser;

/// Runs one of the repository's git hooks.
///
/// Each file in `.githooks` calls this command. `pre-commit` checks formatting
/// and lints, and the other hooks hand over to Git LFS.
#[derive(Clone, Debug, Parser)]
#[command(name = "hook")]
pub struct Hook {
    /// The hook to run.
    #[arg(value_name = "hook")]
    pub hook: GitHook,

    /// The arguments git passed the hook.
    #[arg(
        value_name = "args",
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    pub args: Vec<String>,
}

impl Hook {
    /// Runs the hook.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self.hook {
            GitHook::PreCommit => pre_commit(&dependencies),
            hook => lfs_hook(&dependencies, hook, &self.args),
        }
    }
}
