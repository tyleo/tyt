use crate::{
    RenderScene, RenderShadow,
    fixtures::{glass, look_at_view, matte, place_at_identity, solid_object, sun_under_marked_sky},
};
use branded_id::U32Id;
use ty_math::{TyLinSrgbaF64, TyVector3F64, TyVector3U32};

/// A clear pane and a red pane standing on a grey floor against the marked
/// sky, its sun behind the view casting `shadow`. The view looks up past
/// the panes, so the sky shows through them.
pub fn sky_glass_scene(shadow: RenderShadow) -> RenderScene {
    let mut scene = RenderScene::default();

    let floor_id = scene
        .retain_material(matte(TyLinSrgbaF64::new(0.5, 0.5, 0.5, 1.0)))
        .unwrap();
    let clear_id = scene
        .retain_material(glass(TyLinSrgbaF64::new(1.0, 1.0, 1.0, 1.0)))
        .unwrap();
    let red_id = scene
        .retain_material(glass(TyLinSrgbaF64::new(1.0, 0.1, 0.1, 1.0)))
        .unwrap();

    place_at_identity(
        &mut scene,
        U32Id::from_u32(0),
        solid_object("floor", TyVector3U32::new(10, 1, 6), floor_id, |_| true),
    );

    let pane = |name: &str, columns: [u32; 2], material_id| {
        solid_object(name, TyVector3U32::new(10, 7, 6), material_id, |position| {
            position.y >= 1 && position.z == 3 && (columns[0]..columns[1]).contains(&position.x)
        })
    };

    place_at_identity(
        &mut scene,
        U32Id::from_u32(1),
        pane("clear", [1, 4], clear_id),
    );
    place_at_identity(&mut scene, U32Id::from_u32(2), pane("red", [6, 9], red_id));

    sun_under_marked_sky(&mut scene, 20.0, 40.0, shadow);

    scene
        .retain_view(look_at_view(
            TyVector3F64::new(5.0, 2.5, 14.0),
            TyVector3F64::new(5.0, 4.5, 3.0),
            60.0,
        ))
        .unwrap();

    scene
}
