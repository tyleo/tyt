use branded_id::U32Id;
use meshdoc::{BMeshHierarchyNode, BMeshObject};
use std::ops::Range;
use ty_math::{TyBoundsF64, TyTransformF64, TyVector3F64};

/// One placement of a mesh object by a hierarchy node, the unit that becomes
/// one voxel object.
pub struct PlacedObject {
    /// The mesh object placed.
    pub mesh_object_id: U32Id<BMeshObject>,

    /// The voxel object's name: the mesh object's, else the placing node's,
    /// else the fallback name, else empty.
    pub name: String,

    /// The placing node's name, empty when it has none.
    pub node_name: String,

    /// The root node the placing node sits at or below.
    pub root_node_id: U32Id<BMeshHierarchyNode>,

    /// The placement's triangles within the mesh's triangle list, in the
    /// grid frame.
    pub range: Range<usize>,

    /// The bounds of the placement's triangles in the grid frame.
    pub bounds: TyBoundsF64,

    /// The bounds of the placement's geometry in world space.
    pub world_bounds: TyBoundsF64,

    /// The length of one grid-frame unit on each axis, in the units the voxel
    /// size is given in. One except in a local frame with the scale baked,
    /// where the grid is in local units and the voxel size in world units.
    pub grid_unit: TyVector3F64,

    /// The transform of the node placing a grid of unit cubes built in the
    /// grid frame.
    pub placing: TyTransformF64,
}

impl PlacedObject {
    /// The transform of the node placing a grid of `voxel_size` cubes built
    /// in the grid frame.
    pub fn node_transform(&self, voxel_size: f64) -> TyTransformF64 {
        TyTransformF64 {
            scale: self.placing.scale * voxel_size,
            ..self.placing
        }
    }
}
