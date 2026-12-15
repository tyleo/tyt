use ty_math::TyTransformF64;

/// `grid_walk.wgsl`'s `Placement`'s floats for a grid that `transform`
/// places: its scale, its position, and its rotation.
pub fn placed_bytes(transform: &TyTransformF64) -> Vec<u8> {
    (transform.scale.to_array().into_iter().chain([0.0]))
        .chain(transform.position.to_array().into_iter().chain([0.0]))
        .chain(transform.rotation.to_array())
        .flat_map(|value| (value as f32).to_le_bytes())
        .collect()
}
