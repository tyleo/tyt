use crate::{BVoxHierarchyNode, VoxFlipbookFrame, VoxMaterialValue, VoxNodeField};
use branded_id::U32Id;
use ty_math::TyTransformF64;

/// What a clip's tracks drive at a sampled time, one entry per track in track
/// order. Anything no track drives stays at rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxClipPose {
    /// The rigid tracks' values.
    pub node_fields: Vec<VoxNodeField>,

    /// The flipbook tracks' frames.
    pub flipbook_frames: Vec<VoxFlipbookFrame>,

    /// The palette tracks' values.
    pub material_values: Vec<VoxMaterialValue>,
}

impl VoxClipPose {
    /// `rest` with every field this pose drives on node `node_id` written in.
    pub fn node_transform(
        &self,
        node_id: U32Id<BVoxHierarchyNode>,
        rest: TyTransformF64,
    ) -> TyTransformF64 {
        let mut transform = rest;

        for node_field in &self.node_fields {
            if node_field.node_id == node_id {
                node_field.field.set_in(&mut transform);
            }
        }

        transform
    }
}
