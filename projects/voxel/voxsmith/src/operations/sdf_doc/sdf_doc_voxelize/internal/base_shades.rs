use branded_id::{IteratorExt, U32Id};
use sdfcore::{BSdfMaterial, SdfMaterial, SdfShades, SdfState};

/// Each shade of the material at `base_id` in `state`, with the `shades` entry
/// it comes from and its index in the run.
pub fn base_shades(
    state: &SdfState,
    base_id: U32Id<BSdfMaterial>,
) -> impl Iterator<Item = (U32Id<BSdfMaterial>, &SdfShades, u32)> {
    state
        .materials
        .iter()
        .enumerate_ids()
        .filter_map(move |(material_id, material)| {
            let SdfMaterial::Shade { shades_id, index } = material else {
                return None;
            };

            let shades = &state.shades[shades_id.to_usize_id()];

            (shades.base_id == base_id).then_some((material_id, shades, *index))
        })
}
