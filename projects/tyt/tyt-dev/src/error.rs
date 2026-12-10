use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};
use tyt_release::Error as ReleaseError;
#[cfg(feature = "quest")]
use voxrender_bench_adb::Error as QuestError;
#[cfg(feature = "vxl")]
use vxl::Error as VxlError;

/// An error from a development command.
#[derive(Debug)]
pub enum Error {
    /// An I/O operation failed.
    IO(IOError),

    /// A step could not proceed.
    Dev(String),

    /// A release step failed.
    Release(ReleaseError),

    /// A Quest bench run failed.
    #[cfg(feature = "quest")]
    Quest(QuestError),

    /// A vxl trials step failed.
    #[cfg(feature = "vxl")]
    Vxl(VxlError),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::IO(e) => e.fmt(f),
            Error::Dev(msg) => write!(f, "{msg}"),
            Error::Release(e) => e.fmt(f),
            #[cfg(feature = "quest")]
            Error::Quest(e) => e.fmt(f),
            #[cfg(feature = "vxl")]
            Error::Vxl(e) => e.fmt(f),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::IO(e) => Some(e),
            Error::Dev(_) => None,
            Error::Release(e) => Some(e),
            #[cfg(feature = "quest")]
            Error::Quest(e) => Some(e),
            #[cfg(feature = "vxl")]
            Error::Vxl(e) => Some(e),
        }
    }
}

impl From<IOError> for Error {
    fn from(e: IOError) -> Self {
        Error::IO(e)
    }
}

impl From<ReleaseError> for Error {
    fn from(e: ReleaseError) -> Self {
        Error::Release(e)
    }
}

#[cfg(feature = "quest")]
impl From<QuestError> for Error {
    fn from(e: QuestError) -> Self {
        Error::Quest(e)
    }
}

#[cfg(feature = "vxl")]
impl From<VxlError> for Error {
    fn from(e: VxlError) -> Self {
        Error::Vxl(e)
    }
}
