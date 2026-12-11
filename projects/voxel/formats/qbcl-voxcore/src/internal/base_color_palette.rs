use branded_id::{IteratorExt, U32Id};
use std::collections::{HashMap, HashSet};
use ty_math::TySrgbaU8;
use voxcore::{
    BVoxMaterial, BVoxPalette, VoxMain, VoxPalette, VoxValuePool,
    color::lin_srgba_f64_from_srgba_u8, material::BASE_COLOR,
};

/// Retains the one palette a Qubicle file's objects share: a color value pool
/// of one entry per distinct color of `solid_colors` in first-seen order,
/// bound to `baseColor`, with one material per color. Returns the palette's id
/// and a map from a color to its material.
pub fn base_color_palette(
    main: &mut VoxMain<()>,
    solid_colors: impl Iterator<Item = [u8; 3]>,
) -> (U32Id<BVoxPalette>, HashMap<[u8; 3], U32Id<BVoxMaterial>>) {
    let mut seen = HashSet::new();
    let order: Vec<[u8; 3]> = solid_colors.filter(|&color| seen.insert(color)).collect();
    // A Qubicle voxel carries no alpha, so colors decode to linear light and
    // ride in a shared `vec-3-float` value pool. Each material draws one value
    // id into it.
    let value_pool_id = main.retain_value_pool(
        VoxValuePool::vec_3_float(order.iter().map(|&color| color_floats(color)).collect())
            .expect("byte-derived components are finite"),
    );

    let mut palette = VoxPalette::default();
    palette
        .retain_property(BASE_COLOR.to_owned(), value_pool_id)
        .expect("the property names are distinct");
    let mut material_ids = HashMap::with_capacity(order.len());
    for (value_id, color) in order.iter().enumerate_ids() {
        let material_id = palette
            .retain_material(vec![value_id])
            .expect("one value id for the one property");
        material_ids.insert(*color, material_id);
    }

    let palette_id = main
        .retain_palette(palette)
        .expect("the palette draws only on its own value pool");

    (palette_id, material_ids)
}

/// The linear-light components of an `[r, g, b]` byte color.
fn color_floats(color: [u8; 3]) -> [f64; 3] {
    let [red, green, blue] = color;
    let linear = lin_srgba_f64_from_srgba_u8(TySrgbaU8::new(red, green, blue, 255));
    [linear.red, linear.green, linear.blue]
}
