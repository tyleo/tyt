use branded_id::U32Id;
use voxcore::{
    BVoxMaterial, BVoxPalette, VoxMain, VoxPalette, VoxValuePool,
    material::{BASE_COLOR, METALLIC, TRANSMISSION},
};

/// Retains into `main` a palette carrying `baseColor` and `metallic` with two
/// materials, a red metal and a blue dielectric, returning their ids. With
/// `glass` the palette also carries `transmission`, which makes the blue one
/// glass.
pub fn paint(main: &mut VoxMain, glass: bool) -> (U32Id<BVoxPalette>, [U32Id<BVoxMaterial>; 2]) {
    let colors = main.retain_value_pool(
        VoxValuePool::vec_4_float(vec![[1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]]).unwrap(),
    );
    let scalars = main.retain_value_pool(VoxValuePool::float(vec![1.0, 0.0]).unwrap());

    let mut palette = VoxPalette::default();
    palette
        .retain_property(BASE_COLOR.to_owned(), colors)
        .unwrap();
    palette
        .retain_property(METALLIC.to_owned(), scalars)
        .unwrap();
    if glass {
        palette
            .retain_property(TRANSMISSION.to_owned(), scalars)
            .unwrap();
    }

    // Material `index` draws entry `index` of the color and the metal, and
    // the other entry of the transmission.
    let material_ids = [0, 1].map(|index| {
        let mut value_ids = vec![U32Id::from_u32(index); 2];
        if glass {
            value_ids.push(U32Id::from_u32(1 - index));
        }
        palette.retain_material(value_ids).unwrap()
    });

    (main.retain_palette(palette).unwrap(), material_ids)
}
