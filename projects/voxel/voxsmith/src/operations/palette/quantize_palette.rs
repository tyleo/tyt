use crate::{
    Error, Result,
    utilities::{QuantizeOptions, apply_quantize_plan, choose_quantize_plan, drawn_value_ids},
};
use branded_id::U32Id;
use std::collections::HashSet;
use voxcore::{
    BVoxLayer, BVoxObject, BVoxPalette, BVoxValuePool, BVoxValuePoolValue, Error as VoxError,
    VoxExt, VoxMain,
};

/// Quantizes each palette of `palette_ids` to at most `options.max_materials`
/// materials, snapping every layer referencing it. The materials no voxel
/// samples afterward drop along with the values only they held. Errors,
/// changing nothing, when an id is not one of the main's, no live voxel
/// samples a palette, or a clip drives one of a palette's materials.
pub fn quantize_palette<T: VoxExt>(
    main: &mut VoxMain<T>,
    palette_ids: &[U32Id<BVoxPalette>],
    options: &QuantizeOptions,
) -> Result<()> {
    let mut palette_layers = Vec::with_capacity(palette_ids.len());

    for &palette_id in palette_ids {
        if main.palette(palette_id).is_none() {
            return Err(VoxError::UnknownPalette { palette_id }.into());
        }

        let clip_ids = main.clip_ids_driving_palette(palette_id);

        if !clip_ids.is_empty() {
            return Err(VoxError::PaletteAnimated {
                palette_id,
                clip_ids,
            }
            .into());
        }

        let layers = referencing_layers(main, palette_id);

        if !is_sampled(main, &layers) {
            return Err(Error::invalid(format!(
                "no live voxel samples palette {palette_id}"
            )));
        }

        palette_layers.push((palette_id, layers));
    }

    for (palette_id, layers) in palette_layers {
        if let Some(plan) = choose_quantize_plan(main, palette_id, &layers, options)? {
            apply_quantize_plan(main, &plan, &layers, options.dither)?;
        }

        release_unsampled_materials(main, palette_id, &layers)?;
    }

    main.gc()?;

    Ok(())
}

/// The layers referencing `palette_id`, with their objects.
fn referencing_layers<T: VoxExt>(
    main: &VoxMain<T>,
    palette_id: U32Id<BVoxPalette>,
) -> Vec<(U32Id<BVoxObject>, U32Id<BVoxLayer>)> {
    main.iter_objects()
        .flat_map(|(object_id, object)| {
            object
                .iter_layers()
                .filter(|&(_, layer_palette_id)| layer_palette_id == palette_id)
                .map(move |(layer_id, _)| (object_id, layer_id))
        })
        .collect()
}

/// Whether a live voxel samples one of `layers`. Every live voxel samples a
/// material in each of its object's layers.
fn is_sampled<T: VoxExt>(
    main: &VoxMain<T>,
    layers: &[(U32Id<BVoxObject>, U32Id<BVoxLayer>)],
) -> bool {
    layers.iter().any(|&(object_id, _)| {
        main.object(object_id)
            .expect("a referencing layer's object is one of the main's")
            .live_count()
            > 0
    })
}

/// Releases the materials of `palette_id` no live voxel of `layers` samples,
/// then the value-pool values only those materials held.
fn release_unsampled_materials<T: VoxExt>(
    main: &mut VoxMain<T>,
    palette_id: U32Id<BVoxPalette>,
    layers: &[(U32Id<BVoxObject>, U32Id<BVoxLayer>)],
) -> Result<()> {
    let mut sampled_ids = HashSet::new();
    for &(object_id, layer_id) in layers {
        let samples = main
            .object(object_id)
            .and_then(|object| object.iter_live_samples(layer_id))
            .expect("a referencing layer is one of its object's");
        sampled_ids.extend(samples.map(|(_, material_id)| material_id));
    }

    let palette = main
        .palette(palette_id)
        .expect("the quantized palette is one of the main's");

    let doomed_ids: Vec<_> = palette
        .iter_materials()
        .filter(|material_id| !sampled_ids.contains(material_id))
        .collect();

    // The values the doomed materials hold, in listing order.
    let doomed_value_ids = doomed_ids
        .iter()
        .flat_map(|&material_id| {
            palette
                .iter_properties()
                .map(move |(property_id, property)| {
                    let value_id = palette
                        .value_id(material_id, property_id)
                        .expect("a live material holds a value for every property");
                    (property.value_pool_id, value_id)
                })
        })
        .collect();

    main.release_materials(palette_id, &doomed_ids.into_iter().collect())?;

    release_undrawn_values(main, doomed_value_ids)
}

/// Releases each of `value_ids` no material of any palette draws, in order and
/// once each.
fn release_undrawn_values<T: VoxExt>(
    main: &mut VoxMain<T>,
    value_ids: Vec<(U32Id<BVoxValuePool>, U32Id<BVoxValuePoolValue>)>,
) -> Result<()> {
    let mut drawn_or_released = HashSet::new();

    for (_, palette) in main.iter_palettes() {
        for (property_id, property) in palette.iter_properties() {
            let drawn = drawn_value_ids(palette, property_id).into_iter();
            drawn_or_released.extend(drawn.map(|id| (property.value_pool_id, id)));
        }
    }

    for (value_pool_id, value_id) in value_ids {
        if drawn_or_released.insert((value_pool_id, value_id)) {
            main.release_value_pool_value(value_pool_id, value_id)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::palette::quantize_palette,
        utilities::{
            AlphaMode, ColorSpace, Dither, PartitionProperties, PropertyInterpretation,
            QuantizeOptions, ReductionMethod,
        },
    };
    use branded_id::{IdRange, IteratorExt, U32Id};
    use std::{iter, num::NonZeroUsize};
    use ty_math::{TyLinSrgbaF64, TySrgbaU8, TyVector3U32};
    use voxcore::{
        BVoxMaterial, BVoxObject, BVoxPalette, BVoxValuePoolValue, VoxClip, VoxInterpolation,
        VoxMain, VoxObject, VoxPalette, VoxPaletteTrack, VoxPaletteTrackValues, VoxValueColumn,
        VoxValuePool,
        color::{lin_srgba_f64_from_srgba_u8, srgba_u8_from_lin_srgba_f64},
        material::{BASE_COLOR, METALLIC, ROUGHNESS},
    };

    /// The branded value id `index`.
    fn value_id(index: u32) -> U32Id<BVoxValuePoolValue> {
        U32Id::from_u32(index)
    }

    /// Median-cut quantizing of `baseColor` in OKLab with no dither, capped at
    /// `max_materials`.
    fn options(max_materials: usize) -> QuantizeOptions {
        QuantizeOptions {
            max_materials: NonZeroUsize::new(max_materials).unwrap(),
            property: BASE_COLOR.to_owned(),
            interpret_property: PropertyInterpretation::Auto,
            alpha: None,
            partition: PartitionProperties::Named(Vec::new()),
            method: ReductionMethod::MedianCut,
            space: None,
            dither: Dither::None,
        }
    }

    /// The linear-light components of a `#RRGGBBAA` hex string.
    fn linear_rgba(hex: &str) -> [f64; 4] {
        let digits = hex.strip_prefix('#').expect("a leading #");
        let byte = |index: usize| {
            u8::from_str_radix(&digits[index * 2..index * 2 + 2], 16).expect("two hex digits")
        };
        lin_srgba_f64_from_srgba_u8(TySrgbaU8::new(byte(0), byte(1), byte(2), byte(3))).into()
    }

    /// A `#RRGGBBAA` uppercase hex string of a stored linear color.
    fn hex_of(color: [f64; 4]) -> String {
        let bytes = <[u8; 4]>::from(srgba_u8_from_lin_srgba_f64(TyLinSrgbaF64::from(color)));
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            bytes[0], bytes[1], bytes[2], bytes[3]
        )
    }

    /// The value a material holds for the property `name`.
    fn material_value<'a, T>(
        main: &'a VoxMain,
        palette_id: U32Id<BVoxPalette>,
        material_id: U32Id<BVoxMaterial>,
        name: &str,
        column: fn(&'a VoxValuePool) -> Option<VoxValueColumn<'a, T>>,
    ) -> &'a T {
        let property_id = main
            .palette(palette_id)
            .unwrap()
            .property_id_by_name(name)
            .unwrap();

        let (value_pool, value_id) = main
            .material_value(palette_id, material_id, property_id)
            .unwrap();

        column(value_pool).unwrap().get(value_id).unwrap()
    }

    /// The `#RRGGBBAA` hex of a material's `baseColor`, uppercase.
    fn material_hex(
        main: &VoxMain,
        palette_id: U32Id<BVoxPalette>,
        material_id: U32Id<BVoxMaterial>,
    ) -> String {
        hex_of(*material_value(
            main,
            palette_id,
            material_id,
            BASE_COLOR,
            VoxValuePool::vec_4_float_values,
        ))
    }

    /// The float each material of `palette_id` holds for `name`, in material
    /// order.
    fn material_floats(main: &VoxMain, palette_id: U32Id<BVoxPalette>, name: &str) -> Vec<f64> {
        main.palette(palette_id)
            .unwrap()
            .iter_materials()
            .map(|material_id| {
                *material_value(
                    main,
                    palette_id,
                    material_id,
                    name,
                    VoxValuePool::float_values,
                )
            })
            .collect()
    }

    /// One object over a palette of `properties`, each drawing from its own
    /// value pool, and one material per `rows` entry picking a value index per
    /// property. Voxel `i` samples material `i`, and `repeats[i]` adds extra
    /// voxels on material `i`.
    fn main_with_rows(
        properties: Vec<(&str, VoxValuePool)>,
        rows: &[Vec<u32>],
        repeats: &[usize],
    ) -> (VoxMain, U32Id<BVoxPalette>, U32Id<BVoxObject>) {
        let mut main = VoxMain::default();

        let (palette_id, object_id) = retain_rows(&mut main, properties, rows, repeats);

        (main, palette_id, object_id)
    }

    /// Retains the palette and object [`main_with_rows`] builds into `main`.
    fn retain_rows(
        main: &mut VoxMain,
        properties: Vec<(&str, VoxValuePool)>,
        rows: &[Vec<u32>],
        repeats: &[usize],
    ) -> (U32Id<BVoxPalette>, U32Id<BVoxObject>) {
        let mut palette = VoxPalette::default();
        for (name, value_pool) in properties {
            let value_pool_id = main.retain_value_pool(value_pool);
            palette
                .retain_property(name.to_owned(), value_pool_id)
                .unwrap();
        }
        let material_ids: Vec<_> = rows
            .iter()
            .map(|row| {
                palette
                    .retain_material(row.iter().map(|&index| value_id(index)).collect())
                    .unwrap()
            })
            .collect();

        let count: usize = rows.len() + repeats.iter().sum::<usize>();
        let mut object =
            VoxObject::new("o".to_owned(), TyVector3U32::new(count as u32, 1, 1)).unwrap();
        let palette_id = main.retain_palette(palette).unwrap();
        object.retain_layer(palette_id).unwrap();

        let placements = material_ids
            .iter()
            .enumerate()
            .flat_map(|(index, &material_id)| {
                iter::repeat_n(material_id, 1 + repeats.get(index).copied().unwrap_or(0))
            });

        for (voxel_id, material_id) in placements.enumerate_ids() {
            object.retain_voxel(voxel_id, &[material_id]).unwrap();
        }
        let object_id = main.retain_object(object).unwrap();
        (palette_id, object_id)
    }

    /// One object over a palette of `#RRGGBBAA` `colors`, each material with a
    /// distinct `tag` float so a merge's whole-material take is visible.
    fn main_with_colors(
        colors: &[&str],
        repeats: &[usize],
    ) -> (VoxMain, U32Id<BVoxPalette>, U32Id<BVoxObject>) {
        let mut main = VoxMain::default();

        let (palette_id, object_id) = retain_colors(&mut main, colors, repeats);

        (main, palette_id, object_id)
    }

    /// Retains the palette and object [`main_with_colors`] builds into `main`.
    fn retain_colors(
        main: &mut VoxMain,
        colors: &[&str],
        repeats: &[usize],
    ) -> (U32Id<BVoxPalette>, U32Id<BVoxObject>) {
        retain_rows(
            main,
            vec![
                (
                    BASE_COLOR,
                    VoxValuePool::vec_4_float(
                        colors.iter().map(|color| linear_rgba(color)).collect(),
                    )
                    .unwrap(),
                ),
                (
                    "tag",
                    VoxValuePool::float((0..colors.len()).map(|index| index as f64).collect())
                        .unwrap(),
                ),
            ],
            &(0..)
                .take(colors.len())
                .map(|index| vec![index, index])
                .collect::<Vec<_>>(),
            repeats,
        )
    }

    /// One object of size `bounds` over a `baseColor` palette of `colors` and
    /// one live voxel per `(position, color index)` entry.
    fn grid_main(
        bounds: TyVector3U32,
        colors: &[&str],
        voxels: &[(TyVector3U32, usize)],
    ) -> (VoxMain, U32Id<BVoxPalette>, U32Id<BVoxObject>) {
        let mut main = VoxMain::default();

        let base_value_pool_id = main.retain_value_pool(
            VoxValuePool::vec_4_float(colors.iter().map(|color| linear_rgba(color)).collect())
                .unwrap(),
        );

        let mut palette = VoxPalette::default();
        palette
            .retain_property(BASE_COLOR.to_owned(), base_value_pool_id)
            .unwrap();
        let material_ids: Vec<_> = IdRange::from_len(colors.len())
            .map(|value_id| palette.retain_material(vec![value_id]).unwrap())
            .collect();

        let mut object = VoxObject::new("o".to_owned(), bounds).unwrap();
        let palette_id = main.retain_palette(palette).unwrap();
        object.retain_layer(palette_id).unwrap();

        for &(position, color_index) in voxels {
            let voxel_id = object.voxel_id(position).unwrap();
            object
                .retain_voxel(voxel_id, &[material_ids[color_index]])
                .unwrap();
        }

        let object_id = main.retain_object(object).unwrap();
        (main, palette_id, object_id)
    }

    fn material_count(main: &VoxMain, palette_id: U32Id<BVoxPalette>) -> usize {
        main.palette(palette_id).unwrap().material_count()
    }

    /// The `baseColor` hexes still in the palette, sorted.
    fn colors(main: &VoxMain, palette_id: U32Id<BVoxPalette>) -> Vec<String> {
        let mut colors: Vec<_> = main
            .palette(palette_id)
            .unwrap()
            .iter_materials()
            .map(|material_id| material_hex(main, palette_id, material_id))
            .collect();
        colors.sort();
        colors
    }

    /// The material the voxel at `position` samples through the object's
    /// first layer.
    fn voxel_material(
        main: &VoxMain,
        object_id: U32Id<BVoxObject>,
        position: TyVector3U32,
    ) -> U32Id<BVoxMaterial> {
        let object = main.object(object_id).unwrap();
        let (layer_id, _) = object.iter_layers().next().unwrap();
        let voxel_id = object.voxel_id(position).unwrap();
        object.voxel_material(voxel_id, layer_id).unwrap()
    }

    /// The `baseColor` hex the voxel at `position` samples.
    fn voxel_color(
        main: &VoxMain,
        object_id: U32Id<BVoxObject>,
        palette_id: U32Id<BVoxPalette>,
        position: TyVector3U32,
    ) -> String {
        material_hex(main, palette_id, voxel_material(main, object_id, position))
    }

    /// The number of values in the value pool the property `name` draws from
    /// in the first palette that carries it.
    fn value_pool_len(main: &VoxMain, name: &str) -> usize {
        for (_, palette) in main.iter_palettes() {
            if let Some(property_id) = palette.property_id_by_name(name) {
                let value_pool_id = palette.property(property_id).unwrap().value_pool_id;
                return main.value_pool(value_pool_id).unwrap().len();
            }
        }
        panic!("no palette carries {name}");
    }

    /// The error message quantizing `palette_id` under `options` gives.
    fn error_of(
        main: &mut VoxMain,
        palette_id: U32Id<BVoxPalette>,
        options: &QuantizeOptions,
    ) -> String {
        quantize_palette(main, &[palette_id], options)
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn leaves_a_palette_within_the_cap_unchanged() {
        let (mut main, palette_id, _) = main_with_colors(&["#FF0000FF", "#00FF00FF"], &[]);
        quantize_palette(&mut main, &[palette_id], &options(5)).unwrap();
        assert_eq!(material_count(&main, palette_id), 2);
    }

    #[test]
    fn merges_near_colors_and_keeps_a_real_representative_material() {
        // Two near reds and a blue; cap 2 fuses the reds onto the more-sampled
        // second red, whose whole material (tag 1) survives.
        let (mut main, palette_id, object_id) =
            main_with_colors(&["#FE0000FF", "#FF0000FF", "#0000FFFF"], &[0, 3, 0]);
        quantize_palette(&mut main, &[palette_id], &options(2)).unwrap();
        assert_eq!(main.validate(), Ok(()));
        assert_eq!(colors(&main, palette_id), ["#0000FFFF", "#FF0000FF"]);

        let material_id = voxel_material(&main, object_id, TyVector3U32::new(0, 0, 0));
        assert_eq!(
            material_value(
                &main,
                palette_id,
                material_id,
                "tag",
                VoxValuePool::float_values
            ),
            &1.0
        );
    }

    #[test]
    fn every_method_and_color_space_reduces_to_the_cap() {
        // A method may merge the four distinct colors below the cap, but
        // median cut keeps exactly two clusters in every color space, so a
        // space that collapses them into one fails.
        let methods = [
            ReductionMethod::Kmeans,
            ReductionMethod::MedianCut,
            ReductionMethod::Octree,
        ]
        .map(|method| {
            let by_method = QuantizeOptions {
                method,
                ..options(2)
            };
            (by_method, 1..=2)
        });
        let spaces = [ColorSpace::Lab, ColorSpace::Oklab, ColorSpace::Srgb].map(|space| {
            let spaced = QuantizeOptions {
                space: Some(space),
                ..options(2)
            };
            (spaced, 2..=2)
        });
        for (options, expected) in methods.into_iter().chain(spaces) {
            let (mut main, palette_id, _) =
                main_with_colors(&["#FF0000FF", "#00FF00FF", "#0000FFFF", "#FFFF00FF"], &[]);
            quantize_palette(&mut main, &[palette_id], &options).unwrap();
            let after = material_count(&main, palette_id);
            assert!(expected.contains(&after), "{options:?} left {after}");
            assert_eq!(main.validate(), Ok(()), "{options:?}");
        }
    }

    #[test]
    fn dither_is_inert_under_the_cap_and_reduces_over_it() {
        let (mut main, palette_id, _) = main_with_colors(&["#FF0000FF", "#00FF00FF"], &[]);
        let dithered = QuantizeOptions {
            dither: Dither::FloydSteinberg,
            ..options(5)
        };
        quantize_palette(&mut main, &[palette_id], &dithered).unwrap();
        assert_eq!(material_count(&main, palette_id), 2);

        for dither in [Dither::FloydSteinberg, Dither::Ordered] {
            let (mut main, palette_id, _) =
                main_with_colors(&["#FF0000FF", "#00FF00FF", "#0000FFFF"], &[]);
            quantize_palette(
                &mut main,
                &[palette_id],
                &QuantizeOptions {
                    dither,
                    ..options(2)
                },
            )
            .unwrap();
            assert_eq!(material_count(&main, palette_id), 2, "dither {dither:?}");
            assert_eq!(main.validate(), Ok(()), "dither {dither:?}");
        }
    }

    #[test]
    fn ordered_dither_lands_a_known_pattern() {
        // srgb space, so coords are the #-bytes over 255: black (0,0,0), mid
        // #800000 (~0.502,0,0), red (1,0,0), all on x. The four mid voxels at
        // z=0 are under test; the black and seven red seeds at z=1,2 make black
        // and red the representatives (red outvotes mid 7 to 4).
        let black = "#000000FF";
        let mid = "#800000FF";
        let red = "#FF0000FF";
        let mut voxels = vec![
            (TyVector3U32::new(0, 0, 0), 1),
            (TyVector3U32::new(1, 0, 0), 1),
            (TyVector3U32::new(2, 0, 0), 1),
            (TyVector3U32::new(3, 0, 0), 1),
            (TyVector3U32::new(0, 0, 1), 0),
        ];
        for x in 1..4 {
            voxels.push((TyVector3U32::new(x, 0, 1), 2));
        }
        for x in 0..4 {
            voxels.push((TyVector3U32::new(x, 0, 2), 2));
        }
        let (mut main, palette_id, object_id) =
            grid_main(TyVector3U32::new(4, 1, 3), &[black, mid, red], &voxels);

        let ordered = QuantizeOptions {
            space: Some(ColorSpace::Srgb),
            dither: Dither::Ordered,
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &ordered).unwrap();
        assert_eq!(material_count(&main, palette_id), 2);
        assert_eq!(main.validate(), Ok(()));

        // Representatives differ only on x, so only the x offset decides:
        // bayer(x,0,0) is 0, 48, 6, 54 for x=0..3, below/above the midpoint
        // 31.5, so mid snaps black, red, black, red.
        let expected = [black, red, black, red];
        for (x, want) in expected.iter().enumerate() {
            let got = voxel_color(
                &main,
                object_id,
                palette_id,
                TyVector3U32::new(x as u32, 0, 0),
            );
            assert_eq!(&got, want, "x = {x}");
        }
    }

    #[test]
    fn ordered_dither_never_moves_a_voxel_off_its_representative() {
        // A 4x4x4 grid of red and blue with one near red beside red. Red and
        // blue stay the representatives, so every red or blue voxel keeps its
        // color whatever the Bayer offset at its position.
        let colors = ["#FF0000FF", "#FE0000FF", "#0000FFFF"];
        let mut voxels = Vec::new();
        for x in 0..4 {
            for y in 0..4 {
                for z in 0..4 {
                    let color_index = if (x + y + z) % 2 == 0 { 0 } else { 2 };
                    voxels.push((TyVector3U32::new(x, y, z), color_index));
                }
            }
        }
        voxels[1].1 = 1;
        let (mut main, palette_id, object_id) =
            grid_main(TyVector3U32::new(4, 4, 4), &colors, &voxels);

        let ordered = QuantizeOptions {
            dither: Dither::Ordered,
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &ordered).unwrap();

        for &(position, color_index) in &voxels {
            if color_index == 1 {
                continue;
            }
            assert_eq!(
                voxel_color(&main, object_id, palette_id, position),
                colors[color_index],
                "position {position:?}"
            );
        }
    }

    #[test]
    fn floyd_steinberg_dither_lands_a_known_pattern() {
        // The same x-axis colors on a (1,1,10) line: the mid voxels are the
        // highest ids (z=6..9) so error diffuses only among them; the black and
        // five red seeds (z=0..5) snap to their own representative with zero
        // residual. Red outvotes mid 5 to 4.
        let black = "#000000FF";
        let mid = "#800000FF";
        let red = "#FF0000FF";
        let mut voxels = vec![(TyVector3U32::new(0, 0, 0), 0)];
        for z in 1..6 {
            voxels.push((TyVector3U32::new(0, 0, z), 2));
        }
        for z in 6..10 {
            voxels.push((TyVector3U32::new(0, 0, z), 1));
        }
        let (mut main, palette_id, object_id) =
            grid_main(TyVector3U32::new(1, 1, 10), &[black, mid, red], &voxels);

        let diffused = QuantizeOptions {
            space: Some(ColorSpace::Srgb),
            dither: Dither::FloydSteinberg,
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &diffused).unwrap();
        assert_eq!(material_count(&main, palette_id), 2);
        assert_eq!(main.validate(), Ok(()));

        // On a line only +z carries, at 3/8. Tracing mid = 0.502 from zero
        // error:
        //   z=6: 0.502          -> red   (residual -0.498, carries -0.187)
        //   z=7: 0.502 - 0.187  -> black (residual  0.315, carries  0.118)
        //   z=8: 0.502 + 0.118  -> red   (residual -0.380, carries -0.142)
        //   z=9: 0.502 - 0.142  -> black
        let expected = [(6, red), (7, black), (8, red), (9, black)];
        for (z, want) in expected {
            let got = voxel_color(&main, object_id, palette_id, TyVector3U32::new(0, 0, z));
            assert_eq!(&got, want, "z = {z}");
        }
    }

    #[test]
    fn drops_the_merged_away_values() {
        let (mut main, palette_id, _) =
            main_with_colors(&["#FE0000FF", "#FF0000FF", "#0000FFFF"], &[0, 3, 0]);
        quantize_palette(&mut main, &[palette_id], &options(2)).unwrap();

        assert_eq!(value_pool_len(&main, BASE_COLOR), 2);
        assert_eq!(value_pool_len(&main, "tag"), 2);
        assert_eq!(main.validate(), Ok(()));
        assert_eq!(colors(&main, palette_id), ["#0000FFFF", "#FF0000FF"]);
    }

    #[test]
    fn keeps_values_other_palettes_hold_and_values_nothing_held() {
        // A second palette shares the tag value pool and holds tag 0, which
        // the merged-away first red also held. The pool's spare value 3 was
        // never held by anything.
        let (mut main, palette_id, _) =
            main_with_colors(&["#FE0000FF", "#FF0000FF", "#0000FFFF"], &[0, 3, 0]);
        let tag_value_pool_id = {
            let palette = main.palette(palette_id).unwrap();
            let tag_property_id = palette.property_id_by_name("tag").unwrap();
            palette.property(tag_property_id).unwrap().value_pool_id
        };
        let spare_value_pool_id =
            main.retain_value_pool(VoxValuePool::float(vec![0.0, 1.0, 2.0, 3.0]).unwrap());
        let mut other = VoxPalette::default();
        other
            .retain_property("tag".to_owned(), tag_value_pool_id)
            .unwrap();
        other.retain_material(vec![value_id(0)]).unwrap();
        main.retain_palette(other).unwrap();

        quantize_palette(&mut main, &[palette_id], &options(2)).unwrap();

        assert_eq!(main.value_pool(tag_value_pool_id).unwrap().len(), 3);
        assert_eq!(main.value_pool(spare_value_pool_id).unwrap().len(), 4);
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn drops_materials_no_voxel_samples() {
        let (mut main, palette_id, object_id) =
            main_with_colors(&["#FF0000FF", "#00FF00FF", "#0000FFFF"], &[]);
        let object = main.object(object_id).unwrap();
        let voxel_id = object.voxel_id(TyVector3U32::new(2, 0, 0)).unwrap();
        main.release_voxel(object_id, voxel_id).unwrap();

        quantize_palette(&mut main, &[palette_id], &options(5)).unwrap();
        assert_eq!(colors(&main, palette_id), ["#00FF00FF", "#FF0000FF"]);
        assert_eq!(value_pool_len(&main, BASE_COLOR), 2);
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn a_palette_a_clip_drives_is_an_error_that_changes_nothing() {
        let (mut main, palette_id, _) =
            main_with_colors(&["#FE0000FF", "#FF0000FF", "#0000FFFF"], &[]);
        let palette = main.palette(palette_id).unwrap();
        let (property_id, _) = palette.iter_properties().next().unwrap();
        let material_id = palette.iter_materials().nth(2).unwrap();
        let clip = VoxClip {
            name: "glow".to_owned(),
            palette_tracks: vec![VoxPaletteTrack {
                palette_id,
                material_id,
                property_id,
                interpolation: VoxInterpolation::Step,
                times: vec![0.0],
                values: VoxPaletteTrackValues::Vec4Float(vec![[1.0, 1.0, 1.0, 1.0]]),
            }],
            ..VoxClip::default()
        };
        main.retain_clip(clip).unwrap();

        let error = error_of(&mut main, palette_id, &options(2));
        assert!(error.contains("driven by clips"), "{error}");
        assert_eq!(material_count(&main, palette_id), 3);
    }

    #[test]
    fn dithering_reduces_around_a_second_layer() {
        let (mut main, palette_id, object_id) =
            main_with_colors(&["#FF0000FF", "#00FF00FF", "#0000FFFF"], &[]);
        let strength_value_pool_id =
            main.retain_value_pool(VoxValuePool::float(vec![1.5]).unwrap());

        let mut glow_palette = VoxPalette::default();
        glow_palette
            .retain_property("emissiveStrength".to_owned(), strength_value_pool_id)
            .unwrap();
        let glow_material_id = glow_palette.retain_material(vec![value_id(0)]).unwrap();
        let glow_palette_id = main.retain_palette(glow_palette).unwrap();
        main.retain_layer_filled(object_id, glow_palette_id, glow_material_id)
            .unwrap();

        let dithered = QuantizeOptions {
            dither: Dither::FloydSteinberg,
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &dithered).unwrap();

        assert_eq!(material_count(&main, palette_id), 2);
        assert_eq!(main.validate(), Ok(()));
        assert_eq!(main.object(object_id).unwrap().layer_count(), 2);
        assert_eq!(material_count(&main, glow_palette_id), 1);
    }

    #[test]
    fn alpha_partitions_by_default_and_merges_when_ignored() {
        // A half-clear red keeps apart from the opaque colors by default, so
        // the opaque red and blue merge instead.
        let (mut main, palette_id, _) =
            main_with_colors(&["#FF0000FF", "#FF000080", "#0000FFFF"], &[1, 0, 0]);
        quantize_palette(&mut main, &[palette_id], &options(2)).unwrap();
        assert_eq!(colors(&main, palette_id), ["#FF000080", "#FF0000FF"]);

        // Ignoring alpha, the reds merge and so do the blues.
        let (mut main, palette_id, _) = main_with_colors(
            &["#FF0000FF", "#FF000080", "#0000FFFF", "#0000FEFF"],
            &[1, 0, 0, 0],
        );
        let ignored = QuantizeOptions {
            alpha: Some(AlphaMode::Ignore),
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &ignored).unwrap();
        assert_eq!(colors(&main, palette_id), ["#0000FFFF", "#FF0000FF"]);
    }

    #[test]
    fn errors_when_alpha_partitions_outnumber_the_cap() {
        let (mut main, palette_id, _) =
            main_with_colors(&["#FF0000FF", "#FF000080", "#FF000040"], &[]);
        assert_eq!(
            error_of(&mut main, palette_id, &options(2)),
            "the partitions split palette 0's sampled materials into 3 groups, more than the \
             2 material(s) allowed"
        );
    }

    #[test]
    fn alpha_distance_clusters_on_four_axes() {
        // Two opaque reds and a nearly clear red: with alpha as a distance,
        // the clear red stands apart and the opaque reds merge.
        let (mut main, palette_id, _) =
            main_with_colors(&["#FF0000FF", "#FE0000FF", "#FF000010"], &[1, 0, 0]);
        let distance = QuantizeOptions {
            alpha: Some(AlphaMode::Distance),
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &distance).unwrap();
        assert_eq!(colors(&main, palette_id), ["#FF000010", "#FF0000FF"]);
    }

    #[test]
    fn partition_keeps_metals_and_dielectrics_apart() {
        // Two near reds, one metal and one not, plus a blue metal. Clustering
        // alone merges the reds; partitioning on metallic keeps them apart and
        // merges the two metals instead.
        let properties = || {
            vec![
                (
                    BASE_COLOR,
                    VoxValuePool::vec_4_float(vec![
                        linear_rgba("#FF0000FF"),
                        linear_rgba("#FE0000FF"),
                        linear_rgba("#0000FFFF"),
                    ])
                    .unwrap(),
                ),
                (METALLIC, VoxValuePool::float(vec![0.0, 1.0]).unwrap()),
            ]
        };
        let rows = [vec![0, 0], vec![1, 1], vec![2, 1]];

        let (mut main, palette_id, _) = main_with_rows(properties(), &rows, &[1, 0, 0]);
        quantize_palette(&mut main, &[palette_id], &options(2)).unwrap();
        assert_eq!(colors(&main, palette_id), ["#0000FFFF", "#FF0000FF"]);

        let (mut main, palette_id, _) = main_with_rows(properties(), &rows, &[0, 0, 1]);
        let partitioned = QuantizeOptions {
            partition: PartitionProperties::Named(vec![METALLIC.to_owned()]),
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &partitioned).unwrap();
        assert_eq!(colors(&main, palette_id), ["#0000FFFF", "#FF0000FF"]);
        assert_eq!(material_floats(&main, palette_id, METALLIC), [0.0, 1.0]);
    }

    #[test]
    fn partitioning_on_every_property_errors_past_the_cap() {
        // Each material's distinct tag makes it a partition of its own.
        let (mut main, palette_id, _) =
            main_with_colors(&["#FF0000FF", "#FE0000FF", "#0000FFFF"], &[]);
        let everything = QuantizeOptions {
            partition: PartitionProperties::All,
            ..options(2)
        };
        assert_eq!(
            error_of(&mut main, palette_id, &everything),
            "the partitions split palette 0's sampled materials into 3 groups, more than the \
             2 material(s) allowed"
        );
    }

    #[test]
    fn partitioned_kmeans_and_octree_give_each_partition_a_slot() {
        for method in [ReductionMethod::Kmeans, ReductionMethod::Octree] {
            let (mut main, palette_id, _) = main_with_rows(
                vec![
                    (
                        BASE_COLOR,
                        VoxValuePool::vec_4_float(vec![
                            linear_rgba("#FF0000FF"),
                            linear_rgba("#00FF00FF"),
                            linear_rgba("#0000FFFF"),
                        ])
                        .unwrap(),
                    ),
                    (METALLIC, VoxValuePool::float(vec![0.0, 1.0]).unwrap()),
                ],
                &[vec![0, 0], vec![1, 0], vec![2, 1]],
                &[],
            );
            let partitioned = QuantizeOptions {
                method,
                partition: PartitionProperties::Named(vec![METALLIC.to_owned()]),
                ..options(2)
            };
            quantize_palette(&mut main, &[palette_id], &partitioned).unwrap();
            let mut metallic = material_floats(&main, palette_id, METALLIC);
            metallic.dedup();
            assert_eq!(metallic.len(), 2, "method {method:?}");
        }
    }

    #[test]
    fn quantizes_a_numeric_property() {
        // Two smooth and two rough materials: cap 2 merges each pair onto its
        // more-sampled material, ties to the lower id.
        let (mut main, palette_id, _) = main_with_rows(
            vec![(
                ROUGHNESS,
                VoxValuePool::float(vec![0.1, 0.12, 0.9, 0.92]).unwrap(),
            )],
            &[vec![0], vec![1], vec![2], vec![3]],
            &[0, 2, 0, 0],
        );
        let roughness = QuantizeOptions {
            property: ROUGHNESS.to_owned(),
            ..options(2)
        };
        quantize_palette(&mut main, &[palette_id], &roughness).unwrap();
        assert_eq!(material_floats(&main, palette_id, ROUGHNESS), [0.12, 0.9]);
    }

    #[test]
    fn errors_when_options_do_not_fit_the_property() {
        let (mut main, palette_id, _) = main_with_rows(
            vec![
                (
                    BASE_COLOR,
                    VoxValuePool::vec_3_float(vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]).unwrap(),
                ),
                (ROUGHNESS, VoxValuePool::float(vec![0.1, 0.9]).unwrap()),
                ("flag", VoxValuePool::boolean(vec![false, true])),
                (
                    "tint",
                    VoxValuePool::vec_4_float(vec![[0.0; 4], [1.0; 4]]).unwrap(),
                ),
            ],
            &[vec![0, 0, 0, 0], vec![1, 1, 1, 1]],
            &[],
        );

        let cases = [
            (
                QuantizeOptions {
                    property: "missing".to_owned(),
                    ..options(1)
                },
                "palette 0 has no property `missing`",
            ),
            (
                QuantizeOptions {
                    alpha: Some(AlphaMode::Distance),
                    ..options(1)
                },
                "property `baseColor` reads as a 3-component color, which has no alpha to take \
                 part",
            ),
            (
                QuantizeOptions {
                    property: ROUGHNESS.to_owned(),
                    space: Some(ColorSpace::Lab),
                    ..options(1)
                },
                "property `roughness` reads as numeric, which a color space does not apply to",
            ),
            (
                QuantizeOptions {
                    property: ROUGHNESS.to_owned(),
                    interpret_property: PropertyInterpretation::LinearColor,
                    ..options(1)
                },
                "property `roughness` holds float values, but a color reading needs \
                 vec-3-float or vec-4-float",
            ),
            (
                QuantizeOptions {
                    property: "flag".to_owned(),
                    ..options(1)
                },
                "property `flag` holds bool values, which read as no points",
            ),
            (
                QuantizeOptions {
                    property: "tint".to_owned(),
                    method: ReductionMethod::Octree,
                    ..options(1)
                },
                "property `tint` reads as 4D points, but octree clusters 3D points",
            ),
            (
                QuantizeOptions {
                    partition: PartitionProperties::Named(vec![METALLIC.to_owned()]),
                    ..options(1)
                },
                "palette 0 has no property `metallic` to partition on",
            ),
            (
                QuantizeOptions {
                    partition: PartitionProperties::Named(vec![BASE_COLOR.to_owned()]),
                    ..options(1)
                },
                "property `baseColor` is the quantized property, so it cannot also partition",
            ),
        ];

        for (options, message) in cases {
            assert_eq!(error_of(&mut main, palette_id, &options), message);
        }
    }

    #[test]
    fn quantizes_each_palette_separately_and_leaves_the_rest() {
        let (mut main, first_id, _) =
            main_with_colors(&["#FF0000FF", "#FE0000FF", "#0000FFFF"], &[]);

        let (second_id, _) =
            retain_colors(&mut main, &["#00FF00FF", "#00FE00FF", "#FFFF00FF"], &[]);

        let (third_id, _) = retain_colors(&mut main, &["#FF00FFFF", "#FE00FFFF", "#00FFFFFF"], &[]);

        quantize_palette(&mut main, &[first_id, second_id], &options(2)).unwrap();

        assert_eq!(material_count(&main, first_id), 2);

        assert_eq!(material_count(&main, second_id), 2);

        assert_eq!(material_count(&main, third_id), 3);

        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn errors_on_an_unknown_palette() {
        let (mut main, palette_id, _) = main_with_colors(&["#FF0000FF"], &[]);

        let released_id = main.retain_palette(VoxPalette::default()).unwrap();

        main.release_palette(released_id).unwrap();

        assert_eq!(
            quantize_palette(&mut main, &[palette_id, released_id], &options(1))
                .unwrap_err()
                .to_string(),
            "palette 1 is not one of this state's"
        );
    }

    #[test]
    fn errors_on_an_unsampled_palette_changing_nothing() {
        let (mut main, palette_id, _) =
            main_with_colors(&["#FF0000FF", "#FE0000FF", "#0000FFFF"], &[]);

        let unreferenced_id = main.retain_palette(VoxPalette::default()).unwrap();

        assert_eq!(
            quantize_palette(&mut main, &[palette_id, unreferenced_id], &options(1))
                .unwrap_err()
                .to_string(),
            "no live voxel samples palette 1"
        );

        assert_eq!(material_count(&main, palette_id), 3);

        let (emptied_id, emptied_object_id) =
            retain_colors(&mut main, &["#00FF00FF", "#0000FFFF"], &[]);

        let voxel_ids: Vec<_> = main
            .object(emptied_object_id)
            .unwrap()
            .iter_live()
            .collect();

        for voxel_id in voxel_ids {
            main.release_voxel(emptied_object_id, voxel_id).unwrap();
        }

        assert_eq!(
            quantize_palette(&mut main, &[palette_id, emptied_id], &options(1))
                .unwrap_err()
                .to_string(),
            "no live voxel samples palette 2"
        );

        assert_eq!(material_count(&main, palette_id), 3);
    }
}
