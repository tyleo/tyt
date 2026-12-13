use crate::{Error, Result};
use branded_id::U32Id;
use voxcore::{BVoxHierarchyNode, BVoxObject, Error as VoxError, VoxExt, VoxMain};

/// Places each object in `object_ids` under node `parent_id`, after its
/// existing children. Errors, changing nothing, when an id is not one of the
/// main's, `parent_id` is a flipbook, or `parent_id` already places one of the
/// objects.
pub fn link_objects<T: VoxExt>(
    main: &mut VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    parent_id: U32Id<BVoxHierarchyNode>,
) -> Result<()> {
    let Some(parent) = main.hierarchy_node(parent_id) else {
        return Err(VoxError::UnknownHierarchyNode { node_id: parent_id }.into());
    };

    let Some(child_object_ids) = parent.child_object_ids() else {
        return Err(VoxError::FlipbookNode { node_id: parent_id }.into());
    };

    let mut child_object_ids = child_object_ids.to_vec();

    for &object_id in object_ids {
        let Some(object) = main.object(object_id) else {
            return Err(VoxError::UnknownObject { object_id }.into());
        };

        if child_object_ids.contains(&object_id) {
            return Err(Error::invalid(format!(
                "node \"{}\" already places object \"{}\"",
                parent.name,
                object.name()
            )));
        }

        child_object_ids.push(object_id);
    }

    let child_node_ids = parent.child_node_ids().to_vec();

    Ok(main.set_hierarchy_node_children(parent_id, child_node_ids, child_object_ids)?)
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::object::link_objects,
        test_utilities::{HookRecorder, flipbook_id, node_id, object_id},
    };
    use branded_id::U32Id;
    use voxcore::VoxMain;

    /// `root` places `a`. `b` is unplaced.
    fn scene() -> VoxMain<HookRecorder> {
        let mut main: VoxMain = VoxMain::default();

        let a_id = object_id(&mut main, "a");
        object_id(&mut main, "b");

        let root_id = node_id(&mut main, "root", vec![], vec![a_id]);
        main.push_root_hierarchy_node_id(root_id).unwrap();

        main.put_ext(HookRecorder::default())
    }

    #[test]
    fn appends_the_objects_to_the_parent() {
        let mut main = scene();

        link_objects(&mut main, &[U32Id::from_u32(1)], U32Id::from_u32(0)).unwrap();

        assert_eq!(
            main.hierarchy_node(U32Id::from_u32(0))
                .unwrap()
                .child_object_ids()
                .unwrap(),
            [U32Id::from_u32(0), U32Id::from_u32(1)]
        );
        assert_eq!(HookRecorder::events(&main), ["node 0 children set"]);
        main.validate().unwrap();
    }

    #[test]
    fn an_existing_edge_is_an_error_that_changes_nothing() {
        let mut main = scene();

        assert!(
            link_objects(
                &mut main,
                &[U32Id::from_u32(1), U32Id::from_u32(0)],
                U32Id::from_u32(0)
            )
            .is_err()
        );
        assert!(HookRecorder::events(&main).is_empty());
    }

    #[test]
    fn a_flipbook_parent_is_an_error_that_changes_nothing() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = object_id(&mut main, "a");
        let b_id = object_id(&mut main, "b");
        let flame_id = flipbook_id(&mut main, "flame", vec![a_id]);
        let mut main = main.put_ext(HookRecorder::default());

        let error = link_objects(&mut main, &[b_id], flame_id).unwrap_err();

        assert!(error.to_string().contains("is a flipbook"), "{error}");
        assert!(HookRecorder::events(&main).is_empty());
    }
}
