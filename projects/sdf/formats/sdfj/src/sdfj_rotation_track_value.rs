use crate::SdfjAxisRotation;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One value of a rotation track.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum SdfjRotationTrackValue {
    /// A key's rotation, in the form of a part's `rotation`.
    Rotation(Vec<SdfjAxisRotation>),

    /// A cubic key's tangent: an `[x, y, z]` angular velocity in degrees per
    /// second about the axes of the frame above.
    AngularVelocity(
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))] [f64; 3],
    ),
}
