use crate::fixtures::{
    art_room_scene, bush_interior_scene, city_scene, foliage_scene, grazing_floor_scene,
    greenhouse_scene, moving_cubes, torch_hall_scene,
};
use voxrender::{
    RenderScene, RenderShadow,
    fixtures::{
        cube_scene, glass_scene, glow_scene, l_shape_scene, precision_shadow_scene,
        precision_view_scene, random_scene, room_scene, sky_glass_scene, sky_metals_scene,
        spot_room_scene, stairs_scene, two_placements_scene,
    },
};

type Build = fn() -> RenderScene;

/// The golden, precision-sim, and bench scenes, each with its name and
/// what builds it.
pub fn scene_builders() -> Vec<(&'static str, Build)> {
    vec![
        ("cube", || cube_scene(RenderShadow::PerCorner)),
        ("unshadowed l-shape", || l_shape_scene(RenderShadow::None)),
        ("glass", || glass_scene(RenderShadow::PerCorner)),
        ("glow", || glow_scene(RenderShadow::PerCorner)),
        ("l-shape", || l_shape_scene(RenderShadow::PerCorner)),
        ("room", || room_scene(RenderShadow::PerCorner)),
        ("spot-room", || spot_room_scene(RenderShadow::PerCorner)),
        ("two-placements", || {
            two_placements_scene(RenderShadow::PerCorner)
        }),
        ("sky metals", || sky_metals_scene(RenderShadow::PerCorner)),
        ("sky glass", || sky_glass_scene(RenderShadow::PerCorner)),
        ("precision views", precision_view_scene),
        ("precision shadows, sparse", || {
            precision_shadow_scene(random_scene(1, 0.15, 1))
        }),
        ("precision shadows, dense", || {
            precision_shadow_scene(random_scene(2, 0.40, 1))
        }),
        ("precision shadows, stairs", || {
            precision_shadow_scene(stairs_scene())
        }),
        ("S1 art room", art_room_scene),
        ("S2 city", city_scene),
        ("S3 greenhouse", greenhouse_scene),
        ("S4 foliage", foliage_scene),
        ("S5 grazing floor", grazing_floor_scene),
        ("S6 moving cubes", || moving_cubes(false).0),
        ("polished moving cubes", || moving_cubes(true).0),
        ("inside a bush", bush_interior_scene),
        ("torch hall", || {
            torch_hall_scene(Some(RenderShadow::PerCorner))
        }),
        ("torch hall, unshadowed", || {
            torch_hall_scene(Some(RenderShadow::None))
        }),
        ("torch hall, dark", || torch_hall_scene(None)),
    ]
}
