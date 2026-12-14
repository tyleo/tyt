use crate::{Error, ModelLook, Result, model_rig};
use std::path::Path;
use voxconv::{DependenciesImpl, ReadFormat, load};
use voxrender::{RenderBloom, RenderScene};

/// The scene of the Voxel Json document at `path`, every object at its
/// nodes' placements in meters, under vxl's hero view for a square image
/// and `look`, with the bloom of vxl's review renders. Errors if the
/// document does not load, holds no live voxel, or holds a material the
/// contract cannot shade, and if `look` does.
pub fn model_scene(path: &Path, look: ModelLook<'_>) -> Result<(RenderScene, RenderBloom)> {
    let main = load(&DependenciesImpl, ReadFormat::Voxj, path)
        .map_err(|error| Error::model(path, error))?;

    let object_ids: Vec<_> = main
        .iter_objects()
        .map(|(object_id, _)| object_id)
        .collect();

    let mut scene = RenderScene::from_vox_main(&main, &object_ids, 1.0).map_err(Error::Render)?;

    let placement_ids: Vec<_> = scene.iter_placements().map(|(id, _)| id).collect();

    let bounds = scene
        .subject_bounds(&placement_ids)
        .expect("the placements are the scene's")
        .ok_or_else(|| Error::model(path, "the document holds no live voxel"))?;

    let (view, rig, bloom) = model_rig(path, &bounds, look)?;

    scene.retain_view(view).map_err(Error::Render)?;

    // The rig's lights keep their ids, which its sky's sprites follow.
    for (_, &light) in rig.iter_lights() {
        scene.retain_light(light).map_err(Error::Render)?;
    }

    scene.set_sky(rig.sky().cloned()).map_err(Error::Render)?;

    Ok((scene, bloom))
}
