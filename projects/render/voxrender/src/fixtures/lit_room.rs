use crate::{
    RenderLight, RenderMaterial, RenderScene,
    fixtures::{orbit_view, place_at_identity, solid_object},
};
use branded_id::U32Id;
use ty_math::{TyLinSrgbF64, TyLinSrgbaF64, TyVector3F64, TyVector3U32};

/// A floor with two walls meeting in a corner and a pillar on the floor,
/// under `key` and a dim hemisphere light, seen from above the open corner.
pub fn lit_room(key: RenderLight) -> RenderScene {
    let mut scene = RenderScene::default();

    let material_id = scene
        .retain_material(RenderMaterial {
            base_color: TyLinSrgbaF64::new(0.75, 0.7, 0.6, 1.0),
            metallic: 0.0,
            roughness: 0.9,
            ..RenderMaterial::default()
        })
        .unwrap();

    place_at_identity(
        &mut scene,
        U32Id::from_u32(0),
        solid_object(
            "room",
            TyVector3U32::new(8, 6, 8),
            material_id,
            |position| {
                position.y == 0
                    || position.x == 0
                    || position.z == 0
                    || (position.x == 5 && position.z == 5 && position.y < 3)
            },
        ),
    );

    scene.retain_light(key).unwrap();

    scene
        .retain_light(RenderLight::Hemisphere {
            sky: TyLinSrgbF64::new(0.1, 0.1, 0.15),
            ground: TyLinSrgbF64::new(0.05, 0.05, 0.05),
            strength: 1.0,
        })
        .unwrap();

    scene
        .retain_view(orbit_view(
            TyVector3F64::new(4.0, 2.0, 4.0),
            45.0,
            35.0,
            22.0,
        ))
        .unwrap();

    scene
}
