use crate::{BRenderPlacement, RenderObject, RenderPlacement, RenderScene};
use branded_id::U32Id;
use ty_math::TyTransformF64;
use voxcore::BVoxObject;

/// Retains `object` in `scene` under `object_id` and places it once at the
/// identity, returning the placement's id.
pub fn place_at_identity(
    scene: &mut RenderScene,
    object_id: U32Id<BVoxObject>,
    object: RenderObject,
) -> U32Id<BRenderPlacement> {
    scene.retain_object(object_id, object).unwrap();

    scene
        .retain_placement(RenderPlacement {
            object_id,
            transform: TyTransformF64::IDENTITY,
        })
        .unwrap()
}
