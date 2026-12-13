use crate::{
    BVoxClip, BVoxEffectiveProperty, BVoxHierarchyNode, BVoxMaterial, BVoxObject, BVoxPalette,
    BVoxProperty, BVoxValuePool, BVoxValuePoolValue, Error, Result, VoxClip, VoxClipPose,
    VoxEffectivePalette, VoxEffectiveProperty, VoxFlipbookFrame, VoxHierarchyNode,
    VoxHierarchyNodeKind, VoxInterpolation, VoxMaterialValue, VoxNodeField, VoxObject, VoxPalette,
    VoxPaletteTrack, VoxPaletteTrackValues, VoxPropertyValue, VoxRigidTrack, VoxRigidTrackValues,
    VoxTrackIndex, VoxTransformField, VoxValuePool, check_clip, check_node_transform,
    first_cycle_node_index, hermite_value, round_to_int,
};
use branded_id::{IdVec, U32Id, UsizeId, soa::IdList};
use std::{
    array,
    collections::{HashMap, HashSet},
};
use ty_math::{TyQuaternionExt, TyQuaternionF64, TyVector3F64, UNIT_ROTATION_TOLERANCE};

/// The scene of a voxel model: the read side of [`VoxMain`](crate::VoxMain),
/// which forwards to it.
///
/// This is the backing store. [`VoxMain`](crate::VoxMain) owns mutation logic
/// over these fields. The fields are crate-private so every mutation goes
/// through its cross-reference checks. An ext hook reads the scene through this
/// type.
#[derive(Debug, Default)]
pub struct VoxState {
    /// The shared value pools.
    pub(crate) value_pools: IdList<BVoxValuePool, VoxValuePool>,

    /// The shared palettes.
    pub(crate) palettes: IdList<BVoxPalette, VoxPalette>,

    /// The objects.
    pub(crate) objects: IdList<BVoxObject, VoxObject>,

    /// The hierarchy nodes.
    pub(crate) hierarchy_nodes: IdList<BVoxHierarchyNode, VoxHierarchyNode>,

    /// The scene's roots: hierarchy node ids.
    pub(crate) root_hierarchy_node_ids: Vec<U32Id<BVoxHierarchyNode>>,

    /// The clips.
    pub(crate) clips: IdList<BVoxClip, VoxClip>,
}

impl VoxState {
    /// Audits the full rule set. Every rule here is also enforced at a mutation
    /// point (a constructor, an insertion, or the mutation itself), so a state
    /// reached through the public API always passes; a failure reports a
    /// voxcore bug, never a caller error. The checks stay as the specification
    /// of what the mutations preserve:
    ///
    /// 1. every value pool value is within its kind's value domain
    /// 2. per palette:
    ///    1. every property names a live value pool
    ///    2. no property name repeats
    ///    3. every material value id is within its property's value pool
    /// 3. every object layer references a live palette (two layers may share
    ///    one), and every live-voxel sample material is within its layer's
    ///    palette
    /// 4. every child node, child object, and frame resolves, and no node lists
    ///    the same one twice
    /// 5. every root resolves, and no root repeats
    /// 6. every node transform has finite position and scale components, a
    ///    non-zero scale on each axis, and a unit-length rotation quaternion
    ///    within `1e-6`
    /// 7. the `child_node_ids` graph is acyclic
    /// 8. every flipbook rests on one of its frames
    /// 9. every clip's tracks drive live targets, one track per target, with
    ///    keys that fit what they drive
    ///
    /// A node may have several parents because the hierarchy is a DAG; that
    /// sharing is not a cycle.
    pub fn validate(&self) -> Result<()> {
        // Value pool values are within their kind's value domain. This runs
        // first, so a palette that reads a malformed value pool is reported
        // after the value pool it reads.
        for (value_pool_id, value_pool) in self.iter_value_pools() {
            if let Some(value_id) = value_pool.first_out_of_domain_value() {
                return Err(Error::ValuePoolValue {
                    value_pool_id,
                    value_id,
                });
            }
        }

        // Palette property rules: value pools resolve, names are unique, and
        // every value id is within its value pool.
        for (palette_id, palette) in self.iter_palettes() {
            let mut seen_property_names = HashSet::with_capacity(palette.property_count());
            for (property_id, property) in palette.iter_properties() {
                let value_pool =
                    self.value_pool(property.value_pool_id)
                        .ok_or(Error::PropertyValuePool {
                            palette_id,
                            property_id,
                            value_pool_id: property.value_pool_id,
                        })?;

                if !seen_property_names.insert(property.name.as_str()) {
                    return Err(Error::DuplicatePropertyName {
                        name: property.name.clone(),
                    });
                }

                for material_id in palette.iter_materials() {
                    let value_id = palette
                        .value_id(material_id, property_id)
                        .expect("a material has a value id for every property");
                    if !value_pool.contains_value(value_id) {
                        return Err(Error::MaterialValue {
                            palette_id,
                            property_id,
                            material_id,
                        });
                    }
                }
            }
        }

        // Object layer palette refs and live-voxel sample materials. Checks are
        // by id retention, not index range, so they hold whether or not
        // releases have left the id pools with holes. Because two layers may
        // reference the same palette, there is no duplicate-layer rule.
        for (object_id, object) in self.iter_objects() {
            let mut layer_palettes = Vec::with_capacity(object.layer_count());
            for (layer_id, palette_id) in object.iter_layers() {
                let palette = self.palette(palette_id).ok_or(Error::PaletteRef {
                    object_id,
                    palette_id,
                })?;
                layer_palettes.push((layer_id, palette));
            }

            // Every live voxel samples a material within each layer's palette.
            // Layer-major so each layer's sample column is read once.
            for &(layer_id, palette) in &layer_palettes {
                let samples = object
                    .iter_live_samples(layer_id)
                    .expect("an iterated layer is one of the object's layers");

                for (voxel_id, material_id) in samples {
                    if !palette.contains_material(material_id) {
                        return Err(Error::SampleMaterial {
                            object_id,
                            voxel_id,
                            material_id,
                        });
                    }
                }
            }
        }

        // Node children; retention-checked before the cycle pass.
        for (node_id, node) in self.iter_hierarchy_nodes() {
            self.check_node_children(node_id, node.child_node_ids(), node.placed_object_ids())?;
            check_node_transform(node_id, &node.transform)?;

            if let VoxHierarchyNodeKind::Flipbook {
                rest_frame,
                frame_ids,
            } = &node.kind
                && *rest_frame >= frame_ids.len()
            {
                return Err(Error::FlipbookRestFrame {
                    node_id,
                    rest_frame: *rest_frame,
                    frame_count: frame_ids.len(),
                });
            }
        }

        // Roots.
        let mut seen_root_ids = HashSet::with_capacity(self.root_hierarchy_node_ids.len());

        for &root_id in &self.root_hierarchy_node_ids {
            if self.hierarchy_node(root_id).is_none() {
                return Err(Error::Root { root_id });
            }
            if !seen_root_ids.insert(root_id) {
                return Err(Error::DuplicateRoot { root_id });
            }
        }

        // Acyclicity; every child is now known live. Works over the retained
        // node ids by position, so it holds whether or not the node id pool has
        // holes.
        let node_ids: Vec<_> = self.hierarchy_nodes.ids().iter().collect();

        let index_of: HashMap<U32Id<BVoxHierarchyNode>, usize> = node_ids
            .iter()
            .enumerate()
            .map(|(node_index, &node_id)| (node_id, node_index))
            .collect();

        let children: Vec<&[U32Id<BVoxHierarchyNode>]> = self
            .hierarchy_nodes
            .iter()
            .map(|(_, node)| node.child_node_ids())
            .collect();

        if let Some(node_index) = first_cycle_node_index(&children, &index_of) {
            return Err(Error::Cycle {
                node_id: node_ids[node_index],
            });
        }

        for (_, clip) in self.iter_clips() {
            check_clip(self, clip)?;
        }

        Ok(())
    }

    /// Checks the children of node `node_id`: each is one of this state's and
    /// none repeats.
    pub(crate) fn check_node_children(
        &self,
        node_id: U32Id<BVoxHierarchyNode>,
        child_node_ids: &[U32Id<BVoxHierarchyNode>],
        child_object_ids: &[U32Id<BVoxObject>],
    ) -> Result<()> {
        let mut seen_child_node_ids = HashSet::with_capacity(child_node_ids.len());
        for &child_id in child_node_ids {
            if self.hierarchy_node(child_id).is_none() {
                return Err(Error::ChildNode { node_id, child_id });
            }
            if !seen_child_node_ids.insert(child_id) {
                return Err(Error::DuplicateChildNode { node_id, child_id });
            }
        }

        let mut seen_child_object_ids = HashSet::with_capacity(child_object_ids.len());
        for &object_id in child_object_ids {
            if self.object(object_id).is_none() {
                return Err(Error::ChildObject { node_id, object_id });
            }
            if !seen_child_object_ids.insert(object_id) {
                return Err(Error::DuplicateChildObject { node_id, object_id });
            }
        }

        Ok(())
    }

    /// Checks a node about to be inserted at listing position `node_index` of
    /// its batch, resolving child nodes against this state and the batch's
    /// prospective `batch_ids`.
    pub(crate) fn check_inserted_node(
        &self,
        node: &VoxHierarchyNode,
        node_index: usize,
        batch_ids: &HashSet<U32Id<BVoxHierarchyNode>>,
    ) -> Result<()> {
        let mut seen_child_node_ids = HashSet::with_capacity(node.child_node_ids().len());

        for &child_id in node.child_node_ids() {
            if self.hierarchy_node(child_id).is_none() && !batch_ids.contains(&child_id) {
                return Err(Error::UnknownHierarchyNode { node_id: child_id });
            }

            if !seen_child_node_ids.insert(child_id) {
                return Err(Error::InsertedDuplicateChildNode {
                    index: node_index,
                    child_id,
                });
            }
        }

        let mut seen_child_object_ids = HashSet::with_capacity(node.placed_object_ids().len());

        for &object_id in node.placed_object_ids() {
            if self.object(object_id).is_none() {
                return Err(Error::UnknownObject { object_id });
            }

            if !seen_child_object_ids.insert(object_id) {
                return Err(Error::InsertedDuplicateChildObject {
                    index: node_index,
                    object_id,
                });
            }
        }

        // The rotation needs no finiteness guard of its own: a non-finite
        // component fails the unit-length check.
        let position = node.transform.position;
        let scale = node.transform.scale;
        if !position.is_finite() || !scale.is_finite() {
            return Err(Error::InsertedNonFiniteTransform { index: node_index });
        }

        if scale.x == 0.0 || scale.y == 0.0 || scale.z == 0.0 {
            return Err(Error::InsertedZeroScale { index: node_index });
        }

        if !node
            .transform
            .rotation
            .is_normalized_within(UNIT_ROTATION_TOLERANCE)
        {
            return Err(Error::InsertedNonUnitRotation { index: node_index });
        }

        if let VoxHierarchyNodeKind::Flipbook {
            rest_frame,
            frame_ids,
        } = &node.kind
            && *rest_frame >= frame_ids.len()
        {
            return Err(Error::InsertedFlipbookRestFrame {
                index: node_index,
                rest_frame: *rest_frame,
                frame_count: frame_ids.len(),
            });
        }

        Ok(())
    }

    /// The clip `id`, or `None` if not one of this state's.
    pub fn clip(&self, id: U32Id<BVoxClip>) -> Option<&VoxClip> {
        self.clips.get(id)
    }

    /// Number of clips.
    pub fn clip_count(&self) -> usize {
        self.clips.len()
    }

    /// Clips in listing order, as `(id, clip)`.
    pub fn iter_clips(&self) -> impl Iterator<Item = (U32Id<BVoxClip>, &VoxClip)> + '_ {
        self.clips.iter()
    }

    /// Maps each clip's label to its id. Errors if two clips share a label.
    pub fn clip_ids_by_name(&self) -> Result<HashMap<&str, U32Id<BVoxClip>>> {
        let mut clip_ids = HashMap::with_capacity(self.clips.len());

        for (clip_id, clip) in self.iter_clips() {
            if clip_ids.insert(clip.name.as_str(), clip_id).is_some() {
                return Err(Error::DuplicateClipName {
                    name: clip.name.clone(),
                });
            }
        }

        Ok(clip_ids)
    }

    /// The clips with a track that drives hierarchy node `id`, in listing
    /// order.
    pub fn clip_ids_driving_hierarchy_node(
        &self,
        id: U32Id<BVoxHierarchyNode>,
    ) -> Vec<U32Id<BVoxClip>> {
        self.iter_clips()
            .filter(|(_, clip)| {
                clip.rigid_tracks.iter().any(|track| track.node_id == id)
                    || clip.flipbook_tracks.iter().any(|track| track.node_id == id)
            })
            .map(|(clip_id, _)| clip_id)
            .collect()
    }

    /// The clips with a track that drives a material of palette `id`, in
    /// listing order.
    pub fn clip_ids_driving_palette(&self, id: U32Id<BVoxPalette>) -> Vec<U32Id<BVoxClip>> {
        self.iter_clips()
            .filter(|(_, clip)| {
                clip.palette_tracks
                    .iter()
                    .any(|track| track.palette_id == id)
            })
            .map(|(clip_id, _)| clip_id)
            .collect()
    }

    /// What clip `id`'s tracks drive at `time` seconds. The first key's value
    /// applies to all times before the first key, and the last key's value
    /// applies to all times after the last key. Errors if:
    ///
    /// 1. `id` is not one of this state's clips
    /// 2. `time` is negative or not finite
    /// 3. a blend rounds to a value its target cannot take
    pub fn sample_clip(&self, id: U32Id<BVoxClip>, time: f64) -> Result<VoxClipPose> {
        let Some(clip) = self.clip(id) else {
            return Err(Error::UnknownClip { clip_id: id });
        };

        if !time.is_finite() || time < 0.0 {
            return Err(Error::ClipTime);
        }

        let slip = |track| Error::TrackSample { clip_id: id, track };

        let node_fields = clip
            .rigid_tracks
            .iter()
            .enumerate()
            .map(|(index, track)| {
                sample_rigid_track(track, time).ok_or_else(|| slip(VoxTrackIndex::Rigid(index)))
            })
            .collect::<Result<_>>()?;

        let flipbook_frames = clip
            .flipbook_tracks
            .iter()
            .map(|track| VoxFlipbookFrame {
                node_id: track.node_id,
                frame: track.frames[key_span(&track.times, time).held_key()],
            })
            .collect();

        let material_values = clip
            .palette_tracks
            .iter()
            .enumerate()
            .map(|(index, track)| {
                sample_palette_track(track, time).ok_or_else(|| slip(VoxTrackIndex::Palette(index)))
            })
            .collect::<Result<_>>()?;

        Ok(VoxClipPose {
            node_fields,
            flipbook_frames,
            material_values,
        })
    }

    /// The hierarchy node `id`, or `None` if not one of this state's.
    pub fn hierarchy_node(&self, id: U32Id<BVoxHierarchyNode>) -> Option<&VoxHierarchyNode> {
        self.hierarchy_nodes.get(id)
    }

    /// Number of hierarchy nodes.
    pub fn hierarchy_node_count(&self) -> usize {
        self.hierarchy_nodes.len()
    }

    /// Hierarchy nodes in listing order, as `(id, node)`.
    pub fn iter_hierarchy_nodes(
        &self,
    ) -> impl Iterator<Item = (U32Id<BVoxHierarchyNode>, &VoxHierarchyNode)> + '_ {
        self.hierarchy_nodes.iter()
    }

    /// Whether `target` is one of `from` or reachable from any of them through
    /// `child_node_ids`. The walk is iterative, so a deep chain cannot
    /// overflow the stack, and visits a shared node once.
    pub(crate) fn reaches_hierarchy_node(
        &self,
        from: &[U32Id<BVoxHierarchyNode>],
        target: U32Id<BVoxHierarchyNode>,
    ) -> bool {
        let mut visited = HashSet::new();
        let mut stack: Vec<U32Id<BVoxHierarchyNode>> = from.to_vec();

        while let Some(node_id) = stack.pop() {
            if node_id == target {
                return true;
            }

            if !visited.insert(node_id) {
                continue;
            }

            if let Some(node) = self.hierarchy_node(node_id) {
                stack.extend(node.child_node_ids().iter().copied());
            }
        }

        false
    }

    /// Resolves what `material_id` in `palette_id` draws for `property_id`: the
    /// value pool the property draws from and the value id it holds in that
    /// value pool. `None` if any id is not this state's, `property_id` is not
    /// `palette_id`'s, or the property names a value pool this state does not
    /// hold. Read the value at that id out of the returned value pool by the
    /// value pool's kind.
    pub fn material_value(
        &self,
        palette_id: U32Id<BVoxPalette>,
        material_id: U32Id<BVoxMaterial>,
        property_id: U32Id<BVoxProperty>,
    ) -> Option<(&VoxValuePool, U32Id<BVoxValuePoolValue>)> {
        let palette = self.palette(palette_id)?;
        let value_id = palette.value_id(material_id, property_id)?;
        let value_pool = self.value_pool(palette.property(property_id)?.value_pool_id)?;
        Some((value_pool, value_id))
    }

    /// Objects in listing order, as `(id, object)`.
    pub fn iter_objects(&self) -> impl Iterator<Item = (U32Id<BVoxObject>, &VoxObject)> + '_ {
        self.objects.iter()
    }

    /// The object `id`, or `None` if not one of this state's.
    pub fn object(&self, id: U32Id<BVoxObject>) -> Option<&VoxObject> {
        self.objects.get(id)
    }

    /// Number of objects.
    pub fn object_count(&self) -> usize {
        self.objects.len()
    }

    /// The effective palette of `object`, resolving its layer override rule
    /// once. Layers are walked front to back, each palette property landing at
    /// its name's entry, so the last supplying layer wins while the first fixes
    /// the entry's position. Errors if a layer references a palette that is not
    /// one of this state's.
    pub fn effective_palette<'a>(
        &'a self,
        object: &'a VoxObject,
    ) -> Result<VoxEffectivePalette<'a>> {
        let mut properties: IdVec<BVoxEffectiveProperty, VoxEffectiveProperty<'a>> =
            IdVec::default();

        let mut property_id_by_name: HashMap<&'a str, UsizeId<BVoxEffectiveProperty>> =
            HashMap::new();

        for (layer_id, palette_id) in object.iter_layers() {
            let Some(palette) = self.palette(palette_id) else {
                return Err(Error::LayerPaletteRef {
                    layer_id,
                    palette_id,
                });
            };

            for (property_id, property) in palette.iter_properties() {
                let value_pool = self
                    .value_pool(property.value_pool_id)
                    .expect("a property names a live value pool");

                let entry = VoxEffectiveProperty {
                    name: property.name.as_str(),
                    layer_id,
                    palette_id,
                    palette,
                    property_id,
                    value_pool,
                };

                match property_id_by_name.get(property.name.as_str()) {
                    Some(&effective_id) => properties[effective_id] = entry,

                    None => {
                        let effective_id = properties.push(entry);
                        property_id_by_name.insert(property.name.as_str(), effective_id);
                    }
                }
            }
        }

        Ok(VoxEffectivePalette {
            object,
            properties,
            property_id_by_name,
        })
    }

    /// Palettes in listing order, as `(id, palette)`.
    pub fn iter_palettes(&self) -> impl Iterator<Item = (U32Id<BVoxPalette>, &VoxPalette)> + '_ {
        self.palettes.iter()
    }

    /// The palette `id`, or `None` if not one of this state's.
    pub fn palette(&self, id: U32Id<BVoxPalette>) -> Option<&VoxPalette> {
        self.palettes.get(id)
    }

    /// Number of shared palettes.
    pub fn palette_count(&self) -> usize {
        self.palettes.len()
    }

    /// The scene's roots: hierarchy node ids.
    pub fn root_hierarchy_node_ids(&self) -> &[U32Id<BVoxHierarchyNode>] {
        &self.root_hierarchy_node_ids
    }

    /// Value pools in listing order, as `(id, value_pool)`.
    pub fn iter_value_pools(
        &self,
    ) -> impl Iterator<Item = (U32Id<BVoxValuePool>, &VoxValuePool)> + '_ {
        self.value_pools.iter()
    }

    /// The value pool `id`, or `None` if not one of this state's.
    pub fn value_pool(&self, id: U32Id<BVoxValuePool>) -> Option<&VoxValuePool> {
        self.value_pools.get(id)
    }

    /// Number of shared value pools.
    pub fn value_pool_count(&self) -> usize {
        self.value_pools.len()
    }
}

/// Where a sampled time falls among a track's key times.
#[derive(Clone, Copy)]
enum KeySpan {
    /// Held at a key: the time lies before the first key, or at or after the
    /// last.
    Key(usize),

    /// Between key `key` and the next, `fraction` of the way along a stretch
    /// `length` seconds long.
    Between {
        key: usize,

        fraction: f64,

        length: f64,
    },
}

impl KeySpan {
    /// The key a stepping track shows.
    fn held_key(self) -> usize {
        match self {
            KeySpan::Key(key) | KeySpan::Between { key, .. } => key,
        }
    }
}

fn key_span(times: &[f64], time: f64) -> KeySpan {
    let next = times.partition_point(|&key_time| key_time <= time);

    if next == 0 {
        return KeySpan::Key(0);
    }

    if next == times.len() {
        return KeySpan::Key(next - 1);
    }

    let key = next - 1;

    let length = times[next] - times[key];

    KeySpan::Between {
        key,
        fraction: (time - times[key]) / length,
        length,
    }
}

/// Whether a track blends at `span` instead of showing a stored value.
fn blends(interpolation: VoxInterpolation, span: KeySpan) -> bool {
    interpolation != VoxInterpolation::Step && matches!(span, KeySpan::Between { .. })
}

/// A track's components at `span`. `value` gives the track's value at an
/// index, where a cubic spline stores an in-tangent, the value, and an
/// out-tangent per key.
fn blend<const N: usize>(
    interpolation: VoxInterpolation,
    span: KeySpan,
    value: impl Fn(usize) -> [f64; N],
) -> [f64; N] {
    let KeySpan::Between {
        key,
        fraction,
        length,
    } = span
    else {
        let key = span.held_key();

        return match interpolation {
            VoxInterpolation::Step | VoxInterpolation::Linear => value(key),
            VoxInterpolation::CubicSpline => value(3 * key + 1),
        };
    };

    match interpolation {
        VoxInterpolation::Step => value(key),

        VoxInterpolation::Linear => {
            let (start, end) = (value(key), value(key + 1));

            array::from_fn(|component| {
                start[component] * (1.0 - fraction) + end[component] * fraction
            })
        }

        VoxInterpolation::CubicSpline => {
            let (start, out_tangent) = (value(3 * key + 1), value(3 * key + 2));

            let (in_tangent, end) = (value(3 * key + 3), value(3 * key + 4));

            array::from_fn(|component| {
                hermite_value(
                    start[component],
                    out_tangent[component] * length,
                    end[component],
                    in_tangent[component] * length,
                    fraction,
                )
            })
        }
    }
}

/// Float components at `span`, or `None` if a blend rounded to an infinity.
fn sample_floats<const N: usize>(
    interpolation: VoxInterpolation,
    span: KeySpan,
    value: impl Fn(usize) -> [f64; N],
) -> Option<[f64; N]> {
    let floats = blend(interpolation, span, value);

    let finite = floats.iter().all(|float| float.is_finite());

    (finite || !blends(interpolation, span)).then_some(floats)
}

/// Int components at `span`, a blend rounding to the nearest integer, halves
/// away from zero. `None` if one rounds outside the int value domain.
fn sample_ints<const N: usize>(
    interpolation: VoxInterpolation,
    span: KeySpan,
    value: impl Fn(usize) -> [i64; N],
) -> Option<[i64; N]> {
    let floats = blend(interpolation, span, |index| {
        value(index).map(|int| int as f64)
    });

    let mut ints = [0; N];

    for (int, float) in ints.iter_mut().zip(floats) {
        *int = round_to_int(float)?;
    }

    Some(ints)
}

/// A linear rotation blends along the shortest arc. A cubic one blends its
/// components and normalizes, which fails on a blend with no direction.
fn sample_rotation(
    rotations: &[TyQuaternionF64],
    interpolation: VoxInterpolation,
    span: KeySpan,
) -> Option<TyQuaternionF64> {
    match (interpolation, span) {
        (VoxInterpolation::Linear, KeySpan::Between { key, fraction, .. }) => {
            Some(rotations[key].slerp(rotations[key + 1], fraction))
        }

        (VoxInterpolation::CubicSpline, KeySpan::Between { .. }) => {
            let blended = TyQuaternionF64::from_array(blend(interpolation, span, |index| {
                rotations[index].to_array()
            }));

            let length_squared = blended.length_squared();

            (length_squared > 0.0 && length_squared.is_finite()).then(|| blended.normalize())
        }

        _ => Some(TyQuaternionF64::from_array(blend(
            interpolation,
            span,
            |index| rotations[index].to_array(),
        ))),
    }
}

/// A rigid track's field at `time`, or `None` if a blend rounded to a value
/// the field cannot take.
fn sample_rigid_track(track: &VoxRigidTrack, time: f64) -> Option<VoxNodeField> {
    let span = key_span(&track.times, time);

    let interpolation = track.interpolation;

    let field = match &track.values {
        VoxRigidTrackValues::Position(positions) => {
            let position = sample_floats(interpolation, span, |index| positions[index].to_array())?;

            VoxTransformField::Position(TyVector3F64::from_array(position))
        }

        VoxRigidTrackValues::Rotation(rotations) => {
            VoxTransformField::Rotation(sample_rotation(rotations, interpolation, span)?)
        }

        VoxRigidTrackValues::Scale(scales) => {
            let scale = sample_floats(interpolation, span, |index| scales[index].to_array())?;

            if scale.contains(&0.0) {
                return None;
            }

            VoxTransformField::Scale(TyVector3F64::from_array(scale))
        }
    };

    Some(VoxNodeField {
        node_id: track.node_id,
        field,
    })
}

/// A palette track's value at `time`, or `None` if a blend rounded to a value
/// the property cannot take.
fn sample_palette_track(track: &VoxPaletteTrack, time: f64) -> Option<VoxMaterialValue> {
    let span = key_span(&track.times, time);

    let interpolation = track.interpolation;

    let value = match &track.values {
        VoxPaletteTrackValues::Bool(values) => VoxPropertyValue::Bool(values[span.held_key()]),

        VoxPaletteTrackValues::Json(values) => {
            VoxPropertyValue::Json(values[span.held_key()].clone())
        }

        VoxPaletteTrackValues::String(values) => {
            VoxPropertyValue::String(values[span.held_key()].clone())
        }

        VoxPaletteTrackValues::Float(values) => {
            let [float] = sample_floats(interpolation, span, |index| [values[index]])?;

            VoxPropertyValue::Float(float)
        }

        VoxPaletteTrackValues::Int(values) => {
            let [int] = sample_ints(interpolation, span, |index| [values[index]])?;

            VoxPropertyValue::Int(int)
        }

        VoxPaletteTrackValues::Vec2Float(values) => {
            VoxPropertyValue::Vec2Float(sample_floats(interpolation, span, |index| values[index])?)
        }

        VoxPaletteTrackValues::Vec2Int(values) => {
            VoxPropertyValue::Vec2Int(sample_ints(interpolation, span, |index| values[index])?)
        }

        VoxPaletteTrackValues::Vec3Float(values) => {
            VoxPropertyValue::Vec3Float(sample_floats(interpolation, span, |index| values[index])?)
        }

        VoxPaletteTrackValues::Vec3Int(values) => {
            VoxPropertyValue::Vec3Int(sample_ints(interpolation, span, |index| values[index])?)
        }

        VoxPaletteTrackValues::Vec4Float(values) => {
            VoxPropertyValue::Vec4Float(sample_floats(interpolation, span, |index| values[index])?)
        }

        VoxPaletteTrackValues::Vec4Int(values) => {
            VoxPropertyValue::Vec4Int(sample_ints(interpolation, span, |index| values[index])?)
        }
    };

    Some(VoxMaterialValue {
        palette_id: track.palette_id,
        material_id: track.material_id,
        property_id: track.property_id,
        value,
    })
}
