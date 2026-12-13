use crate::{
    RenderMaterial, RenderScene, RenderShadow,
    fixtures::{look_at_view, place_at_identity, solid_object, sun_under_marked_sky},
};
use branded_id::U32Id;
use ty_math::{TyLinSrgbaF64, TyVector3F64, TyVector3U32};

/// A mirror floor with a rough metal block on it under the marked sky, its
/// sun behind the view casting `shadow`. The view looks down over the
/// floor, which mirrors the sky overhead, with the horizon past it.
pub fn sky_metals_scene(shadow: RenderShadow) -> RenderScene {
    let mut scene = RenderScene::default();

    let metal = |base_color: TyLinSrgbaF64, roughness: f64| RenderMaterial {
        base_color,
        metallic: 1.0,
        roughness,
        ..RenderMaterial::default()
    };

    let mirror_id = scene
        .retain_material(metal(TyLinSrgbaF64::new(0.95, 0.95, 0.95, 1.0), 0.0))
        .unwrap();
    let rough_id = scene
        .retain_material(metal(TyLinSrgbaF64::new(0.9, 0.75, 0.5, 1.0), 0.5))
        .unwrap();

    place_at_identity(
        &mut scene,
        U32Id::from_u32(0),
        solid_object("floor", TyVector3U32::new(10, 1, 10), mirror_id, |_| true),
    );

    place_at_identity(
        &mut scene,
        U32Id::from_u32(1),
        solid_object(
            "block",
            TyVector3U32::new(10, 4, 10),
            rough_id,
            |position| {
                position.y >= 1 && (3..6).contains(&position.x) && (3..6).contains(&position.z)
            },
        ),
    );

    sun_under_marked_sky(&mut scene, 30.0, 45.0, shadow);

    scene
        .retain_view(look_at_view(
            TyVector3F64::new(5.0, 9.0, 17.0),
            TyVector3F64::new(5.0, 1.0, 3.0),
            80.0,
        ))
        .unwrap();

    scene
}
