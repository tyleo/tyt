use crate::{Dependencies, Result};
use clap::ValueEnum;
use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    path::PathBuf,
};

/// Which config file `add-profile` / `set-profile` should write to.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Scope {
    /// `~/.tytconfig`
    User,

    /// `<git-root>/.tytconfig` (checked into the repo)
    Repo,

    /// `<git-root>/.tytusrconfig` (user-local, not checked in)
    RepoUser,
}

impl Scope {
    /// Resolves the absolute path of the config file this scope writes to.
    pub fn resolve_target_path(&self, dependencies: &impl Dependencies) -> Result<PathBuf> {
        Ok(match self {
            Scope::User => dependencies.user_home_dir()?.join(".tytconfig"),
            Scope::Repo => dependencies.git_root_dir()?.join(".tytconfig"),
            Scope::RepoUser => dependencies.git_root_dir()?.join(".tytusrconfig"),
        })
    }
}

impl Display for Scope {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Scope::User => f.write_str("user"),
            Scope::Repo => f.write_str("repo"),
            Scope::RepoUser => f.write_str("repo-user"),
        }
    }
}
