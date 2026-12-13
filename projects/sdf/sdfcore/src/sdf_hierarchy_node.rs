use crate::{BSdfHierarchyNode, BSdfObject, SdfAxisRotation, SdfHierarchyNodeKind};
use branded_id::U32Id;
use ty_math::TyVector3F64;

/// A part's place in the hierarchy: an entry of
/// [`SdfState::hierarchy_nodes`](crate::SdfState::hierarchy_nodes).
#[derive(Clone, Debug, PartialEq)]
pub struct SdfHierarchyNode {
    /// The part's name.
    pub name: String,

    /// The joint the part turns about, in meters.
    pub pivot: TyVector3F64,

    /// How far the part moves, in meters.
    pub offset: TyVector3F64,

    /// The rotations of the part about its pivot, in order.
    pub rotation: Vec<SdfAxisRotation>,

    /// What the part places.
    pub kind: SdfHierarchyNodeKind,
}

impl SdfHierarchyNode {
    /// The nodes of the part's child parts. A flipbook has none.
    pub fn child_node_ids(&self) -> &[U32Id<BSdfHierarchyNode>] {
        match &self.kind {
            SdfHierarchyNodeKind::Node { child_node_ids, .. } => child_node_ids,
            SdfHierarchyNodeKind::Flipbook { .. } => &[],
        }
    }

    /// The part's object, or `None` for a flipbook.
    pub fn child_object_ids(&self) -> Option<&[U32Id<BSdfObject>]> {
        match &self.kind {
            SdfHierarchyNodeKind::Node {
                child_object_ids, ..
            } => Some(child_object_ids),

            SdfHierarchyNodeKind::Flipbook { .. } => None,
        }
    }

    /// The part's object, or a flipbook's frames.
    pub fn placed_object_ids(&self) -> &[U32Id<BSdfObject>] {
        match &self.kind {
            SdfHierarchyNodeKind::Node {
                child_object_ids, ..
            } => child_object_ids,

            SdfHierarchyNodeKind::Flipbook { frame_ids, .. } => frame_ids,
        }
    }

    /// Whether the part keeps its node when the hierarchy flattens. A flipbook
    /// always does.
    pub fn joint(&self) -> bool {
        match &self.kind {
            SdfHierarchyNodeKind::Node { joint, .. } => *joint,
            SdfHierarchyNodeKind::Flipbook { .. } => true,
        }
    }
}
