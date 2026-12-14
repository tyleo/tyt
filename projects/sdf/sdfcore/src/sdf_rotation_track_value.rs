use crate::SdfAxisRotation;
use ty_math::TyVector3F64;

/// One value of a rotation track.
#[derive(Clone, Debug, PartialEq)]
pub enum SdfRotationTrackValue {
    /// A key's rotation, in the form of
    /// [`SdfHierarchyNode::rotation`](crate::SdfHierarchyNode::rotation).
    Rotation(Vec<SdfAxisRotation>),

    /// A cubic key's tangent: an angular velocity in degrees per second about
    /// the axes of the frame above.
    AngularVelocity(TyVector3F64),
}
