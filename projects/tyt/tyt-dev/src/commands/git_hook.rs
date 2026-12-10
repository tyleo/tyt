use clap::ValueEnum;

/// A git hook the repository's `.githooks` folder runs.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum GitHook {
    /// Checks formatting and lints before a commit.
    PreCommit,

    /// Uploads Git LFS objects before a push.
    PrePush,

    /// Fetches Git LFS objects after a checkout.
    PostCheckout,

    /// Updates Git LFS locks after a commit.
    PostCommit,

    /// Fetches Git LFS objects after a merge.
    PostMerge,
}

impl GitHook {
    /// The hook's name as git knows it.
    pub fn name(self) -> &'static str {
        match self {
            GitHook::PreCommit => "pre-commit",
            GitHook::PrePush => "pre-push",
            GitHook::PostCheckout => "post-checkout",
            GitHook::PostCommit => "post-commit",
            GitHook::PostMerge => "post-merge",
        }
    }
}
