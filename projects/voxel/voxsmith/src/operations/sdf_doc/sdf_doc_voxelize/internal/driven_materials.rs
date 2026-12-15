use crate::operations::sdf_doc::base_shades;
use branded_id::U32Id;
use sdfcore::{BSdfMaterial, SdfState};
use std::collections::HashSet;

/// The materials a palette track of `state` drives, with their shades.
pub fn driven_materials(state: &SdfState) -> HashSet<U32Id<BSdfMaterial>> {
    let mut driven = HashSet::new();

    for track in state.clips.iter().flat_map(|clip| &clip.palette_tracks) {
        driven.insert(track.material_id);
        driven.extend(base_shades(state, track.material_id).map(|(material_id, _, _)| material_id));
    }

    driven
}
