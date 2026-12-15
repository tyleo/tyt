use crate::operations::sdf_doc::{Clarity, SdfMaterialProperties, driven_materials};
use branded_id::{IdSlice, IdVec, IteratorExt};
use sdfcore::{BSdfMaterial, SdfState};
use voxcore::material;

/// The clarity of each of `materials` under the palette tracks of `state`.
pub fn material_clarities(
    state: &SdfState,
    materials: &IdSlice<BSdfMaterial, SdfMaterialProperties>,
) -> IdVec<BSdfMaterial, Clarity> {
    let driven = driven_materials(state);

    IdVec::from_vec(
        materials
            .iter()
            .enumerate_ids()
            .map(|(material_id, material)| {
                let pass = material::pass(
                    material.base_color,
                    material.metallic,
                    material.transmission,
                    material.ior,
                );

                if pass.red > 0.0 || pass.green > 0.0 || pass.blue > 0.0 {
                    Clarity::SeeThrough
                } else if driven.contains(&material_id) {
                    Clarity::Driven
                } else {
                    Clarity::Opaque
                }
            })
            .collect(),
    )
}
