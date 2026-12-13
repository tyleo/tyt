use crate::fixtures::{
    art_room_scene, bush_interior_scene, city_scene, foliage_scene, grazing_floor_scene,
    greenhouse_scene,
};
use voxrender::{
    RenderScene, RenderShadow,
    fixtures::{
        cube_scene, glass_scene, glow_scene, l_shape_scene, precision_shadow_scene,
        precision_view_scene, random_scene, room_scene, spot_room_scene, stairs_scene,
        two_placements_scene,
    },
};

/// The golden, precision-sim, and bench scenes, each with its name.
pub fn bench_scenes() -> Vec<(&'static str, RenderScene)> {
    vec![
        ("cube", cube_scene(RenderShadow::PerPixel)),
        ("glass", glass_scene(RenderShadow::PerPixel)),
        ("glow", glow_scene(RenderShadow::PerPixel)),
        ("l-shape", l_shape_scene(RenderShadow::PerPixel)),
        ("room", room_scene(RenderShadow::PerPixel)),
        ("spot-room", spot_room_scene(RenderShadow::PerPixel)),
        (
            "two-placements",
            two_placements_scene(RenderShadow::PerPixel),
        ),
        ("precision views", precision_view_scene()),
        (
            "precision shadows, sparse",
            precision_shadow_scene(random_scene(1, 0.15, 1)),
        ),
        (
            "precision shadows, dense",
            precision_shadow_scene(random_scene(2, 0.40, 1)),
        ),
        (
            "precision shadows, stairs",
            precision_shadow_scene(stairs_scene()),
        ),
        ("S1 art room", art_room_scene()),
        ("S2 city", city_scene()),
        ("S3 greenhouse", greenhouse_scene()),
        ("S4 foliage", foliage_scene()),
        ("S5 grazing floor", grazing_floor_scene()),
        ("inside a bush", bush_interior_scene()),
    ]
}

#[cfg(test)]
mod tests {
    use crate::{checks::reference_hits, fixtures::bench_scenes};

    #[test]
    fn every_view_of_a_research_scene_sees_its_scene() {
        for (name, scene) in bench_scenes() {
            if !name.starts_with('S') {
                continue;
            }

            for (view_id, _) in scene.iter_views() {
                let hits = reference_hits(&scene, view_id, 32).unwrap();
                let seen = hits.iter().filter(|hit| hit.is_some()).count();

                assert!(seen * 10 > hits.len(), "{name}");
            }
        }
    }
}
