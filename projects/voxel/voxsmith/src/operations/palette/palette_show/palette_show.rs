use crate::{
    Error, Result,
    operations::palette::{
        PaletteShowLabel, PaletteShowLayout, PaletteShowOptions, PaletteShowPresentation,
        PaletteShowReading, PaletteShowTableShape, PropertyRef, PropertySelector,
        palette_show::StoredColor,
    },
    utilities::{VectorComponent, drawn_value_ids, property_names, resolve_palette_selectors},
};
use branded_id::U32Id;
use serde_json::{Value, json};
use std::slice;
use treegrid::{
    BTreeGridNode, TreeGrid, TreeGridCellFormat, TreeGridJsonValue, TreeGridJsonValueCells,
    TreeGridLabel, TreeGridLabelKind, TreeGridOptions, TreeGridRenderBoxHierarchy,
    TreeGridRenderBoxTables, TreeGridRenderJson, TreeGridRenderMdTables, TreeGridRenderTextColumns,
    TreeGridRenderTextRows, TreeGridSwatch, TreeGridTableShapeKind, number_json,
};
use voxcore::{
    BVoxPalette, BVoxProperty, BVoxValuePoolValue, VoxExt, VoxMain, VoxPalette, VoxValue,
    VoxValueColumn, VoxValuePool, VoxValuePoolValues, material::MaterialPropertyKind,
};

/// Renders the value collections `selectors` name in `main`, each a
/// property's values down a palette, populated into a tree grid of palette,
/// property, and component nodes and rendered under `options`. Errors when a
/// selector names an absent palette or property, a component off its shape,
/// a color reading off a color shape, or an option the layout ignores.
pub fn palette_show<T: VoxExt>(
    main: &VoxMain<T>,
    selectors: &[PropertySelector],
    options: &PaletteShowOptions,
) -> Result<String> {
    let value_collections = resolve_value_collections(main, selectors)?;

    let grid = build_grid(value_collections);

    render(&grid, options)
}

/// One resolved value collection: a property's values down one palette.
struct ValueCollection {
    /// The resolved palette id, even when the selector used `*`.
    palette_id: U32Id<BVoxPalette>,

    /// The property key, without any component.
    key: String,

    /// The vector component read from the property, when one was given.
    component: Option<VectorComponent>,

    /// What renders for each value.
    presentation: PaletteShowPresentation,

    /// One sample per palette material in material order.
    samples: Vec<TreeGridJsonValue>,
}

/// A selector's reading with `auto` resolved to the key's default.
#[derive(Clone, Copy)]
enum Reading {
    Plain,

    Color(ColorReading),
}

/// A reading that spells a color-shaped value as a color.
#[derive(Clone, Copy)]
enum ColorReading {
    LinearFloat,

    SrgbFloat,

    SrgbHex,
}

/// Resolves the selectors against the document's palettes into value
/// collections in render order: selector order, then palette order, then
/// property order. A selected palette or a `*` property expands to one value
/// collection per match. A named palette the document lacks or an absent named
/// property is an error, while a `*` palette quietly skips a palette that
/// lacks a named property.
fn resolve_value_collections<T: VoxExt>(
    main: &VoxMain<T>,
    selectors: &[PropertySelector],
) -> Result<Vec<ValueCollection>> {
    let mut value_collections = Vec::new();

    for selector in selectors {
        let palette_ids = resolve_palette_selectors(main, slice::from_ref(&selector.palette))?;

        for palette_id in palette_ids {
            let palette = main
                .palette(palette_id)
                .expect("a resolved palette is one of the main's");

            value_collections.extend(expand_property(main, palette_id, palette, selector)?);
        }
    }

    Ok(value_collections)
}

/// Expands one selector's property against one palette into its value
/// collections. A palette from a `*` skips a named property it lacks instead
/// of erroring.
fn expand_property<T: VoxExt>(
    main: &VoxMain<T>,
    palette_id: U32Id<BVoxPalette>,
    palette: &VoxPalette,
    selector: &PropertySelector,
) -> Result<Vec<ValueCollection>> {
    match &selector.property {
        PropertyRef::All => palette
            .iter_properties()
            .map(|(property_id, _)| {
                build_value_collection(main, palette_id, palette, property_id, None, selector)
            })
            .collect(),

        PropertyRef::Key { key, component } => {
            let Some(property_id) = palette.property_id_by_name(key) else {
                if selector.palette.is_all() {
                    return Ok(Vec::new());
                }
                return Err(Error::invalid(format!(
                    "palette {palette_id} has no property `{key}`; available properties: {}",
                    property_names(palette).join(", ")
                )));
            };
            Ok(vec![build_value_collection(
                main,
                palette_id,
                palette,
                property_id,
                *component,
                selector,
            )?])
        }
    }
}

/// Builds one value collection from the palette's property `property_id`
/// under the selector's presentation and reading.
fn build_value_collection<T: VoxExt>(
    main: &VoxMain<T>,
    palette_id: U32Id<BVoxPalette>,
    palette: &VoxPalette,
    property_id: U32Id<BVoxProperty>,
    component: Option<VectorComponent>,
    selector: &PropertySelector,
) -> Result<ValueCollection> {
    let property = palette
        .property(property_id)
        .expect("a property id from this palette resolves");
    let key = property.name.as_str();
    let value_pool = main
        .value_pool(property.value_pool_id)
        .expect("a property references a value pool the main holds");

    // A component is shape addressing: legal on any vector value pool whose
    // width exceeds its index, whatever the reading.
    if let Some(component) = component {
        match vector_width(value_pool) {
            None => {
                return Err(Error::invalid(format!(
                    "property `{key}` is not a vector and has no `.{}` component",
                    component.letter()
                )));
            }

            Some(width) if component.index() >= width => {
                return Err(Error::invalid(format!(
                    "property `{key}` is {width} components wide and has no `.{}` component",
                    component.letter()
                )));
            }

            Some(_) => {}
        }
    }

    let reading = resolve_reading(key, value_pool, selector.reading)?;

    let value_ids = drawn_value_ids(palette, property_id);

    let samples = samples(key, value_pool, &value_ids, reading, component)?;

    Ok(ValueCollection {
        palette_id,
        key: key.to_string(),
        component,
        presentation: selector.presentation,
        samples,
    })
}

/// The width of the value pool's vector values, or `None` for a non-vector
/// kind.
fn vector_width(value_pool: &VoxValuePool) -> Option<usize> {
    match value_pool.values() {
        VoxValuePoolValues::Bool(_)
        | VoxValuePoolValues::Float(_)
        | VoxValuePoolValues::Int(_)
        | VoxValuePoolValues::Json(_)
        | VoxValuePoolValues::String(_) => None,

        VoxValuePoolValues::Vec2Float(_) | VoxValuePoolValues::Vec2Int(_) => Some(2),

        VoxValuePoolValues::Vec3Float(_) | VoxValuePoolValues::Vec3Int(_) => Some(3),

        VoxValuePoolValues::Vec4Float(_) | VoxValuePoolValues::Vec4Int(_) => Some(4),
    }
}

/// Whether the value pool holds a color-shaped value, three or four float
/// components.
fn color_shape(value_pool: &VoxValuePool) -> bool {
    matches!(
        value_pool.values(),
        VoxValuePoolValues::Vec3Float(_) | VoxValuePoolValues::Vec4Float(_)
    )
}

/// Resolves a selector's reading for the property `key`. The three color
/// readings are the color assertion and require a color-shaped value pool.
/// `auto` interprets a known glTF property by its vocabulary kind: a color
/// name reads `srgb-hex` and errors off a color shape, and the reading's
/// range rule holds an out-of-range color to an explicit `linear-float` or
/// `plain`. Everything else assumes `plain`.
fn resolve_reading(
    key: &str,
    value_pool: &VoxValuePool,
    reading: PaletteShowReading,
) -> Result<Reading> {
    match reading {
        PaletteShowReading::Auto => match MaterialPropertyKind::of(key) {
            Some(MaterialPropertyKind::ColorRgb | MaterialPropertyKind::ColorRgba) => {
                if !color_shape(value_pool) {
                    return Err(Error::invalid(format!(
                        "property `{key}` names a glTF color and must bind a vec-3-float or \
                         vec-4-float value pool"
                    )));
                }
                Ok(Reading::Color(ColorReading::SrgbHex))
            }

            Some(MaterialPropertyKind::Scalar) | None => Ok(Reading::Plain),
        },

        PaletteShowReading::LinearFloat => {
            color_reading(key, value_pool, "linear-float", ColorReading::LinearFloat)
        }

        PaletteShowReading::Plain => Ok(Reading::Plain),

        PaletteShowReading::SrgbFloat => {
            color_reading(key, value_pool, "srgb-float", ColorReading::SrgbFloat)
        }

        PaletteShowReading::SrgbHex => {
            color_reading(key, value_pool, "srgb-hex", ColorReading::SrgbHex)
        }
    }
}

/// Admits a color reading on a color-shaped value pool and errors on every
/// other kind.
fn color_reading(
    key: &str,
    value_pool: &VoxValuePool,
    name: &str,
    reading: ColorReading,
) -> Result<Reading> {
    if color_shape(value_pool) {
        Ok(Reading::Color(reading))
    } else {
        Err(Error::invalid(format!(
            "property `{key}` does not bind a vec-3-float or vec-4-float value pool, which \
             the `{name}` reading requires"
        )))
    }
}

/// The samples for the values `value_ids` draw, under the resolved `reading`
/// and an optional vector `component`. The kind and the reading match once
/// for all values.
fn samples(
    key: &str,
    value_pool: &VoxValuePool,
    value_ids: &[U32Id<BVoxValuePoolValue>],
    reading: Reading,
    component: Option<VectorComponent>,
) -> Result<Vec<TreeGridJsonValue>> {
    let Reading::Color(reading) = reading else {
        return Ok(match component {
            Some(component) => plain_component_samples(value_pool, value_ids, component.index()),
            None => plain_samples(value_pool, value_ids),
        });
    };

    match value_pool.values() {
        VoxValuePoolValues::Vec3Float(colors) => {
            color_samples(key, colors, value_ids, reading, component)
        }

        VoxValuePoolValues::Vec4Float(colors) => {
            color_samples(key, colors, value_ids, reading, component)
        }

        _ => unreachable!("a color reading resolves only on a color shape"),
    }
}

/// The color-reading samples for the colors `value_ids` draw. A component's
/// grayscale swatch shows the sRGB byte the whole-color spelling carries for
/// that channel. An sRGB reading errors on a component outside `[0, 1]`.
fn color_samples<C: StoredColor>(
    key: &str,
    colors: VoxValueColumn<'_, C>,
    value_ids: &[U32Id<BVoxValuePoolValue>],
    reading: ColorReading,
    component: Option<VectorComponent>,
) -> Result<Vec<TreeGridJsonValue>> {
    let colors: Vec<&C> = drawn(colors, value_ids).collect();

    if !matches!(reading, ColorReading::LinearFloat) {
        for color in &colors {
            let components = color.components();
            match component {
                Some(component) => require_unit(key, &[components[component.index()]])?,
                None => require_unit(key, components)?,
            }
        }
    }

    let Some(component) = component else {
        let spell: fn(&C) -> TreeGridJsonValue = match reading {
            ColorReading::LinearFloat => C::linear_float,
            ColorReading::SrgbFloat => C::srgb_float,
            ColorReading::SrgbHex => C::srgb_hex,
        };

        return Ok(colors.into_iter().map(spell).collect());
    };

    let index = component.index();

    let spell: fn(&C, usize) -> TreeGridJsonValue = match reading {
        ColorReading::LinearFloat => stored_component,
        // Alpha, index 3 under either alias, never transfer-encodes.
        ColorReading::SrgbFloat if index == 3 => stored_component,
        ColorReading::SrgbFloat => srgb_float_component,
        ColorReading::SrgbHex => srgb_hex_component,
    };

    Ok(colors
        .into_iter()
        .map(|color| {
            let byte = color.display_bytes()[index];
            spell(color, index).with_swatch(TreeGridSwatch::Gray(byte))
        })
        .collect())
}

/// Color component `index` as its stored number.
fn stored_component<C: StoredColor>(color: &C, index: usize) -> TreeGridJsonValue {
    TreeGridJsonValue::float(color.components()[index])
}

/// Rgb component `index` under `srgb-float`: transfer-encoded.
fn srgb_float_component<C: StoredColor>(color: &C, index: usize) -> TreeGridJsonValue {
    TreeGridJsonValue::float(color.srgb_float_rgb_component(index))
}

/// Color component `index` under `srgb-hex`: its sRGB byte.
fn srgb_hex_component<C: StoredColor>(color: &C, index: usize) -> TreeGridJsonValue {
    TreeGridJsonValue::new(format!("{:02X}", color.display_bytes()[index]))
}

/// The `plain` samples for whole values: each stored value as it is, with a
/// `float` or `int` number on the grayscale ramp.
fn plain_samples(
    value_pool: &VoxValuePool,
    value_ids: &[U32Id<BVoxValuePoolValue>],
) -> Vec<TreeGridJsonValue> {
    match value_pool.values() {
        VoxValuePoolValues::Bool(flags) => {
            spelled(flags, value_ids, |&flag| TreeGridJsonValue::bool(flag))
        }

        VoxValuePoolValues::Float(numbers) => spelled(numbers, value_ids, |&number| {
            TreeGridJsonValue::unorm(number)
        }),

        VoxValuePoolValues::Int(numbers) => spelled(numbers, value_ids, |&number| {
            TreeGridJsonValue::unorm(number as f64)
        }),

        VoxValuePoolValues::Json(values) => spelled(values, value_ids, |value| {
            TreeGridJsonValue::json(vox_value_to_json(value))
        }),

        VoxValuePoolValues::String(texts) => spelled(texts, value_ids, |text| {
            TreeGridJsonValue::new(text.clone())
        }),

        VoxValuePoolValues::Vec2Float(vectors) => {
            spelled(vectors, value_ids, |vector| float_array_json(vector))
        }

        VoxValuePoolValues::Vec2Int(vectors) => {
            spelled(vectors, value_ids, |vector| int_array_json(vector))
        }

        VoxValuePoolValues::Vec3Float(vectors) => {
            spelled(vectors, value_ids, |vector| float_array_json(vector))
        }

        VoxValuePoolValues::Vec3Int(vectors) => {
            spelled(vectors, value_ids, |vector| int_array_json(vector))
        }

        VoxValuePoolValues::Vec4Float(vectors) => {
            spelled(vectors, value_ids, |vector| float_array_json(vector))
        }

        VoxValuePoolValues::Vec4Int(vectors) => {
            spelled(vectors, value_ids, |vector| int_array_json(vector))
        }
    }
}

/// The `plain` samples for vector component `index`: each stored number on
/// the grayscale ramp.
fn plain_component_samples(
    value_pool: &VoxValuePool,
    value_ids: &[U32Id<BVoxValuePoolValue>],
    index: usize,
) -> Vec<TreeGridJsonValue> {
    match value_pool.values() {
        VoxValuePoolValues::Vec2Float(vectors) => float_components(vectors, value_ids, index),

        VoxValuePoolValues::Vec2Int(vectors) => int_components(vectors, value_ids, index),

        VoxValuePoolValues::Vec3Float(vectors) => float_components(vectors, value_ids, index),

        VoxValuePoolValues::Vec3Int(vectors) => int_components(vectors, value_ids, index),

        VoxValuePoolValues::Vec4Float(vectors) => float_components(vectors, value_ids, index),

        VoxValuePoolValues::Vec4Int(vectors) => int_components(vectors, value_ids, index),

        VoxValuePoolValues::Bool(_)
        | VoxValuePoolValues::Float(_)
        | VoxValuePoolValues::Int(_)
        | VoxValuePoolValues::Json(_)
        | VoxValuePoolValues::String(_) => {
            unreachable!("a component was validated against a vector shape")
        }
    }
}

/// Ramp samples of component `index` of each float vector `value_ids` draws.
fn float_components<const N: usize>(
    vectors: VoxValueColumn<'_, [f64; N]>,
    value_ids: &[U32Id<BVoxValuePoolValue>],
    index: usize,
) -> Vec<TreeGridJsonValue> {
    spelled(vectors, value_ids, |vector| {
        TreeGridJsonValue::unorm(vector[index])
    })
}

/// Ramp samples of component `index` of each int vector `value_ids` draws.
fn int_components<const N: usize>(
    vectors: VoxValueColumn<'_, [i64; N]>,
    value_ids: &[U32Id<BVoxValuePoolValue>],
    index: usize,
) -> Vec<TreeGridJsonValue> {
    spelled(vectors, value_ids, |vector| {
        TreeGridJsonValue::unorm(vector[index] as f64)
    })
}

fn spelled<T>(
    values: VoxValueColumn<'_, T>,
    value_ids: &[U32Id<BVoxValuePoolValue>],
    spell: impl Fn(&T) -> TreeGridJsonValue,
) -> Vec<TreeGridJsonValue> {
    drawn(values, value_ids).map(spell).collect()
}

/// The value each of `value_ids` draws from `values`, in material order.
fn drawn<'a, T>(
    values: VoxValueColumn<'a, T>,
    value_ids: &[U32Id<BVoxValuePoolValue>],
) -> impl Iterator<Item = &'a T> {
    value_ids.iter().map(move |&value_id| {
        values
            .get(value_id)
            .expect("a material draws a retained value")
    })
}

/// Requires every component an sRGB reading would spell to lie in `[0, 1]`:
/// the transfer is defined there, and a byte cannot spell values outside it.
fn require_unit(key: &str, components: &[f64]) -> Result<()> {
    if components
        .iter()
        .all(|component| (0.0..=1.0).contains(component))
    {
        Ok(())
    } else {
        Err(Error::invalid(format!(
            "property `{key}` holds a component outside [0, 1], which an sRGB reading \
             cannot spell; read it as `linear-float` or `plain`"
        )))
    }
}

/// A float vector as a JSON array, each component spelled as a number.
fn float_array_json(vector: &[f64]) -> TreeGridJsonValue {
    TreeGridJsonValue::json(Value::Array(
        vector
            .iter()
            .map(|&component| number_json(component))
            .collect(),
    ))
}

/// An int vector as a JSON array.
fn int_array_json(vector: &[i64]) -> TreeGridJsonValue {
    TreeGridJsonValue::json(Value::Array(
        vector.iter().map(|&component| json!(component)).collect(),
    ))
}

/// A [`VoxValue`] from a `json` value pool as a [`serde_json::Value`].
fn vox_value_to_json(value: &VoxValue) -> Value {
    match value {
        VoxValue::Bool(boolean) => Value::Bool(*boolean),

        VoxValue::Number(number) => number_json(*number),

        VoxValue::Text(text) => Value::String(text.clone()),

        VoxValue::Null => Value::Null,

        VoxValue::Array(items) => Value::Array(items.iter().map(vox_value_to_json).collect()),

        VoxValue::Object(map) => Value::Object(
            map.entries()
                .iter()
                .map(|entry| (entry.key.clone(), vox_value_to_json(&entry.value)))
                .collect(),
        ),
    }
}

/// Populates a tree grid from the value collections in order: palette root,
/// property child, component leaf, with each value collection's samples on
/// its deepest node. A value collection reuses the immediately preceding
/// value collection's palette and property nodes when they match, so a
/// contiguous run shares its ancestors and pre-order keeps the selector
/// order in every layout.
fn build_grid(value_collections: Vec<ValueCollection>) -> TreeGrid<TreeGridJsonValueCells> {
    let mut grid = TreeGrid::with_cells(TreeGridJsonValueCells);
    let mut palette_node: Option<(U32Id<BVoxPalette>, U32Id<BTreeGridNode>)> = None;
    let mut property_node: Option<(String, U32Id<BTreeGridNode>)> = None;
    for value_collection in value_collections {
        let palette_node_id = match palette_node {
            Some((palette_id, node_id)) if palette_id == value_collection.palette_id => node_id,

            _ => {
                let node_id =
                    grid.retain_root(TreeGridLabel::bare(value_collection.palette_id.to_string()));
                palette_node = Some((value_collection.palette_id, node_id));
                property_node = None;
                node_id
            }
        };
        let data_node_id = match value_collection.component {
            Some(component) => {
                let property_node_id = match &property_node {
                    Some((key, node_id)) if *key == value_collection.key => *node_id,

                    _ => grid.retain_child(
                        palette_node_id,
                        TreeGridLabel::quoted(value_collection.key.as_str()),
                    ),
                };
                property_node = Some((value_collection.key, property_node_id));
                let letter = component.letter().to_string();
                grid.retain_child(property_node_id, TreeGridLabel::bare(letter))
            }

            None => {
                // A data node is always fresh, so a property selected twice
                // keeps one value collection per selector.
                let node_id = grid.retain_child(
                    palette_node_id,
                    TreeGridLabel::quoted(value_collection.key.as_str()),
                );
                property_node = Some((value_collection.key, node_id));
                node_id
            }
        };
        let node = grid.node_mut(data_node_id);
        node.format = cell_format(value_collection.presentation);
        node.values = value_collection.samples;
    }
    grid
}

/// The node cell format a `--property` presentation maps to. `auto` leaves
/// the format unset so the grid's cell policy decides per value.
fn cell_format(presentation: PaletteShowPresentation) -> Option<TreeGridCellFormat> {
    match presentation {
        PaletteShowPresentation::Auto => None,
        PaletteShowPresentation::Swatch => Some(TreeGridCellFormat::Visual),
        PaletteShowPresentation::SwatchValue => Some(TreeGridCellFormat::VisualText),
        PaletteShowPresentation::Value => Some(TreeGridCellFormat::Text),
    }
}

/// Renders the grid under `options`, mapping them into treegrid's loose
/// options. Each render errors on an option it ignores, and only the `Rows`
/// render consumes a width.
fn render(grid: &TreeGrid<TreeGridJsonValueCells>, options: &PaletteShowOptions) -> Result<String> {
    let PaletteShowOptions {
        layout,
        label,
        header_level,
        table_shape,
        width,
    } = *options;
    let options = TreeGridOptions {
        label: label.map(|label| match label {
            PaletteShowLabel::None => TreeGridLabelKind::None,
            PaletteShowLabel::Concat => TreeGridLabelKind::Concat,
            PaletteShowLabel::Header => TreeGridLabelKind::Header,
        }),
        width,
        header_level,
        table_shape: table_shape.map(|shape| match shape {
            PaletteShowTableShape::Nested => TreeGridTableShapeKind::Nested,
            PaletteShowTableShape::Flat => TreeGridTableShapeKind::Flat,
            PaletteShowTableShape::Records => TreeGridTableShapeKind::Records,
        }),
        ..TreeGridOptions::default()
    };
    Ok(match layout {
        PaletteShowLayout::BoxHierarchy => {
            grid.render_box_hierarchy(&options.resolve_box_hierarchy()?)
        }

        PaletteShowLayout::BoxTables => grid.render_box_tables(options.resolve_box_tables()?),

        PaletteShowLayout::JsonCompact => {
            options.resolve_json()?;
            grid.render_json_compact()
        }

        PaletteShowLayout::JsonPretty => {
            options.resolve_json()?;
            grid.render_json_pretty()
        }

        PaletteShowLayout::MdTables => grid.render_md_tables(&options.resolve_md_tables()?),

        PaletteShowLayout::TextColumns => {
            grid.render_text_columns(&options.resolve_text_columns()?)
        }

        PaletteShowLayout::TextRows => grid.render_text_rows(&options.resolve_text_rows()?),
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::palette::{
            PaletteShowLabel, PaletteShowLayout, PaletteShowOptions, PaletteShowPresentation,
            PaletteShowReading, PaletteShowTableShape, PropertyRef, PropertySelector, palette_show,
            palette_show::palette_show::resolve_value_collections,
        },
        utilities::{IdSelector, VectorComponent},
    };
    use branded_id::U32Id;
    use std::num::NonZeroU8;
    use ty_math::TySrgbaU8;
    use voxcore::{
        BVoxPalette, BVoxValuePool, BVoxValuePoolValue, VoxMain, VoxPalette, VoxValue, VoxValuePool,
    };

    /// The branded value id `index`.
    fn value_id(index: u32) -> U32Id<BVoxValuePoolValue> {
        U32Id::from_u32(index)
    }

    /// A `vec-4-float` value pool of the given 8-bit sRGB colors, each decoded
    /// to linear light, the way the importers store colors.
    fn lin_srgba_f64_value_pool_id(main: &mut VoxMain, colors: &[[u8; 4]]) -> U32Id<BVoxValuePool> {
        let values = colors
            .iter()
            .map(|&[red, green, blue, alpha]| {
                let linear = TySrgbaU8::new(red, green, blue, alpha)
                    .into_format::<f64, f64>()
                    .into_linear();
                [linear.red, linear.green, linear.blue, linear.alpha]
            })
            .collect();
        main.retain_value_pool(VoxValuePool::vec_4_float(values).unwrap())
    }

    /// A document with two palettes: palette 0 has `baseColor` and
    /// `metallic` with two materials, palette 1 has `baseColor` with
    /// one material.
    fn sample_main() -> VoxMain {
        let mut main: VoxMain = VoxMain::default();

        let colors_zero_value_pool_id =
            lin_srgba_f64_value_pool_id(&mut main, &[[255, 0, 0, 255], [0, 255, 0, 128]]);
        let metallic_value_pool_id =
            main.retain_value_pool(VoxValuePool::float(vec![1.0, 0.2]).unwrap());
        let colors_one_value_pool_id = lin_srgba_f64_value_pool_id(&mut main, &[[0, 0, 255, 255]]);

        let mut first = VoxPalette::default();
        first
            .retain_property("baseColor".to_owned(), colors_zero_value_pool_id)
            .unwrap();
        first
            .retain_property("metallic".to_owned(), metallic_value_pool_id)
            .unwrap();
        first
            .retain_material(vec![value_id(0), value_id(0)])
            .unwrap();
        first
            .retain_material(vec![value_id(1), value_id(1)])
            .unwrap();
        main.retain_palette(first).unwrap();

        let mut second = VoxPalette::default();
        second
            .retain_property("baseColor".to_owned(), colors_one_value_pool_id)
            .unwrap();
        second.retain_material(vec![value_id(0)]).unwrap();
        main.retain_palette(second).unwrap();

        main
    }

    /// One palette binding `key` to `value_pool`, with one material per entry
    /// of `value_indices` drawing that value.
    fn single_property_main(key: &str, value_pool: VoxValuePool, value_indices: &[u32]) -> VoxMain {
        let mut main: VoxMain = VoxMain::default();
        let value_pool_id = main.retain_value_pool(value_pool);
        let mut palette = VoxPalette::default();
        palette
            .retain_property(key.to_owned(), value_pool_id)
            .unwrap();
        for &index in value_indices {
            palette.retain_material(vec![value_id(index)]).unwrap();
        }
        main.retain_palette(palette).unwrap();
        main
    }

    /// The selectors the CLI spells `<palette> <property> <presentation>
    /// <reading>`, in the fixtures' shorthand.
    fn selectors(fields: &[(&str, &str, &str, &str)]) -> Vec<PropertySelector> {
        fields
            .iter()
            .map(
                |&(palette, property, presentation, reading)| PropertySelector {
                    palette: match palette.split_once('-') {
                        _ if palette == "*" => IdSelector::all(),

                        Some((start, end)) => {
                            IdSelector::range(start.parse().unwrap()..=end.parse().unwrap())
                                .unwrap()
                        }

                        None => IdSelector::id(palette.parse().unwrap()),
                    },
                    property: match property {
                        "*" => PropertyRef::All,

                        key => {
                            let (key, component) = match key.rsplit_once('.') {
                                Some((key, letter)) if letter.len() == 1 => {
                                    (key, Some(vector_component(letter)))
                                }

                                _ => (key, None),
                            };
                            PropertyRef::Key {
                                key: key.to_owned(),
                                component,
                            }
                        }
                    },
                    presentation: match presentation {
                        "auto" => PaletteShowPresentation::Auto,
                        "swatch" => PaletteShowPresentation::Swatch,
                        "swatch-value" => PaletteShowPresentation::SwatchValue,
                        "value" => PaletteShowPresentation::Value,
                        other => panic!("unknown presentation {other}"),
                    },
                    reading: match reading {
                        "auto" => PaletteShowReading::Auto,
                        "linear-float" => PaletteShowReading::LinearFloat,
                        "plain" => PaletteShowReading::Plain,
                        "srgb-float" => PaletteShowReading::SrgbFloat,
                        "srgb-hex" => PaletteShowReading::SrgbHex,
                        other => panic!("unknown reading {other}"),
                    },
                },
            )
            .collect()
    }

    fn vector_component(letter: &str) -> VectorComponent {
        match letter {
            "r" => VectorComponent::R,
            "g" => VectorComponent::G,
            "b" => VectorComponent::B,
            "a" => VectorComponent::A,
            "x" => VectorComponent::X,
            "y" => VectorComponent::Y,
            "z" => VectorComponent::Z,
            "w" => VectorComponent::W,
            other => panic!("unknown component {other}"),
        }
    }

    /// Renders the selectors under `options`.
    fn show_with(
        main: &VoxMain,
        fields: &[(&str, &str, &str, &str)],
        options: PaletteShowOptions,
    ) -> String {
        palette_show(main, &selectors(fields), &options).unwrap()
    }

    /// Renders the selectors under `layout` with default label options and no
    /// wrapping.
    fn show(
        main: &VoxMain,
        fields: &[(&str, &str, &str, &str)],
        layout: PaletteShowLayout,
    ) -> String {
        show_with(
            main,
            fields,
            PaletteShowOptions {
                layout,
                ..PaletteShowOptions::default()
            },
        )
    }

    /// Renders the selectors under the default `text-rows` options.
    fn rows(main: &VoxMain, fields: &[(&str, &str, &str, &str)]) -> String {
        show_with(main, fields, PaletteShowOptions::default())
    }

    /// Whether resolving the one selector `fields` spells errors.
    fn fails(main: &VoxMain, fields: (&str, &str, &str, &str)) -> bool {
        resolve_value_collections(main, &selectors(&[fields])).is_err()
    }

    #[test]
    fn value_presentation_prints_canonical_hex_with_a_label() {
        let main = sample_main();
        let output = rows(&main, &[("0", "baseColor", "value", "auto")]);
        assert_eq!(output, "0.\"baseColor\" #FF0000FF #00FF0080\n");
    }

    #[test]
    fn a_color_component_under_auto_spells_its_hex_pair() {
        let main = sample_main();
        let output = rows(&main, &[("0", "baseColor.a", "value", "auto")]);
        // A vocabulary color name reads srgb-hex, so the alpha bytes FF and
        // 80 spell their hex pairs.
        assert_eq!(output, "0.\"baseColor\".a FF 80\n");
    }

    #[test]
    fn swatch_presentation_abuts_swatches_into_a_strip() {
        let main = sample_main();
        let output = rows(&main, &[("0", "baseColor", "swatch", "auto")]);
        assert_eq!(
            output,
            "0.\"baseColor\" \x1b[48;2;255;0;0m  \x1b[0m\x1b[48;2;0;255;0m  \x1b[0m\n"
        );
    }

    #[test]
    fn rows_wrap_cells_to_the_width() {
        let main = sample_main();
        // Width 30 leaves 16 columns after the `0."baseColor" ` prefix:
        // one 9-wide hex fits per line, so the second wraps under the first.
        let output = show_with(
            &main,
            &[("0", "baseColor", "value", "auto")],
            PaletteShowOptions {
                width: Some(30),
                ..PaletteShowOptions::default()
            },
        );
        assert_eq!(
            output,
            "0.\"baseColor\" #FF0000FF\n              #00FF0080\n"
        );
    }

    #[test]
    fn rows_with_label_none_drop_the_label_column() {
        let main = sample_main();
        let output = show_with(
            &main,
            &[("0", "baseColor", "value", "auto")],
            PaletteShowOptions {
                label: Some(PaletteShowLabel::None),
                ..PaletteShowOptions::default()
            },
        );
        assert_eq!(output, "#FF0000FF #00FF0080\n");
    }

    #[test]
    fn default_selector_shows_every_palette_and_property() {
        let main = sample_main();
        let output = palette_show(
            &main,
            &[PropertySelector::default()],
            &PaletteShowOptions::default(),
        )
        .unwrap();
        assert_eq!(
            output,
            "0.\"baseColor\" \x1b[48;2;255;0;0m  \x1b[0m #FF0000FF \x1b[48;2;0;255;0m  \x1b[0m #00FF0080\n\
             \n\
             0.\"metallic\"  1 0.2\n\
             \n\
             1.\"baseColor\" \x1b[48;2;0;0;255m  \x1b[0m #0000FFFF\n"
        );
    }

    #[test]
    fn value_collections_render_in_selector_order() {
        let main = sample_main();
        // A palette revisited later starts a fresh root rather than merging
        // backward, so pre-order keeps the selector order.
        let output = rows(
            &main,
            &[
                ("1", "baseColor", "value", "auto"),
                ("0", "baseColor", "value", "auto"),
            ],
        );
        assert_eq!(
            output,
            "1.\"baseColor\" #0000FFFF\n\
             \n\
             0.\"baseColor\" #FF0000FF #00FF0080\n"
        );
    }

    #[test]
    fn a_repeated_property_keeps_one_row_per_selector() {
        let main = sample_main();
        let output = rows(
            &main,
            &[
                ("0", "baseColor", "value", "auto"),
                ("0", "baseColor", "swatch", "auto"),
            ],
        );
        assert_eq!(
            output,
            "0.\"baseColor\" #FF0000FF #00FF0080\n\
             \n\
             0.\"baseColor\" \x1b[48;2;255;0;0m  \x1b[0m\x1b[48;2;0;255;0m  \x1b[0m\n"
        );
    }

    #[test]
    fn columns_stack_value_collections_under_labels() {
        let main = sample_main();
        let output = show(
            &main,
            &[
                ("0", "baseColor.a", "value", "auto"),
                ("1", "baseColor.a", "value", "auto"),
            ],
            PaletteShowLayout::TextColumns,
        );
        assert_eq!(
            output,
            "0.\"baseColor\".a 1.\"baseColor\".a\nFF              FF\n80\n"
        );
    }

    #[test]
    fn hierarchy_layout_renders_the_palette_tree() {
        let main = sample_main();
        let output = show(
            &main,
            &[("0", "*", "value", "auto")],
            PaletteShowLayout::BoxHierarchy,
        );
        assert_eq!(
            output,
            "└ 0\n  ├ \"baseColor\": #FF0000FF #00FF0080\n  └ \"metallic\": 1 0.2\n"
        );
    }

    #[test]
    fn header_labels_group_rows_under_palette_headings() {
        let main = sample_main();
        let output = show_with(
            &main,
            &[("*", "baseColor", "value", "auto")],
            PaletteShowOptions {
                label: Some(PaletteShowLabel::Header),
                ..PaletteShowOptions::default()
            },
        );
        assert_eq!(
            output,
            "# 0\n\n\"baseColor\" #FF0000FF #00FF0080\n\n# 1\n\n\"baseColor\" #0000FFFF\n"
        );
    }

    #[test]
    fn a_header_level_shifts_the_headings() {
        let main = sample_main();
        let output = show_with(
            &main,
            &[("*", "baseColor", "value", "auto")],
            PaletteShowOptions {
                label: Some(PaletteShowLabel::Header),
                header_level: NonZeroU8::new(2),
                ..PaletteShowOptions::default()
            },
        );
        assert!(output.starts_with("## 0\n"));
    }

    #[test]
    fn box_tables_group_one_box_per_palette_under_bare_lines() {
        let main = sample_main();
        let output = show(
            &main,
            &[("*", "baseColor", "value", "auto")],
            PaletteShowLayout::BoxTables,
        );
        assert_eq!(
            output,
            "0\n\
             \n\
             ┌───┬─────────────┐\n\
             │ # │ \"baseColor\" │\n\
             ├───┼─────────────┤\n\
             │ 0 │ #FF0000FF   │\n\
             ├───┼─────────────┤\n\
             │ 1 │ #00FF0080   │\n\
             └───┴─────────────┘\n\
             \n\
             1\n\
             \n\
             ┌───┬─────────────┐\n\
             │ # │ \"baseColor\" │\n\
             ├───┼─────────────┤\n\
             │ 0 │ #0000FFFF   │\n\
             └───┴─────────────┘\n"
        );
    }

    #[test]
    fn flat_tables_fill_one_aligned_comparison_table() {
        let main = sample_main();
        let output = show_with(
            &main,
            &[("*", "baseColor", "value", "auto")],
            PaletteShowOptions {
                layout: PaletteShowLayout::MdTables,
                table_shape: Some(PaletteShowTableShape::Flat),
                ..PaletteShowOptions::default()
            },
        );
        assert_eq!(
            output,
            "| #   | 0.\"baseColor\" | 1.\"baseColor\" |\n\
             | --- | ------------- | ------------- |\n\
             | 0   | #FF0000FF     | #0000FFFF     |\n\
             | 1   | #00FF0080     |               |\n"
        );
    }

    #[test]
    fn records_tables_list_one_property_per_row() {
        let main = sample_main();
        let output = show_with(
            &main,
            &[("*", "baseColor", "value", "auto")],
            PaletteShowOptions {
                layout: PaletteShowLayout::MdTables,
                table_shape: Some(PaletteShowTableShape::Records),
                ..PaletteShowOptions::default()
            },
        );
        assert_eq!(
            output,
            "# 0\n\
             \n\
             | label       | value               |\n\
             | ----------- | ------------------- |\n\
             | \"baseColor\" | #FF0000FF #00FF0080 |\n\
             \n\
             # 1\n\
             \n\
             | label       | value     |\n\
             | ----------- | --------- |\n\
             | \"baseColor\" | #0000FFFF |\n"
        );
    }

    #[test]
    fn an_option_the_layout_ignores_is_invalid_input() {
        let main = sample_main();
        let selectors = selectors(&[("0", "baseColor", "value", "auto")]);
        for options in [
            PaletteShowOptions {
                layout: PaletteShowLayout::BoxHierarchy,
                label: Some(PaletteShowLabel::Concat),
                ..PaletteShowOptions::default()
            },
            PaletteShowOptions {
                layout: PaletteShowLayout::MdTables,
                width: Some(30),
                ..PaletteShowOptions::default()
            },
        ] {
            assert!(palette_show(&main, &selectors, &options).is_err());
        }
    }

    #[test]
    fn compact_json_nests_component_records_under_the_property() {
        let main = sample_main();
        let output = show(
            &main,
            &[
                ("0", "baseColor", "value", "auto"),
                ("0", "baseColor.a", "value", "auto"),
            ],
            PaletteShowLayout::JsonCompact,
        );
        assert_eq!(
            output,
            "[{\"label\":\"0\",\"children\":[{\"label\":\"baseColor\",\
             \"values\":[\"#FF0000FF\",\"#00FF0080\"],\"children\":[\
             {\"label\":\"a\",\"values\":[\"FF\",\"80\"]}]}]}]\n"
        );
    }

    #[test]
    fn star_palette_skips_a_palette_lacking_a_named_property() {
        let main = sample_main();
        // Only palette 0 has `metallic`; palette 1 is skipped, not an error.
        let value_collections =
            resolve_value_collections(&main, &selectors(&[("*", "metallic", "value", "auto")]))
                .unwrap();
        let labels: Vec<(U32Id<BVoxPalette>, &str)> = value_collections
            .iter()
            .map(|c| (c.palette_id, c.key.as_str()))
            .collect();
        assert_eq!(labels, [(U32Id::from_u32(0), "metallic")]);
    }

    #[test]
    fn a_palette_range_errors_on_a_palette_lacking_a_named_property_or_the_document() {
        let main = sample_main();

        assert_eq!(
            resolve_value_collections(&main, &selectors(&[("0-1", "metallic", "value", "auto")]))
                .err()
                .unwrap()
                .to_string(),
            resolve_value_collections(&main, &selectors(&[("1", "metallic", "value", "auto")]))
                .err()
                .unwrap()
                .to_string()
        );

        assert_eq!(
            resolve_value_collections(&main, &selectors(&[("1-2", "baseColor", "value", "auto")]))
                .err()
                .unwrap()
                .to_string(),
            "palette 2 is not one of this state's"
        );
    }

    #[test]
    fn a_selector_off_the_sample_is_an_error() {
        let main = sample_main();
        // An absent property, a component on a scalar, and a color reading
        // on the float `metallic`, which no color reading spells.
        for fields in [
            ("0", "missing", "value", "auto"),
            ("0", "metallic.r", "value", "auto"),
            ("0", "metallic", "value", "linear-float"),
            ("0", "metallic", "value", "srgb-float"),
            ("0", "metallic", "value", "srgb-hex"),
        ] {
            assert!(fails(&main, fields), "{fields:?}");
        }
    }

    #[test]
    fn auto_presentation_prints_scalars_and_components_as_bare_text() {
        let main = sample_main();
        let scalar = rows(&main, &[("0", "metallic", "auto", "auto")]);
        assert_eq!(scalar, "0.\"metallic\" 1 0.2\n");
        let component = rows(&main, &[("0", "baseColor.r", "auto", "auto")]);
        assert_eq!(component, "0.\"baseColor\".r FF 00\n");
    }

    #[test]
    fn a_three_component_color_has_no_alpha() {
        // `emissiveColor` binds a `vec-3-float` red: six hex digits with no
        // alpha pair, and `.a` is out of the three-wide shape.
        let red = VoxValuePool::vec_3_float(vec![[1.0, 0.0, 0.0]]).unwrap();
        let main = single_property_main("emissiveColor", red, &[0]);
        let output = rows(
            &main,
            &[
                ("0", "emissiveColor", "value", "auto"),
                ("0", "emissiveColor.r", "value", "auto"),
            ],
        );
        assert_eq!(
            output,
            "0.\"emissiveColor\"   #FF0000\n\
             \n\
             0.\"emissiveColor\".r FF\n"
        );
        assert!(fails(&main, ("0", "emissiveColor.a", "value", "auto")));
    }

    #[test]
    fn an_hdr_color_errors_under_auto_and_the_srgb_readings() {
        // The sRGB readings never clamp, and the vocabulary bounds a glTF
        // color at [0, 1], so only linear-float spells the HDR red's stored
        // values.
        let hdr_red = VoxValuePool::vec_4_float(vec![[2.0, 1.0, 0.5, 1.0]]).unwrap();
        let main = single_property_main("emissiveColor", hdr_red, &[0]);

        for reading in ["auto", "srgb-hex", "srgb-float"] {
            assert!(fails(&main, ("0", "emissiveColor", "value", reading)));
        }
        let output = rows(&main, &[("0", "emissiveColor", "value", "linear-float")]);
        assert_eq!(output, "0.\"emissiveColor\" lin_srgba(2, 1, 0.5, 1)\n");
    }

    #[test]
    fn a_vocabulary_color_off_its_shape_errors_under_auto() {
        let mut main: VoxMain = VoxMain::default();
        // `baseColor` names a glTF color, so a binding no color reading
        // spells is an error under auto, whatever the shape holds.
        let base_color_value_pool_id =
            main.retain_value_pool(VoxValuePool::vec_3_int(vec![[1, 0, 0]]).unwrap());
        let strength_value_pool_id =
            main.retain_value_pool(VoxValuePool::float(vec![1.0]).unwrap());
        let mut palette = VoxPalette::default();
        palette
            .retain_property("baseColor".to_owned(), base_color_value_pool_id)
            .unwrap();
        palette
            .retain_property("emissiveColor".to_owned(), strength_value_pool_id)
            .unwrap();
        palette
            .retain_material(vec![value_id(0), value_id(0)])
            .unwrap();
        main.retain_palette(palette).unwrap();

        for key in ["baseColor", "emissiveColor"] {
            assert!(fails(&main, ("0", key, "value", "auto")));
        }
    }

    #[test]
    fn a_custom_float_vector_defaults_to_plain_numbers() {
        let red = VoxValuePool::vec_3_float(vec![[1.0, 0.0, 0.0]]).unwrap();
        let main = single_property_main("tint", red, &[0]);
        // A custom vec-3-float could hold a color or a normal, so it renders
        // plain numbers. A component reads its stored float, and an index
        // past the width errors.
        let output = rows(&main, &[("0", "tint", "value", "auto")]);
        assert_eq!(output, "0.\"tint\" [1,0,0]\n");
        let component = rows(&main, &[("0", "tint.r", "value", "auto")]);
        assert_eq!(component, "0.\"tint\".r 1\n");
        assert!(fails(&main, ("0", "tint.w", "value", "auto")));
    }

    #[test]
    fn the_readings_spell_one_color_per_the_design_examples() {
        // The custom `tint` holds `[1, 0, 0.25, 0.5]`, the design page's
        // worked example.
        let tint = VoxValuePool::vec_4_float(vec![[1.0, 0.0, 0.25, 0.5]]).unwrap();
        let main = single_property_main("tint", tint, &[0]);
        let row = |fields| rows(&main, &[fields]);
        // The sRGB readings encode the stored 0.25 to 0.537099, byte 0x89;
        // the linear reading keeps the stored numbers; alpha never
        // transfer-encodes. A component respells under the same reading, and
        // either alias set addresses it.
        assert_eq!(
            row(("0", "tint", "value", "auto")),
            "0.\"tint\" [1,0,0.25,0.5]\n"
        );
        assert_eq!(
            row(("0", "tint", "value", "srgb-hex")),
            "0.\"tint\" #FF008980\n"
        );
        assert_eq!(
            row(("0", "tint", "value", "srgb-float")),
            "0.\"tint\" srgba(1, 0, 0.537099, 0.5)\n"
        );
        assert_eq!(
            row(("0", "tint", "value", "linear-float")),
            "0.\"tint\" lin_srgba(1, 0, 0.25, 0.5)\n"
        );
        assert_eq!(
            row(("0", "tint", "swatch-value", "srgb-hex")),
            "0.\"tint\" \x1b[48;2;255;0;137m  \x1b[0m #FF008980\n"
        );
        assert_eq!(
            row(("0", "tint.b", "value", "srgb-hex")),
            "0.\"tint\".b 89\n"
        );
        assert_eq!(row(("0", "tint.z", "value", "auto")), "0.\"tint\".z 0.25\n");
        assert_eq!(
            row(("0", "tint.a", "value", "srgb-float")),
            "0.\"tint\".a 0.5\n"
        );
        assert_eq!(
            row(("0", "tint.w", "value", "srgb-float")),
            "0.\"tint\".w 0.5\n"
        );
    }

    #[test]
    fn a_component_reads_any_vector_shape() {
        let position = VoxValuePool::vec_3_int(vec![[3, 7, 2]]).unwrap();
        let main = single_property_main("position", position, &[0]);

        // An int vector's component reads its stored int; the width still
        // bounds the index, and no color reading spells an int vector.
        let output = rows(&main, &[("0", "position.x", "value", "auto")]);
        assert_eq!(output, "0.\"position\".x 3\n");
        assert!(fails(&main, ("0", "position.w", "value", "auto")));
        assert!(fails(&main, ("0", "position.x", "value", "srgb-hex")));
    }

    #[test]
    fn an_int_value_pool_renders_integers() {
        let main = single_property_main("count", VoxValuePool::int(vec![3, 7]).unwrap(), &[0, 1]);

        let output = rows(&main, &[("0", "count", "value", "auto")]);
        assert_eq!(output, "0.\"count\" 3 7\n");
    }

    #[test]
    fn a_json_value_pool_renders_arrays_rather_than_null() {
        let extra = VoxValuePool::json(vec![VoxValue::Array(vec![
            VoxValue::Number(1.0),
            VoxValue::Number(2.0),
        ])]);
        let main = single_property_main("extra", extra, &[0]);

        // The array survives into both the text and JSON layouts.
        let text = rows(&main, &[("0", "extra", "value", "auto")]);
        assert_eq!(text, "0.\"extra\" [1,2]\n");
        let json = show(
            &main,
            &[("0", "extra", "value", "auto")],
            PaletteShowLayout::JsonCompact,
        );
        assert_eq!(
            json,
            "[{\"label\":\"0\",\"children\":[{\"label\":\"extra\",\"values\":[[1,2]]}]}]\n"
        );
    }

    #[test]
    fn an_empty_property_name_is_quoted_in_the_label_but_raw_in_json() {
        // A binding with no property name, reached through the `*` property.
        let main = single_property_main("", VoxValuePool::boolean(vec![true]), &[0]);

        // An empty name prints quoted as `""` rather than vanishing after the
        // `0.` prefix.
        let row = rows(&main, &[("0", "*", "value", "auto")]);
        assert_eq!(row, "0.\"\" true\n");
        // JSON keeps the raw name; its own string quoting is enough there.
        let json = show(
            &main,
            &[("0", "*", "value", "auto")],
            PaletteShowLayout::JsonCompact,
        );
        assert_eq!(
            json,
            "[{\"label\":\"0\",\"children\":[{\"label\":\"\",\"values\":[true]}]}]\n"
        );
    }

    #[test]
    fn a_shared_value_pool_cell_repeats_per_material() {
        // Both material rows draw the strength value pool's one value, so the
        // column shows it twice.
        let strengths = VoxValuePool::float(vec![2.0]).unwrap();
        let main = single_property_main("emissiveStrength", strengths, &[0, 0]);

        let output = rows(&main, &[("0", "emissiveStrength", "value", "auto")]);
        assert_eq!(output, "0.\"emissiveStrength\" 2 2\n");
    }
}
