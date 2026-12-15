use branded_id::U32Id;
use sdfcore::{
    SdfAxes2d, SdfAxes3d, SdfAxisRotation, SdfBorder, SdfCaps, SdfClip, SdfFlipbookTrack, SdfFont,
    SdfFontData, SdfGlyph, SdfGlyphContour, SdfGlyphSegment, SdfHierarchyNode,
    SdfHierarchyNodeKind, SdfInterpolation, SdfMain, SdfMap, SdfMaterial, SdfObject,
    SdfPaletteTrack, SdfPaletteTrackValue, SdfPattern, SdfPropertyValue, SdfRectCorners,
    SdfRigidTrack, SdfRigidTrackValues, SdfRotationTrackValue, SdfShades, SdfShape2d, SdfShape3d,
    SdfSide, SdfSplineCurve, SdfStep, SdfStepMaterial, SdfStepOnto, SdfStepWithin, SdfTextAlign,
    SdfTorusRing, SdfValue,
};
use sdfj::{
    SdfjAxes2d, SdfjAxes3d, SdfjAxis, SdfjAxisRotation, SdfjBorder, SdfjCaps, SdfjClip, SdfjFile,
    SdfjFlipbookTrack, SdfjFont, SdfjFontData, SdfjGlyph, SdfjGlyphContour, SdfjGlyphSegment,
    SdfjHierarchyNode, SdfjInterpolation, SdfjMain, SdfjMap, SdfjMapEntry, SdfjMaterial, SdfjNames,
    SdfjObject, SdfjPaletteTrack, SdfjPaletteTrackValue, SdfjPattern, SdfjPropertyValue,
    SdfjRectCorners, SdfjRigidTrack, SdfjRotationTrackValue, SdfjRuntimeState, SdfjShades,
    SdfjShape2d, SdfjShape3d, SdfjSide, SdfjSplineCurve, SdfjStep, SdfjStepMaterial, SdfjStepOnto,
    SdfjStepWithin, SdfjTextAlign, SdfjTorusRing, SdfjValue, SdfjVersion,
};
use ty_math::{TyAxis3, TyVector2F64, TyVector3F64};

/// Encodes an [`SdfMain`] as an [`SdfjFile`]. Every entry keeps its place, so
/// the document reads back as the same state.
pub fn to_sdfj_file(main: &SdfMain) -> SdfjFile {
    let state = main.state();

    let runtime_state = SdfjRuntimeState {
        shapes3d: state
            .shapes3d
            .iter()
            .map(sdfj_shape3d_from_sdf_shape3d)
            .collect(),
        shapes2d: state
            .shapes2d
            .iter()
            .map(sdfj_shape2d_from_sdf_shape2d)
            .collect(),
        fonts: state.fonts.iter().map(sdfj_font_from_sdf_font).collect(),
        materials: state
            .materials
            .iter()
            .map(sdfj_material_from_sdf_material)
            .collect(),
        shades: state
            .shades
            .iter()
            .map(sdfj_shades_from_sdf_shades)
            .collect(),
        patterns: state
            .patterns
            .iter()
            .map(sdfj_pattern_from_sdf_pattern)
            .collect(),
        steps: state.steps.iter().map(sdfj_step_from_sdf_step).collect(),
        objects: state
            .objects
            .iter()
            .map(sdfj_object_from_sdf_object)
            .collect(),
        nodes: state
            .hierarchy_nodes
            .iter()
            .map(sdfj_hierarchy_node_from_sdf_hierarchy_node)
            .collect(),
        root_nodes: wire_indices(&state.root_hierarchy_node_ids),
        animations: state.clips.iter().map(sdfj_clip_from_sdf_clip).collect(),
        names: SdfjNames {
            shapes3d: sdfj_names(&state.names.shapes3d),
            shapes2d: sdfj_names(&state.names.shapes2d),
            materials: sdfj_names(&state.names.materials),
            patterns: sdfj_names(&state.names.patterns),
            steps: sdfj_names(&state.names.steps),
            parts: sdfj_names(&state.names.parts),
            clips: sdfj_names(&state.names.clips),
        },
    };

    SdfjFile {
        version: SdfjVersion,
        main: SdfjMain { runtime_state },
    }
}

/// A names table as a document holds it.
fn sdfj_names<TBrand>(names: &[(String, U32Id<TBrand>)]) -> SdfjMap<u32> {
    SdfjMap::new(
        names
            .iter()
            .map(|(name, named_id)| SdfjMapEntry {
                key: name.clone(),
                value: wire_index(*named_id),
            })
            .collect(),
    )
}

/// The wire index of `id`.
fn wire_index<TBrand>(id: U32Id<TBrand>) -> u32 {
    id.to_u32()
}

/// The wire indices of `ids`.
fn wire_indices<TBrand>(ids: &[U32Id<TBrand>]) -> Vec<u32> {
    ids.iter().map(|&id| wire_index(id)).collect()
}

fn wire_frame(frame: usize) -> u32 {
    u32::try_from(frame).expect("a flipbook's frames are distinct u32 ids, so its frames fit a u32")
}

/// A 3D shape as a document holds it.
fn sdfj_shape3d_from_sdf_shape3d(shape: &SdfShape3d) -> SdfjShape3d {
    match shape {
        SdfShape3d::Bend {
            shape_id,
            along,
            toward,
            radius,
            pivot,
        } => SdfjShape3d::Bend {
            shape: wire_index(*shape_id),
            along: sdfj_axis_from_ty_axis3(*along),
            toward: sdfj_side_from_sdf_side(*toward),
            radius: *radius,
            pivot: pivot.to_array(),
        },

        SdfShape3d::Box { min, max, round } => SdfjShape3d::Box {
            min: min.to_array(),
            max: max.to_array(),
            round: *round,
        },

        SdfShape3d::BoxFrame {
            min,
            max,
            thickness,
        } => SdfjShape3d::BoxFrame {
            min: min.to_array(),
            max: max.to_array(),
            thickness: *thickness,
        },

        SdfShape3d::Capsule { a, b, radius } => SdfjShape3d::Capsule {
            a: a.to_array(),
            b: b.to_array(),
            radius: *radius,
        },

        SdfShape3d::Cone {
            a,
            b,
            radius_a,
            radius_b,
        } => SdfjShape3d::Cone {
            a: a.to_array(),
            b: b.to_array(),
            radius_a: *radius_a,
            radius_b: *radius_b,
        },

        SdfShape3d::Cylinder {
            a,
            b,
            radius,
            round,
        } => SdfjShape3d::Cylinder {
            a: a.to_array(),
            b: b.to_array(),
            radius: *radius,
            round: *round,
        },

        SdfShape3d::Displace {
            shape_id,
            amplitude,
            scale,
            octaves,
            seed,
        } => SdfjShape3d::Displace {
            shape: wire_index(*shape_id),
            amplitude: *amplitude,
            scale: *scale,
            octaves: *octaves,
            seed: *seed,
        },

        SdfShape3d::Elongate {
            shape_id,
            lengths,
            center,
        } => SdfjShape3d::Elongate {
            shape: wire_index(*shape_id),
            lengths: lengths.to_array(),
            center: center.to_array(),
        },

        SdfShape3d::Ellipsoid { center, radii } => SdfjShape3d::Ellipsoid {
            center: center.to_array(),
            radii: radii.to_array(),
        },

        SdfShape3d::Extrude {
            profile_id,
            axis,
            from,
            to,
        } => SdfjShape3d::Extrude {
            profile: wire_index(*profile_id),
            axis: sdfj_axis_from_ty_axis3(*axis),
            from: *from,
            to: *to,
        },

        SdfShape3d::HalfSpace { side, at } => SdfjShape3d::HalfSpace {
            side: sdfj_side_from_sdf_side(*side),
            at: *at,
        },

        SdfShape3d::Intersect { shape_ids } => SdfjShape3d::Intersect {
            shapes: wire_indices(shape_ids),
        },

        SdfShape3d::Lathe {
            points,
            axis,
            center,
        } => SdfjShape3d::Lathe {
            points: points.iter().map(TyVector2F64::to_array).collect(),
            axis: sdfj_axis_from_ty_axis3(*axis),
            center: center.to_array(),
        },

        SdfShape3d::Mirror {
            shape_id,
            axes,
            center,
        } => SdfjShape3d::Mirror {
            shape: wire_index(*shape_id),
            axes: sdfj_axes3d_from_sdf_axes3d(*axes),
            center: center.to_array(),
        },

        SdfShape3d::Octahedron { center, radius } => SdfjShape3d::Octahedron {
            center: center.to_array(),
            radius: *radius,
        },

        SdfShape3d::Offset { shape_id, distance } => SdfjShape3d::Offset {
            shape: wire_index(*shape_id),
            distance: *distance,
        },

        SdfShape3d::Orient {
            shape_id,
            from,
            to,
            pivot,
        } => SdfjShape3d::Orient {
            shape: wire_index(*shape_id),
            from: from.to_array(),
            to: to.to_array(),
            pivot: pivot.to_array(),
        },

        SdfShape3d::Pyramid {
            base_center,
            width,
            height,
        } => SdfjShape3d::Pyramid {
            base_center: base_center.to_array(),
            width: *width,
            height: *height,
        },

        SdfShape3d::Repeat {
            shape_id,
            step,
            count,
        } => SdfjShape3d::Repeat {
            shape: wire_index(*shape_id),
            step: step.to_array(),
            count: *count,
        },

        SdfShape3d::RepeatPolar {
            shape_id,
            axis,
            count,
            center,
        } => SdfjShape3d::RepeatPolar {
            shape: wire_index(*shape_id),
            axis: sdfj_axis_from_ty_axis3(*axis),
            count: *count,
            center: center.to_array(),
        },

        SdfShape3d::Revolve {
            profile_id,
            axis,
            center,
        } => SdfjShape3d::Revolve {
            profile: wire_index(*profile_id),
            axis: sdfj_axis_from_ty_axis3(*axis),
            center: center.to_array(),
        },

        SdfShape3d::Rotate {
            shape_id,
            axis,
            degrees,
            pivot,
        } => SdfjShape3d::Rotate {
            shape: wire_index(*shape_id),
            axis: sdfj_axis_from_ty_axis3(*axis),
            degrees: *degrees,
            pivot: pivot.to_array(),
        },

        SdfShape3d::RoundCone {
            a,
            b,
            radius_a,
            radius_b,
        } => SdfjShape3d::RoundCone {
            a: a.to_array(),
            b: b.to_array(),
            radius_a: *radius_a,
            radius_b: *radius_b,
        },

        SdfShape3d::Scale {
            shape_id,
            factor,
            pivot,
        } => SdfjShape3d::Scale {
            shape: wire_index(*shape_id),
            factor: factor.to_array(),
            pivot: pivot.to_array(),
        },

        SdfShape3d::Shell {
            shape_id,
            thickness,
        } => SdfjShape3d::Shell {
            shape: wire_index(*shape_id),
            thickness: *thickness,
        },

        SdfShape3d::SmoothIntersect { radius, shape_ids } => SdfjShape3d::SmoothIntersect {
            radius: *radius,
            shapes: wire_indices(shape_ids),
        },

        SdfShape3d::SmoothSubtract {
            radius,
            base_id,
            cutter_ids,
        } => SdfjShape3d::SmoothSubtract {
            radius: *radius,
            base: wire_index(*base_id),
            cutters: wire_indices(cutter_ids),
        },

        SdfShape3d::SmoothUnion { radius, shape_ids } => SdfjShape3d::SmoothUnion {
            radius: *radius,
            shapes: wire_indices(shape_ids),
        },

        SdfShape3d::Sphere { center, radius } => SdfjShape3d::Sphere {
            center: center.to_array(),
            radius: *radius,
        },

        SdfShape3d::Subtract {
            base_id,
            cutter_ids,
        } => SdfjShape3d::Subtract {
            base: wire_index(*base_id),
            cutters: wire_indices(cutter_ids),
        },

        SdfShape3d::Sweep {
            profile_id,
            points,
            scales,
            up,
        } => SdfjShape3d::Sweep {
            profile: wire_index(*profile_id),
            points: points.iter().map(TyVector3F64::to_array).collect(),
            scales: scales.clone(),
            up: up.to_array(),
        },

        SdfShape3d::Torus {
            center,
            ring_radius,
            tube_radius,
            axis,
            ring,
        } => SdfjShape3d::Torus {
            center: center.to_array(),
            ring_radius: *ring_radius,
            tube_radius: *tube_radius,
            axis: sdfj_axis_from_ty_axis3(*axis),
            ring: match ring {
                SdfTorusRing::Arc { from, to } => SdfjTorusRing::Arc {
                    from: *from,
                    to: *to,
                },

                SdfTorusRing::Full => SdfjTorusRing::Full {},
            },
        },

        SdfShape3d::Translate { shape_id, offset } => SdfjShape3d::Translate {
            shape: wire_index(*shape_id),
            offset: offset.to_array(),
        },

        SdfShape3d::Twist {
            shape_id,
            axis,
            degrees_per_meter,
            center,
        } => SdfjShape3d::Twist {
            shape: wire_index(*shape_id),
            axis: sdfj_axis_from_ty_axis3(*axis),
            degrees_per_meter: *degrees_per_meter,
            center: center.to_array(),
        },

        SdfShape3d::Union { shape_ids } => SdfjShape3d::Union {
            shapes: wire_indices(shape_ids),
        },
    }
}

/// A 2D shape as a document holds it.
fn sdfj_shape2d_from_sdf_shape2d(shape: &SdfShape2d) -> SdfjShape2d {
    match shape {
        SdfShape2d::Arc {
            center,
            radius,
            from_degrees,
            to_degrees,
            width,
            caps,
        } => SdfjShape2d::Arc {
            center: center.to_array(),
            radius: *radius,
            from_degrees: *from_degrees,
            to_degrees: *to_degrees,
            width: *width,
            caps: sdfj_caps_from_sdf_caps(*caps),
        },

        SdfShape2d::Arch { min, max } => SdfjShape2d::Arch {
            min: min.to_array(),
            max: max.to_array(),
        },

        SdfShape2d::Circle { center, radius } => SdfjShape2d::Circle {
            center: center.to_array(),
            radius: *radius,
        },

        SdfShape2d::Ellipse { center, radii } => SdfjShape2d::Ellipse {
            center: center.to_array(),
            radii: radii.to_array(),
        },

        SdfShape2d::Intersect { shape_ids } => SdfjShape2d::Intersect {
            shapes: wire_indices(shape_ids),
        },

        SdfShape2d::Mirror {
            shape_id,
            axes,
            center,
        } => SdfjShape2d::Mirror {
            shape: wire_index(*shape_id),
            axes: sdfj_axes2d_from_sdf_axes2d(*axes),
            center: center.to_array(),
        },

        SdfShape2d::Ngon {
            center,
            sides,
            radius,
        } => SdfjShape2d::Ngon {
            center: center.to_array(),
            sides: *sides,
            radius: *radius,
        },

        SdfShape2d::Offset { shape_id, distance } => SdfjShape2d::Offset {
            shape: wire_index(*shape_id),
            distance: *distance,
        },

        SdfShape2d::Polygon { points } => SdfjShape2d::Polygon {
            points: points.iter().map(TyVector2F64::to_array).collect(),
        },

        SdfShape2d::Polyline { points, width } => SdfjShape2d::Polyline {
            points: points.iter().map(TyVector2F64::to_array).collect(),
            width: *width,
        },

        SdfShape2d::Rect { min, max, corners } => SdfjShape2d::Rect {
            min: min.to_array(),
            max: max.to_array(),
            corners: match corners {
                SdfRectCorners::Chamfer { leg } => SdfjRectCorners::Chamfer { leg: *leg },
                SdfRectCorners::Round { radius } => SdfjRectCorners::Round { radius: *radius },
            },
        },

        SdfShape2d::Repeat {
            shape_id,
            step,
            count,
        } => SdfjShape2d::Repeat {
            shape: wire_index(*shape_id),
            step: step.to_array(),
            count: *count,
        },

        SdfShape2d::RepeatPolar {
            shape_id,
            count,
            center,
        } => SdfjShape2d::RepeatPolar {
            shape: wire_index(*shape_id),
            count: *count,
            center: center.to_array(),
        },

        SdfShape2d::Rotate {
            shape_id,
            degrees,
            pivot,
        } => SdfjShape2d::Rotate {
            shape: wire_index(*shape_id),
            degrees: *degrees,
            pivot: pivot.to_array(),
        },

        SdfShape2d::Scale {
            shape_id,
            factor,
            pivot,
        } => SdfjShape2d::Scale {
            shape: wire_index(*shape_id),
            factor: factor.to_array(),
            pivot: pivot.to_array(),
        },

        SdfShape2d::Sector {
            center,
            radius,
            from_degrees,
            to_degrees,
        } => SdfjShape2d::Sector {
            center: center.to_array(),
            radius: *radius,
            from_degrees: *from_degrees,
            to_degrees: *to_degrees,
        },

        SdfShape2d::Shell {
            shape_id,
            thickness,
        } => SdfjShape2d::Shell {
            shape: wire_index(*shape_id),
            thickness: *thickness,
        },

        SdfShape2d::SmoothIntersect { radius, shape_ids } => SdfjShape2d::SmoothIntersect {
            radius: *radius,
            shapes: wire_indices(shape_ids),
        },

        SdfShape2d::SmoothSubtract {
            radius,
            base_id,
            cutter_ids,
        } => SdfjShape2d::SmoothSubtract {
            radius: *radius,
            base: wire_index(*base_id),
            cutters: wire_indices(cutter_ids),
        },

        SdfShape2d::SmoothUnion { radius, shape_ids } => SdfjShape2d::SmoothUnion {
            radius: *radius,
            shapes: wire_indices(shape_ids),
        },

        SdfShape2d::Spline { points, curve } => SdfjShape2d::Spline {
            points: points.iter().map(TyVector2F64::to_array).collect(),
            curve: match curve {
                SdfSplineCurve::Closed => SdfjSplineCurve::Closed {},
                SdfSplineCurve::Open { width } => SdfjSplineCurve::Open { width: *width },
            },
        },

        SdfShape2d::Star {
            center,
            points,
            outer_radius,
            inner_radius,
        } => SdfjShape2d::Star {
            center: center.to_array(),
            points: *points,
            outer_radius: *outer_radius,
            inner_radius: *inner_radius,
        },

        SdfShape2d::Subtract {
            base_id,
            cutter_ids,
        } => SdfjShape2d::Subtract {
            base: wire_index(*base_id),
            cutters: wire_indices(cutter_ids),
        },

        SdfShape2d::Text {
            font_id,
            string,
            size,
            align,
        } => SdfjShape2d::Text {
            font: wire_index(*font_id),
            string: string.clone(),
            size: *size,
            align: sdfj_text_align_from_sdf_text_align(*align),
        },

        SdfShape2d::Translate { shape_id, offset } => SdfjShape2d::Translate {
            shape: wire_index(*shape_id),
            offset: offset.to_array(),
        },

        SdfShape2d::Union { shape_ids } => SdfjShape2d::Union {
            shapes: wire_indices(shape_ids),
        },

        SdfShape2d::Vesica { a, b, width } => SdfjShape2d::Vesica {
            a: a.to_array(),
            b: b.to_array(),
            width: *width,
        },
    }
}

/// A material as a document holds it.
fn sdfj_material_from_sdf_material(material: &SdfMaterial) -> SdfjMaterial {
    match material {
        SdfMaterial::Material { properties } => SdfjMaterial::Material {
            properties: SdfjMap::new(
                properties
                    .iter()
                    .map(|property| SdfjMapEntry {
                        key: property.name.clone(),
                        value: sdfj_property_value_from_sdf_property_value(&property.value),
                    })
                    .collect(),
            ),
        },

        SdfMaterial::Shade { shades_id, index } => SdfjMaterial::Shade {
            shades: wire_index(*shades_id),
            index: *index,
        },
    }
}

/// A property value as a document holds it.
fn sdfj_property_value_from_sdf_property_value(value: &SdfPropertyValue) -> SdfjPropertyValue {
    match value {
        SdfPropertyValue::Bool(bool) => SdfjPropertyValue::Bool(*bool),

        SdfPropertyValue::Float(number) => SdfjPropertyValue::Float(*number),

        SdfPropertyValue::Int(number) => SdfjPropertyValue::Int(*number),

        SdfPropertyValue::Json(value) => SdfjPropertyValue::Json(sdfj_value_from_sdf_value(value)),

        SdfPropertyValue::String(text) => SdfjPropertyValue::String(text.clone()),

        SdfPropertyValue::Vec2Float(numbers) => SdfjPropertyValue::Vec2Float(*numbers),

        SdfPropertyValue::Vec2Int(numbers) => SdfjPropertyValue::Vec2Int(*numbers),

        SdfPropertyValue::Vec3Float(numbers) => SdfjPropertyValue::Vec3Float(*numbers),

        SdfPropertyValue::Vec3Int(numbers) => SdfjPropertyValue::Vec3Int(*numbers),

        SdfPropertyValue::Vec4Float(numbers) => SdfjPropertyValue::Vec4Float(*numbers),

        SdfPropertyValue::Vec4Int(numbers) => SdfjPropertyValue::Vec4Int(*numbers),
    }
}

/// A `json` value as a document holds it.
fn sdfj_value_from_sdf_value(value: &SdfValue) -> SdfjValue {
    match value {
        SdfValue::Array(values) => {
            SdfjValue::Array(values.iter().map(sdfj_value_from_sdf_value).collect())
        }

        SdfValue::Bool(bool) => SdfjValue::Bool(*bool),

        SdfValue::Null => SdfjValue::Null,

        SdfValue::Number(number) => SdfjValue::Number(*number),

        SdfValue::Object(map) => SdfjValue::Object(sdfj_map_from_sdf_map(map)),

        SdfValue::Text(text) => SdfjValue::Text(text.clone()),
    }
}

/// A `json` object as a document holds it.
fn sdfj_map_from_sdf_map(map: &SdfMap) -> SdfjMap {
    SdfjMap::new(
        map.entries()
            .iter()
            .map(|entry| SdfjMapEntry {
                key: entry.key.clone(),
                value: sdfj_value_from_sdf_value(&entry.value),
            })
            .collect(),
    )
}

/// A shades entry as a document holds it.
fn sdfj_shades_from_sdf_shades(shades: &SdfShades) -> SdfjShades {
    SdfjShades {
        base: wire_index(shades.base_id),
        color: shades.color.clone(),
        count: shades.count,
        spread: shades.spread,
    }
}

/// A pattern as a document holds it.
fn sdfj_pattern_from_sdf_pattern(pattern: &SdfPattern) -> SdfjPattern {
    match pattern {
        SdfPattern::Bands {
            material_ids,
            axis,
            period,
            warp,
            seed,
        } => SdfjPattern::Bands {
            materials: wire_indices(material_ids),
            axis: sdfj_axis_from_ty_axis3(*axis),
            period: *period,
            warp: *warp,
            seed: *seed,
        },

        SdfPattern::Bricks {
            material_ids,
            length,
            height,
            axis,
            seed,
            border,
        } => SdfjPattern::Bricks {
            materials: wire_indices(material_ids),
            length: *length,
            height: *height,
            axis: sdfj_axis_from_ty_axis3(*axis),
            seed: *seed,
            border: sdfj_border_from_sdf_border(*border),
        },

        SdfPattern::Cells {
            material_ids,
            size,
            seed,
            border,
        } => SdfjPattern::Cells {
            materials: wire_indices(material_ids),
            size: *size,
            seed: *seed,
            border: sdfj_border_from_sdf_border(*border),
        },

        SdfPattern::Checker { material_ids, size } => SdfjPattern::Checker {
            materials: wire_indices(material_ids),
            size: *size,
        },

        SdfPattern::Gradient {
            material_ids,
            axis,
            from,
            to,
            warp,
            seed,
        } => SdfjPattern::Gradient {
            materials: wire_indices(material_ids),
            axis: sdfj_axis_from_ty_axis3(*axis),
            from: *from,
            to: *to,
            warp: *warp,
            seed: *seed,
        },

        SdfPattern::Grain {
            material_ids,
            axis,
            period,
            warp,
            seed,
        } => SdfjPattern::Grain {
            materials: wire_indices(material_ids),
            axis: sdfj_axis_from_ty_axis3(*axis),
            period: *period,
            warp: *warp,
            seed: *seed,
        },

        SdfPattern::Noise {
            material_ids,
            scale,
            octaves,
            seed,
        } => SdfjPattern::Noise {
            materials: wire_indices(material_ids),
            scale: *scale,
            octaves: *octaves,
            seed: *seed,
        },

        SdfPattern::Speckle {
            base_id,
            accent_ids,
            size,
            density,
            seed,
        } => SdfjPattern::Speckle {
            base: wire_index(*base_id),
            accents: wire_indices(accent_ids),
            size: *size,
            density: *density,
            seed: *seed,
        },
    }
}

/// A step as a document holds it.
fn sdfj_step_from_sdf_step(step: &SdfStep) -> SdfjStep {
    match step {
        SdfStep::Add {
            name,
            shape_id,
            material,
        } => SdfjStep::Add {
            name: name.clone(),
            shape: wire_index(*shape_id),
            material: sdfj_step_material_from_sdf_step_material(*material),
        },

        SdfStep::Carve { name, shape_id } => SdfjStep::Carve {
            name: name.clone(),
            shape: wire_index(*shape_id),
        },

        SdfStep::Coat {
            name,
            material,
            sides,
            depth,
            slope,
            within,
            onto,
        } => SdfjStep::Coat {
            name: name.clone(),
            material: sdfj_step_material_from_sdf_step_material(*material),
            sides: sides.iter().copied().map(sdfj_side_from_sdf_side).collect(),
            depth: *depth,
            slope: *slope,
            within: match within {
                SdfStepWithin::Anywhere => SdfjStepWithin::Anywhere {},

                SdfStepWithin::Shape(shape_id) => SdfjStepWithin::Shape {
                    shape: wire_index(*shape_id),
                },
            },
            onto: sdfj_step_onto_from_sdf_step_onto(onto),
        },

        SdfStep::Paint {
            name,
            shape_id,
            material,
            onto,
        } => SdfjStep::Paint {
            name: name.clone(),
            shape: wire_index(*shape_id),
            material: sdfj_step_material_from_sdf_step_material(*material),
            onto: sdfj_step_onto_from_sdf_step_onto(onto),
        },

        SdfStep::Set {
            name,
            points,
            size,
            material,
        } => SdfjStep::Set {
            name: name.clone(),
            points: points.iter().map(TyVector3F64::to_array).collect(),
            size: *size,
            material: sdfj_step_material_from_sdf_step_material(*material),
        },
    }
}

fn sdfj_step_material_from_sdf_step_material(material: SdfStepMaterial) -> SdfjStepMaterial {
    match material {
        SdfStepMaterial::Material(material_id) => SdfjStepMaterial::Material {
            material: wire_index(material_id),
        },

        SdfStepMaterial::Pattern(pattern_id) => SdfjStepMaterial::Pattern {
            pattern: wire_index(pattern_id),
        },
    }
}

fn sdfj_step_onto_from_sdf_step_onto(onto: &SdfStepOnto) -> SdfjStepOnto {
    match onto {
        SdfStepOnto::All => SdfjStepOnto::All {},

        SdfStepOnto::Steps(step_ids) => SdfjStepOnto::Steps {
            steps: wire_indices(step_ids),
        },
    }
}

fn sdfj_border_from_sdf_border(border: SdfBorder) -> SdfjBorder {
    match border {
        SdfBorder::None => SdfjBorder::None {},

        SdfBorder::Seam { material_id, width } => SdfjBorder::Seam {
            material: wire_index(material_id),
            width,
        },
    }
}

/// An object as a document holds it.
fn sdfj_object_from_sdf_object(object: &SdfObject) -> SdfjObject {
    SdfjObject {
        name: object.name.clone(),
        steps: wire_indices(&object.step_ids),
    }
}

/// A node as a document holds it.
fn sdfj_hierarchy_node_from_sdf_hierarchy_node(node: &SdfHierarchyNode) -> SdfjHierarchyNode {
    let name = node.name.clone();
    let pivot = node.pivot.to_array();
    let offset = node.offset.to_array();
    let rotation = sdfj_rotation_from_sdf_rotation(&node.rotation);

    match &node.kind {
        SdfHierarchyNodeKind::Node {
            joint,
            child_object_ids,
            child_node_ids,
        } => SdfjHierarchyNode::Node {
            name,
            pivot,
            offset,
            rotation,
            joint: *joint,
            child_objects: wire_indices(child_object_ids),
            child_nodes: wire_indices(child_node_ids),
        },

        SdfHierarchyNodeKind::Flipbook {
            rest_frame,
            frame_ids,
        } => SdfjHierarchyNode::Flipbook {
            name,
            pivot,
            offset,
            rotation,
            rest_frame: wire_frame(*rest_frame),
            frames: wire_indices(frame_ids),
        },
    }
}

/// A rotation list as a document holds it.
fn sdfj_rotation_from_sdf_rotation(rotation: &[SdfAxisRotation]) -> Vec<SdfjAxisRotation> {
    rotation
        .iter()
        .map(|axis_rotation| SdfjAxisRotation {
            axis: sdfj_axis_from_ty_axis3(axis_rotation.axis),
            degrees: axis_rotation.degrees,
        })
        .collect()
}

/// A clip as a document holds it.
fn sdfj_clip_from_sdf_clip(clip: &SdfClip) -> SdfjClip {
    SdfjClip {
        name: clip.name.clone(),
        rigid_tracks: clip
            .rigid_tracks
            .iter()
            .map(sdfj_rigid_track_from_sdf_rigid_track)
            .collect(),
        flipbook_tracks: clip
            .flipbook_tracks
            .iter()
            .map(sdfj_flipbook_track_from_sdf_flipbook_track)
            .collect(),
        palette_tracks: clip
            .palette_tracks
            .iter()
            .map(sdfj_palette_track_from_sdf_palette_track)
            .collect(),
    }
}

/// A rigid track as a document holds it.
fn sdfj_rigid_track_from_sdf_rigid_track(track: &SdfRigidTrack) -> SdfjRigidTrack {
    let node = wire_index(track.node_id);
    let interpolation = sdfj_interpolation_from_sdf_interpolation(track.interpolation);
    let times = track.times.clone();

    match &track.values {
        SdfRigidTrackValues::Offset(offsets) => SdfjRigidTrack::Offset {
            node,
            interpolation,
            times,
            values: offsets.iter().map(|offset| offset.to_array()).collect(),
        },

        SdfRigidTrackValues::Rotation(values) => SdfjRigidTrack::Rotation {
            node,
            interpolation,
            times,
            values: values
                .iter()
                .map(|value| match value {
                    SdfRotationTrackValue::Rotation(rotation) => {
                        SdfjRotationTrackValue::Rotation(sdfj_rotation_from_sdf_rotation(rotation))
                    }

                    SdfRotationTrackValue::AngularVelocity(velocity) => {
                        SdfjRotationTrackValue::AngularVelocity(velocity.to_array())
                    }
                })
                .collect(),
        },
    }
}

/// A flipbook track as a document holds it.
fn sdfj_flipbook_track_from_sdf_flipbook_track(track: &SdfFlipbookTrack) -> SdfjFlipbookTrack {
    SdfjFlipbookTrack {
        node: wire_index(track.node_id),
        times: track.times.clone(),
        frames: track.frames.iter().copied().map(wire_frame).collect(),
    }
}

/// A palette track as a document holds it.
fn sdfj_palette_track_from_sdf_palette_track(track: &SdfPaletteTrack) -> SdfjPaletteTrack {
    SdfjPaletteTrack {
        material: wire_index(track.material_id),
        property: track.property.clone(),
        interpolation: sdfj_interpolation_from_sdf_interpolation(track.interpolation),
        times: track.times.clone(),
        values: track
            .values
            .iter()
            .map(sdfj_palette_track_value_from_sdf_palette_track_value)
            .collect(),
    }
}

/// A palette track value as a document holds it.
fn sdfj_palette_track_value_from_sdf_palette_track_value(
    value: &SdfPaletteTrackValue,
) -> SdfjPaletteTrackValue {
    match value {
        SdfPaletteTrackValue::Array(values) => SdfjPaletteTrackValue::Array(
            values
                .iter()
                .map(sdfj_palette_track_value_from_sdf_palette_track_value)
                .collect(),
        ),

        SdfPaletteTrackValue::Bool(bool) => SdfjPaletteTrackValue::Bool(*bool),

        SdfPaletteTrackValue::Float(number) => SdfjPaletteTrackValue::Float(*number),

        SdfPaletteTrackValue::Int(number) => SdfjPaletteTrackValue::Int(*number),

        SdfPaletteTrackValue::Null => SdfjPaletteTrackValue::Null,

        SdfPaletteTrackValue::Object(map) => {
            SdfjPaletteTrackValue::Object(sdfj_map_from_sdf_map(map))
        }

        SdfPaletteTrackValue::Text(text) => SdfjPaletteTrackValue::Text(text.clone()),
    }
}

/// An interpolation as a document holds it.
fn sdfj_interpolation_from_sdf_interpolation(interpolation: SdfInterpolation) -> SdfjInterpolation {
    match interpolation {
        SdfInterpolation::Step => SdfjInterpolation::Step,
        SdfInterpolation::Linear => SdfjInterpolation::Linear,
        SdfInterpolation::CubicSpline => SdfjInterpolation::CubicSpline,
    }
}

/// An axis as a document holds it.
fn sdfj_axis_from_ty_axis3(axis: TyAxis3) -> SdfjAxis {
    match axis {
        TyAxis3::X => SdfjAxis::X,
        TyAxis3::Y => SdfjAxis::Y,
        TyAxis3::Z => SdfjAxis::Z,
    }
}

/// 2D mirror axes as a document holds them.
fn sdfj_axes2d_from_sdf_axes2d(axes: SdfAxes2d) -> SdfjAxes2d {
    match axes {
        SdfAxes2d::U => SdfjAxes2d::U,
        SdfAxes2d::Uv => SdfjAxes2d::Uv,
        SdfAxes2d::V => SdfjAxes2d::V,
    }
}

/// 3D mirror axes as a document holds them.
fn sdfj_axes3d_from_sdf_axes3d(axes: SdfAxes3d) -> SdfjAxes3d {
    match axes {
        SdfAxes3d::X => SdfjAxes3d::X,
        SdfAxes3d::Xy => SdfjAxes3d::Xy,
        SdfAxes3d::Xyz => SdfjAxes3d::Xyz,
        SdfAxes3d::Xz => SdfjAxes3d::Xz,
        SdfAxes3d::Y => SdfjAxes3d::Y,
        SdfAxes3d::Yz => SdfjAxes3d::Yz,
        SdfAxes3d::Z => SdfjAxes3d::Z,
    }
}

/// A font as a document holds it.
fn sdfj_font_from_sdf_font(font: &SdfFont) -> SdfjFont {
    match font {
        SdfFont::Embedded { name, data } => SdfjFont::Embedded {
            name: name.clone(),
            data: sdfj_font_data_from_sdf_font_data(data),
        },

        SdfFont::File { name, path } => SdfjFont::File {
            name: name.clone(),
            path: path.clone(),
        },

        SdfFont::Installed { name, font } => SdfjFont::Installed {
            name: name.clone(),
            font: font.clone(),
        },
    }
}

/// Writes the glyphs and kerning in character order.
fn sdfj_font_data_from_sdf_font_data(data: &SdfFontData) -> SdfjFontData {
    SdfjFontData {
        units_per_em: data.units_per_em,
        cap_height: data.cap_height,
        glyphs: SdfjMap::new(
            data.glyphs
                .iter()
                .map(|(character, glyph)| SdfjMapEntry {
                    key: character.to_string(),
                    value: sdfj_glyph_from_sdf_glyph(glyph),
                })
                .collect(),
        ),
        kerning: SdfjMap::new(
            data.kerning
                .iter()
                .map(|(&(first, second), &value)| SdfjMapEntry {
                    key: format!("{first}{second}"),
                    value,
                })
                .collect(),
        ),
    }
}

fn sdfj_glyph_from_sdf_glyph(glyph: &SdfGlyph) -> SdfjGlyph {
    SdfjGlyph {
        advance: glyph.advance,
        contours: glyph
            .contours
            .iter()
            .map(sdfj_glyph_contour_from_sdf_glyph_contour)
            .collect(),
    }
}

fn sdfj_glyph_contour_from_sdf_glyph_contour(contour: &SdfGlyphContour) -> SdfjGlyphContour {
    SdfjGlyphContour {
        start: contour.start.to_array(),
        segments: contour
            .segments
            .iter()
            .map(|segment| match segment {
                SdfGlyphSegment::Cubic {
                    control1,
                    control2,
                    to,
                } => SdfjGlyphSegment::Cubic {
                    control1: control1.to_array(),
                    control2: control2.to_array(),
                    to: to.to_array(),
                },

                SdfGlyphSegment::Line { to } => SdfjGlyphSegment::Line { to: to.to_array() },

                SdfGlyphSegment::Quadratic { control, to } => SdfjGlyphSegment::Quadratic {
                    control: control.to_array(),
                    to: to.to_array(),
                },
            })
            .collect(),
    }
}

/// A text alignment as a document holds it.
fn sdfj_text_align_from_sdf_text_align(align: SdfTextAlign) -> SdfjTextAlign {
    match align {
        SdfTextAlign::Center => SdfjTextAlign::Center,
        SdfTextAlign::End => SdfjTextAlign::End,
        SdfTextAlign::Start => SdfjTextAlign::Start,
    }
}

/// Arc caps as a document holds them.
fn sdfj_caps_from_sdf_caps(caps: SdfCaps) -> SdfjCaps {
    match caps {
        SdfCaps::Flat => SdfjCaps::Flat,
        SdfCaps::Round => SdfjCaps::Round,
    }
}

/// A side as a document holds it.
fn sdfj_side_from_sdf_side(side: SdfSide) -> SdfjSide {
    match side {
        SdfSide::NegativeX => SdfjSide::NegativeX,
        SdfSide::NegativeY => SdfjSide::NegativeY,
        SdfSide::NegativeZ => SdfjSide::NegativeZ,
        SdfSide::PositiveX => SdfjSide::PositiveX,
        SdfSide::PositiveY => SdfjSide::PositiveY,
        SdfSide::PositiveZ => SdfjSide::PositiveZ,
    }
}
