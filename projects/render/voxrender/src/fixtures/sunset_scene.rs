use crate::{
    RenderScene, RenderShadow,
    fixtures::{look_at_view, matte, place_at_identity, solid_object, sun_under_marked_sky},
};
use branded_id::U32Id;
use ty_math::{TyLinSrgbaF64, TyVector3F64, TyVector3U32};

/// The marked sky's sun setting ahead of the view, five degrees up, so the
/// horizon cuts its sprite. A pillar on a small floor stands against it,
/// casting `shadow` toward the view.
pub fn sunset_scene(shadow: RenderShadow) -> RenderScene {
    let mut scene = RenderScene::default();

    let floor_id = scene
        .retain_material(matte(TyLinSrgbaF64::new(0.4, 0.35, 0.3, 1.0)))
        .unwrap();

    place_at_identity(
        &mut scene,
        U32Id::from_u32(0),
        solid_object("ground", TyVector3U32::new(6, 4, 6), floor_id, |position| {
            position.y == 0 || (position.x == 3 && position.z == 1)
        }),
    );

    sun_under_marked_sky(&mut scene, 180.0, 5.0, shadow);

    scene
        .retain_view(look_at_view(
            TyVector3F64::new(3.5, 2.0, 10.0),
            TyVector3F64::new(3.5, 2.5, 0.0),
            60.0,
        ))
        .unwrap();

    scene
}
