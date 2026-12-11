use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};
use voxrender_bench_adb::Error as QuestError;
use vxl_trials::Error as TrialsError;

/// An error from a command for working on vxl.
#[derive(Debug)]
pub enum Error {
    /// A Quest bench run failed.
    Quest(QuestError),

    /// A trials step failed.
    Trials(TrialsError),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Quest(e) => e.fmt(f),
            Error::Trials(e) => e.fmt(f),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Quest(e) => Some(e),
            Error::Trials(e) => Some(e),
        }
    }
}

impl From<QuestError> for Error {
    fn from(e: QuestError) -> Self {
        Error::Quest(e)
    }
}

impl From<TrialsError> for Error {
    fn from(e: TrialsError) -> Self {
        Error::Trials(e)
    }
}
