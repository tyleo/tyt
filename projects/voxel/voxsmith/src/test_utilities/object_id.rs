use branded_id::U32Id;
use ty_math::TyVector3U32;
use voxcore::{BVoxObject, VoxMain, VoxObject};

/// Adds an empty 1x1x1 object named `name` and returns its id.
pub fn object_id(main: &mut VoxMain, name: &str) -> U32Id<BVoxObject> {
    let object = VoxObject::new(name.to_owned(), TyVector3U32::new(1, 1, 1)).unwrap();

    main.retain_object(object).unwrap()
}
