use crate::GoxlExtMaterial;
use goxl::GoxlMaterial;

/// The ext entry for one material.
pub fn material_provenance(material: &GoxlMaterial) -> GoxlExtMaterial {
    GoxlExtMaterial {
        name: material.name.clone(),
        base_color: material.base_color,
        metallic: material.metallic,
        roughness: material.roughness,
        emission: material.emission,
        extra: material.extra.0.clone(),
    }
}
