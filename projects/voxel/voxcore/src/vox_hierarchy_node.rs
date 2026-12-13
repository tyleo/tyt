use crate::{BVoxHierarchyNode, BVoxObject, VoxHierarchyNodeKind};
use branded_id::U32Id;
use ty_math::TyTransformF64;

/// A node in the scene hierarchy.
///
/// Nodes form a DAG: a node may have several parents, so the same node can be
/// reused across the scene. The ids reference a [`VoxMain`](crate::VoxMain)
/// and are meaningful only within it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxHierarchyNode {
    /// Display name.
    pub name: String,

    /// Transform applied to this node and its subtree.
    pub transform: TyTransformF64,

    /// What the node holds.
    pub kind: VoxHierarchyNodeKind,
}

impl VoxHierarchyNode {
    /// The child nodes. A flipbook has none.
    pub fn child_node_ids(&self) -> &[U32Id<BVoxHierarchyNode>] {
        match &self.kind {
            VoxHierarchyNodeKind::Node { child_node_ids, .. } => child_node_ids,
            VoxHierarchyNodeKind::Flipbook { .. } => &[],
        }
    }

    /// The child objects, or `None` for a flipbook.
    pub fn child_object_ids(&self) -> Option<&[U32Id<BVoxObject>]> {
        match &self.kind {
            VoxHierarchyNodeKind::Node {
                child_object_ids, ..
            } => Some(child_object_ids),

            VoxHierarchyNodeKind::Flipbook { .. } => None,
        }
    }

    /// The child objects, or a flipbook's frames.
    pub fn placed_object_ids(&self) -> &[U32Id<BVoxObject>] {
        match &self.kind {
            VoxHierarchyNodeKind::Node {
                child_object_ids, ..
            } => child_object_ids,

            VoxHierarchyNodeKind::Flipbook { frame_ids, .. } => frame_ids,
        }
    }
}
