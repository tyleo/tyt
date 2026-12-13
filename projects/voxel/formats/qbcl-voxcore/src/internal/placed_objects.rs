use branded_id::U32Id;
use voxcore::{BVoxObject, VoxExt, VoxMain, VoxObject};

/// The objects behind `child_object_ids`, in order.
pub fn placed_objects<'a, T: VoxExt>(
    child_object_ids: &[U32Id<BVoxObject>],
    main: &'a VoxMain<T>,
) -> Vec<&'a VoxObject> {
    child_object_ids
        .iter()
        .map(|&object_id| {
            main.object(object_id)
                .expect("a placed object is one of the state's")
        })
        .collect()
}
