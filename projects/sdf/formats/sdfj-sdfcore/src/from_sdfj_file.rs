use crate::{Error, Result};
use branded_id::{IdVec, U32Id};
use sdfcore::{
    SdfAxes2d, SdfAxes3d, SdfAxisRotation, SdfBorder, SdfCaps, SdfClip, SdfFlipbookTrack, SdfFont,
    SdfFontData, SdfGlyph, SdfGlyphContour, SdfGlyphSegment, SdfHierarchyNode,
    SdfHierarchyNodeKind, SdfInterpolation, SdfMain, SdfMap, SdfMapEntry, SdfMaterial, SdfNames,
    SdfObject, SdfPaletteTrack, SdfPaletteTrackValue, SdfPattern, SdfProperty, SdfPropertyValue,
    SdfRectCorners, SdfRigidTrack, SdfRigidTrackValues, SdfRotationTrackValue, SdfShades,
    SdfShape2d, SdfShape3d, SdfSide, SdfSplineCurve, SdfState, SdfStep, SdfStepMaterial,
    SdfStepOnto, SdfStepWithin, SdfTextAlign, SdfTorusRing, SdfValue,
};
use sdfj::{
    SDFJ_VERSION, SdfjAxes2d, SdfjAxes3d, SdfjAxis, SdfjAxisRotation, SdfjBorder, SdfjCaps,
    SdfjClip, SdfjFile, SdfjFlipbookTrack, SdfjFont, SdfjFontData, SdfjGlyph, SdfjGlyphContour,
    SdfjGlyphSegment, SdfjHierarchyNode, SdfjInterpolation, SdfjMap, SdfjMapEntry, SdfjMaterial,
    SdfjObject, SdfjPaletteTrack, SdfjPaletteTrackValue, SdfjPattern, SdfjPropertyValue,
    SdfjRectCorners, SdfjRigidTrack, SdfjRotationTrackValue, SdfjShades, SdfjShape2d, SdfjShape3d,
    SdfjSide, SdfjSplineCurve, SdfjStep, SdfjStepMaterial, SdfjStepOnto, SdfjStepWithin,
    SdfjTextAlign, SdfjTorusRing, SdfjValue,
};
use std::{collections::BTreeMap, result::Result as StdResult};
use ty_math::{TyAxis3, TyVector2F64, TyVector3F64};

/// Loads an [`SdfjFile`] into an [`SdfMain`]. An error about one entry starts
/// with the entry's place.
pub fn from_sdfj_file(file: &SdfjFile) -> Result<SdfMain> {
    if file.version != SDFJ_VERSION {
        return Err(Error::invalid(format!(
            "version {} is not {SDFJ_VERSION}",
            file.version
        )));
    }

    let runtime_state = &file.main.runtime_state;

    let root_hierarchy_node_ids = runtime_state
        .root_nodes
        .iter()
        .map(|&index| wire_id(index))
        .collect::<StdResult<_, _>>()
        .map_err(|message| Error::invalid(format!("rootNodes {message}")))?;

    let state = SdfState {
        shapes3d: entries(
            "shapes3d",
            &runtime_state.shapes3d,
            sdf_shape3d_from_sdfj_shape3d,
        )?,
        shapes2d: entries(
            "shapes2d",
            &runtime_state.shapes2d,
            sdf_shape2d_from_sdfj_shape2d,
        )?,
        fonts: entries("fonts", &runtime_state.fonts, sdf_font_from_sdfj_font)?,
        materials: entries(
            "materials",
            &runtime_state.materials,
            sdf_material_from_sdfj_material,
        )?,
        shades: entries("shades", &runtime_state.shades, sdf_shades_from_sdfj_shades)?,
        patterns: entries(
            "patterns",
            &runtime_state.patterns,
            sdf_pattern_from_sdfj_pattern,
        )?,
        steps: entries("steps", &runtime_state.steps, sdf_step_from_sdfj_step)?,
        objects: entries(
            "objects",
            &runtime_state.objects,
            sdf_object_from_sdfj_object,
        )?,
        hierarchy_nodes: entries(
            "nodes",
            &runtime_state.nodes,
            sdf_hierarchy_node_from_sdfj_hierarchy_node,
        )?,
        root_hierarchy_node_ids,
        clips: entries(
            "animations",
            &runtime_state.animations,
            sdf_clip_from_sdfj_clip,
        )?,
        names: SdfNames {
            shapes3d: names("shapes3d", &runtime_state.names.shapes3d)?,
            shapes2d: names("shapes2d", &runtime_state.names.shapes2d)?,
            materials: names("materials", &runtime_state.names.materials)?,
            patterns: names("patterns", &runtime_state.names.patterns)?,
            steps: names("steps", &runtime_state.names.steps)?,
            parts: names("parts", &runtime_state.names.parts)?,
            clips: names("clips", &runtime_state.names.clips)?,
        },
    };

    Ok(SdfMain::new(state)?)
}

/// Converts each entry of the table `table`. A failure starts with the
/// entry's place.
fn entries<TSdfj, TBrand, TSdf>(
    table: &str,
    sdfj_entries: &[TSdfj],
    convert: impl Fn(&TSdfj) -> StdResult<TSdf, String>,
) -> Result<IdVec<TBrand, TSdf>> {
    sdfj_entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            convert(entry).map_err(|message| Error::invalid(format!("{table}[{index}] {message}")))
        })
        .collect()
}

/// Converts each name of the names table `table`. A failure starts with the
/// name's place.
fn names<TBrand>(table: &str, map: &SdfjMap<usize>) -> Result<Vec<(String, U32Id<TBrand>)>> {
    map.entries()
        .iter()
        .map(|SdfjMapEntry { key, value }| {
            let named_id = wire_id(*value)
                .map_err(|message| Error::invalid(format!("names.{table} `{key}` {message}")))?;

            Ok((key.clone(), named_id))
        })
        .collect()
}

/// The id that wire index `index` references. Errors when `index` is past the
/// id space. A cast would wrap such an index onto a real entry.
fn wire_id<TBrand>(index: usize) -> StdResult<U32Id<TBrand>, String> {
    let Ok(id) = u32::try_from(index) else {
        return Err(format!("references index {index}, past the id space"));
    };

    Ok(U32Id::from_u32(id))
}

/// The ids that wire indices `indices` reference.
fn wire_ids<TBrand>(indices: &[usize]) -> StdResult<Vec<U32Id<TBrand>>, String> {
    indices.iter().map(|&index| wire_id(index)).collect()
}

/// A 3D shape as sdfcore holds it.
fn sdf_shape3d_from_sdfj_shape3d(shape: &SdfjShape3d) -> StdResult<SdfShape3d, String> {
    Ok(match shape {
        SdfjShape3d::Bend {
            shape,
            along,
            toward,
            radius,
            pivot,
        } => SdfShape3d::Bend {
            shape_id: wire_id(*shape)?,
            along: ty_axis3_from_sdfj_axis(*along),
            toward: sdf_side_from_sdfj_side(*toward),
            radius: *radius,
            pivot: TyVector3F64::from_array(*pivot),
        },

        SdfjShape3d::Box { min, max, round } => SdfShape3d::Box {
            min: TyVector3F64::from_array(*min),
            max: TyVector3F64::from_array(*max),
            round: *round,
        },

        SdfjShape3d::BoxFrame {
            min,
            max,
            thickness,
        } => SdfShape3d::BoxFrame {
            min: TyVector3F64::from_array(*min),
            max: TyVector3F64::from_array(*max),
            thickness: *thickness,
        },

        SdfjShape3d::Capsule { a, b, radius } => SdfShape3d::Capsule {
            a: TyVector3F64::from_array(*a),
            b: TyVector3F64::from_array(*b),
            radius: *radius,
        },

        SdfjShape3d::Cone {
            a,
            b,
            radius_a,
            radius_b,
        } => SdfShape3d::Cone {
            a: TyVector3F64::from_array(*a),
            b: TyVector3F64::from_array(*b),
            radius_a: *radius_a,
            radius_b: *radius_b,
        },

        SdfjShape3d::Cylinder {
            a,
            b,
            radius,
            round,
        } => SdfShape3d::Cylinder {
            a: TyVector3F64::from_array(*a),
            b: TyVector3F64::from_array(*b),
            radius: *radius,
            round: *round,
        },

        SdfjShape3d::Displace {
            shape,
            amplitude,
            scale,
            octaves,
            seed,
        } => SdfShape3d::Displace {
            shape_id: wire_id(*shape)?,
            amplitude: *amplitude,
            scale: *scale,
            octaves: *octaves,
            seed: *seed,
        },

        SdfjShape3d::Elongate {
            shape,
            lengths,
            center,
        } => SdfShape3d::Elongate {
            shape_id: wire_id(*shape)?,
            lengths: TyVector3F64::from_array(*lengths),
            center: TyVector3F64::from_array(*center),
        },

        SdfjShape3d::Ellipsoid { center, radii } => SdfShape3d::Ellipsoid {
            center: TyVector3F64::from_array(*center),
            radii: TyVector3F64::from_array(*radii),
        },

        SdfjShape3d::Extrude {
            profile,
            axis,
            from,
            to,
        } => SdfShape3d::Extrude {
            profile_id: wire_id(*profile)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            from: *from,
            to: *to,
        },

        SdfjShape3d::HalfSpace { side, at } => SdfShape3d::HalfSpace {
            side: sdf_side_from_sdfj_side(*side),
            at: *at,
        },

        SdfjShape3d::Intersect { shapes } => SdfShape3d::Intersect {
            shape_ids: wire_ids(shapes)?,
        },

        SdfjShape3d::Lathe {
            points,
            axis,
            center,
        } => SdfShape3d::Lathe {
            points: points
                .iter()
                .copied()
                .map(TyVector2F64::from_array)
                .collect(),
            axis: ty_axis3_from_sdfj_axis(*axis),
            center: TyVector3F64::from_array(*center),
        },

        SdfjShape3d::Mirror {
            shape,
            axes,
            center,
        } => SdfShape3d::Mirror {
            shape_id: wire_id(*shape)?,
            axes: sdf_axes3d_from_sdfj_axes3d(*axes),
            center: TyVector3F64::from_array(*center),
        },

        SdfjShape3d::Octahedron { center, radius } => SdfShape3d::Octahedron {
            center: TyVector3F64::from_array(*center),
            radius: *radius,
        },

        SdfjShape3d::Offset { shape, distance } => SdfShape3d::Offset {
            shape_id: wire_id(*shape)?,
            distance: *distance,
        },

        SdfjShape3d::Orient {
            shape,
            from,
            to,
            pivot,
        } => SdfShape3d::Orient {
            shape_id: wire_id(*shape)?,
            from: TyVector3F64::from_array(*from),
            to: TyVector3F64::from_array(*to),
            pivot: TyVector3F64::from_array(*pivot),
        },

        SdfjShape3d::Pyramid {
            base_center,
            width,
            height,
        } => SdfShape3d::Pyramid {
            base_center: TyVector3F64::from_array(*base_center),
            width: *width,
            height: *height,
        },

        SdfjShape3d::Repeat { shape, step, count } => SdfShape3d::Repeat {
            shape_id: wire_id(*shape)?,
            step: TyVector3F64::from_array(*step),
            count: *count,
        },

        SdfjShape3d::RepeatPolar {
            shape,
            axis,
            count,
            center,
        } => SdfShape3d::RepeatPolar {
            shape_id: wire_id(*shape)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            count: *count,
            center: TyVector3F64::from_array(*center),
        },

        SdfjShape3d::Revolve {
            profile,
            axis,
            center,
        } => SdfShape3d::Revolve {
            profile_id: wire_id(*profile)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            center: TyVector3F64::from_array(*center),
        },

        SdfjShape3d::Rotate {
            shape,
            axis,
            degrees,
            pivot,
        } => SdfShape3d::Rotate {
            shape_id: wire_id(*shape)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            degrees: *degrees,
            pivot: TyVector3F64::from_array(*pivot),
        },

        SdfjShape3d::RoundCone {
            a,
            b,
            radius_a,
            radius_b,
        } => SdfShape3d::RoundCone {
            a: TyVector3F64::from_array(*a),
            b: TyVector3F64::from_array(*b),
            radius_a: *radius_a,
            radius_b: *radius_b,
        },

        SdfjShape3d::Scale {
            shape,
            factor,
            pivot,
        } => SdfShape3d::Scale {
            shape_id: wire_id(*shape)?,
            factor: TyVector3F64::from_array(*factor),
            pivot: TyVector3F64::from_array(*pivot),
        },

        SdfjShape3d::Shell { shape, thickness } => SdfShape3d::Shell {
            shape_id: wire_id(*shape)?,
            thickness: *thickness,
        },

        SdfjShape3d::SmoothIntersect { radius, shapes } => SdfShape3d::SmoothIntersect {
            radius: *radius,
            shape_ids: wire_ids(shapes)?,
        },

        SdfjShape3d::SmoothSubtract {
            radius,
            base,
            cutters,
        } => SdfShape3d::SmoothSubtract {
            radius: *radius,
            base_id: wire_id(*base)?,
            cutter_ids: wire_ids(cutters)?,
        },

        SdfjShape3d::SmoothUnion { radius, shapes } => SdfShape3d::SmoothUnion {
            radius: *radius,
            shape_ids: wire_ids(shapes)?,
        },

        SdfjShape3d::Sphere { center, radius } => SdfShape3d::Sphere {
            center: TyVector3F64::from_array(*center),
            radius: *radius,
        },

        SdfjShape3d::Subtract { base, cutters } => SdfShape3d::Subtract {
            base_id: wire_id(*base)?,
            cutter_ids: wire_ids(cutters)?,
        },

        SdfjShape3d::Sweep {
            profile,
            points,
            scales,
            up,
        } => SdfShape3d::Sweep {
            profile_id: wire_id(*profile)?,
            points: points
                .iter()
                .copied()
                .map(TyVector3F64::from_array)
                .collect(),
            scales: scales.clone(),
            up: TyVector3F64::from_array(*up),
        },

        SdfjShape3d::Torus {
            center,
            ring_radius,
            tube_radius,
            axis,
            ring,
        } => SdfShape3d::Torus {
            center: TyVector3F64::from_array(*center),
            ring_radius: *ring_radius,
            tube_radius: *tube_radius,
            axis: ty_axis3_from_sdfj_axis(*axis),
            ring: match ring {
                SdfjTorusRing::Arc { from, to } => SdfTorusRing::Arc {
                    from: *from,
                    to: *to,
                },

                SdfjTorusRing::Full {} => SdfTorusRing::Full,
            },
        },

        SdfjShape3d::Translate { shape, offset } => SdfShape3d::Translate {
            shape_id: wire_id(*shape)?,
            offset: TyVector3F64::from_array(*offset),
        },

        SdfjShape3d::Twist {
            shape,
            axis,
            degrees_per_meter,
            center,
        } => SdfShape3d::Twist {
            shape_id: wire_id(*shape)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            degrees_per_meter: *degrees_per_meter,
            center: TyVector3F64::from_array(*center),
        },

        SdfjShape3d::Union { shapes } => SdfShape3d::Union {
            shape_ids: wire_ids(shapes)?,
        },
    })
}

/// A 2D shape as sdfcore holds it.
fn sdf_shape2d_from_sdfj_shape2d(shape: &SdfjShape2d) -> StdResult<SdfShape2d, String> {
    Ok(match shape {
        SdfjShape2d::Arc {
            center,
            radius,
            from_degrees,
            to_degrees,
            width,
            caps,
        } => SdfShape2d::Arc {
            center: TyVector2F64::from_array(*center),
            radius: *radius,
            from_degrees: *from_degrees,
            to_degrees: *to_degrees,
            width: *width,
            caps: sdf_caps_from_sdfj_caps(*caps),
        },

        SdfjShape2d::Arch { min, max } => SdfShape2d::Arch {
            min: TyVector2F64::from_array(*min),
            max: TyVector2F64::from_array(*max),
        },

        SdfjShape2d::Circle { center, radius } => SdfShape2d::Circle {
            center: TyVector2F64::from_array(*center),
            radius: *radius,
        },

        SdfjShape2d::Ellipse { center, radii } => SdfShape2d::Ellipse {
            center: TyVector2F64::from_array(*center),
            radii: TyVector2F64::from_array(*radii),
        },

        SdfjShape2d::Intersect { shapes } => SdfShape2d::Intersect {
            shape_ids: wire_ids(shapes)?,
        },

        SdfjShape2d::Mirror {
            shape,
            axes,
            center,
        } => SdfShape2d::Mirror {
            shape_id: wire_id(*shape)?,
            axes: sdf_axes2d_from_sdfj_axes2d(*axes),
            center: TyVector2F64::from_array(*center),
        },

        SdfjShape2d::Ngon {
            center,
            sides,
            radius,
        } => SdfShape2d::Ngon {
            center: TyVector2F64::from_array(*center),
            sides: *sides,
            radius: *radius,
        },

        SdfjShape2d::Offset { shape, distance } => SdfShape2d::Offset {
            shape_id: wire_id(*shape)?,
            distance: *distance,
        },

        SdfjShape2d::Polygon { points } => SdfShape2d::Polygon {
            points: points
                .iter()
                .copied()
                .map(TyVector2F64::from_array)
                .collect(),
        },

        SdfjShape2d::Polyline { points, width } => SdfShape2d::Polyline {
            points: points
                .iter()
                .copied()
                .map(TyVector2F64::from_array)
                .collect(),
            width: *width,
        },

        SdfjShape2d::Rect { min, max, corners } => SdfShape2d::Rect {
            min: TyVector2F64::from_array(*min),
            max: TyVector2F64::from_array(*max),
            corners: match corners {
                SdfjRectCorners::Chamfer { leg } => SdfRectCorners::Chamfer { leg: *leg },
                SdfjRectCorners::Round { radius } => SdfRectCorners::Round { radius: *radius },
            },
        },

        SdfjShape2d::Repeat { shape, step, count } => SdfShape2d::Repeat {
            shape_id: wire_id(*shape)?,
            step: TyVector2F64::from_array(*step),
            count: *count,
        },

        SdfjShape2d::RepeatPolar {
            shape,
            count,
            center,
        } => SdfShape2d::RepeatPolar {
            shape_id: wire_id(*shape)?,
            count: *count,
            center: TyVector2F64::from_array(*center),
        },

        SdfjShape2d::Rotate {
            shape,
            degrees,
            pivot,
        } => SdfShape2d::Rotate {
            shape_id: wire_id(*shape)?,
            degrees: *degrees,
            pivot: TyVector2F64::from_array(*pivot),
        },

        SdfjShape2d::Scale {
            shape,
            factor,
            pivot,
        } => SdfShape2d::Scale {
            shape_id: wire_id(*shape)?,
            factor: TyVector2F64::from_array(*factor),
            pivot: TyVector2F64::from_array(*pivot),
        },

        SdfjShape2d::Sector {
            center,
            radius,
            from_degrees,
            to_degrees,
        } => SdfShape2d::Sector {
            center: TyVector2F64::from_array(*center),
            radius: *radius,
            from_degrees: *from_degrees,
            to_degrees: *to_degrees,
        },

        SdfjShape2d::Shell { shape, thickness } => SdfShape2d::Shell {
            shape_id: wire_id(*shape)?,
            thickness: *thickness,
        },

        SdfjShape2d::SmoothIntersect { radius, shapes } => SdfShape2d::SmoothIntersect {
            radius: *radius,
            shape_ids: wire_ids(shapes)?,
        },

        SdfjShape2d::SmoothSubtract {
            radius,
            base,
            cutters,
        } => SdfShape2d::SmoothSubtract {
            radius: *radius,
            base_id: wire_id(*base)?,
            cutter_ids: wire_ids(cutters)?,
        },

        SdfjShape2d::SmoothUnion { radius, shapes } => SdfShape2d::SmoothUnion {
            radius: *radius,
            shape_ids: wire_ids(shapes)?,
        },

        SdfjShape2d::Spline { points, curve } => SdfShape2d::Spline {
            points: points
                .iter()
                .copied()
                .map(TyVector2F64::from_array)
                .collect(),
            curve: match curve {
                SdfjSplineCurve::Closed {} => SdfSplineCurve::Closed,
                SdfjSplineCurve::Open { width } => SdfSplineCurve::Open { width: *width },
            },
        },

        SdfjShape2d::Star {
            center,
            points,
            outer_radius,
            inner_radius,
        } => SdfShape2d::Star {
            center: TyVector2F64::from_array(*center),
            points: *points,
            outer_radius: *outer_radius,
            inner_radius: *inner_radius,
        },

        SdfjShape2d::Subtract { base, cutters } => SdfShape2d::Subtract {
            base_id: wire_id(*base)?,
            cutter_ids: wire_ids(cutters)?,
        },

        SdfjShape2d::Text {
            font,
            string,
            size,
            align,
        } => SdfShape2d::Text {
            font_id: wire_id(*font)?,
            string: string.clone(),
            size: *size,
            align: sdf_text_align_from_sdfj_text_align(*align),
        },

        SdfjShape2d::Translate { shape, offset } => SdfShape2d::Translate {
            shape_id: wire_id(*shape)?,
            offset: TyVector2F64::from_array(*offset),
        },

        SdfjShape2d::Union { shapes } => SdfShape2d::Union {
            shape_ids: wire_ids(shapes)?,
        },

        SdfjShape2d::Vesica { a, b, width } => SdfShape2d::Vesica {
            a: TyVector2F64::from_array(*a),
            b: TyVector2F64::from_array(*b),
            width: *width,
        },
    })
}

/// A material as sdfcore holds it. Errors on a shade index past the `u32`
/// range.
fn sdf_material_from_sdfj_material(material: &SdfjMaterial) -> StdResult<SdfMaterial, String> {
    Ok(match material {
        SdfjMaterial::Material { properties } => SdfMaterial::Material {
            properties: properties
                .entries()
                .iter()
                .map(|entry| SdfProperty {
                    name: entry.key.clone(),
                    value: sdf_property_value_from_sdfj_property_value(&entry.value),
                })
                .collect(),
        },

        SdfjMaterial::Shade { shades, index } => SdfMaterial::Shade {
            shades_id: wire_id(*shades)?,
            index: u32::try_from(*index)
                .map_err(|_| format!("takes shade {index}, past the u32 range"))?,
        },
    })
}

/// A property value as sdfcore holds it.
fn sdf_property_value_from_sdfj_property_value(value: &SdfjPropertyValue) -> SdfPropertyValue {
    match value {
        SdfjPropertyValue::Bool(bool) => SdfPropertyValue::Bool(*bool),

        SdfjPropertyValue::Float(number) => SdfPropertyValue::Float(*number),

        SdfjPropertyValue::Int(number) => SdfPropertyValue::Int(*number),

        SdfjPropertyValue::Json(value) => SdfPropertyValue::Json(sdf_value_from_sdfj_value(value)),

        SdfjPropertyValue::String(text) => SdfPropertyValue::String(text.clone()),

        SdfjPropertyValue::Vec2Float(numbers) => SdfPropertyValue::Vec2Float(*numbers),

        SdfjPropertyValue::Vec2Int(numbers) => SdfPropertyValue::Vec2Int(*numbers),

        SdfjPropertyValue::Vec3Float(numbers) => SdfPropertyValue::Vec3Float(*numbers),

        SdfjPropertyValue::Vec3Int(numbers) => SdfPropertyValue::Vec3Int(*numbers),

        SdfjPropertyValue::Vec4Float(numbers) => SdfPropertyValue::Vec4Float(*numbers),

        SdfjPropertyValue::Vec4Int(numbers) => SdfPropertyValue::Vec4Int(*numbers),
    }
}

/// A `json` value as sdfcore holds it.
fn sdf_value_from_sdfj_value(value: &SdfjValue) -> SdfValue {
    match value {
        SdfjValue::Array(values) => {
            SdfValue::Array(values.iter().map(sdf_value_from_sdfj_value).collect())
        }

        SdfjValue::Bool(bool) => SdfValue::Bool(*bool),

        SdfjValue::Null => SdfValue::Null,

        SdfjValue::Number(number) => SdfValue::Number(*number),

        SdfjValue::Object(map) => SdfValue::Object(sdf_map_from_sdfj_map(map)),

        SdfjValue::Text(text) => SdfValue::Text(text.clone()),
    }
}

/// A `json` object as sdfcore holds it.
fn sdf_map_from_sdfj_map(map: &SdfjMap) -> SdfMap {
    SdfMap::new(
        map.entries()
            .iter()
            .map(|entry| SdfMapEntry {
                key: entry.key.clone(),
                value: sdf_value_from_sdfj_value(&entry.value),
            })
            .collect(),
    )
}

/// A shades entry as sdfcore holds it.
fn sdf_shades_from_sdfj_shades(shades: &SdfjShades) -> StdResult<SdfShades, String> {
    Ok(SdfShades {
        base_id: wire_id(shades.base)?,
        color: shades.color.clone(),
        count: shades.count,
        spread: shades.spread,
    })
}

/// A pattern as sdfcore holds it.
fn sdf_pattern_from_sdfj_pattern(pattern: &SdfjPattern) -> StdResult<SdfPattern, String> {
    Ok(match pattern {
        SdfjPattern::Bands {
            materials,
            axis,
            period,
            warp,
            seed,
        } => SdfPattern::Bands {
            material_ids: wire_ids(materials)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            period: *period,
            warp: *warp,
            seed: *seed,
        },

        SdfjPattern::Bricks {
            materials,
            length,
            height,
            axis,
            seed,
            border,
        } => SdfPattern::Bricks {
            material_ids: wire_ids(materials)?,
            length: *length,
            height: *height,
            axis: ty_axis3_from_sdfj_axis(*axis),
            seed: *seed,
            border: sdf_border_from_sdfj_border(*border)?,
        },

        SdfjPattern::Cells {
            materials,
            size,
            seed,
            border,
        } => SdfPattern::Cells {
            material_ids: wire_ids(materials)?,
            size: *size,
            seed: *seed,
            border: sdf_border_from_sdfj_border(*border)?,
        },

        SdfjPattern::Checker { materials, size } => SdfPattern::Checker {
            material_ids: wire_ids(materials)?,
            size: *size,
        },

        SdfjPattern::Gradient {
            materials,
            axis,
            from,
            to,
            warp,
            seed,
        } => SdfPattern::Gradient {
            material_ids: wire_ids(materials)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            from: *from,
            to: *to,
            warp: *warp,
            seed: *seed,
        },

        SdfjPattern::Grain {
            materials,
            axis,
            period,
            warp,
            seed,
        } => SdfPattern::Grain {
            material_ids: wire_ids(materials)?,
            axis: ty_axis3_from_sdfj_axis(*axis),
            period: *period,
            warp: *warp,
            seed: *seed,
        },

        SdfjPattern::Noise {
            materials,
            scale,
            octaves,
            seed,
        } => SdfPattern::Noise {
            material_ids: wire_ids(materials)?,
            scale: *scale,
            octaves: *octaves,
            seed: *seed,
        },

        SdfjPattern::Speckle {
            base,
            accents,
            size,
            density,
            seed,
        } => SdfPattern::Speckle {
            base_id: wire_id(*base)?,
            accent_ids: wire_ids(accents)?,
            size: *size,
            density: *density,
            seed: *seed,
        },
    })
}

/// A step as sdfcore holds it.
fn sdf_step_from_sdfj_step(step: &SdfjStep) -> StdResult<SdfStep, String> {
    Ok(match step {
        SdfjStep::Add {
            name,
            shape,
            material,
        } => SdfStep::Add {
            name: name.clone(),
            shape_id: wire_id(*shape)?,
            material: sdf_step_material_from_sdfj_step_material(*material)?,
        },

        SdfjStep::Carve { name, shape } => SdfStep::Carve {
            name: name.clone(),
            shape_id: wire_id(*shape)?,
        },

        SdfjStep::Coat {
            name,
            material,
            sides,
            depth,
            slope,
            within,
            onto,
        } => SdfStep::Coat {
            name: name.clone(),
            material: sdf_step_material_from_sdfj_step_material(*material)?,
            sides: sides.iter().copied().map(sdf_side_from_sdfj_side).collect(),
            depth: *depth,
            slope: *slope,
            within: match within {
                SdfjStepWithin::Anywhere {} => SdfStepWithin::Anywhere,
                SdfjStepWithin::Shape { shape } => SdfStepWithin::Shape(wire_id(*shape)?),
            },
            onto: sdf_step_onto_from_sdfj_step_onto(onto)?,
        },

        SdfjStep::Paint {
            name,
            shape,
            material,
            onto,
        } => SdfStep::Paint {
            name: name.clone(),
            shape_id: wire_id(*shape)?,
            material: sdf_step_material_from_sdfj_step_material(*material)?,
            onto: sdf_step_onto_from_sdfj_step_onto(onto)?,
        },

        SdfjStep::Set {
            name,
            points,
            size,
            material,
        } => SdfStep::Set {
            name: name.clone(),
            points: points
                .iter()
                .copied()
                .map(TyVector3F64::from_array)
                .collect(),
            size: *size,
            material: sdf_step_material_from_sdfj_step_material(*material)?,
        },
    })
}

fn sdf_step_material_from_sdfj_step_material(
    material: SdfjStepMaterial,
) -> StdResult<SdfStepMaterial, String> {
    Ok(match material {
        SdfjStepMaterial::Material { material } => SdfStepMaterial::Material(wire_id(material)?),
        SdfjStepMaterial::Pattern { pattern } => SdfStepMaterial::Pattern(wire_id(pattern)?),
    })
}

fn sdf_step_onto_from_sdfj_step_onto(onto: &SdfjStepOnto) -> StdResult<SdfStepOnto, String> {
    Ok(match onto {
        SdfjStepOnto::All {} => SdfStepOnto::All,
        SdfjStepOnto::Steps { steps } => SdfStepOnto::Steps(wire_ids(steps)?),
    })
}

fn sdf_border_from_sdfj_border(border: SdfjBorder) -> StdResult<SdfBorder, String> {
    Ok(match border {
        SdfjBorder::None {} => SdfBorder::None,

        SdfjBorder::Seam { material, width } => SdfBorder::Seam {
            material_id: wire_id(material)?,
            width,
        },
    })
}

/// An object as sdfcore holds it.
fn sdf_object_from_sdfj_object(object: &SdfjObject) -> StdResult<SdfObject, String> {
    Ok(SdfObject {
        name: object.name.clone(),
        step_ids: wire_ids(&object.steps)?,
    })
}

/// A node as sdfcore holds it.
fn sdf_hierarchy_node_from_sdfj_hierarchy_node(
    node: &SdfjHierarchyNode,
) -> StdResult<SdfHierarchyNode, String> {
    let (name, pivot, offset, rotation, kind) = match node {
        SdfjHierarchyNode::Node {
            name,
            pivot,
            offset,
            rotation,
            joint,
            child_objects,
            child_nodes,
        } => (
            name,
            pivot,
            offset,
            rotation,
            SdfHierarchyNodeKind::Node {
                joint: *joint,
                child_object_ids: wire_ids(child_objects)?,
                child_node_ids: wire_ids(child_nodes)?,
            },
        ),

        SdfjHierarchyNode::Flipbook {
            name,
            pivot,
            offset,
            rotation,
            rest_frame,
            frames,
        } => (
            name,
            pivot,
            offset,
            rotation,
            SdfHierarchyNodeKind::Flipbook {
                rest_frame: *rest_frame,
                frame_ids: wire_ids(frames)?,
            },
        ),
    };

    Ok(SdfHierarchyNode {
        name: name.clone(),
        pivot: TyVector3F64::from_array(*pivot),
        offset: TyVector3F64::from_array(*offset),
        rotation: sdf_rotation_from_sdfj_rotation(rotation),
        kind,
    })
}

/// A rotation list as sdfcore holds it.
fn sdf_rotation_from_sdfj_rotation(rotation: &[SdfjAxisRotation]) -> Vec<SdfAxisRotation> {
    rotation
        .iter()
        .map(|axis_rotation| SdfAxisRotation {
            axis: ty_axis3_from_sdfj_axis(axis_rotation.axis),
            degrees: axis_rotation.degrees,
        })
        .collect()
}

/// A clip as sdfcore holds it.
fn sdf_clip_from_sdfj_clip(clip: &SdfjClip) -> StdResult<SdfClip, String> {
    Ok(SdfClip {
        name: clip.name.clone(),
        rigid_tracks: tracks(
            "rigidTracks",
            &clip.rigid_tracks,
            sdf_rigid_track_from_sdfj_rigid_track,
        )?,
        flipbook_tracks: tracks(
            "flipbookTracks",
            &clip.flipbook_tracks,
            sdf_flipbook_track_from_sdfj_flipbook_track,
        )?,
        palette_tracks: tracks(
            "paletteTracks",
            &clip.palette_tracks,
            sdf_palette_track_from_sdfj_palette_track,
        )?,
    })
}

/// Converts each track of the list `list`. A failure starts with the track's
/// place.
fn tracks<TSdfj, TSdf>(
    list: &str,
    sdfj_tracks: &[TSdfj],
    convert: impl Fn(&TSdfj) -> StdResult<TSdf, String>,
) -> StdResult<Vec<TSdf>, String> {
    sdfj_tracks
        .iter()
        .enumerate()
        .map(|(index, track)| {
            convert(track).map_err(|message| format!("{list}[{index}] {message}"))
        })
        .collect()
}

/// A rigid track as sdfcore holds it.
fn sdf_rigid_track_from_sdfj_rigid_track(
    track: &SdfjRigidTrack,
) -> StdResult<SdfRigidTrack, String> {
    Ok(match track {
        SdfjRigidTrack::Offset {
            node,
            interpolation,
            times,
            values,
        } => SdfRigidTrack {
            node_id: wire_id(*node)?,
            interpolation: sdf_interpolation_from_sdfj_interpolation(*interpolation),
            times: times.clone(),
            values: SdfRigidTrackValues::Offset(
                values
                    .iter()
                    .copied()
                    .map(TyVector3F64::from_array)
                    .collect(),
            ),
        },

        SdfjRigidTrack::Rotation {
            node,
            interpolation,
            times,
            values,
        } => SdfRigidTrack {
            node_id: wire_id(*node)?,
            interpolation: sdf_interpolation_from_sdfj_interpolation(*interpolation),
            times: times.clone(),
            values: SdfRigidTrackValues::Rotation(
                values
                    .iter()
                    .map(|value| match value {
                        SdfjRotationTrackValue::Rotation(rotation) => {
                            SdfRotationTrackValue::Rotation(sdf_rotation_from_sdfj_rotation(
                                rotation,
                            ))
                        }

                        SdfjRotationTrackValue::AngularVelocity(velocity) => {
                            SdfRotationTrackValue::AngularVelocity(TyVector3F64::from_array(
                                *velocity,
                            ))
                        }
                    })
                    .collect(),
            ),
        },
    })
}

/// A flipbook track as sdfcore holds it.
fn sdf_flipbook_track_from_sdfj_flipbook_track(
    track: &SdfjFlipbookTrack,
) -> StdResult<SdfFlipbookTrack, String> {
    Ok(SdfFlipbookTrack {
        node_id: wire_id(track.node)?,
        times: track.times.clone(),
        frames: track.frames.clone(),
    })
}

/// A palette track as sdfcore holds it.
fn sdf_palette_track_from_sdfj_palette_track(
    track: &SdfjPaletteTrack,
) -> StdResult<SdfPaletteTrack, String> {
    Ok(SdfPaletteTrack {
        material_id: wire_id(track.material)?,
        property: track.property.clone(),
        interpolation: sdf_interpolation_from_sdfj_interpolation(track.interpolation),
        times: track.times.clone(),
        values: track
            .values
            .iter()
            .map(sdf_palette_track_value_from_sdfj_palette_track_value)
            .collect(),
    })
}

/// A palette track value as sdfcore holds it.
fn sdf_palette_track_value_from_sdfj_palette_track_value(
    value: &SdfjPaletteTrackValue,
) -> SdfPaletteTrackValue {
    match value {
        SdfjPaletteTrackValue::Array(values) => SdfPaletteTrackValue::Array(
            values
                .iter()
                .map(sdf_palette_track_value_from_sdfj_palette_track_value)
                .collect(),
        ),

        SdfjPaletteTrackValue::Bool(bool) => SdfPaletteTrackValue::Bool(*bool),

        SdfjPaletteTrackValue::Float(number) => SdfPaletteTrackValue::Float(*number),

        SdfjPaletteTrackValue::Int(number) => SdfPaletteTrackValue::Int(*number),

        SdfjPaletteTrackValue::Null => SdfPaletteTrackValue::Null,

        SdfjPaletteTrackValue::Object(map) => {
            SdfPaletteTrackValue::Object(sdf_map_from_sdfj_map(map))
        }

        SdfjPaletteTrackValue::Text(text) => SdfPaletteTrackValue::Text(text.clone()),
    }
}

/// An interpolation as sdfcore holds it.
fn sdf_interpolation_from_sdfj_interpolation(interpolation: SdfjInterpolation) -> SdfInterpolation {
    match interpolation {
        SdfjInterpolation::Step => SdfInterpolation::Step,
        SdfjInterpolation::Linear => SdfInterpolation::Linear,
        SdfjInterpolation::CubicSpline => SdfInterpolation::CubicSpline,
    }
}

/// An axis as ty-math holds it.
fn ty_axis3_from_sdfj_axis(axis: SdfjAxis) -> TyAxis3 {
    match axis {
        SdfjAxis::X => TyAxis3::X,
        SdfjAxis::Y => TyAxis3::Y,
        SdfjAxis::Z => TyAxis3::Z,
    }
}

/// 2D mirror axes as sdfcore holds them.
fn sdf_axes2d_from_sdfj_axes2d(axes: SdfjAxes2d) -> SdfAxes2d {
    match axes {
        SdfjAxes2d::U => SdfAxes2d::U,
        SdfjAxes2d::Uv => SdfAxes2d::Uv,
        SdfjAxes2d::V => SdfAxes2d::V,
    }
}

/// 3D mirror axes as sdfcore holds them.
fn sdf_axes3d_from_sdfj_axes3d(axes: SdfjAxes3d) -> SdfAxes3d {
    match axes {
        SdfjAxes3d::X => SdfAxes3d::X,
        SdfjAxes3d::Xy => SdfAxes3d::Xy,
        SdfjAxes3d::Xyz => SdfAxes3d::Xyz,
        SdfjAxes3d::Xz => SdfAxes3d::Xz,
        SdfjAxes3d::Y => SdfAxes3d::Y,
        SdfjAxes3d::Yz => SdfAxes3d::Yz,
        SdfjAxes3d::Z => SdfAxes3d::Z,
    }
}

/// Arc caps as sdfcore holds them.
fn sdf_caps_from_sdfj_caps(caps: SdfjCaps) -> SdfCaps {
    match caps {
        SdfjCaps::Flat => SdfCaps::Flat,
        SdfjCaps::Round => SdfCaps::Round,
    }
}

/// A font as sdfcore holds it.
fn sdf_font_from_sdfj_font(font: &SdfjFont) -> StdResult<SdfFont, String> {
    Ok(match font {
        SdfjFont::Embedded { name, data } => SdfFont::Embedded {
            name: name.clone(),
            data: sdf_font_data_from_sdfj_font_data(data)?,
        },

        SdfjFont::File { name, path } => SdfFont::File {
            name: name.clone(),
            path: path.clone(),
        },

        SdfjFont::Installed { name, font } => SdfFont::Installed {
            name: name.clone(),
            font: font.clone(),
        },
    })
}

fn sdf_font_data_from_sdfj_font_data(data: &SdfjFontData) -> StdResult<SdfFontData, String> {
    let mut glyphs = BTreeMap::new();

    for SdfjMapEntry { key, value } in data.glyphs.entries() {
        if glyphs
            .insert(key_character(key)?, sdf_glyph_from_sdfj_glyph(value))
            .is_some()
        {
            return Err(format!("holds the glyph `{key}` twice"));
        }
    }

    let mut kerning = BTreeMap::new();

    for SdfjMapEntry { key, value } in data.kerning.entries() {
        if kerning.insert(key_pair(key)?, *value).is_some() {
            return Err(format!("holds the kerning of `{key}` twice"));
        }
    }

    Ok(SdfFontData {
        units_per_em: data.units_per_em,
        cap_height: data.cap_height,
        glyphs,
        kerning,
    })
}

/// The character a glyph key holds. Errors unless the key is one character.
fn key_character(key: &str) -> StdResult<char, String> {
    let mut characters = key.chars();

    match (characters.next(), characters.next()) {
        (Some(character), None) => Ok(character),
        _ => Err(format!(
            "holds the glyph key `{key}`, which is not one character"
        )),
    }
}

/// The pair of characters a kerning key holds. Errors unless the key is two
/// characters.
fn key_pair(key: &str) -> StdResult<(char, char), String> {
    let mut characters = key.chars();

    match (characters.next(), characters.next(), characters.next()) {
        (Some(first), Some(second), None) => Ok((first, second)),
        _ => Err(format!(
            "holds the kerning key `{key}`, which is not two characters"
        )),
    }
}

fn sdf_glyph_from_sdfj_glyph(glyph: &SdfjGlyph) -> SdfGlyph {
    SdfGlyph {
        advance: glyph.advance,
        contours: glyph
            .contours
            .iter()
            .map(sdf_glyph_contour_from_sdfj_glyph_contour)
            .collect(),
    }
}

fn sdf_glyph_contour_from_sdfj_glyph_contour(contour: &SdfjGlyphContour) -> SdfGlyphContour {
    SdfGlyphContour {
        start: TyVector2F64::from_array(contour.start),
        segments: contour
            .segments
            .iter()
            .map(|segment| match *segment {
                SdfjGlyphSegment::Cubic {
                    control1,
                    control2,
                    to,
                } => SdfGlyphSegment::Cubic {
                    control1: TyVector2F64::from_array(control1),
                    control2: TyVector2F64::from_array(control2),
                    to: TyVector2F64::from_array(to),
                },

                SdfjGlyphSegment::Line { to } => SdfGlyphSegment::Line {
                    to: TyVector2F64::from_array(to),
                },

                SdfjGlyphSegment::Quadratic { control, to } => SdfGlyphSegment::Quadratic {
                    control: TyVector2F64::from_array(control),
                    to: TyVector2F64::from_array(to),
                },
            })
            .collect(),
    }
}

/// A text alignment as sdfcore holds it.
fn sdf_text_align_from_sdfj_text_align(align: SdfjTextAlign) -> SdfTextAlign {
    match align {
        SdfjTextAlign::Center => SdfTextAlign::Center,
        SdfjTextAlign::End => SdfTextAlign::End,
        SdfjTextAlign::Start => SdfTextAlign::Start,
    }
}

/// A side as sdfcore holds it.
fn sdf_side_from_sdfj_side(side: SdfjSide) -> SdfSide {
    match side {
        SdfjSide::NegativeX => SdfSide::NegativeX,
        SdfjSide::NegativeY => SdfSide::NegativeY,
        SdfjSide::NegativeZ => SdfSide::NegativeZ,
        SdfjSide::PositiveX => SdfSide::PositiveX,
        SdfjSide::PositiveY => SdfSide::PositiveY,
        SdfjSide::PositiveZ => SdfSide::PositiveZ,
    }
}

#[cfg(test)]
mod tests {
    use crate::{CHAIR_SDFJ, EVERY_KIND_SDFJ, Error, FOREST_SDFJ, from_sdfj_file, to_sdfj_file};
    use branded_id::U32Id;
    use sdfcore::{
        Error as SdfError, SdfAxes3d, SdfAxisRotation, SdfEntryId, SdfFont, SdfGlyphSegment,
        SdfHierarchyNodeKind, SdfInterpolation, SdfPaletteTrackValue, SdfRigidTrackValues,
        SdfRotationTrackValue, SdfShape3d, SdfStep, SdfStepMaterial,
    };
    use sdfj::{
        SdfjFile, SdfjFont, SdfjGlyph, SdfjHierarchyNode, SdfjMap, SdfjMapEntry, SdfjRigidTrack,
        SdfjRotationTrackValue,
    };
    use sdfj_codec::{DependenciesImpl, from_sdfj_file_bytes};
    use ty_math::{TyAxis3, TyVector2F64, TyVector3F64};

    /// The chair document.
    fn chair() -> SdfjFile {
        from_sdfj_file_bytes(&DependenciesImpl, CHAIR_SDFJ.as_bytes()).unwrap()
    }

    fn every_kind() -> SdfjFile {
        from_sdfj_file_bytes(&DependenciesImpl, EVERY_KIND_SDFJ.as_bytes()).unwrap()
    }

    fn first_font_glyphs(file: &mut SdfjFile) -> &mut SdfjMap<SdfjGlyph> {
        match &mut file.main.runtime_state.fonts[0] {
            SdfjFont::Embedded { data, .. } => &mut data.glyphs,
            SdfjFont::File { .. } | SdfjFont::Installed { .. } => panic!("the font is embedded"),
        }
    }

    #[test]
    fn each_example_round_trips() {
        for text in [CHAIR_SDFJ, EVERY_KIND_SDFJ, FOREST_SDFJ] {
            let file = from_sdfj_file_bytes(&DependenciesImpl, text.as_bytes()).unwrap();

            let main = from_sdfj_file(&file).unwrap();

            assert_eq!(to_sdfj_file(&main), file);
        }
    }

    #[test]
    fn entries_keep_their_places_and_references() {
        let main = from_sdfj_file(&chair()).unwrap();

        let state = main.state();

        assert_eq!(
            state.shapes3d[U32Id::from_u32(2).to_usize_id()],
            SdfShape3d::Mirror {
                shape_id: U32Id::from_u32(1),
                axes: SdfAxes3d::Xz,
                center: TyVector3F64::ZERO,
            }
        );

        assert_eq!(
            state.steps[U32Id::from_u32(0).to_usize_id()],
            SdfStep::Add {
                name: "legs".to_owned(),
                shape_id: U32Id::from_u32(2),
                material: SdfStepMaterial::Pattern(U32Id::from_u32(0)),
            }
        );
    }

    #[test]
    fn a_flipbook_keeps_its_frames() {
        let state = from_sdfj_file(&every_kind()).unwrap().into_state();

        let node = &state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()];

        assert_eq!(
            node.kind,
            SdfHierarchyNodeKind::Flipbook {
                rest_frame: 1,
                frame_ids: vec![U32Id::from_u32(1), U32Id::from_u32(2)],
            }
        );

        assert_eq!(
            state.hierarchy_nodes[U32Id::from_u32(2).to_usize_id()].child_node_ids(),
            [U32Id::from_u32(0), U32Id::from_u32(1)]
        );
    }

    #[test]
    fn a_flipbook_resting_past_its_frames_errors_with_the_sdfcore_rule() {
        let mut file = every_kind();

        let SdfjHierarchyNode::Flipbook { rest_frame, .. } = &mut file.main.runtime_state.nodes[1]
        else {
            panic!("the second node is a flipbook");
        };

        *rest_frame = 2;

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "flipbook nodes[1] rests on frame 2, but it has 2 frames"
        );
    }

    #[test]
    fn a_clip_keeps_its_tracks() {
        let state = from_sdfj_file(&every_kind()).unwrap().into_state();

        let clip = &state.clips[U32Id::from_u32(0).to_usize_id()];

        let rotation = &clip.rigid_tracks[1];

        assert_eq!(rotation.node_id, U32Id::from_u32(0));

        assert_eq!(rotation.interpolation, SdfInterpolation::CubicSpline);

        let SdfRigidTrackValues::Rotation(values) = &rotation.values else {
            panic!("the second rigid track turns its part");
        };

        assert_eq!(
            values[3..],
            [
                SdfRotationTrackValue::AngularVelocity(TyVector3F64::new(0.0, 90.0, 0.0)),
                SdfRotationTrackValue::Rotation(vec![SdfAxisRotation {
                    axis: TyAxis3::Y,
                    degrees: 90.0,
                }]),
                SdfRotationTrackValue::AngularVelocity(TyVector3F64::ZERO),
            ]
        );

        assert_eq!(clip.flipbook_tracks[0].frames, [1, 0]);

        let loot = &clip.palette_tracks[2];

        assert_eq!(
            (loot.material_id, loot.property.as_str()),
            (U32Id::from_u32(0), "lootTier")
        );

        assert_eq!(
            loot.values,
            [SdfPaletteTrackValue::Int(3), SdfPaletteTrackValue::Int(4)]
        );

        assert_eq!(
            clip.palette_tracks[4].values,
            [
                SdfPaletteTrackValue::Float(0.5),
                SdfPaletteTrackValue::Float(1.0),
            ]
        );

        assert_eq!(
            state.names.clips,
            [("flicker".to_owned(), U32Id::from_u32(0))]
        );
    }

    #[test]
    fn a_rotation_key_out_of_form_errors_with_the_sdfcore_rule() {
        let mut file = every_kind();

        let SdfjRigidTrack::Rotation { values, .. } =
            &mut file.main.runtime_state.animations[0].rigid_tracks[1]
        else {
            panic!("the second rigid track turns its part");
        };

        values[1] = SdfjRotationTrackValue::AngularVelocity([0.0, 0.0, 240.0]);

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "animations[0].rigidTracks[1] value 1 is a key's value and must be a rotation"
        );
    }

    #[test]
    fn a_track_index_past_the_id_space_errors() {
        let mut file = every_kind();

        let SdfjRigidTrack::Offset { node, .. } =
            &mut file.main.runtime_state.animations[0].rigid_tracks[0]
        else {
            panic!("the first rigid track moves its part");
        };

        *node += 1 << 32;

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "animations[0] rigidTracks[0] references index 4294967298, past the id space"
        );
    }

    #[test]
    fn a_version_other_than_one_errors() {
        let mut file = chair();

        file.version = 2;

        let error = from_sdfj_file(&file).unwrap_err();

        assert!(matches!(error, Error::Invalid(_)));

        assert_eq!(error.to_string(), "version 2 is not 1");
    }

    #[test]
    fn an_embedded_font_keeps_its_glyphs_and_kerning() {
        let state = from_sdfj_file(&every_kind()).unwrap().into_state();

        let SdfFont::Embedded { name, data } = &state.fonts[U32Id::from_u32(0).to_usize_id()]
        else {
            panic!("the first font is embedded");
        };

        assert_eq!(name, "label");

        assert_eq!((data.units_per_em, data.cap_height), (1000.0, 700.0));

        assert_eq!(data.glyphs.keys().collect::<String>(), "ENOP");

        assert_eq!(
            data.glyphs[&'O'].contours[0].segments[1],
            SdfGlyphSegment::Quadratic {
                control: TyVector2F64::new(350.0, 750.0),
                to: TyVector2F64::new(650.0, 700.0),
            }
        );

        assert_eq!(
            data.kerning.iter().collect::<Vec<_>>(),
            [
                (&('O', 'P'), &-20.0),
                (&('P', 'E'), &-15.0),
                (&('P', 'O'), &10.0),
            ]
        );
    }

    #[test]
    fn a_kerning_key_holds_two_characters() {
        for key in ["O", "OPE"] {
            let mut file = every_kind();

            let SdfjFont::Embedded { data, .. } = &mut file.main.runtime_state.fonts[0] else {
                panic!("the font is embedded");
            };

            data.kerning = SdfjMap::new(vec![SdfjMapEntry {
                key: key.to_owned(),
                value: -20.0,
            }]);

            assert_eq!(
                from_sdfj_file(&file).unwrap_err().to_string(),
                format!("fonts[0] holds the kerning key `{key}`, which is not two characters")
            );
        }
    }

    #[test]
    fn a_font_key_holds_one_character() {
        let mut file = every_kind();

        let glyphs = first_font_glyphs(&mut file);

        *glyphs = SdfjMap::new(vec![SdfjMapEntry {
            key: "OP".to_owned(),
            value: SdfjGlyph::default(),
        }]);

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "fonts[0] holds the glyph key `OP`, which is not one character"
        );

        let glyphs = first_font_glyphs(&mut file);

        *glyphs = SdfjMap::new(vec![
            SdfjMapEntry {
                key: "O".to_owned(),
                value: SdfjGlyph::default(),
            };
            2
        ]);

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "fonts[0] holds the glyph `O` twice"
        );
    }

    #[test]
    fn an_index_past_the_id_space_errors() {
        let mut file = chair();

        file.main.runtime_state.objects[0].steps[0] += 1 << 32;

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "objects[0] references index 4294967296, past the id space"
        );

        let mut file = chair();

        file.main.runtime_state.root_nodes[0] += 1 << 32;

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "rootNodes references index 4294967296, past the id space"
        );

        let mut file = chair();

        file.main.runtime_state.names.parts = SdfjMap::new(vec![SdfjMapEntry {
            key: "chair".to_owned(),
            value: 1 << 32,
        }]);

        assert_eq!(
            from_sdfj_file(&file).unwrap_err().to_string(),
            "names.parts `chair` references index 4294967296, past the id space"
        );
    }

    #[test]
    fn names_keep_their_order_and_entries() {
        let names = from_sdfj_file(&every_kind()).unwrap().into_state().names;

        assert_eq!(
            names.materials,
            [
                ("rune".to_owned(), U32Id::from_u32(0)),
                ("glass".to_owned(), U32Id::from_u32(1)),
                ("stone".to_owned(), U32Id::from_u32(0)),
            ]
        );

        assert_eq!(
            names.parts,
            [
                ("flame".to_owned(), U32Id::from_u32(1)),
                ("part".to_owned(), U32Id::from_u32(0)),
            ]
        );
    }

    #[test]
    fn a_broken_reference_errors_with_the_sdfcore_rule() {
        let mut file = chair();

        file.main.runtime_state.objects[0].steps.push(5);

        let error = from_sdfj_file(&file).unwrap_err();

        assert!(matches!(
            error,
            Error::Sdf(SdfError::Reference {
                entry_id: SdfEntryId::Object(_),
                referenced_entry_id: SdfEntryId::Step(_),
            })
        ));

        assert_eq!(
            error.to_string(),
            "objects[0] references steps[5], past the end of steps"
        );
    }
}
