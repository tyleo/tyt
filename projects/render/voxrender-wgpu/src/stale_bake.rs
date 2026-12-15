use crate::BakeHead;
use std::fmt::{Display, Formatter, Result as FmtResult};

/// Why a model's baked file gives a load no view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StaleBake {
    /// The file holds version `held` of the format, which this build does
    /// not read.
    Version { held: u32 },

    /// The model's document changed since the bake.
    Model,

    /// Whether the file's scene keeps glass is `held`, and the device
    /// draws glass where it is not.
    Glass { held: bool },

    /// Whether the file's scene keeps coarser copies is `held`, and the
    /// view draws them where it is not.
    Coarser { held: bool },

    /// The rig's sun moved or changed its shadow since the bake.
    Sun,
}

impl Display for StaleBake {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            StaleBake::Version { held } => write!(
                f,
                "it holds version {held} of the format where this build reads version {}",
                BakeHead::VERSION
            ),

            StaleBake::Model => write!(f, "the model's document changed since the bake"),

            StaleBake::Glass { held: true } => {
                write!(f, "its scene keeps glass, which this device does not draw")
            }

            StaleBake::Glass { held: false } => {
                write!(f, "its scene keeps no glass, which this device draws")
            }

            StaleBake::Coarser { held: true } => write!(
                f,
                "its scene keeps coarser copies, which this view draws none of"
            ),

            StaleBake::Coarser { held: false } => {
                write!(f, "its scene keeps no coarser copy for this view to draw")
            }

            StaleBake::Sun => write!(
                f,
                "the rig's sun moved or changed its shadow since the bake"
            ),
        }
    }
}
