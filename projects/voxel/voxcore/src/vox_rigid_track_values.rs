use ty_math::{TyQuaternionF64, TyVector3F64};

/// The part of a node's transform a [`VoxRigidTrack`](crate::VoxRigidTrack)
/// drives, with its keys' values.
#[derive(Clone, Debug, PartialEq)]
pub enum VoxRigidTrackValues {
    /// Positions in the parent's units.
    Position(Vec<TyVector3F64>),

    /// Rotations.
    Rotation(Vec<TyQuaternionF64>),

    /// Per-axis scales.
    Scale(Vec<TyVector3F64>),
}
