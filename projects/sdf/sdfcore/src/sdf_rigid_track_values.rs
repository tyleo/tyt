use crate::SdfRotationTrackValue;
use ty_math::TyVector3F64;

/// The field of a part's placement an [`SdfRigidTrack`](crate::SdfRigidTrack)
/// drives, with its keys' values.
#[derive(Clone, Debug, PartialEq)]
pub enum SdfRigidTrackValues {
    /// Offsets in meters. A cubic key's tangents count meters per second.
    Offset(Vec<TyVector3F64>),

    /// Rotations, with a cubic key's tangents around each.
    Rotation(Vec<SdfRotationTrackValue>),
}
