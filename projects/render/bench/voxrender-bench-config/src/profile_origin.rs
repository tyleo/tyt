use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    path::PathBuf,
};

/// Where a profile or a stand comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileOrigin {
    /// The profiles and stands the apps build in.
    BuiltIn,

    /// The `.voxbenchconfig` at the path.
    File(PathBuf),
}

impl Display for ProfileOrigin {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            ProfileOrigin::BuiltIn => write!(f, "built in"),
            ProfileOrigin::File(path) => write!(f, "{}", path.display()),
        }
    }
}
