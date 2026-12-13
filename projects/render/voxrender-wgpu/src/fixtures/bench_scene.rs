use crate::fixtures::scene_builders;
use voxrender::RenderScene;

/// The first of the bench's scenes whose name starts with `name`, such as
/// `S1`.
pub fn bench_scene(name: &str) -> Option<RenderScene> {
    scene_builders()
        .into_iter()
        .find(|(scene_name, _)| scene_name.starts_with(name))
        .map(|(_, build)| build())
}
