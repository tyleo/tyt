use crate::{
    BSdfClip, BSdfFont, BSdfHierarchyNode, BSdfMaterial, BSdfObject, BSdfPattern, BSdfShades,
    BSdfShape2d, BSdfShape3d, BSdfStep, Error, Result, SdfBorder, SdfClip, SdfEntryId, SdfFont,
    SdfGlyphSegment, SdfHierarchyNode, SdfHierarchyNodeKind, SdfInterpolation, SdfMap, SdfMaterial,
    SdfNames, SdfObject, SdfPaletteTrackValue, SdfPattern, SdfPropertyValue, SdfRectCorners,
    SdfRigidTrackValues, SdfRotationTrackValue, SdfShades, SdfShape2d, SdfShape3d, SdfSplineCurve,
    SdfStep, SdfStepMaterial, SdfTorusRing, SdfTrackIndex, SdfValue,
};
use branded_id::{IdVec, IteratorExt, U32Id, UsizeId};
use std::{collections::HashSet, iter};
use ty_math::{TyVector2F64, TyVector3F64};

/// A model's tables, whose entries reference each other by id.
/// [`validate`](SdfState::validate) checks every reference.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdfState {
    /// The 3D shapes.
    pub shapes3d: IdVec<BSdfShape3d, SdfShape3d>,

    /// The 2D shapes.
    pub shapes2d: IdVec<BSdfShape2d, SdfShape2d>,

    /// The fonts.
    pub fonts: IdVec<BSdfFont, SdfFont>,

    /// The materials.
    pub materials: IdVec<BSdfMaterial, SdfMaterial>,

    /// The `shades` calls.
    pub shades: IdVec<BSdfShades, SdfShades>,

    /// The patterns.
    pub patterns: IdVec<BSdfPattern, SdfPattern>,

    /// The steps.
    pub steps: IdVec<BSdfStep, SdfStep>,

    /// The parts' objects.
    pub objects: IdVec<BSdfObject, SdfObject>,

    /// The parts' nodes.
    pub hierarchy_nodes: IdVec<BSdfHierarchyNode, SdfHierarchyNode>,

    /// The nodes at the top of the hierarchy.
    pub root_hierarchy_node_ids: Vec<U32Id<BSdfHierarchyNode>>,

    /// The clips.
    pub clips: IdVec<BSdfClip, SdfClip>,

    /// The names a model reads the entries by when the document serves as a
    /// library.
    pub names: SdfNames,
}

impl SdfState {
    /// Checks the rules a document follows. Each [`Error`] variant reports one
    /// rule.
    pub fn validate(&self) -> Result<()> {
        for (table, length) in [
            ("shapes3d", self.shapes3d.len()),
            ("shapes2d", self.shapes2d.len()),
            ("fonts", self.fonts.len()),
            ("materials", self.materials.len()),
            ("shades", self.shades.len()),
            ("patterns", self.patterns.len()),
            ("steps", self.steps.len()),
            ("objects", self.objects.len()),
            ("nodes", self.hierarchy_nodes.len()),
            ("animations", self.clips.len()),
        ] {
            if u32::try_from(length).is_err() {
                return Err(Error::TooManyEntries { table, length });
            }
        }

        for (shape3d_id, shape) in self.shapes3d.iter().enumerate_ids() {
            check_shape3d(&self.entry_check(SdfEntryId::Shape3d(shape3d_id)), shape)?;
        }

        for (shape2d_id, shape) in self.shapes2d.iter().enumerate_ids() {
            check_shape2d(&self.entry_check(SdfEntryId::Shape2d(shape2d_id)), shape)?;
        }

        for (font_id, font) in self.fonts.iter().enumerate_ids() {
            check_font(&self.entry_check(SdfEntryId::Font(font_id)), font)?;
        }

        // A shade compares its index against its shades entry's count, and the
        // shades therefore validate first.
        for (shades_id, shades) in self.shades.iter().enumerate_ids() {
            check_shades(&self.entry_check(SdfEntryId::Shades(shades_id)), shades)?;
        }

        for (material_id, material) in self.materials.iter().enumerate_ids() {
            check_material(
                &self.entry_check(SdfEntryId::Material(material_id)),
                material_id,
                material,
            )?;
        }

        for (pattern_id, pattern) in self.patterns.iter().enumerate_ids() {
            check_pattern(&self.entry_check(SdfEntryId::Pattern(pattern_id)), pattern)?;
        }

        for (step_id, step) in self.steps.iter().enumerate_ids() {
            check_step(&self.entry_check(SdfEntryId::Step(step_id)), step)?;
        }

        for (object_id, object) in self.objects.iter().enumerate_ids() {
            check_object(&self.entry_check(SdfEntryId::Object(object_id)), object)?;
        }

        for (node_id, node) in self.hierarchy_nodes.iter().enumerate_ids() {
            check_hierarchy_node(
                &self.entry_check(SdfEntryId::HierarchyNode(node_id)),
                node_id,
                node,
            )?;
        }

        let mut root_node_ids = HashSet::with_capacity(self.root_hierarchy_node_ids.len());

        for &node_id in &self.root_hierarchy_node_ids {
            if node_id.to_usize_id() >= self.hierarchy_nodes.end() {
                return Err(Error::RootNodeMissing { node_id });
            }

            if !root_node_ids.insert(node_id) {
                return Err(Error::RootNodeRepeated { node_id });
            }
        }

        for (parent_node_id, node) in self.hierarchy_nodes.iter().enumerate_ids() {
            if let Some(&node_id) = node
                .child_node_ids()
                .iter()
                .find(|node_id| root_node_ids.contains(node_id))
            {
                return Err(Error::RootNodeChild {
                    node_id,
                    parent_node_id,
                });
            }
        }

        for (clip_id, clip) in self.clips.iter().enumerate_ids() {
            check_clip(
                &self.entry_check(SdfEntryId::Clip(clip_id)),
                clip_id,
                clip,
                &root_node_ids,
            )?;
        }

        let names = &self.names;

        check_names(
            "shapes3d",
            &names.shapes3d,
            self.shapes3d.end(),
            SdfEntryId::Shape3d,
        )?;

        check_names(
            "shapes2d",
            &names.shapes2d,
            self.shapes2d.end(),
            SdfEntryId::Shape2d,
        )?;

        check_names(
            "materials",
            &names.materials,
            self.materials.end(),
            SdfEntryId::Material,
        )?;

        check_names(
            "patterns",
            &names.patterns,
            self.patterns.end(),
            SdfEntryId::Pattern,
        )?;

        check_names("steps", &names.steps, self.steps.end(), SdfEntryId::Step)?;

        check_names(
            "parts",
            &names.parts,
            self.hierarchy_nodes.end(),
            SdfEntryId::HierarchyNode,
        )?;

        check_names("clips", &names.clips, self.clips.end(), SdfEntryId::Clip)
    }

    /// The check of the entry at `entry_id`.
    fn entry_check(&self, entry_id: SdfEntryId) -> EntryCheck<'_> {
        EntryCheck {
            state: self,
            entry_id,
        }
    }
}

/// Checks the numbers and references of one entry.
struct EntryCheck<'a> {
    state: &'a SdfState,

    entry_id: SdfEntryId,
}

impl EntryCheck<'_> {
    /// Errors on a number that is not finite.
    fn numbers(&self, numbers: impl IntoIterator<Item = f64>) -> Result<()> {
        match numbers.into_iter().find(|number| !number.is_finite()) {
            Some(number) => Err(Error::NonFiniteNumber {
                entry_id: self.entry_id,
                number,
            }),

            None => Ok(()),
        }
    }

    /// Errors on a vector with a component that is not finite.
    fn vector2s(&self, vectors: impl IntoIterator<Item = TyVector2F64>) -> Result<()> {
        self.numbers(vectors.into_iter().flat_map(|vector| vector.to_array()))
    }

    /// Errors on a vector with a component that is not finite.
    fn vector3s(&self, vectors: impl IntoIterator<Item = TyVector3F64>) -> Result<()> {
        self.numbers(vectors.into_iter().flat_map(|vector| vector.to_array()))
    }

    /// Errors on a 3D shape that is not earlier in `shapes3d` when this entry
    /// is a 3D shape, or past the end of `shapes3d` otherwise.
    fn shape3d_ids(&self, shape3d_ids: impl IntoIterator<Item = U32Id<BSdfShape3d>>) -> Result<()> {
        let end_id = match self.entry_id {
            SdfEntryId::Shape3d(shape3d_id) => shape3d_id.to_usize_id(),
            _ => self.state.shapes3d.end(),
        };

        shape3d_ids.into_iter().try_for_each(|shape3d_id| {
            self.reference(SdfEntryId::Shape3d(shape3d_id), shape3d_id, end_id)
        })
    }

    /// Errors on a 2D shape that is not earlier in `shapes2d` when this entry
    /// is a 2D shape, or past the end of `shapes2d` otherwise.
    fn shape2d_ids(&self, shape2d_ids: impl IntoIterator<Item = U32Id<BSdfShape2d>>) -> Result<()> {
        let end_id = match self.entry_id {
            SdfEntryId::Shape2d(shape2d_id) => shape2d_id.to_usize_id(),
            _ => self.state.shapes2d.end(),
        };

        shape2d_ids.into_iter().try_for_each(|shape2d_id| {
            self.reference(SdfEntryId::Shape2d(shape2d_id), shape2d_id, end_id)
        })
    }

    /// Errors on a node that is not earlier in `nodes`.
    fn hierarchy_node_ids(
        &self,
        node_ids: impl IntoIterator<Item = U32Id<BSdfHierarchyNode>>,
    ) -> Result<()> {
        let end_id = match self.entry_id {
            SdfEntryId::HierarchyNode(node_id) => node_id.to_usize_id(),
            _ => self.state.hierarchy_nodes.end(),
        };

        node_ids.into_iter().try_for_each(|node_id| {
            self.reference(SdfEntryId::HierarchyNode(node_id), node_id, end_id)
        })
    }

    /// Errors on a font past the end of `fonts`.
    fn font_ids(&self, font_ids: impl IntoIterator<Item = U32Id<BSdfFont>>) -> Result<()> {
        font_ids.into_iter().try_for_each(|font_id| {
            self.reference(SdfEntryId::Font(font_id), font_id, self.state.fonts.end())
        })
    }

    /// Errors on a material past the end of `materials`.
    fn material_ids(
        &self,
        material_ids: impl IntoIterator<Item = U32Id<BSdfMaterial>>,
    ) -> Result<()> {
        material_ids.into_iter().try_for_each(|material_id| {
            self.reference(
                SdfEntryId::Material(material_id),
                material_id,
                self.state.materials.end(),
            )
        })
    }

    /// Errors on an object past the end of `objects`.
    fn object_ids(&self, object_ids: impl IntoIterator<Item = U32Id<BSdfObject>>) -> Result<()> {
        object_ids.into_iter().try_for_each(|object_id| {
            self.reference(
                SdfEntryId::Object(object_id),
                object_id,
                self.state.objects.end(),
            )
        })
    }

    /// Errors on a pattern past the end of `patterns`.
    fn pattern_ids(&self, pattern_ids: impl IntoIterator<Item = U32Id<BSdfPattern>>) -> Result<()> {
        pattern_ids.into_iter().try_for_each(|pattern_id| {
            self.reference(
                SdfEntryId::Pattern(pattern_id),
                pattern_id,
                self.state.patterns.end(),
            )
        })
    }

    /// Errors on a shades entry past the end of `shades`.
    fn shades_ids(&self, shades_ids: impl IntoIterator<Item = U32Id<BSdfShades>>) -> Result<()> {
        shades_ids.into_iter().try_for_each(|shades_id| {
            self.reference(
                SdfEntryId::Shades(shades_id),
                shades_id,
                self.state.shades.end(),
            )
        })
    }

    /// Errors on a step past the end of `steps`.
    fn step_ids(&self, step_ids: impl IntoIterator<Item = U32Id<BSdfStep>>) -> Result<()> {
        step_ids.into_iter().try_for_each(|step_id| {
            self.reference(SdfEntryId::Step(step_id), step_id, self.state.steps.end())
        })
    }

    /// Errors unless `id` comes before `end_id`.
    fn reference<TBrand>(
        &self,
        referenced_entry_id: SdfEntryId,
        id: U32Id<TBrand>,
        end_id: UsizeId<TBrand>,
    ) -> Result<()> {
        if id.to_usize_id() < end_id {
            return Ok(());
        }

        Err(Error::Reference {
            entry_id: self.entry_id,
            referenced_entry_id,
        })
    }
}

/// Checks a 3D shape's numbers and references.
fn check_shape3d(check: &EntryCheck, shape: &SdfShape3d) -> Result<()> {
    match shape {
        SdfShape3d::Bend {
            shape_id,
            radius,
            pivot,
            ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check.numbers([*radius])?;
            check.vector3s([*pivot])
        }

        SdfShape3d::Box { min, max, round } => {
            check.vector3s([*min, *max])?;
            check.numbers([*round])
        }

        SdfShape3d::BoxFrame {
            min,
            max,
            thickness,
        } => {
            check.vector3s([*min, *max])?;
            check.numbers([*thickness])
        }

        SdfShape3d::Capsule { a, b, radius } => {
            check.vector3s([*a, *b])?;
            check.numbers([*radius])
        }

        SdfShape3d::Cone {
            a,
            b,
            radius_a,
            radius_b,
        }
        | SdfShape3d::RoundCone {
            a,
            b,
            radius_a,
            radius_b,
        } => {
            check.vector3s([*a, *b])?;
            check.numbers([*radius_a, *radius_b])
        }

        SdfShape3d::Cylinder {
            a,
            b,
            radius,
            round,
        } => {
            check.vector3s([*a, *b])?;
            check.numbers([*radius, *round])
        }

        SdfShape3d::Displace {
            shape_id,
            amplitude,
            scale,
            ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check.numbers([*amplitude, *scale])
        }

        SdfShape3d::Elongate {
            shape_id,
            lengths,
            center,
        } => {
            check.shape3d_ids([*shape_id])?;
            check.vector3s([*lengths, *center])
        }

        SdfShape3d::Ellipsoid { center, radii } => check.vector3s([*center, *radii]),

        SdfShape3d::Extrude {
            profile_id,
            from,
            to,
            ..
        } => {
            check.shape2d_ids([*profile_id])?;
            check.numbers([*from, *to])
        }

        SdfShape3d::HalfSpace { at, .. } => check.numbers([*at]),

        SdfShape3d::Intersect { shape_ids } | SdfShape3d::Union { shape_ids } => {
            check.shape3d_ids(shape_ids.iter().copied())
        }

        SdfShape3d::Lathe { points, center, .. } => {
            check.vector2s(points.iter().copied())?;
            check.vector3s([*center])
        }

        SdfShape3d::Mirror {
            shape_id, center, ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check.vector3s([*center])
        }

        SdfShape3d::Octahedron { center, radius } | SdfShape3d::Sphere { center, radius } => {
            check.vector3s([*center])?;
            check.numbers([*radius])
        }

        SdfShape3d::Offset { shape_id, distance } => {
            check.shape3d_ids([*shape_id])?;
            check.numbers([*distance])
        }

        SdfShape3d::Orient {
            shape_id,
            from,
            to,
            pivot,
        } => {
            check.shape3d_ids([*shape_id])?;
            check.vector3s([*from, *to, *pivot])
        }

        SdfShape3d::Pyramid {
            base_center,
            width,
            height,
        } => {
            check.vector3s([*base_center])?;
            check.numbers([*width, *height])
        }

        SdfShape3d::Repeat { shape_id, step, .. } => {
            check.shape3d_ids([*shape_id])?;
            check.vector3s([*step])
        }

        SdfShape3d::RepeatPolar {
            shape_id, center, ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check.vector3s([*center])
        }

        SdfShape3d::Revolve {
            profile_id, center, ..
        } => {
            check.shape2d_ids([*profile_id])?;
            check.vector3s([*center])
        }

        SdfShape3d::Rotate {
            shape_id,
            degrees,
            pivot,
            ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check.numbers([*degrees])?;
            check.vector3s([*pivot])
        }

        SdfShape3d::Scale {
            shape_id,
            factor,
            pivot,
        } => {
            check.shape3d_ids([*shape_id])?;
            check.vector3s([*factor, *pivot])
        }

        SdfShape3d::Shell {
            shape_id,
            thickness,
        } => {
            check.shape3d_ids([*shape_id])?;
            check.numbers([*thickness])
        }

        SdfShape3d::SmoothIntersect { radius, shape_ids }
        | SdfShape3d::SmoothUnion { radius, shape_ids } => {
            check.numbers([*radius])?;
            check.shape3d_ids(shape_ids.iter().copied())
        }

        SdfShape3d::SmoothSubtract {
            radius,
            base_id,
            cutter_ids,
        } => {
            check.numbers([*radius])?;
            check.shape3d_ids(iter::once(*base_id).chain(cutter_ids.iter().copied()))
        }

        SdfShape3d::Subtract {
            base_id,
            cutter_ids,
        } => check.shape3d_ids(iter::once(*base_id).chain(cutter_ids.iter().copied())),

        SdfShape3d::Sweep {
            profile_id,
            points,
            scales,
            up,
        } => {
            check.shape2d_ids([*profile_id])?;
            check.vector3s(points.iter().copied().chain([*up]))?;
            check.numbers(scales.iter().copied())
        }

        SdfShape3d::Torus {
            center,
            ring_radius,
            tube_radius,
            ring,
            ..
        } => {
            check.vector3s([*center])?;
            check.numbers([*ring_radius, *tube_radius])?;

            match ring {
                SdfTorusRing::Arc { from, to } => check.numbers([*from, *to]),
                SdfTorusRing::Full => Ok(()),
            }
        }

        SdfShape3d::Translate { shape_id, offset } => {
            check.shape3d_ids([*shape_id])?;
            check.vector3s([*offset])
        }

        SdfShape3d::Twist {
            shape_id,
            degrees_per_meter,
            center,
            ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check.numbers([*degrees_per_meter])?;
            check.vector3s([*center])
        }
    }
}

/// Checks a 2D shape's numbers and references.
fn check_shape2d(check: &EntryCheck, shape: &SdfShape2d) -> Result<()> {
    match shape {
        SdfShape2d::Arc {
            center,
            radius,
            from_degrees,
            to_degrees,
            width,
            ..
        } => {
            check.vector2s([*center])?;
            check.numbers([*radius, *from_degrees, *to_degrees, *width])
        }

        SdfShape2d::Arch { min, max } => check.vector2s([*min, *max]),

        SdfShape2d::Circle { center, radius } => {
            check.vector2s([*center])?;
            check.numbers([*radius])
        }

        SdfShape2d::Ellipse { center, radii } => check.vector2s([*center, *radii]),

        SdfShape2d::Intersect { shape_ids } | SdfShape2d::Union { shape_ids } => {
            check.shape2d_ids(shape_ids.iter().copied())
        }

        SdfShape2d::Mirror {
            shape_id, center, ..
        } => {
            check.shape2d_ids([*shape_id])?;
            check.vector2s([*center])
        }

        SdfShape2d::Ngon { center, radius, .. } => {
            check.vector2s([*center])?;
            check.numbers([*radius])
        }

        SdfShape2d::Offset { shape_id, distance } => {
            check.shape2d_ids([*shape_id])?;
            check.numbers([*distance])
        }

        SdfShape2d::Polygon { points } => check.vector2s(points.iter().copied()),

        SdfShape2d::Polyline { points, width } => {
            check.vector2s(points.iter().copied())?;
            check.numbers([*width])
        }

        SdfShape2d::Rect { min, max, corners } => {
            check.vector2s([*min, *max])?;

            match corners {
                SdfRectCorners::Chamfer { leg } => check.numbers([*leg]),
                SdfRectCorners::Round { radius } => check.numbers([*radius]),
            }
        }

        SdfShape2d::Repeat { shape_id, step, .. } => {
            check.shape2d_ids([*shape_id])?;
            check.vector2s([*step])
        }

        SdfShape2d::RepeatPolar {
            shape_id, center, ..
        } => {
            check.shape2d_ids([*shape_id])?;
            check.vector2s([*center])
        }

        SdfShape2d::Rotate {
            shape_id,
            degrees,
            pivot,
        } => {
            check.shape2d_ids([*shape_id])?;
            check.numbers([*degrees])?;
            check.vector2s([*pivot])
        }

        SdfShape2d::Scale {
            shape_id,
            factor,
            pivot,
        } => {
            check.shape2d_ids([*shape_id])?;
            check.vector2s([*factor, *pivot])
        }

        SdfShape2d::Sector {
            center,
            radius,
            from_degrees,
            to_degrees,
        } => {
            check.vector2s([*center])?;
            check.numbers([*radius, *from_degrees, *to_degrees])
        }

        SdfShape2d::Shell {
            shape_id,
            thickness,
        } => {
            check.shape2d_ids([*shape_id])?;
            check.numbers([*thickness])
        }

        SdfShape2d::SmoothIntersect { radius, shape_ids }
        | SdfShape2d::SmoothUnion { radius, shape_ids } => {
            check.numbers([*radius])?;
            check.shape2d_ids(shape_ids.iter().copied())
        }

        SdfShape2d::SmoothSubtract {
            radius,
            base_id,
            cutter_ids,
        } => {
            check.numbers([*radius])?;
            check.shape2d_ids(iter::once(*base_id).chain(cutter_ids.iter().copied()))
        }

        SdfShape2d::Spline { points, curve } => {
            check.vector2s(points.iter().copied())?;

            match curve {
                SdfSplineCurve::Closed => Ok(()),
                SdfSplineCurve::Open { width } => check.numbers([*width]),
            }
        }

        SdfShape2d::Star {
            center,
            outer_radius,
            inner_radius,
            ..
        } => {
            check.vector2s([*center])?;
            check.numbers([*outer_radius, *inner_radius])
        }

        SdfShape2d::Subtract {
            base_id,
            cutter_ids,
        } => check.shape2d_ids(iter::once(*base_id).chain(cutter_ids.iter().copied())),

        SdfShape2d::Text { font_id, size, .. } => {
            check.font_ids([*font_id])?;
            check.numbers([*size])
        }

        SdfShape2d::Translate { shape_id, offset } => {
            check.shape2d_ids([*shape_id])?;
            check.vector2s([*offset])
        }

        SdfShape2d::Vesica { a, b, width } => {
            check.vector2s([*a, *b])?;
            check.numbers([*width])
        }
    }
}

/// Checks an embedded font's numbers.
fn check_font(check: &EntryCheck, font: &SdfFont) -> Result<()> {
    let Some(data) = font.data() else {
        return Ok(());
    };

    check.numbers([data.units_per_em, data.cap_height])?;
    check.numbers(data.kerning.values().copied())?;

    for glyph in data.glyphs.values() {
        check.numbers([glyph.advance])?;

        for contour in &glyph.contours {
            check.vector2s([contour.start])?;

            for segment in &contour.segments {
                match segment {
                    SdfGlyphSegment::Cubic {
                        control1,
                        control2,
                        to,
                    } => check.vector2s([*control1, *control2, *to])?,

                    SdfGlyphSegment::Line { to } => check.vector2s([*to])?,

                    SdfGlyphSegment::Quadratic { control, to } => {
                        check.vector2s([*control, *to])?
                    }
                }
            }
        }
    }

    Ok(())
}

/// Checks a shades entry's numbers and base.
fn check_shades(check: &EntryCheck, shades: &SdfShades) -> Result<()> {
    check.material_ids([shades.base_id])?;
    check.numbers([shades.spread])
}

/// Checks a material's properties, or a shade's place in its shades entry.
fn check_material(
    check: &EntryCheck,
    material_id: U32Id<BSdfMaterial>,
    material: &SdfMaterial,
) -> Result<()> {
    match material {
        SdfMaterial::Material { properties } => {
            let mut names = HashSet::with_capacity(properties.len());

            for property in properties {
                if !names.insert(property.name.as_str()) {
                    return Err(Error::RepeatedPropertyName {
                        material_id,
                        name: property.name.clone(),
                    });
                }

                match &property.value {
                    SdfPropertyValue::Bool(_)
                    | SdfPropertyValue::Int(_)
                    | SdfPropertyValue::IntArray(_)
                    | SdfPropertyValue::Text(_) => {}

                    SdfPropertyValue::Float(number) => check.numbers([*number])?,

                    SdfPropertyValue::FloatArray(numbers) => {
                        check.numbers(numbers.iter().copied())?
                    }

                    SdfPropertyValue::Json(value) => check_value(check, value)?,
                }
            }

            Ok(())
        }

        SdfMaterial::Shade { shades_id, index } => {
            check.shades_ids([*shades_id])?;

            let shades = &check.state.shades[shades_id.to_usize_id()];

            if *index >= shades.count.get() {
                return Err(Error::ShadeIndex {
                    material_id,
                    shades_id: *shades_id,
                    index: *index,
                    count: shades.count,
                });
            }

            if shades.base_id >= material_id {
                return Err(Error::ShadeBase {
                    material_id,
                    shades_id: *shades_id,
                    base_id: shades.base_id,
                });
            }

            Ok(())
        }
    }
}

/// Checks a `json` value's numbers and keys.
fn check_value(check: &EntryCheck, value: &SdfValue) -> Result<()> {
    match value {
        SdfValue::Array(values) => values
            .iter()
            .try_for_each(|value| check_value(check, value)),

        SdfValue::Bool(_) | SdfValue::Null | SdfValue::Text(_) => Ok(()),

        SdfValue::Number(number) => check.numbers([*number]),

        SdfValue::Object(map) => check_map(check, map),
    }
}

/// Checks an object's keys and its values' numbers and keys.
fn check_map(check: &EntryCheck, map: &SdfMap) -> Result<()> {
    let mut keys = HashSet::with_capacity(map.entries().len());

    for entry in map.entries() {
        if !keys.insert(entry.key.as_str()) {
            return Err(Error::RepeatedMapKey {
                entry_id: check.entry_id,
                key: entry.key.clone(),
            });
        }

        check_value(check, &entry.value)?;
    }

    Ok(())
}

/// Checks a pattern's numbers and materials.
fn check_pattern(check: &EntryCheck, pattern: &SdfPattern) -> Result<()> {
    match pattern {
        SdfPattern::Bands {
            material_ids,
            period,
            warp,
            ..
        } => {
            check.material_ids(material_ids.iter().copied())?;
            check.numbers([*period, *warp])
        }

        SdfPattern::Bricks {
            material_ids,
            length,
            height,
            border,
            ..
        } => {
            check.material_ids(material_ids.iter().copied())?;
            check.numbers([*length, *height])?;
            check_border(check, *border)
        }

        SdfPattern::Cells {
            material_ids,
            size,
            border,
            ..
        } => {
            check.material_ids(material_ids.iter().copied())?;
            check.numbers([*size])?;
            check_border(check, *border)
        }

        SdfPattern::Checker { material_ids, size } => {
            check.material_ids(material_ids.iter().copied())?;
            check.numbers([*size])
        }

        SdfPattern::Gradient {
            material_ids,
            from,
            to,
            warp,
            ..
        } => {
            check.material_ids(material_ids.iter().copied())?;
            check.numbers([*from, *to, *warp])
        }

        SdfPattern::Grain {
            material_ids,
            period,
            warp,
            ..
        } => {
            check.material_ids(material_ids.iter().copied())?;
            check.numbers([*period, *warp])
        }

        SdfPattern::Noise {
            material_ids,
            scale,
            ..
        } => {
            check.material_ids(material_ids.iter().copied())?;
            check.numbers([*scale])
        }

        SdfPattern::Speckle {
            base_id,
            accent_ids,
            size,
            density,
            ..
        } => {
            check.material_ids(iter::once(*base_id).chain(accent_ids.iter().copied()))?;
            check.numbers([*size, *density])
        }
    }
}

/// Checks a border's material and width.
fn check_border(check: &EntryCheck, border: SdfBorder) -> Result<()> {
    match border {
        SdfBorder::None => Ok(()),

        SdfBorder::Seam { material_id, width } => {
            check.material_ids([material_id])?;
            check.numbers([width])
        }
    }
}

/// Checks a step's numbers, shapes, material, and steps.
fn check_step(check: &EntryCheck, step: &SdfStep) -> Result<()> {
    match step {
        SdfStep::Add {
            shape_id, material, ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check_step_material(check, *material)
        }

        SdfStep::Carve { shape_id, .. } => check.shape3d_ids([*shape_id]),

        SdfStep::Coat {
            material,
            depth,
            slope,
            within,
            onto,
            ..
        } => {
            check_step_material(check, *material)?;
            check.numbers([*depth, *slope])?;
            check.shape3d_ids(within.shape_id())?;
            check.step_ids(onto.step_ids().into_iter().flatten().copied())
        }

        SdfStep::Paint {
            shape_id,
            material,
            onto,
            ..
        } => {
            check.shape3d_ids([*shape_id])?;
            check_step_material(check, *material)?;
            check.step_ids(onto.step_ids().into_iter().flatten().copied())
        }

        SdfStep::Set {
            points,
            size,
            material,
            ..
        } => {
            check.vector3s(points.iter().copied())?;
            check.numbers([*size])?;
            check_step_material(check, *material)
        }
    }
}

/// Checks the material or pattern a step writes.
fn check_step_material(check: &EntryCheck, material: SdfStepMaterial) -> Result<()> {
    match material {
        SdfStepMaterial::Material(material_id) => check.material_ids([material_id]),
        SdfStepMaterial::Pattern(pattern_id) => check.pattern_ids([pattern_id]),
    }
}

/// Checks an object's steps.
fn check_object(check: &EntryCheck, object: &SdfObject) -> Result<()> {
    check.step_ids(object.step_ids.iter().copied())
}

/// Checks a node's numbers and children, or a flipbook's frames.
fn check_hierarchy_node(
    check: &EntryCheck,
    node_id: U32Id<BSdfHierarchyNode>,
    node: &SdfHierarchyNode,
) -> Result<()> {
    check.vector3s([node.pivot, node.offset])?;
    check.numbers(node.rotation.iter().map(|rotation| rotation.degrees))?;

    match &node.kind {
        SdfHierarchyNodeKind::Node {
            child_object_ids,
            child_node_ids,
            ..
        } => {
            check.object_ids(child_object_ids.iter().copied())?;
            check.hierarchy_node_ids(child_node_ids.iter().copied())
        }

        SdfHierarchyNodeKind::Flipbook {
            rest_frame,
            frame_ids,
        } => {
            check.object_ids(frame_ids.iter().copied())?;

            let mut seen = HashSet::with_capacity(frame_ids.len());

            if let Some(&object_id) = frame_ids.iter().find(|&&object_id| !seen.insert(object_id)) {
                return Err(Error::FlipbookFrameRepeated { node_id, object_id });
            }

            if *rest_frame >= frame_ids.len() {
                return Err(Error::FlipbookRestFrame {
                    node_id,
                    rest_frame: *rest_frame,
                    frame_count: frame_ids.len(),
                });
            }

            Ok(())
        }
    }
}

/// Checks each track's target, keys, and values.
fn check_clip(
    check: &EntryCheck,
    clip_id: U32Id<BSdfClip>,
    clip: &SdfClip,
    root_node_ids: &HashSet<U32Id<BSdfHierarchyNode>>,
) -> Result<()> {
    let state = check.state;

    let mut rigid_targets = HashSet::with_capacity(clip.rigid_tracks.len());

    for (index, rigid_track) in clip.rigid_tracks.iter().enumerate() {
        let track = SdfTrackIndex::Rigid(index);
        let node_id = rigid_track.node_id;

        check.hierarchy_node_ids([node_id])?;

        if !root_node_ids.contains(&node_id)
            && !state.hierarchy_nodes[node_id.to_usize_id()].joint()
        {
            return Err(Error::RigidTrackNode {
                clip_id,
                track,
                node_id,
            });
        }

        let (path, value_count) = match &rigid_track.values {
            SdfRigidTrackValues::Offset(offsets) => ("offset", offsets.len()),
            SdfRigidTrackValues::Rotation(values) => ("rotation", values.len()),
        };

        if !rigid_targets.insert((node_id, path)) {
            return Err(Error::TrackTargetRepeated { clip_id, track });
        }

        check_keys(
            check,
            clip_id,
            track,
            &rigid_track.times,
            rigid_track.interpolation,
            value_count,
        )?;

        match &rigid_track.values {
            SdfRigidTrackValues::Offset(offsets) => check.vector3s(offsets.iter().copied())?,

            SdfRigidTrackValues::Rotation(values) => {
                for (value, rotation_value) in values.iter().enumerate() {
                    let tangent = rigid_track.interpolation == SdfInterpolation::CubicSpline
                        && value % 3 != 1;

                    match rotation_value {
                        SdfRotationTrackValue::Rotation(rotation) if !tangent => {
                            check.numbers(rotation.iter().map(|rotation| rotation.degrees))?
                        }

                        SdfRotationTrackValue::AngularVelocity(velocity) if tangent => {
                            check.vector3s([*velocity])?
                        }

                        _ => {
                            return Err(Error::RotationTrackValue {
                                clip_id,
                                track,
                                value,
                                tangent,
                            });
                        }
                    }
                }
            }
        }
    }

    let mut flipbook_targets = HashSet::with_capacity(clip.flipbook_tracks.len());

    for (index, flipbook_track) in clip.flipbook_tracks.iter().enumerate() {
        let track = SdfTrackIndex::Flipbook(index);
        let node_id = flipbook_track.node_id;

        check.hierarchy_node_ids([node_id])?;

        let SdfHierarchyNodeKind::Flipbook { frame_ids, .. } =
            &state.hierarchy_nodes[node_id.to_usize_id()].kind
        else {
            return Err(Error::FlipbookTrackNode {
                clip_id,
                track,
                node_id,
            });
        };

        if !flipbook_targets.insert(node_id) {
            return Err(Error::TrackTargetRepeated { clip_id, track });
        }

        check_keys(
            check,
            clip_id,
            track,
            &flipbook_track.times,
            SdfInterpolation::Step,
            flipbook_track.frames.len(),
        )?;

        if let Some((key, &frame)) = flipbook_track
            .frames
            .iter()
            .enumerate()
            .find(|&(_, &frame)| frame >= frame_ids.len())
        {
            return Err(Error::FlipbookTrackFrame {
                clip_id,
                track,
                key,
                frame,
                frame_count: frame_ids.len(),
            });
        }
    }

    let mut palette_targets = HashSet::with_capacity(clip.palette_tracks.len());

    for (index, palette_track) in clip.palette_tracks.iter().enumerate() {
        let track = SdfTrackIndex::Palette(index);
        let material_id = palette_track.material_id;

        check.material_ids([material_id])?;

        if let SdfMaterial::Shade { .. } = state.materials[material_id.to_usize_id()] {
            return Err(Error::PaletteTrackShade {
                clip_id,
                track,
                material_id,
            });
        }

        if !palette_targets.insert((material_id, palette_track.property.as_str())) {
            return Err(Error::TrackTargetRepeated { clip_id, track });
        }

        check_keys(
            check,
            clip_id,
            track,
            &palette_track.times,
            palette_track.interpolation,
            palette_track.values.len(),
        )?;

        palette_track
            .values
            .iter()
            .try_for_each(|value| check_palette_track_value(check, value))?;
    }

    Ok(())
}

/// Checks a track's `times`, and that `value_count` matches its keys and
/// `interpolation`.
fn check_keys(
    check: &EntryCheck,
    clip_id: U32Id<BSdfClip>,
    track: SdfTrackIndex,
    times: &[f64],
    interpolation: SdfInterpolation,
    value_count: usize,
) -> Result<()> {
    check.numbers(times.iter().copied())?;

    if times.is_empty() {
        return Err(Error::TrackEmpty { clip_id, track });
    }

    if let Some(key) = (0..times.len()).find(|&key| match key {
        0 => times[0] < 0.0,
        _ => times[key] <= times[key - 1],
    }) {
        return Err(Error::TrackTime {
            clip_id,
            track,
            key,
        });
    }

    let expected = match interpolation {
        SdfInterpolation::CubicSpline => 3 * times.len(),
        SdfInterpolation::Linear | SdfInterpolation::Step => times.len(),
    };

    if value_count != expected {
        return Err(Error::TrackValueCount {
            clip_id,
            track,
            values: value_count,
            expected,
        });
    }

    Ok(())
}

/// Checks a palette track value's numbers and keys.
fn check_palette_track_value(check: &EntryCheck, value: &SdfPaletteTrackValue) -> Result<()> {
    match value {
        SdfPaletteTrackValue::Array(values) => values
            .iter()
            .try_for_each(|value| check_palette_track_value(check, value)),

        SdfPaletteTrackValue::Bool(_)
        | SdfPaletteTrackValue::Int(_)
        | SdfPaletteTrackValue::Null
        | SdfPaletteTrackValue::Text(_) => Ok(()),

        SdfPaletteTrackValue::Float(number) => check.numbers([*number]),

        SdfPaletteTrackValue::Object(map) => check_map(check, map),
    }
}

/// Checks that each of `names` appears once and points before `end_id`.
fn check_names<TBrand>(
    table: &'static str,
    names: &[(String, U32Id<TBrand>)],
    end_id: UsizeId<TBrand>,
    to_entry_id: fn(U32Id<TBrand>) -> SdfEntryId,
) -> Result<()> {
    let mut seen = HashSet::with_capacity(names.len());

    for (name, named_id) in names {
        if !seen.insert(name.as_str()) {
            return Err(Error::RepeatedName {
                table,
                name: name.clone(),
            });
        }

        if named_id.to_usize_id() >= end_id {
            return Err(Error::NameMissing {
                table,
                name: name.clone(),
                entry_id: to_entry_id(*named_id),
            });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        BSdfObject, Error, SdfAxisRotation, SdfClip, SdfEntryId, SdfFlipbookTrack, SdfFont,
        SdfFontData, SdfGlyph, SdfHierarchyNode, SdfHierarchyNodeKind, SdfInterpolation, SdfMap,
        SdfMapEntry, SdfMaterial, SdfNames, SdfObject, SdfPaletteTrack, SdfPaletteTrackValue,
        SdfPattern, SdfProperty, SdfPropertyValue, SdfRigidTrack, SdfRigidTrackValues,
        SdfRotationTrackValue, SdfShades, SdfShape3d, SdfState, SdfStep, SdfStepMaterial,
        SdfTrackIndex, SdfValue,
    };
    use branded_id::{IdVec, U32Id};
    use std::{collections::BTreeMap, num::NonZeroU32};
    use ty_math::{TyAxis3, TyVector3F64};

    /// A seat painted with grain over two shades of one material, as one part.
    fn state() -> SdfState {
        SdfState {
            shapes3d: IdVec::from(vec![SdfShape3d::Box {
                min: TyVector3F64::ZERO,
                max: TyVector3F64::ONE,
                round: 0.0,
            }]),
            materials: IdVec::from(vec![
                SdfMaterial::Material {
                    properties: vec![SdfProperty {
                        name: "baseColor".to_owned(),
                        value: SdfPropertyValue::Text("#8A5A2B".to_owned()),
                    }],
                },
                SdfMaterial::Shade {
                    shades_id: U32Id::from_u32(0),
                    index: 0,
                },
                SdfMaterial::Shade {
                    shades_id: U32Id::from_u32(0),
                    index: 1,
                },
            ]),
            shades: IdVec::from(vec![SdfShades {
                base_id: U32Id::from_u32(0),
                count: NonZeroU32::new(2).unwrap(),
                spread: 0.05,
            }]),
            patterns: IdVec::from(vec![SdfPattern::Grain {
                material_ids: vec![U32Id::from_u32(1), U32Id::from_u32(2)],
                axis: TyAxis3::Y,
                period: 0.02,
                warp: 0.015,
                seed: 1,
            }]),
            steps: IdVec::from(vec![SdfStep::Add {
                name: "seat".to_owned(),
                shape_id: U32Id::from_u32(0),
                material: SdfStepMaterial::Pattern(U32Id::from_u32(0)),
            }]),
            objects: IdVec::from(vec![SdfObject {
                name: "chair".to_owned(),
                step_ids: vec![U32Id::from_u32(0)],
            }]),
            hierarchy_nodes: IdVec::from(vec![SdfHierarchyNode {
                name: "chair".to_owned(),
                pivot: TyVector3F64::ZERO,
                offset: TyVector3F64::ZERO,
                rotation: Vec::new(),
                kind: SdfHierarchyNodeKind::Node {
                    joint: false,
                    child_object_ids: vec![U32Id::from_u32(0)],
                    child_node_ids: Vec::new(),
                },
            }]),
            root_hierarchy_node_ids: vec![U32Id::from_u32(0)],
            ..SdfState::default()
        }
    }

    /// The state with a second node holding the first.
    fn state_with_parent_node() -> SdfState {
        let mut state = state();

        state.hierarchy_nodes.push(SdfHierarchyNode {
            name: "room".to_owned(),
            pivot: TyVector3F64::ZERO,
            offset: TyVector3F64::ZERO,
            rotation: Vec::new(),
            kind: SdfHierarchyNodeKind::Node {
                joint: false,
                child_object_ids: Vec::new(),
                child_node_ids: vec![U32Id::from_u32(0)],
            },
        });

        state.root_hierarchy_node_ids = vec![U32Id::from_u32(1)];

        state
    }

    /// The state with `value` as a second property of its first material.
    fn state_with_property(value: SdfPropertyValue) -> SdfState {
        let mut state = state();

        let SdfMaterial::Material { properties } =
            &mut state.materials[U32Id::from_u32(0).to_usize_id()]
        else {
            unreachable!("the first material holds properties");
        };

        properties.push(SdfProperty {
            name: "custom".to_owned(),
            value,
        });

        state
    }

    #[test]
    fn a_state_following_the_rules_validates() {
        state().validate().unwrap();

        state_with_parent_node().validate().unwrap();

        SdfState::default().validate().unwrap();
    }

    #[test]
    fn a_reference_past_the_end_of_its_table_errors() {
        let mut state = state();

        state.objects[U32Id::from_u32(0).to_usize_id()]
            .step_ids
            .push(U32Id::from_u32(1));

        let error = state.validate().unwrap_err();

        assert_eq!(
            error,
            Error::Reference {
                entry_id: SdfEntryId::Object(U32Id::from_u32(0)),
                referenced_entry_id: SdfEntryId::Step(U32Id::from_u32(1)),
            }
        );

        assert_eq!(
            error.to_string(),
            "objects[0] references steps[1], past the end of steps"
        );
    }

    #[test]
    fn a_shape_referencing_itself_or_a_later_shape_errors() {
        for shape_id in [U32Id::from_u32(1), U32Id::from_u32(2)] {
            let mut state = state();

            state.shapes3d.push(SdfShape3d::Offset {
                shape_id,
                distance: 0.1,
            });

            state.shapes3d.push(SdfShape3d::Offset {
                shape_id: U32Id::from_u32(0),
                distance: 0.1,
            });

            let error = state.validate().unwrap_err();

            assert_eq!(
                error,
                Error::Reference {
                    entry_id: SdfEntryId::Shape3d(U32Id::from_u32(1)),
                    referenced_entry_id: SdfEntryId::Shape3d(shape_id),
                }
            );

            assert!(
                error.to_string().ends_with("which does not come before it"),
                "{error}"
            );
        }
    }

    #[test]
    fn a_node_referencing_a_later_node_errors() {
        let mut state = state_with_parent_node();

        state.hierarchy_nodes = state.hierarchy_nodes.into_iter().rev().collect();

        let SdfHierarchyNodeKind::Node { child_node_ids, .. } =
            &mut state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].kind
        else {
            unreachable!("the state's nodes are plain nodes");
        };

        *child_node_ids = vec![U32Id::from_u32(1)];

        state.root_hierarchy_node_ids = vec![U32Id::from_u32(0)];

        assert_eq!(
            state.validate(),
            Err(Error::Reference {
                entry_id: SdfEntryId::HierarchyNode(U32Id::from_u32(0)),
                referenced_entry_id: SdfEntryId::HierarchyNode(U32Id::from_u32(1)),
            })
        );
    }

    /// The state with its node turned into a flipbook over `frame_ids`
    /// resting on `rest_frame`.
    fn state_with_flipbook(rest_frame: usize, frame_ids: Vec<U32Id<BSdfObject>>) -> SdfState {
        let mut state = state();

        state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].kind =
            SdfHierarchyNodeKind::Flipbook {
                rest_frame,
                frame_ids,
            };

        state
    }

    #[test]
    fn a_flipbook_resting_on_one_of_its_frames_validates() {
        state_with_flipbook(0, vec![U32Id::from_u32(0)])
            .validate()
            .unwrap();
    }

    #[test]
    fn a_flipbook_frame_past_the_end_of_objects_errors() {
        assert_eq!(
            state_with_flipbook(0, vec![U32Id::from_u32(1)]).validate(),
            Err(Error::Reference {
                entry_id: SdfEntryId::HierarchyNode(U32Id::from_u32(0)),
                referenced_entry_id: SdfEntryId::Object(U32Id::from_u32(1)),
            })
        );
    }

    #[test]
    fn a_flipbook_listing_a_frame_twice_errors() {
        let error = state_with_flipbook(0, vec![U32Id::from_u32(0), U32Id::from_u32(0)])
            .validate()
            .unwrap_err();

        assert_eq!(
            error,
            Error::FlipbookFrameRepeated {
                node_id: U32Id::from_u32(0),
                object_id: U32Id::from_u32(0),
            }
        );

        assert_eq!(
            error.to_string(),
            "flipbook nodes[0] lists the frame objects[0] twice"
        );
    }

    #[test]
    fn a_flipbook_resting_past_its_last_frame_errors() {
        for (rest_frame, frame_ids) in [(1, vec![U32Id::from_u32(0)]), (0, Vec::new())] {
            let frame_count = frame_ids.len();

            let error = state_with_flipbook(rest_frame, frame_ids)
                .validate()
                .unwrap_err();

            assert_eq!(
                error,
                Error::FlipbookRestFrame {
                    node_id: U32Id::from_u32(0),
                    rest_frame,
                    frame_count,
                }
            );
        }

        assert_eq!(
            state_with_flipbook(1, vec![U32Id::from_u32(0)])
                .validate()
                .unwrap_err()
                .to_string(),
            "flipbook nodes[0] rests on frame 1, but it has 1 frames"
        );
    }

    #[test]
    fn a_non_finite_number_errors() {
        for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut state = state();

            state.shapes3d.push(SdfShape3d::Sphere {
                center: TyVector3F64::new(0.0, number, 0.0),
                radius: 1.0,
            });

            assert!(matches!(
                state.validate(),
                Err(Error::NonFiniteNumber { entry_id, .. })
                    if entry_id == SdfEntryId::Shape3d(U32Id::from_u32(1))
            ));
        }
    }

    #[test]
    fn a_non_finite_font_number_errors() {
        let mut state = state();

        state.fonts.push(SdfFont::Embedded {
            name: "sign".to_owned(),
            data: SdfFontData {
                units_per_em: 1000.0,
                cap_height: 700.0,
                glyphs: BTreeMap::from([(
                    'L',
                    SdfGlyph {
                        advance: f64::NAN,
                        contours: Vec::new(),
                    },
                )]),
                kerning: BTreeMap::new(),
            },
        });

        assert!(matches!(
            state.validate(),
            Err(Error::NonFiniteNumber { entry_id, .. })
                if entry_id == SdfEntryId::Font(U32Id::from_u32(0))
        ));
    }

    #[test]
    fn a_non_finite_property_number_errors() {
        let state = state_with_property(SdfPropertyValue::Json(SdfValue::Array(vec![
            SdfValue::Number(f64::NAN),
        ])));

        assert!(matches!(
            state.validate(),
            Err(Error::NonFiniteNumber { entry_id, .. })
                if entry_id == SdfEntryId::Material(U32Id::from_u32(0))
        ));
    }

    #[test]
    fn a_shade_index_reaching_its_count_errors() {
        let mut state = state();

        state.shades[U32Id::from_u32(0).to_usize_id()].count = NonZeroU32::MIN;

        assert_eq!(
            state.validate(),
            Err(Error::ShadeIndex {
                material_id: U32Id::from_u32(2),
                shades_id: U32Id::from_u32(0),
                index: 1,
                count: NonZeroU32::MIN,
            })
        );
    }

    #[test]
    fn a_shade_whose_base_does_not_come_before_it_errors() {
        let mut state = state();

        state.shades[U32Id::from_u32(0).to_usize_id()].base_id = U32Id::from_u32(1);

        assert_eq!(
            state.validate(),
            Err(Error::ShadeBase {
                material_id: U32Id::from_u32(1),
                shades_id: U32Id::from_u32(0),
                base_id: U32Id::from_u32(1),
            })
        );
    }

    #[test]
    fn a_repeated_property_name_errors() {
        let mut state = state_with_property(SdfPropertyValue::Bool(true));

        let SdfMaterial::Material { properties } =
            &mut state.materials[U32Id::from_u32(0).to_usize_id()]
        else {
            unreachable!("the first material holds properties");
        };

        properties[1].name = "baseColor".to_owned();

        assert_eq!(
            state.validate(),
            Err(Error::RepeatedPropertyName {
                material_id: U32Id::from_u32(0),
                name: "baseColor".to_owned(),
            })
        );
    }

    #[test]
    fn a_repeated_json_key_errors() {
        let entry = SdfMapEntry {
            key: "k".to_owned(),
            value: SdfValue::Null,
        };

        let state =
            state_with_property(SdfPropertyValue::Json(SdfValue::Object(SdfMap::new(vec![
                entry.clone(),
                entry,
            ]))));

        assert_eq!(
            state.validate(),
            Err(Error::RepeatedMapKey {
                entry_id: SdfEntryId::Material(U32Id::from_u32(0)),
                key: "k".to_owned(),
            })
        );
    }

    #[test]
    fn root_nodes_are_unique_present_and_parentless() {
        let mut state = state();

        state.root_hierarchy_node_ids.push(U32Id::from_u32(0));

        assert_eq!(
            state.validate(),
            Err(Error::RootNodeRepeated {
                node_id: U32Id::from_u32(0)
            })
        );

        state.root_hierarchy_node_ids = vec![U32Id::from_u32(1)];

        assert_eq!(
            state.validate(),
            Err(Error::RootNodeMissing {
                node_id: U32Id::from_u32(1)
            })
        );

        let mut state = state_with_parent_node();

        state.root_hierarchy_node_ids.push(U32Id::from_u32(0));

        assert_eq!(
            state.validate(),
            Err(Error::RootNodeChild {
                node_id: U32Id::from_u32(0),
                parent_node_id: U32Id::from_u32(1),
            })
        );
    }

    #[test]
    fn a_name_points_into_its_table() {
        let mut state = state();

        state.names = SdfNames {
            materials: vec![
                ("walnut".to_owned(), U32Id::from_u32(0)),
                ("wood".to_owned(), U32Id::from_u32(0)),
            ],
            parts: vec![("chair".to_owned(), U32Id::from_u32(0))],
            ..SdfNames::default()
        };

        state.validate().unwrap();

        state
            .names
            .parts
            .push(("arm".to_owned(), U32Id::from_u32(1)));

        let error = state.validate().unwrap_err();

        assert_eq!(
            error,
            Error::NameMissing {
                table: "parts",
                name: "arm".to_owned(),
                entry_id: SdfEntryId::HierarchyNode(U32Id::from_u32(1)),
            }
        );

        assert_eq!(
            error.to_string(),
            "names.parts gives `arm` to nodes[1], past the end of nodes"
        );
    }

    #[test]
    fn a_repeated_name_errors() {
        let mut state = state();

        state.names.steps = vec![("seat".to_owned(), U32Id::from_u32(0)); 2];

        let error = state.validate().unwrap_err();

        assert_eq!(
            error,
            Error::RepeatedName {
                table: "steps",
                name: "seat".to_owned(),
            }
        );

        assert_eq!(error.to_string(), "names.steps holds `seat` twice");
    }

    /// A track on `node_id`'s `offset` with keys at `times`, holding a value
    /// per key.
    fn offset_track(node_id: u32, times: Vec<f64>) -> SdfRigidTrack {
        SdfRigidTrack {
            node_id: U32Id::from_u32(node_id),
            interpolation: SdfInterpolation::Step,
            values: SdfRigidTrackValues::Offset(vec![TyVector3F64::ZERO; times.len()]),
            times,
        }
    }

    /// A cubic track on `node_id`'s `rotation` holding `values`.
    fn rotation_track(node_id: u32, values: Vec<SdfRotationTrackValue>) -> SdfRigidTrack {
        SdfRigidTrack {
            node_id: U32Id::from_u32(node_id),
            interpolation: SdfInterpolation::CubicSpline,
            times: vec![0.0],
            values: SdfRigidTrackValues::Rotation(values),
        }
    }

    /// A key's turn of 60 degrees about z.
    fn turn() -> SdfRotationTrackValue {
        SdfRotationTrackValue::Rotation(vec![SdfAxisRotation {
            axis: TyAxis3::Z,
            degrees: 60.0,
        }])
    }

    /// A tangent turning 240 degrees per second about z.
    fn spin() -> SdfRotationTrackValue {
        SdfRotationTrackValue::AngularVelocity(TyVector3F64::new(0.0, 0.0, 240.0))
    }

    /// A track on `material_id`'s `emissiveStrength` holding `values`.
    fn glow_track(material_id: u32, values: Vec<SdfPaletteTrackValue>) -> SdfPaletteTrack {
        SdfPaletteTrack {
            material_id: U32Id::from_u32(material_id),
            property: "emissiveStrength".to_owned(),
            interpolation: SdfInterpolation::Linear,
            times: (0..values.len()).map(|key| key as f64 * 0.5).collect(),
            values,
        }
    }

    /// A clip with a track of each kind.
    fn greet() -> SdfClip {
        SdfClip {
            name: "greet".to_owned(),
            rigid_tracks: vec![
                offset_track(1, vec![0.0, 0.25]),
                rotation_track(2, vec![spin(), turn(), spin()]),
            ],
            flipbook_tracks: vec![SdfFlipbookTrack {
                node_id: U32Id::from_u32(2),
                times: vec![0.0, 2.0],
                frames: vec![0, 0],
            }],
            palette_tracks: vec![glow_track(
                0,
                vec![
                    SdfPaletteTrackValue::Int(1),
                    SdfPaletteTrackValue::Float(4.0),
                ],
            )],
        }
    }

    /// The state with a parent node, a flipbook of one frame, and `clip`.
    fn state_with_clip(clip: SdfClip) -> SdfState {
        let mut state = state_with_parent_node();

        state.hierarchy_nodes.push(SdfHierarchyNode {
            name: "eyes".to_owned(),
            pivot: TyVector3F64::ZERO,
            offset: TyVector3F64::ZERO,
            rotation: Vec::new(),
            kind: SdfHierarchyNodeKind::Flipbook {
                rest_frame: 0,
                frame_ids: vec![U32Id::from_u32(0)],
            },
        });

        state.clips.push(clip);

        state
    }

    /// The error and message of validating the state holding `clip`.
    fn clip_error(clip: SdfClip) -> (Error, String) {
        let error = state_with_clip(clip).validate().unwrap_err();
        let message = error.to_string();

        (error, message)
    }

    #[test]
    fn a_clip_following_the_rules_validates() {
        let mut state = state_with_clip(greet());

        state.names.clips = vec![("greet".to_owned(), U32Id::from_u32(0))];

        state.validate().unwrap();
    }

    #[test]
    fn a_track_past_the_end_of_its_table_errors() {
        let mut clip = greet();

        clip.flipbook_tracks[0].node_id = U32Id::from_u32(9);

        let (error, message) = clip_error(clip);

        assert_eq!(
            error,
            Error::Reference {
                entry_id: SdfEntryId::Clip(U32Id::from_u32(0)),
                referenced_entry_id: SdfEntryId::HierarchyNode(U32Id::from_u32(9)),
            }
        );

        assert_eq!(
            message,
            "animations[0] references nodes[9], past the end of nodes"
        );
    }

    #[test]
    fn a_rigid_track_drives_a_root_part_a_flipbook_or_a_joint() {
        let mut clip = greet();

        clip.rigid_tracks.push(offset_track(0, vec![0.0]));

        let (error, message) = clip_error(clip.clone());

        assert_eq!(
            error,
            Error::RigidTrackNode {
                clip_id: U32Id::from_u32(0),
                track: SdfTrackIndex::Rigid(2),
                node_id: U32Id::from_u32(0),
            }
        );

        assert_eq!(
            message,
            "animations[0].rigidTracks[2] drives nodes[0], which is not a root part, a \
             flipbook, or a joint"
        );

        let mut state = state_with_clip(clip);

        let SdfHierarchyNodeKind::Node { joint, .. } =
            &mut state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].kind
        else {
            unreachable!("the chair is a node");
        };

        *joint = true;

        state.validate().unwrap();
    }

    #[test]
    fn a_flipbook_track_shows_a_frame_of_a_flipbook() {
        let mut clip = greet();

        clip.flipbook_tracks[0].node_id = U32Id::from_u32(1);

        assert_eq!(
            clip_error(clip).1,
            "animations[0].flipbookTracks[0] drives nodes[1], which is not a flipbook"
        );

        let mut clip = greet();

        clip.flipbook_tracks[0].frames[1] = 1;

        let (error, message) = clip_error(clip);

        assert_eq!(
            error,
            Error::FlipbookTrackFrame {
                clip_id: U32Id::from_u32(0),
                track: SdfTrackIndex::Flipbook(0),
                key: 1,
                frame: 1,
                frame_count: 1,
            }
        );

        assert_eq!(
            message,
            "animations[0].flipbookTracks[0] key 1 shows frame 1, but its flipbook has 1 frames"
        );
    }

    #[test]
    fn a_palette_track_drives_a_material_entry() {
        let mut clip = greet();

        clip.palette_tracks[0].material_id = U32Id::from_u32(2);

        assert_eq!(
            clip_error(clip).1,
            "animations[0].paletteTracks[0] drives the shade materials[2], which follows its \
             base material"
        );
    }

    #[test]
    fn each_track_of_a_clip_drives_its_own_target() {
        let mut rotation_beside_offset = greet();

        rotation_beside_offset
            .rigid_tracks
            .push(rotation_track(1, vec![spin(), turn(), spin()]));

        state_with_clip(rotation_beside_offset).validate().unwrap();

        let mut clips = [greet(), greet(), greet()];

        clips[0].rigid_tracks.push(offset_track(1, vec![0.0]));
        clips[1]
            .flipbook_tracks
            .push(clips[1].flipbook_tracks[0].clone());
        clips[2]
            .palette_tracks
            .push(clips[2].palette_tracks[0].clone());

        let tracks = [
            SdfTrackIndex::Rigid(2),
            SdfTrackIndex::Flipbook(1),
            SdfTrackIndex::Palette(1),
        ];

        for (clip, track) in clips.into_iter().zip(tracks) {
            assert_eq!(
                clip_error(clip).0,
                Error::TrackTargetRepeated {
                    clip_id: U32Id::from_u32(0),
                    track,
                }
            );
        }

        let mut other_property = greet();
        let mut track = other_property.palette_tracks[0].clone();

        track.property = "roughness".to_owned();
        other_property.palette_tracks.push(track);

        state_with_clip(other_property).validate().unwrap();
    }

    #[test]
    fn a_track_s_times_start_at_zero_or_later_and_rise() {
        let mut clip = greet();

        clip.rigid_tracks[0] = offset_track(1, Vec::new());

        assert_eq!(
            clip_error(clip).1,
            "animations[0].rigidTracks[0] has no keys"
        );

        for (times, key) in [(vec![-0.5], 0), (vec![0.0, 0.5, 0.5], 2)] {
            let mut clip = greet();

            clip.rigid_tracks[0] = offset_track(1, times);

            let (error, message) = clip_error(clip);

            assert_eq!(
                error,
                Error::TrackTime {
                    clip_id: U32Id::from_u32(0),
                    track: SdfTrackIndex::Rigid(0),
                    key,
                }
            );

            assert_eq!(
                message,
                format!(
                    "animations[0].rigidTracks[0] key {key} breaks the time order, which starts \
                     at or after 0 and strictly increases"
                )
            );
        }
    }

    #[test]
    fn a_track_holds_a_value_per_key_or_three_per_cubic_key() {
        let mut clip = greet();

        clip.rigid_tracks[1] = rotation_track(2, vec![turn()]);

        assert_eq!(
            clip_error(clip).1,
            "animations[0].rigidTracks[1] holds 1 values, but its keys and interpolation take 3"
        );

        let mut clip = greet();

        clip.flipbook_tracks[0].frames.pop();

        assert_eq!(
            clip_error(clip).0,
            Error::TrackValueCount {
                clip_id: U32Id::from_u32(0),
                track: SdfTrackIndex::Flipbook(0),
                values: 1,
                expected: 2,
            }
        );
    }

    #[test]
    fn a_rotation_key_holds_a_rotation_between_angular_velocity_tangents() {
        let mut clip = greet();

        clip.rigid_tracks[1] = rotation_track(2, vec![turn(), turn(), spin()]);

        assert_eq!(
            clip_error(clip).1,
            "animations[0].rigidTracks[1] value 0 is a cubic key's tangent and must be an \
             angular velocity"
        );

        let mut clip = greet();
        let mut track = rotation_track(2, vec![spin()]);

        track.interpolation = SdfInterpolation::Linear;
        clip.rigid_tracks[1] = track;

        assert_eq!(
            clip_error(clip).0,
            Error::RotationTrackValue {
                clip_id: U32Id::from_u32(0),
                track: SdfTrackIndex::Rigid(1),
                value: 0,
                tangent: false,
            }
        );
    }

    #[test]
    fn a_clip_s_numbers_are_finite_and_its_keys_unique() {
        let mut clip = greet();

        clip.palette_tracks[0].values[1] =
            SdfPaletteTrackValue::Array(vec![SdfPaletteTrackValue::Float(f64::NAN)]);

        assert_eq!(
            clip_error(clip).1,
            "animations[0] holds the non-finite number NaN"
        );

        let entry = SdfMapEntry {
            key: "k".to_owned(),
            value: SdfValue::Null,
        };

        let mut clip = greet();

        clip.palette_tracks[0].values[1] =
            SdfPaletteTrackValue::Object(SdfMap::new(vec![entry.clone(), entry]));

        assert_eq!(
            clip_error(clip).0,
            Error::RepeatedMapKey {
                entry_id: SdfEntryId::Clip(U32Id::from_u32(0)),
                key: "k".to_owned(),
            }
        );
    }

    #[test]
    fn a_clip_name_points_into_animations() {
        let mut state = state_with_clip(greet());

        state.names.clips = vec![("wave".to_owned(), U32Id::from_u32(1))];

        assert_eq!(
            state.validate().unwrap_err().to_string(),
            "names.clips gives `wave` to animations[1], past the end of animations"
        );
    }
}
