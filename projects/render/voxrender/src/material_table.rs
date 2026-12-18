use crate::{BRenderMaterial, RenderMaterial, RenderScene, Result};
use branded_id::U32Id;
use std::collections::{HashMap, hash_map::Entry};

/// A scene's materials by their values, so voxels of equal materials share
/// one id.
#[derive(Default)]
pub struct MaterialTable {
    /// Each material's id by its values' bits.
    ids: HashMap<[u64; 13], U32Id<BRenderMaterial>>,
}

impl MaterialTable {
    /// The id of `material` in `scene`, retained there when the table holds
    /// none of its values. Errors as
    /// [`RenderScene::retain_material`] does.
    pub fn id(
        &mut self,
        scene: &mut RenderScene,
        material: RenderMaterial,
    ) -> Result<U32Id<BRenderMaterial>> {
        Ok(match self.ids.entry(key(&material)) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => *entry.insert(scene.retain_material(material)?),
        })
    }
}

fn key(material: &RenderMaterial) -> [u64; 13] {
    [
        material.base_color.red,
        material.base_color.green,
        material.base_color.blue,
        material.base_color.alpha,
        material.metallic,
        material.roughness,
        material.transmission,
        material.ior,
        material.emissive_color.red,
        material.emissive_color.green,
        material.emissive_color.blue,
        material.emissive_strength,
        material.occlusion_strength,
    ]
    .map(f64::to_bits)
}
