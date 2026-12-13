use crate::fixtures::scene_builders;
use voxrender::RenderScene;

/// The golden, precision-sim, and bench scenes, each with its name.
pub fn bench_scenes() -> Vec<(&'static str, RenderScene)> {
    (scene_builders().into_iter())
        .map(|(name, build)| (name, build()))
        .collect()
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
