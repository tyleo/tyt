use std::fmt::{Display, Formatter, Result as FmtResult};

/// How a release changes a crate's version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BumpKind {
    /// The crate has no tag and ships at its current version.
    New,

    /// The crate keeps its API: `0.2.3` goes to `0.2.4`.
    Patch,

    /// The crate may break its API: `0.2.3` goes to `0.3.0`.
    Breaking,
}

impl Display for BumpKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            BumpKind::New => write!(f, "new"),
            BumpKind::Patch => write!(f, "patch"),
            BumpKind::Breaking => write!(f, "breaking"),
        }
    }
}
