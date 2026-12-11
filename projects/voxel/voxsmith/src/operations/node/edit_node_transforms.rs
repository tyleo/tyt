use crate::Result;
use branded_id::U32Id;
use ty_math::TyTransformF64;
use voxcore::{BVoxHierarchyNode, Error as VoxError, VoxExt, VoxMain};

/// Applies `edit` to the transform of each node in `node_ids`. Errors,
/// changing nothing, when an id is not one of the main's nodes.
pub fn edit_node_transforms<T: VoxExt>(
    main: &mut VoxMain<T>,
    node_ids: &[U32Id<BVoxHierarchyNode>],
    edit: impl Fn(&mut TyTransformF64),
) -> Result<()> {
    for &node_id in node_ids {
        if main.hierarchy_node(node_id).is_none() {
            return Err(VoxError::UnknownHierarchyNode { node_id }.into());
        }
    }

    for &node_id in node_ids {
        let mut transform = main
            .hierarchy_node(node_id)
            .expect("node_ids are checked above")
            .transform;

        edit(&mut transform);

        main.set_hierarchy_node_transform(node_id, transform)?;
    }

    Ok(())
}
