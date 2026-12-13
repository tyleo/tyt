use branded_id::U32Id;
use ty_math::TyVector3F64;
use voxcore::{BVoxHierarchyNode, VoxClip, VoxInterpolation, VoxRigidTrack, VoxRigidTrackValues};

/// A clip that drives the position of hierarchy node `node_id`.
pub fn node_clip(node_id: U32Id<BVoxHierarchyNode>) -> VoxClip {
    VoxClip {
        name: "move".to_owned(),
        rigid_tracks: vec![VoxRigidTrack {
            node_id,
            interpolation: VoxInterpolation::Step,
            times: vec![0.0],
            values: VoxRigidTrackValues::Position(vec![TyVector3F64::ZERO]),
        }],
        ..VoxClip::default()
    }
}
